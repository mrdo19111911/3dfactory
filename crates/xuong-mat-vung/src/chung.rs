//! Phần dùng chung của các vùng: dựng vùng mặc định (GIẢ) từ `DatVung`, hướng/kiểu mặc định của núm,
//! danh sách 8 vùng. GIẢ: các mục MAT-5.x thay phần dựng bằng xương + trọng số thật.

use crate::kieu::{BangLai, DatVung, LoiMat, NutArkit, RaVung, Trs, VaoVung, Vec3, VungMat, VungTen, XuongMat};
use xuong_mat::kieu::{Da, KhopDinh, Quat, KHONG_CHA};

/// Tiền tố tên xương của vùng.
pub fn tien_to(v: VungTen) -> &'static str {
    match v {
        VungTen::May => "may",
        VungTen::Mi => "mi",
        VungTen::NhanCau => "nhan_cau",
        VungTen::Mui => "mui",
        VungTen::Ma => "ma",
        VungTen::Moi => "moi",
        VungTen::Ham => "ham",
        VungTen::Luoi => "luoi",
    }
}

/// Tâm và nửa chiều cao hộp bao của lưới.
pub fn khung_dau(dinh: &[Vec3]) -> (Vec3, f32) {
    let (lo, hi) = dinh.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(*p), b.max(*p)));
    ((lo + hi) * 0.5, ((hi.y - lo.y) * 0.5).max(1e-6))
}

/// TRS lệch mặc định của núm ở w = 1 (GIẢ): núm cứng (jaw, eyeLook, tongue) quay 0,3 rad, còn lại dời 3 mm.
pub fn trs_mac_dinh(n: NutArkit) -> Trs {
    let t = n.ten();
    let len = ["Up", "Smile", "Wide", "Sneer", "Squint", "Shrug"].iter().any(|k| t.contains(k));
    let xuong = ["Down", "Frown", "Blink", "Close", "Press", "Open"].iter().any(|k| t.contains(k));
    let ngang = if t.ends_with("Left") || t.contains("Out") { 1.0 } else if t.ends_with("Right") || t.contains("In") { -1.0 } else { 0.0 };
    let cung = t.starts_with("jaw") || t.starts_with("eyeLook") || t == "tongueOut";
    if cung {
        let r = if len || xuong { Quat::from_rotation_x(if len { -0.3 } else { 0.3 }) } else { Quat::from_rotation_y(0.3 * ngang) };
        return Trs { r, ..Trs::DON_VI };
    }
    let y = if len { 1.0 } else if xuong { -1.0 } else { 0.0 };
    let huong = Vec3::new(if t.starts_with("mouthLeft") || t.starts_with("mouthRight") { ngang } else { 0.0 }, y, if y == 0.0 { 1.0 } else { 0.0 });
    Trs { t: huong.normalize_or_zero() * 0.003, ..Trs::DON_VI }
}

/// Khớp tại đỉnh gần `p` nhất (+ lệch để đúng vị trí `p`).
fn khop_gan(dinh: &[Vec3], p: Vec3) -> KhopDinh {
    let i = (0..dinh.len()).min_by(|&a, &b| dinh[a].distance(p).total_cmp(&dinh[b].distance(p))).unwrap_or(0);
    KhopDinh { chi_so: vec![i as u32], trong_so: vec![1.0], lech: p - dinh[i] }
}

/// Dựng vùng GIẢ: xương 0 = gốc (tâm đầu), rồi một hoặc hai xương (.L/.R); trọng số tuyến tính theo
/// khoảng cách, phần còn lại về gốc; bảng lái = `trs_mac_dinh` (bên phải lấy gương x).
pub fn dung_mac_dinh(vao: &VaoVung, dat: &DatVung, nut: &[NutArkit]) -> Result<RaVung, LoiMat> {
    let dinh = &vao.luoi.dinh;
    if dinh.is_empty() {
        return Err(LoiMat::ThieuDuLieu("lưới rỗng".into()));
    }
    let (c, r) = khung_dau(dinh);
    let tt = tien_to(dat.vung);
    let mut xuong = vec![XuongMat { ten: format!("{tt}.goc"), cha: KHONG_CHA, dau: KhopDinh::co_dinh(c), duoi: KhopDinh::co_dinh(c + Vec3::Y * r) }];
    let mut tam = vec![c + dat.tam * r];
    if dat.doi_xung {
        tam.push(c + Vec3::new(-dat.tam.x, dat.tam.y, dat.tam.z) * r);
    }
    let duoi_ten = if dat.doi_xung { vec![".L", ".R"] } else { vec![""] };
    for (p, d) in tam.iter().zip(&duoi_ten) {
        let dau = khop_gan(dinh, *p);
        let duoi = KhopDinh { lech: dau.lech + Vec3::Z * 0.005, ..dau.clone() };
        xuong.push(XuongMat { ten: format!("{tt}{d}"), cha: 0, dau, duoi });
    }
    let mut da = Da { con_tro: vec![0], ..Default::default() };
    for p in dinh {
        let mut hang: Vec<(u32, f32)> = tam.iter().enumerate().map(|(k, q)| (k as u32 + 1, (1.0 - p.distance(*q) / (dat.ban_kinh * r)).max(0.0))).filter(|h| h.1 > 0.0).collect();
        let tong: f32 = hang.iter().map(|h| h.1).sum();
        if tong > 1.0 {
            hang.iter_mut().for_each(|h| h.1 /= tong);
        }
        hang.push((0, (1.0 - tong).max(0.0)));
        hang.retain(|h| h.1 > 0.0);
        hang.sort_by(|a, b| b.1.total_cmp(&a.1));
        hang.into_iter().for_each(|(b, w)| { da.xuong.push(b); da.trong_so.push(w); });
        da.con_tro.push(da.xuong.len() as u32);
    }
    let mut bang = BangLai::default();
    for &n in nut {
        let trs = trs_mac_dinh(n);
        let guong = Trs { t: Vec3::new(-trs.t.x, trs.t.y, trs.t.z), r: Quat::from_xyzw(trs.r.x, -trs.r.y, -trs.r.z, trs.r.w), s: trs.s };
        match (dat.doi_xung, n.ten().ends_with("Left"), n.ten().ends_with("Right")) {
            (true, true, _) => bang.dong.push((n, 1, trs)),
            (true, _, true) => bang.dong.push((n, 2, guong)),
            (true, _, _) => { bang.dong.push((n, 1, trs)); bang.dong.push((n, 2, guong)); }
            (false, _, _) => bang.dong.push((n, 1, trs)),
        }
    }
    Ok(RaVung { xuong, da, bang, sua: Vec::new() })
}

/// Cả 8 vùng theo thứ tự `VungTen`.
pub fn tat_ca() -> Vec<Box<dyn VungMat>> {
    use crate::*;
    vec![
        Box::new(may::VungMay), Box::new(mi::VungMi), Box::new(nhan_cau::VungNhanCau), Box::new(mui::VungMui),
        Box::new(ma::VungMa), Box::new(moi::VungMoi), Box::new(ham::VungHam), Box::new(luoi::VungLuoi),
    ]
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn tam_vung_phu_du_52_num() {
        let mut thay = [0u8; 52];
        for v in tat_ca() {
            v.nut().iter().for_each(|n| thay[n.chi_so()] += 1);
        }
        assert!(thay.iter().all(|&k| k == 1), "{thay:?}");
        assert!(trs_mac_dinh(NutArkit::JawOpen).r.angle_between(Quat::IDENTITY) > 0.29);
        assert!(trs_mac_dinh(NutArkit::BrowDownLeft).t.y < 0.0);
    }
}
