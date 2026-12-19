//! Bộ GIẢI hình sửa tiếp xúc của vùng mí (MAT-5.2): tìm một delta (sinh ở bên trái, lật gương sang phải) để một
//! nhóm dáng (mỗi dáng chạy cả bên trái lẫn ảnh gương bên phải) hết cặp da cắt mới và không ép da vào nhãn cầu —
//! lặp: lõi `mi_cap` cho đẩy trên các dáng còn xuyên, gộp trung bình theo đỉnh, cộng vào đích tích luỹ, lan điều hoà
//! trong bán kính trắc địa, lật gương. Dò song song theo dáng (luồng chuẩn), gộp theo thứ tự cố định — tất định.
//! Cách ghép delta thành hình sửa: `mi_tiep_ho`.

use crate::go_cai_cap::Day;
use crate::go_cai_lan::{gop_day, lan_dieu_hoa_tu};
use crate::kieu::{NutArkit, RaVung, TrongNut, Vec3};
use crate::mi::mi_gian::ChongGian;
use crate::mi::mi_kin::Kin;
use crate::mi_cap::{BoGo, NhoCat};
use crate::mi_khe::NhoKhe;

/// Nhớ giữa các vòng của MỘT dáng một bên: dò cắt (`mi_cap`) và đo khe nhắm (`mi_khe`) — chỉ để khỏi tính lại phần
/// không đổi, kết quả trùng bit.
#[derive(Default)]
pub struct NhoDang {
    cat: Option<NhoCat>,
    khe: Option<NhoKhe>,
}
use crate::mi_sua::dang_xuong;
use crate::moi_guong::lat;
use crate::nhan_cau::quay_nhin;
use xuong_mat::tron::kich_hoat;
use xuong_mat_hinh::kieu::Ke;
use NutArkit::*;

/// Số vòng tối đa chỉ còn đẩy mềm (chống giãn / lật / khép kín) — giới hạn thời gian dựng.
const VONG_MEM: usize = 70;
/// Số luồng đang giải một bài (`giai_nhieu`): ít hơn số lõi thì một bài tách hai bên / các dáng ra luồng phụ (đuôi
/// dài của các bài nhắm kín chạy nhiều vòng). Chỉ đổi lịch chạy, không đổi kết quả.
static BAN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn so_luong() -> usize {
    std::thread::available_parallelism().map_or(1, |x| x.get()).clamp(1, 16)
}

/// Một bài của bộ giải: nhóm dáng trái + cờ chống giãn / lật.
pub type Bai = (Vec<TrongNut>, bool);

/// Núm mắt bên trái → bên phải.
pub const CAP_NUT: [(NutArkit, NutArkit); 7] = [
    (EyeBlinkLeft, EyeBlinkRight),
    (EyeSquintLeft, EyeSquintRight),
    (EyeWideLeft, EyeWideRight),
    (EyeLookUpLeft, EyeLookUpRight),
    (EyeLookDownLeft, EyeLookDownRight),
    (EyeLookOutLeft, EyeLookOutRight),
    (EyeLookInLeft, EyeLookInRight),
];

/// Trọng số ảnh gương (núm mắt trái → phải).
pub fn sang_phai(w: &TrongNut) -> TrongNut {
    let mut r = [0.0f32; 52];
    CAP_NUT.iter().for_each(|(l, p)| r[p.chi_so()] = w[l.chi_so()]);
    r
}

/// Dáng đầy đủ của vùng mí (xương + mọi hình sửa đã có).
pub fn dang(ra: &RaVung, nen: &[Vec3], w: &TrongNut) -> Vec<Vec3> {
    let mut p = dang_xuong(ra, nen, w);
    for s in &ra.sua {
        let k = kich_hoat(s, w);
        if k > 0.0 {
            s.hinh.chi_so.iter().zip(&s.hinh.delta_khung).for_each(|(&i, d)| p[i as usize] += Vec3::from(*d) * k);
        }
    }
    p
}

/// Bộ giải.
pub struct Giai<'a> {
    pub bo: &'a BoGo,
    pub ke: Ke,
    pub nen: &'a [Vec3],
    /// Bán kính trắc địa lan điều hoà (m).
    pub lan: f32,
    pub so_vong: usize,
    /// Nhóm đỉnh dải mí trùng vị trí (≥ 2 đỉnh).
    pub trung: Vec<Vec<u32>>,
    /// Dáng nhắm kín bên trái đã hết cắt: đẩy khép khe nhắm (`mi_kin`) — None = không xét.
    pub kin: Option<&'a Kin<'a>>,
    /// Dáng đã hết cắt: đẩy chống giãn cạnh (`mi_gian`, gộp cùng đẩy khép kín) — None = không xét.
    pub gian: Option<&'a ChongGian>,
}

/// Nhóm đỉnh trong `chon` trùng vị trí (làm tròn 0,1 µm).
pub fn nhom_trung(dinh: &[Vec3], chon: &[bool]) -> Vec<Vec<u32>> {
    let mut bam: std::collections::BTreeMap<(i64, i64, i64), Vec<u32>> = std::collections::BTreeMap::new();
    for (i, p) in dinh.iter().enumerate().filter(|(i, _)| chon.get(*i).copied().unwrap_or(false)) {
        let k = |x: f32| (f64::from(x) * 1e7).round() as i64;
        bam.entry((k(p.x), k(p.y), k(p.z))).or_default().push(i as u32);
    }
    bam.into_values().filter(|v| v.len() > 1).collect()
}

impl Giai<'_> {
    /// Đẩy của các dáng (k, bên) trong `viec` và cờ CỨNG (còn cắt da); trả theo thứ tự `viec`. Dáng hết cắt nhận đẩy
    /// mềm: chống giãn + khép kín. `mem`: bài có chống giãn / lật. `nho[k][bên]`: nhớ của từng dáng giữa các vòng
    /// (`NhoDang`). Còn lõi rảnh thì các dáng chạy song song (kết quả theo thứ tự `viec` — tất định).
    fn do_day(&self, goc: &[[Vec<Vec3>; 2]], ws: &[TrongNut], d: &[Vec3], viec: &[(usize, usize)], mem: bool, nho: &mut [[NhoDang; 2]]) -> Vec<(Vec<Day>, bool)> {
        let mut o: Vec<Option<&mut NhoDang>> = nho.iter_mut().flat_map(|x| x.iter_mut()).map(Some).collect();
        let mut viec_nho: Vec<((usize, usize), &mut NhoDang)> = viec.iter().filter_map(|&(k, b)| o.get_mut(2 * k + b).and_then(Option::take).map(|x| ((k, b), x))).collect();
        let mot = |((k, ben), nh): &mut ((usize, usize), &mut NhoDang)| self.mot_dang(&goc[*k][*ben], &ws[*k], d, *ben, mem, nh);
        if viec_nho.len() < 2 || BAN.load(std::sync::atomic::Ordering::Relaxed) * 2 > so_luong() {
            return viec_nho.iter_mut().map(mot).collect();
        }
        std::thread::scope(|s| {
            let (dau, sau) = viec_nho.split_at_mut(1);
            let tay: Vec<_> = sau.iter_mut().map(|x| s.spawn(move || mot(x))).collect();
            let mut kq = vec![mot(&mut dau[0])];
            kq.extend(tay.into_iter().map(|t| t.join().unwrap_or_default()));
            kq
        })
    }

    /// Đẩy của MỘT dáng (bên `ben`, dáng gốc `goc` + delta `d`, trọng số trái `w`) và cờ còn cắt.
    fn mot_dang(&self, goc: &[Vec3], w: &TrongNut, d: &[Vec3], ben: usize, mem: bool, nho: &mut NhoDang) -> (Vec<Day>, bool) {
        let q: Vec<Vec3> = goc.iter().zip(d).map(|(a, b)| *a + *b).collect();
        let wb = if ben == 0 { *w } else { sang_phai(w) };
        let v = self.bo.day(self.nen, &q, ben, quay_nhin(&wb, ben), &mut nho.cat);
        if !v.is_empty() {
            return (v, true);
        }
        let mut m: Vec<Day> = match self.gian.filter(|_| mem) {
            Some(g) => g.day(&q, ben, &self.bo.dong).into_iter().filter_map(|(i, h, x)| self.bo.ve_trai(i, h).map(|(j, h)| (j, h, x))).collect(),
            None => Vec::new(),
        };
        if let Some(kin) = self.kin.filter(|kin| ben == 0 && kin.xet(w)) {
            m.extend(kin.day(&q, w, &mut nho.khe));
        }
        (m, false)
    }
    /// Họ dáng `ws` (bên trái và ảnh gương, trên dáng hiện có của `ra`) cần chống giãn / lật: có dáng giãn cạnh quá
    /// ngưỡng bật hoặc lật tam giác. Quyết theo CẢ HỌ (mọi mốc cùng bật hay cùng tắt) để đa thức ghép qua mốc trơn.
    pub fn can_chong(&self, ra: &RaVung, ws: &[TrongNut]) -> bool {
        let Some(g) = self.gian else { return false };
        ws.iter().any(|w| g.vuot(&dang(ra, self.nen, w), 0) || g.vuot(&dang(ra, self.nen, &sang_phai(w)), 1))
    }

    /// Nhiều bài độc lập (mỗi bài một nhóm dáng + cờ chống giãn) trên cùng `ra`, song song theo bài (luồng chuẩn); kết
    /// quả theo thứ tự bài — tất định.
    pub fn giai_nhieu(&self, ra: &RaVung, bai: &[Bai]) -> Vec<Vec<Vec3>> {
        let so = so_luong();
        if bai.len() <= 1 || so == 1 {
            return bai.iter().map(|(ws, m)| self.giai(ra, ws, *m)).collect();
        }
        // Chia việc ĐỘNG (bài dài ngắn rất khác nhau): mỗi luồng lấy bài kế tiếp; kết quả xếp lại theo chỉ số — tất định.
        let ke_tiep = std::sync::atomic::AtomicUsize::new(0);
        let mut kq: Vec<(usize, Vec<Vec3>)> = std::thread::scope(|s| {
            let tay: Vec<_> = (0..so.min(bai.len()))
                .map(|_| {
                    s.spawn(|| {
                        let mut v = Vec::new();
                        loop {
                            let k = ke_tiep.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            let Some((ws, m)) = bai.get(k) else { break v };
                            BAN.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            v.push((k, self.giai(ra, ws, *m)));
                            BAN.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
                        }
                    })
                })
                .collect();
            // Luồng hỏng (không xảy ra ở mã thuần tính) → bài của nó nhận delta 0 bên dưới.
            tay.into_iter().flat_map(|t| t.join().unwrap_or_default()).collect()
        });
        kq.sort_by_key(|x| x.0);
        let mut ra_kq = vec![vec![Vec3::ZERO; self.nen.len()]; bai.len()];
        kq.into_iter().for_each(|(k, d)| ra_kq[k] = d);
        ra_kq
    }
    /// Delta làm sạch mọi dáng trái `ws` và ảnh gương của chúng (0 nếu đã sạch); `mem` = thêm chống giãn / lật.
    pub fn giai(&self, ra: &RaVung, ws: &[TrongNut], mem: bool) -> Vec<Vec3> {
        let n = self.nen.len();
        let mut d = vec![Vec3::ZERO; n];
        let mut dich: Vec<Option<Vec3>> = vec![None; n];
        let goc: Vec<[Vec<Vec3>; 2]> = ws.iter().map(|w| [dang(ra, self.nen, w), dang(ra, self.nen, &sang_phai(w))]).collect();
        let tat: Vec<(usize, usize)> = (0..ws.len()).flat_map(|k| [(k, 0), (k, 1)]).collect();
        let mut viec = tat.clone();
        let mut nho: Vec<[NhoDang; 2]> = ws.iter().map(|_| Default::default()).collect();
        // Delta cuối cùng mà mọi dáng đang xét đã hết cắt (đẩy mềm có thể chưa xong khi hết vòng).
        let (mut tot, mut vong_mem): (Option<Vec<Vec3>>, usize) = (None, 0);
        for _ in 0..self.so_vong {
            let kq = self.do_day(&goc, ws, &d, &viec, mem, &mut nho);
            let mut day: Vec<Day> = Vec::new();
            let mut con = Vec::new();
            let mut cung = false;
            for (v, (dk, c)) in viec.iter().zip(kq) {
                cung |= c;
                if !dk.is_empty() {
                    con.push(*v);
                    day.extend(dk);
                }
            }
            let du = viec.len() == tat.len();
            if du && !cung {
                tot = Some(d.clone());
                vong_mem += 1;
                if vong_mem > VONG_MEM {
                    break;
                }
            }
            if day.is_empty() {
                if du {
                    break;
                }
                // Dáng đang xét đã sạch: kiểm lại mọi dáng.
                viec = tat.clone();
                continue;
            }
            // Còn cắt: chỉ xét lại dáng còn đẩy; hết cắt (chỉ đẩy mềm): xét mọi dáng — để biết lúc nào sạch hẳn.
            viec = if cung { con } else { tat.clone() };
            for (i, t) in gop_day(n, &day, &[]) {
                dich[i as usize] = Some(dich[i as usize].unwrap_or(d[i as usize]) + t);
            }
            let co_dinh: Vec<(u32, Vec3)> = (0..n).filter_map(|i| dich[i].map(|v| (i as u32, v))).collect();
            d = lan_dieu_hoa_tu(&self.ke, self.nen, &co_dinh, self.lan, &d);
            self.lat_sang_phai(&mut d);
        }
        // Hết vòng khi còn đẩy: lấy delta sạch cắt gần nhất (nếu có).
        tot.unwrap_or(d)
    }

    /// Đỉnh trùng vị trí (đường may UV chưa hàn) lấy trung bình — không rách da; rồi giữ phần bên trái, mỗi đỉnh
    /// bên phải = ảnh gương của cặp gương CỦA NÓ (0 nếu không có).
    fn lat_sang_phai(&self, d: &mut [Vec3]) {
        for nhom in &self.trung {
            let tb = nhom.iter().map(|&i| d[i as usize]).sum::<Vec3>() / nhom.len() as f32;
            nhom.iter().for_each(|&i| d[i as usize] = tb);
        }
        let trai = &self.bo.trai;
        for j in (0..d.len()).filter(|&j| !trai[j]) {
            d[j] = self.bo.guong.get(j).copied().flatten().map(|i| i as usize).filter(|&i| trai[i]).map_or(Vec3::ZERO, |i| lat(d[i]));
        }
    }
}
