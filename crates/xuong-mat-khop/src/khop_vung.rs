//! Khớp L3 cho một vùng đã dựng (`RaVung` của `VungMat`): thay các dòng bảng lái của núm bằng tư thế khớp, rồi đo
//! lại sai số bằng chính `xuong_mat::tron` (đường lái thật của rig, độc lập với số tự báo của bộ giải).

use crate::bai_khop::delta_day;
use crate::khoa_rang::duoc_doi_khoa_rang;
use crate::khop_l3::{bang_tu_khop, chon_xuong, khop_hinh};
use crate::kieu::{Hinh, KetQuaKhop, LoiMat, NutArkit, RaVung, TuyChonKhop, VaoKhop, Vec3, VungMat};
use xuong_mat::tron::tron;

/// Lưới khi chỉ núm `nut` = 1 với bảng `ra`.
fn lai_mot(vung: &dyn VungMat, ra: &RaVung, nut: NutArkit, nen: &[Vec3]) -> Vec<Vec3> {
    let mut w = [0.0; 52];
    w[nut.chi_so()] = 1.0;
    let mut out = vec![Vec3::ZERO; nen.len()];
    tron(&[vung], std::slice::from_ref(ra), &w, nen, &mut out);
    out
}

/// (RMS trên vùng đích, max trên mọi đỉnh) mm giữa `out` và `nen + dich`.
pub fn sai_so_vs_dich(out: &[Vec3], nen: &[Vec3], dich: &Hinh, tc: &TuyChonKhop) -> (f32, f32) {
    let (d, ho_tro) = delta_day(nen.len(), dich, tc.ty_le_ho_tro);
    let (mut tong, mut dem, mut lon) = (0.0f64, 0usize, 0.0f64);
    for i in 0..nen.len().min(out.len()) {
        let e = (out[i].as_dvec3() - nen[i].as_dvec3() - d[i]).length() * 1000.0;
        lon = lon.max(e);
        if ho_tro[i] {
            tong += e * e;
            dem += 1;
        }
    }
    ((tong / dem.max(1) as f64).sqrt() as f32, lon as f32)
}

/// Khớp núm `nut` của vùng theo hình `dich` trên lưới `nen`; mọi xương của vùng trừ xương răng (khoá,
/// `khoa_rang`) là ứng viên (`chon_xuong` lọc).
pub fn khop_l3(vung: &dyn VungMat, ra: &RaVung, nut: NutArkit, dich: &Hinh, nen: &[Vec3], tc: &TuyChonKhop) -> Result<KetQuaKhop, LoiMat> {
    let dau: Vec<Vec3> = ra.xuong.iter().map(|x| x.dau.vi_tri(nen)).collect();
    let duoc_doi = duoc_doi_khoa_rang(ra.xuong.iter().map(|x| Some(x.ten.as_str())));
    let vao = VaoKhop { nen, da: &ra.da, dau: &dau, duoc_doi: &duoc_doi };
    let chon = chon_xuong(&vao, dich, tc)?;
    let k = khop_hinh(&vao, dich, &chon, tc)?;
    let bang = bang_tu_khop(nut, &k)?;
    let mut moi = ra.clone();
    moi.bang.dong.retain(|d| d.0 != nut);
    moi.bang.dong.extend(bang.dong.iter().copied());
    let (rms_mm, max_mm) = sai_so_vs_dich(&lai_mot(vung, &moi, nut, nen), nen, dich, tc);
    Ok(KetQuaKhop { nut, bang, rms_mm, max_mm })
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::gia::ca_gia;

    #[test]
    fn khop_smile_vung_gia_giam_sai_so() {
        let c = ca_gia();
        let nen = &c.vung.dau.nv.dinh;
        let l3 = &c.vung.dau.l3[2];
        let tc = TuyChonKhop::default();
        let truoc = sai_so_vs_dich(&lai_mot(&c.vung, &c.ra, NutArkit::MouthSmileLeft, nen), nen, l3, &tc);
        let k = khop_l3(&c.vung, &c.ra, NutArkit::MouthSmileLeft, l3, nen, &tc).unwrap();
        assert!(!k.bang.dong.is_empty());
        assert!(k.rms_mm.is_finite() && k.rms_mm < truoc.0, "{} ≥ {}", k.rms_mm, truoc.0);
    }
}
