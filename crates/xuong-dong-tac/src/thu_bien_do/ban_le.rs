//! Đoạn thử khớp bản lề + vặn cẳng tay: `_ban_le`, `_khuyu`, `_goi`, `_van_cang_tay` của `_dong_thu.py`
//! (md5 4e5f12b8…). Mọi hàm đặt CẢ HAI bên, trả góc (độ) của bên trái mỗi khung trong `sl`.

use std::ops::Range;

use crate::ban_le_that::ban_le_that;
use xuong_dong::gioi_han::{goc_the_gioi, vuot_thanh_phan, TrucKhop};
use xuong_dong::gioi_han_bang::tra_gioi_han;
use crate::kieu::{
    bat, dau_ben, dau_nghi, huong, q_truc, theo_ben, xoay_the_gioi, Ben, BoKhung, ChuyenDong, LoiDong, TenVrm,
    TRUOC, V3, PhanRa,
};

/// Kiểm `sl` nằm trong clip và dài bằng `p`.
pub fn kiem_doan(cd: &ChuyenDong, sl: &Range<usize>, p: &[f64]) -> Result<(), LoiDong> {
    if sl.end > cd.so_khung || sl.len() != p.len() || p.iter().any(|x| !x.is_finite()) {
        return Err(LoiDong::ThamSoSai(format!("thu_bien_do: đoạn {sl:?} / {} tiến độ không hợp với {} khung", p.len(), cd.so_khung)));
    }
    Ok(())
}

/// Dự phòng (độ) trừ vào biên xoắn/dạng khi đoán đường quay quanh f có rò hay không.
const DU_PHONG_DO: f64 = 0.3;

/// Quay quanh trục lý tưởng `pr.f` tới tiến độ cực trị (`pt`) có làm xoắn/dạng (đo trên trục đo `tr`) vượt biên
/// của bảng trừ `DU_PHONG_DO` không. Không có biên trong bảng → false (đường cũ).
fn ro_sang_dang(pr: &PhanRa, goc_max: f64, tr: &TrucKhop, ten: TenVrm, pt: [f64; 2]) -> bool {
    let Some(mut gh) = tra_gioi_han(ten) else { return false };
    let co = |(a, b): (f64, f64)| (a + DU_PHONG_DO, b - DU_PHONG_DO);
    (gh.xoan, gh.dang) = (co(gh.xoan), co(gh.dang));
    let phi_max = (goc_max.to_radians().cos() / pr.lam0.cos()).clamp(-1.0, 1.0).acos();
    pt.iter().any(|&x| {
        let g = goc_the_gioi(q_truc(pr.f, x * (phi_max - pr.phi0)), tr);
        let v = vuot_thanh_phan(&gh, g);
        v[0] > 0.0 || v[2] > 0.0
    })
}

/// Hướng nghỉ đầu xương `a` → đầu xương `b` (tên bên TRÁI, đổi theo `ben`).
pub fn doc(k: &BoKhung, ben: Ben, a: TenVrm, b: TenVrm) -> Result<V3, LoiDong> {
    Ok(huong(dau_nghi(k, bat(k, theo_ben(ben, a))?), dau_nghi(k, bat(k, theo_ben(ben, b))?)))
}

/// Gập khớp bản lề (ba xương bên TRÁI `ba` = trên, giữa, dưới; bên phải suy bằng `doi_ben`) từ TƯ THẾ NGHỈ tới
/// góc tuyệt đối `goc_max` độ: phần gập φ quanh trục lý tưởng f đi tuyến tính φ0 → φ_max (cos φ_max = cos goc_max /
/// cos λ0), lệch ngang λ0 giữ nguyên. Khung có trục bản lề THẬT xác định (`ban_le_that`, s > 0): quay quanh trục
/// thật n, góc tuyệt đối g0 → goc_max tuyến tính, không rò sang "dạng". `toi` = phía đoạn dưới đi tới khi gập.
/// Trả góc tuyệt đối thực bên trái.
pub fn ban_le(
    k: &BoKhung,
    cd: &mut ChuyenDong,
    sl: Range<usize>,
    p: &[f64],
    ba: [TenVrm; 3],
    toi: V3,
    goc_max: f64,
    theo_bang: bool,
) -> Result<Vec<f64>, LoiDong> {
    kiem_doan(cd, &sl, p)?;
    let mut goc = Vec::new();
    for ben in [Ben::Trai, Ben::Phai] {
        let [a, b, c] = ba.map(|t| bat(k, theo_ben(ben, t)));
        let (a, b, c) = (a?, b?, c?);
        let bl = ban_le_that(k, a, b, c, toi)?;
        let pr = bl.pr;
        // Gối (`theo_bang`): trục GẬP mà bảng giới hạn/phép đo định nghĩa trên chính khung này (`truc_do`). Dùng khi
        // phép đo có bù gập ≠ 0 (gối nghỉ gập thật), HOẶC khi quay quanh trục lý tưởng f tới góc lớn nhất làm dạng/xoắn
        // (đo bằng `goc_the_gioi` trên trục đo) chạm sát biên (trừ dự phòng `DU_PHONG_DO`): trục f lệch trục gập của bảng
        // thì rò sang dạng dù g0 nhỏ. Ngược lại (khung giả) → đường cũ, trùng bit.
        let td = xuong_dong::gioi_han::ban_le::truc_do(k, b, theo_ben(ben, ba[1]), Default::default());
        let (pmin, pmax) = p.iter().fold((0.0f64, 0.0f64), |(lo, hi), &x| (lo.min(x), hi.max(x)));
        let dung_bang = theo_bang && (td.bu_gap != 0.0 || ro_sang_dang(&pr, goc_max, &td.truc, ba[1], [pmin, pmax]));
        let truc_bang = dung_bang.then_some(td.truc.gap);
        let phi_max = (goc_max.to_radians().cos() / pr.lam0.cos()).clamp(-1.0, 1.0).acos();
        for (i, f) in sl.clone().enumerate() {
            // Đường cũ (quanh trục lý tưởng f, giữ λ0): chỉ dùng nguyên khi trục thật kém xác định (s = 0).
            let phi = pr.phi0 + p[i] * (phi_max - pr.phi0);
            let q_cu = q_truc(pr.f, phi - pr.phi0);
            let q = if let Some(g) = truc_bang {
                q_truc(g, p[i] * (goc_max.to_radians() - pr.g0))
            } else if bl.s <= 0.0 {
                q_cu
            } else {
                // Bản lề thật: góc tuyệt đối g0 → goc_max, quay quanh n (trộn slerp ở vùng chuyển).
                let q_moi = q_truc(bl.n, p[i] * (goc_max.to_radians() - pr.g0));
                if bl.s >= 1.0 { q_moi } else { q_cu.slerp(q_moi, bl.s) }
            };
            xoay_the_gioi(k, cd, f, b, q);
            if ben == Ben::Trai {
                let g = if bl.s <= 0.0 && truc_bang.is_none() { (pr.lam0.cos() * phi.cos()).clamp(-1.0, 1.0).acos() } else { bl.goc_sau(q) };
                goc.push(g.to_degrees());
            }
        }
    }
    Ok(goc)
}

/// Gập khuỷu tới 140°.
pub fn khuyu(k: &BoKhung, cd: &mut ChuyenDong, sl: Range<usize>, p: &[f64]) -> Result<Vec<f64>, LoiDong> {
    use TenVrm::*;
    ban_le(k, cd, sl, p, [LeftUpperArm, LeftLowerArm, LeftHand], TRUOC, 140.0, false)
}

/// Gập gối tới 130° (ống chân đưa ra sau → gối chìa ra trước).
pub fn goi(k: &BoKhung, cd: &mut ChuyenDong, sl: Range<usize>, p: &[f64]) -> Result<Vec<f64>, LoiDong> {
    use TenVrm::*;
    ban_le(k, cd, sl, p, [LeftUpperLeg, LeftLowerLeg, LeftFoot], -TRUOC, 130.0, true)
}

/// Vặn quanh trục dọc cẳng tay ±90°, đặt trên xương Hand.
pub fn van_cang_tay(k: &BoKhung, cd: &mut ChuyenDong, sl: Range<usize>, p: &[f64]) -> Result<Vec<f64>, LoiDong> {
    kiem_doan(cd, &sl, p)?;
    for ben in [Ben::Trai, Ben::Phai] {
        let truc = doc(k, ben, TenVrm::LeftLowerArm, TenVrm::LeftHand)?;
        let h = bat(k, theo_ben(ben, TenVrm::LeftHand))?;
        for (i, f) in sl.clone().enumerate() {
            xoay_the_gioi(k, cd, f, h, q_truc(truc, dau_ben(ben) * p[i] * 90f64.to_radians()));
        }
    }
    Ok(p.iter().map(|x| x * 90.0).collect())
}
