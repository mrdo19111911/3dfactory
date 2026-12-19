//! Ghép lưới vải rộng đã mô phỏng vào lưới hiển thị sao cho lớp đồ ÔM bên dưới (quần trong áo khoác buộc eo…) không lòi
//! ra. Bộ giải không biết lớp đó: vật va chạm suy từ DA, và vòng ghim đi theo khớp cứng của cả vòng chứ không theo da
//! uốn → cạp tụt 1–2 cm, vải lún qua quần. Mỗi khung, từng đỉnh rộng: (1) gần ghim thì trộn về vị trí theo xương (LBS,
//! luôn nằm đúng ngoài đồ ôm); (2) còn lún qua điểm đồ ôm nằm dưới nó lúc nghỉ thì đẩy ra theo pháp tuyến của đồ ôm.
//! Chỉ sửa lưới hiển thị, không phản hồi vào bộ giải (không thêm dao động); O(số đỉnh rộng), không truy vấn khoảng cách.

use crate::kieu::{BoDo, LoaiManh, Vec3};
use xuong_kieu::kieu::phap_tuyen;
use xuong_va_cham::kc_luoi::KcLuoi;

/// Vải cách ghim (đường đi trên mặt vải) từ chừng này (m) trở ra thì đung đưa trọn vẹn; gần hơn thì trộn về LBS.
const DAI_TRON: f32 = 0.12;
/// Đồ ôm cách đỉnh rộng quá chừng này (m) ở dáng nghỉ thì không phải lớp ngay dưới nó.
const TAM_DUOI: f32 = 0.06;
/// Khe (m) giữ lại so với đồ ôm; đỉnh nghỉ sát hơn thì giữ đúng khe nghỉ.
const KHE: f32 = 0.004;
/// Đỉnh đã trượt ngang khỏi điểm đồ ôm của nó: đẩy trọn tới `TRUOT.0` m, thôi hẳn từ `TRUOT.1` m (dưới nó đã là chỗ
/// khác; đẩy tiếp thì vải giãn thành gai).
const TRUOT: (f32, f32) = (0.04, 0.08);

/// Một đỉnh rộng: phần đung đưa được giữ (0..1), đỉnh đồ ôm ngay dưới (`u32::MAX` = không có), khe phải giữ với nó (m).
#[derive(Clone, Copy)]
struct DinhRong {
    giu: f32,
    om: u32,
    khe: f32,
}

/// Chỉ số đỉnh theo lưới GỘP của bộ (các mảnh nối tiếp theo thứ tự `BoDo::manh`).
pub struct LopDuoi {
    /// (chỉ số mảnh, đỉnh đầu trong lưới gộp, từng đỉnh).
    manh: Vec<(usize, usize, Vec<DinhRong>)>,
}

impl LopDuoi {
    /// `bo` ở dáng nghỉ, đã mặc; `rong` = (chỉ số mảnh rộng, `RongNhanh::xa_ghim`) của từng mảnh đang mô phỏng.
    pub fn moi<'a>(bo: &BoDo, rong: impl Iterator<Item = (usize, &'a [f32])>) -> LopDuoi {
        let x: Vec<Vec3> = bo.manh.iter().flat_map(|m| m.dinh.iter().copied()).collect();
        let (mut tam, mut om, mut dau) = (Vec::new(), Vec::new(), vec![0usize]);
        for m in &bo.manh {
            let d = dau[dau.len() - 1];
            let t = m.tam.iter().map(|t| t.map(|i| i + d as u32));
            tam.extend(t.clone());
            if m.loai == LoaiManh::Om {
                om.extend(t);
            }
            dau.push(d + m.dinh.len());
        }
        let mut n = Vec::new();
        phap_tuyen(&x, &tam, &mut n);
        let kc = KcLuoi::moi(&x, &om);
        let dinh = |p: Vec3, xa: f32| {
            let w = (xa / DAI_TRON).min(1.0);
            let mut o = DinhRong { giu: w * w * (3.0 - 2.0 * w), om: u32::MAX, khe: 0.0 };
            let (q, t) = kc.diem_gan(p);
            if let Some(t) = om.get(t as usize).filter(|_| p.distance(q) < TAM_DUOI) {
                let g = t.iter().copied().min_by(|a, b| x[*a as usize].distance(q).total_cmp(&x[*b as usize].distance(q))).unwrap_or(t[0]);
                let m = n[g as usize];
                // Chỉ khi vải nằm về phía mặt ngoài của đồ ôm (không phải nắp kín bên trong, cạnh bên).
                if (p - q).dot(m) > 0.7 * p.distance(q) {
                    (o.om, o.khe) = (g, (p - x[g as usize]).dot(m).min(KHE));
                }
            }
            o
        };
        LopDuoi { manh: rong.map(|(i, xa)| (i, dau[i], bo.manh[i].dinh.iter().zip(xa).map(|(&p, &xa)| dinh(p, xa)).collect())).collect() }
    }

    /// Ghi mảnh `i` đã mô phỏng (`song`) vào lưới gộp: `x` đang giữ đỉnh LBS khung này, `n` = pháp tuyến LBS.
    pub fn ghep(&self, i: usize, song: &[Vec3], x: &mut [Vec3], n: &[Vec3]) {
        let Some((_, dau, ds)) = self.manh.iter().find(|m| m.0 == i) else { return };
        for ((k, &s), d) in (*dau..).zip(song).zip(ds) {
            let mut p = x[k].lerp(s, d.giu);
            if let Some(&m) = n.get(d.om as usize) {
                let lech = p - x[d.om as usize];
                let cao = lech.dot(m);
                let truot = (lech - m * cao).length();
                p += m * ((d.khe - cao).max(0.0) * ((TRUOT.1 - truot) / (TRUOT.1 - TRUOT.0)).clamp(0.0, 1.0));
            }
            x[k] = p;
        }
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::kieu::Manh;

    /// Tấm vuông 20 cm nằm ngang ở độ cao `y`, mặt hướng lên.
    fn tam(y: f32, loai: LoaiManh) -> Manh {
        let dinh = (0..121).map(|i| Vec3::new((i % 11) as f32 * 0.02, y, (i / 11) as f32 * 0.02)).collect();
        let o = (0..100u32).map(|i| i / 10 * 11 + i % 10);
        Manh { dinh, tam: o.flat_map(|i| [[i, i + 11, i + 1], [i + 1, i + 11, i + 12]]).collect(), loai, ..Default::default() }
    }

    /// Vải rộng `rong` trên (hoặc dưới) đồ ôm ở y = 0, cả tấm dời `d` so với LBS, cách ghim `xa` → đỉnh giữa tấm.
    fn giua(rong: f32, d: Vec3, xa: f32) -> Vec3 {
        let bo = BoDo { manh: vec![tam(0.0, LoaiManh::Om), tam(rong, LoaiManh::Rong)], ..Default::default() };
        let l = LopDuoi::moi(&bo, [(1, &[xa; 121][..])].into_iter());
        let mut x: Vec<Vec3> = bo.manh.iter().flat_map(|m| m.dinh.iter().copied()).collect();
        let song: Vec<Vec3> = bo.manh[1].dinh.iter().map(|p| *p + d).collect();
        l.ghep(1, &song, &mut x, &vec![Vec3::Y; 242]);
        assert_eq!(x[..121], bo.manh[0].dinh[..], "đồ ôm không được đổi");
        x[121 + 60] - bo.manh[1].dinh[60]
    }

    #[test]
    fn lun_qua_do_om_thi_day_ra_con_bay_ra_thi_giu() {
        let gan = |a: Vec3, b: Vec3| assert!(a.distance(b) < 1e-5, "{a} ≠ {b}");
        let xa = f32::INFINITY;
        gan(giua(0.01, Vec3::new(0.01, -0.03, 0.0), xa), Vec3::new(0.01, KHE - 0.01, 0.0)); // lún 2 cm dưới quần → khe 4 mm
        gan(giua(0.002, Vec3::new(0.0, -0.03, 0.0), xa), Vec3::ZERO); // nghỉ sát hơn 4 mm → giữ khe nghỉ
        gan(giua(0.01, Vec3::new(0.1, 0.05, 0.0), xa), Vec3::new(0.1, 0.05, 0.0)); // bay ra ngoài: nguyên
        gan(giua(0.01, Vec3::new(0.1, -0.05, 0.0), xa), Vec3::new(0.1, -0.05, 0.0)); // trượt đi 10 cm: không còn là chỗ ấy
        gan(giua(-0.01, Vec3::new(0.0, -0.03, 0.0), xa), Vec3::new(0.0, -0.03, 0.0)); // nằm DƯỚI đồ ôm: không đụng
        gan(giua(0.01, Vec3::new(0.1, 0.05, 0.0), 0.0), Vec3::ZERO); // ngay ghim: theo xương
    }
}
