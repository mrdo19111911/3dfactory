//! Lan điều hoà trong vùng môi (Press, Shrug, Close): giá trị cố định ở đỉnh biên (thuộc mép khép), lan ra các đỉnh da
//! cách mép (trắc địa `HinhMoi::kc_mep`, tính một lần) < bán kính VÀ còn trong cổng vùng miệng; mọi đỉnh khác = 0
//! đúng — nên không rò ra ngoài vùng. Bán kính > `dong_lan` bị cắt ở `dong_lan`.
//! Giải Gauss–Seidel quá giãn (SOR) tới hội tụ, nên kết quả không phụ thuộc thứ tự đỉnh (trái/phải như nhau).

use crate::kieu::{LoiMat, Vec3};
use crate::moi_kieu::HinhMoi;

/// Hệ số quá giãn (1 < ω < 2) và số vòng tối đa.
const OMEGA: f32 = 1.85;
const SO_VONG: usize = 4000;
/// Dừng khi thay đổi lớn nhất một vòng < mức này × giá trị biên lớn nhất.
const DUNG: f32 = 1e-5;

/// Trường lan (độ dài = số đỉnh). Lỗi khi `dinh` lệch số đỉnh của `h` hoặc chỉ số biên vượt.
pub fn lan_dieu_hoa(h: &HinhMoi, dinh: &[Vec3], bien: &[(u32, Vec3)], ban_kinh: f32) -> Result<Vec<Vec3>, LoiMat> {
    let n = dinh.len();
    if h.vung.len() != n || h.kc_mep.len() != n || h.ke.so_dinh() != n {
        return Err(LoiMat::KichThuoc { vat: "đỉnh (lan môi)".into(), can: h.vung.len(), co: n });
    }
    if let Some(&(i, _)) = bien.iter().find(|b| b.0 as usize >= n) {
        return Err(LoiMat::KichThuoc { vat: "đỉnh biên lan".into(), can: i as usize + 1, co: n });
    }
    let mut gt = vec![Vec3::ZERO; n];
    let mut tu_do = vec![true; n];
    for &(i, v) in bien {
        gt[i as usize] = v;
        tu_do[i as usize] = false;
    }
    let kc = &h.kc_mep;
    let ds: Vec<usize> = (0..n).filter(|&i| tu_do[i] && kc[i] < ban_kinh && h.vung[i] > 0.0).collect();
    let thang = bien.iter().map(|b| b.1.length()).fold(0.0, f32::max);
    for _ in 0..SO_VONG {
        let mut doi = 0f32;
        for &i in &ds {
            let hang = h.ke.hang(i);
            if hang.is_empty() {
                continue;
            }
            let tb = hang.iter().map(|&j| gt[j as usize]).sum::<Vec3>() / hang.len() as f32;
            let moi = gt[i] + (tb - gt[i]) * OMEGA;
            doi = doi.max(moi.distance(gt[i]));
            gt[i] = moi;
        }
        if doi <= thang * DUNG {
            break;
        }
    }
    Ok(gt)
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::gia_moi::moi_gia;
    use crate::moi_dung::dung_hinh_moi;
    use crate::moi_kieu::ThamSoMoi;

    #[test]
    fn lan_giam_dan_va_khong_ra_ngoai() {
        let g = moi_gia();
        let h = dung_hinh_moi(&g.dinh, &g.tam, &g.moc, &ThamSoMoi::default()).unwrap();
        let i0 = h.mep.dinh[0];
        let bien = vec![(i0, Vec3::Y * 1e-3)];
        let d = lan_dieu_hoa(&h, &g.dinh, &bien, 0.01).unwrap();
        assert_eq!(d[i0 as usize], Vec3::Y * 1e-3);
        assert!(d.iter().all(|v| v.is_finite() && v.length() <= 1e-3 + 1e-9));
        assert!((0..d.len()).all(|i| i == i0 as usize || h.kc_mep[i] < 0.01 || d[i] == Vec3::ZERO), "ngoài bán kính lan phải 0");
        assert!(d.iter().filter(|v| v.length() > 1e-5).count() > 5, "phải lan ra quanh");
        assert!(lan_dieu_hoa(&h, &g.dinh[1..], &bien, 0.01).is_err());
        assert!(lan_dieu_hoa(&h, &g.dinh, &[(u32::MAX, Vec3::X)], 0.01).is_err());
    }
}
