//! Ngoại hình: `NgoaiHinh` (kiểu ở `xuong_bang::ngoai_hinh`) ↔ tệp dự án, và → vật liệu từng bộ phận.
//!
//! Màu hiện ra của MỌI phần = `mau_theo_muc(màu bản 1612, màu chuẩn hoặc màu đã chọn, mức)`. Vật liệu chỉ phụ
//! thuộc `NgoaiHinh` nên đổi màu không tính lại tầng nào.
use crate::ghep::mat_mi::BoPhan;
use serde::{Deserialize, Serialize};
pub use xuong_bang::ngoai_hinh::{moi_theo_da, mong_theo_da, nguc_theo_da, MucMau, NgoaiHinh};
use xuong_ve::kieu::{VatLieu, VlDa, VlMat, VlToc, ANH_SOI};

/// Dạng tệp của `MucMau` (bảng không có serde); trường thiếu = mặc định.
#[derive(Serialize, Deserialize)]
#[serde(remote = "MucMau", default = "MucMau::default")]
struct MucMauTep {
    da: f32,
    moi: f32,
    mat: f32,
    mieng: f32,
    mong: f32,
    may: f32,
    toc: f32,
    nguc: f32,
}

/// Dạng tệp của `NgoaiHinh` (dùng ở `DuAn`: `#[serde(default, with = "…NgoaiHinhTep")]`); trường thiếu = mặc định.
#[derive(Serialize, Deserialize)]
#[serde(remote = "NgoaiHinh", default = "NgoaiHinh::default")]
pub struct NgoaiHinhTep {
    mau_da: [f32; 3],
    mau_moi: Option<[f32; 3]>,
    mau_mat: [f32; 3],
    mau_long_may: [f32; 3],
    long_mi: bool,
    mau_mong: Option<[f32; 3]>,
    mau_toc: Option<[f32; 3]>,
    mau_nguc: Option<[f32; 3]>,
    long_mu: bool,
    #[serde(with = "MucMauTep")]
    muc: MucMau,
}

/// Màu da của bản 1612 = màu cũ của mọi phần trên thân (mức 0). Tóc: `VlToc::default().mau`.
pub const MAU_CU: [f32; 3] = [0.8, 0.6, 0.5];
const RANG: [f32; 3] = [0.76, 0.70, 0.58];
const LOI: [f32; 3] = [0.46, 0.14, 0.13];
const LUOI: [f32; 3] = [0.50, 0.17, 0.16];
/// Màu lông mi của nguồn (`long_mi.mau`).
const LONG_MI: [f32; 3] = [0.012, 0.008, 0.006];
/// Tán xạ của da người bình thường từ mức 0,5: (tỉ lệ đỏ/lục/lam, bán kính m). Mặc định của bộ vẽ (0,9/0,3/0,2, 5 mm)
/// để riêng kênh đỏ loang xa → viền đỏ sẫm quanh hốc mắt, mũi, cằm.
pub const TAN_XA_DA: ([f32; 3], f32) = ([0.9, 0.75, 0.75], 0.0035);
/// Độ nhám quầng ngực: hơi bóng hơn da.
const NHAM_NGUC: f32 = 0.4;
/// Độ sáng còn lại ở mức đậm nhất.
const DAM: f32 = 0.6;
/// Phần sâu trong miệng còn bấy nhiêu màu.
const TOI_HONG: f32 = 0.12;

fn tron(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    // Đầu mút đúng từng bit (a + (b-a)*1 có thể lệch 1 ulp).
    if t >= 1.0 {
        return b;
    }
    std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t)
}

/// Màu theo thanh đậm nhạt, tính trong không gian tuyến tính: 0 → `cu`, 0,5 → `chuan`, 1 → `chuan` đậm nhất
/// (`mau_dam`); ở giữa nội suy thẳng. `muc` kẹp 0..1.
pub fn mau_theo_muc(cu: [f32; 3], chuan: [f32; 3], muc: f32) -> [f32; 3] {
    let m = muc.clamp(0.0, 1.0);
    if m <= 0.5 {
        tron(cu, chuan, m * 2.0)
    } else {
        tron(chuan, mau_dam(chuan), m * 2.0 - 1.0)
    }
}

/// Cùng sắc, no màu hơn và sẫm hơn; kênh lớn nhất giữ trong 0,02..0,85 (không cháy trắng, không đen kịt).
fn mau_dam(c: [f32; 3]) -> [f32; 3] {
    let lon = c[0].max(c[1]).max(c[2]);
    let no = 1.0 - c[0].min(c[1]).min(c[2]) / lon.max(1e-6);
    if no <= 1e-4 || lon <= 1e-6 {
        return [(lon * DAM).clamp(0.02, 0.85); 3];
    }
    let no_moi = (1.0 - (1.0 - no).powf(1.5)).min(0.92).max(no);
    c.map(|x| (lon * DAM).clamp(0.02, 0.85) * (1.0 - (1.0 - x / lon) * no_moi / no))
}

/// Mức 0..0,5 → 0..1: phần "mới" (độ bóng, hình con ngươi, sợi) hiện dần từ bản 1612.
pub fn hien_dan(muc: f32) -> f32 {
    (muc * 2.0).clamp(0.0, 1.0)
}

/// Vật liệu của bộ phận `b`; None = ẩn. Mức 0 → đúng `VlDa::default()` như bản 1612.
pub fn vat_lieu(b: BoPhan, n: &NgoaiHinh) -> Option<VatLieu> {
    let cu = VlDa::default();
    // Bề mặt ướt hoặc cứng: nhám và tán xạ riêng, hiện dần theo mức.
    let be = |mau: [f32; 3], muc: f32, nham: f32, tan_xa: f32| {
        let t = hien_dan(muc);
        let tr = |a: f32, b: f32| a + (b - a) * t;
        VlDa { mau_goc: mau_theo_muc(MAU_CU, mau, muc), nham: tr(cu.nham, nham), ban_kinh_tan_xa: tr(cu.ban_kinh_tan_xa, tan_xa), ..cu.clone() }
    };
    // Trong miệng: uv.x = 1 ở cửa miệng, 0 ở họng (tối dần).
    let mieng = |mau: [f32; 3], nham: f32| {
        let v = be(mau, n.muc.mieng, nham, 0.0015);
        let t = hien_dan(n.muc.mieng);
        let sau = v.mau_goc.map(|x| x * (1.0 + (TOI_HONG - 1.0) * t));
        VatLieu::Da(VlDa { vung_2: Some((v.mau_goc, v.nham)), mau_goc: sau, ..v })
    };
    let soi = |mau: [f32; 3]| {
        let nen = mau_theo_muc(MAU_CU, n.mau_da, n.muc.da);
        // Mi và mày không bóng như tóc: dời hai vệt bóng sang ngang sợi và (nhám âm) bóp hẹp tới mức không thấy.
        (n.muc.may > 0.0).then(|| VatLieu::Toc(VlToc { mau: mau_theo_muc(nen, mau, n.muc.may), anh_alpha: Some(ANH_SOI), lech_bong: [4.0, 4.0], nham: -25.0, ..VlToc::default() }))
    };
    // Da trơn (chưa môi, chưa quầng ngực): màu và tán xạ theo mức; mức 0 giữ đúng bản cũ.
    let t = hien_dan(n.muc.da);
    let da = VlDa { mau_goc: mau_theo_muc(MAU_CU, n.mau_da, n.muc.da), tan_xa: tron(cu.tan_xa, TAN_XA_DA.0, t), ban_kinh_tan_xa: cu.ban_kinh_tan_xa + (TAN_XA_DA.1 - cu.ban_kinh_tan_xa) * t, ..cu.clone() };
    // Mi, mày là dải mảnh thật + lớp nền (`BoSoi::luoi_dai`), tô như da, uv.y pha về đúng màu da đang hiện. Dùng vùng 3
    // chứ không phải vùng 2: bản xuất không có uv cho sợi, chỉ lấy `mau_goc`.
    let dai = |mau: [f32; 3]| (n.muc.may > 0.0).then(|| VatLieu::Da(VlDa { mau_goc: mau_theo_muc(da.mau_goc, mau, n.muc.may), nham: 0.7, vung_3: Some((da.mau_goc, da.nham)), ..da.clone() }));
    match b {
        BoPhan::Da => {
            let moi = be(n.mau_moi.unwrap_or_else(|| moi_theo_da(n.mau_da)), n.muc.moi, 0.34, 0.003);
            // Quầng ngực: nền là màu da đang hiện; mức 0 = không có vùng 3 (giữ ảnh bản cũ).
            let nguc = (n.muc.nguc > 0.0).then(|| (mau_theo_muc(da.mau_goc, n.mau_nguc.unwrap_or_else(|| nguc_theo_da(n.mau_da)), n.muc.nguc), NHAM_NGUC));
            Some(VatLieu::Da(VlDa { vung_2: Some((moi.mau_goc, moi.nham)), vung_3: nguc, ..da }))
        }
        BoPhan::Mat if n.muc.mat <= 0.0 => Some(VatLieu::Da(cu)),
        BoPhan::Mat => {
            let mong = if n.muc.mat < 0.5 { n.mau_mat } else { mau_theo_muc(MAU_CU, n.mau_mat, n.muc.mat) };
            Some(VatLieu::Mat(VlMat { mau_mong: Some(mong), hoa: (MAU_CU, hien_dan(n.muc.mat)), ..VlMat::default() }))
        }
        BoPhan::Rang => Some(mieng(RANG, 0.22)),
        BoPhan::Loi => Some(mieng(LOI, 0.28)),
        BoPhan::Luoi => Some(mieng(LUOI, 0.34)),
        BoPhan::Mong => Some(VatLieu::Da(be(n.mau_mong.unwrap_or_else(|| mong_theo_da(n.mau_da)), n.muc.mong, 0.25, 0.001))),
        BoPhan::LongMi if !n.long_mi => None,
        BoPhan::LongMi => dai(LONG_MI),
        BoPhan::LongMay => dai(n.mau_long_may),
        BoPhan::LongMu if !n.long_mu => None,
        BoPhan::LongMu => soi(n.mau_long_may),
    }
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn mau_theo_muc_qua_ba_moc() {
        let chuan = [0.5, 0.2, 0.1];
        assert_eq!(mau_theo_muc(MAU_CU, chuan, 0.0), MAU_CU);
        assert_eq!(mau_theo_muc(MAU_CU, chuan, 0.5), chuan);
        let dam = mau_theo_muc(MAU_CU, chuan, 1.0);
        assert!(1.0 - dam[2] / dam[0] > 1.0 - chuan[2] / chuan[0], "no màu hơn: {dam:?}");
        assert!(dam[0] > dam[1] && dam[1] > dam[2] && dam[2] > 0.0 && dam[0] < 0.85, "{dam:?}");
        let giua = mau_theo_muc(MAU_CU, chuan, 0.25);
        assert!((giua[0] - 0.65).abs() < 1e-6, "nội suy thẳng: {giua:?}");
        assert_eq!(mau_theo_muc(MAU_CU, chuan, 7.0), dam, "không vượt 1");
        for c in [[1.0; 3], [0.0; 3], [0.9, 0.0, 0.0], LONG_MI] {
            let d = mau_theo_muc(MAU_CU, c, 1.0);
            assert!(d.iter().all(|x| x.is_finite() && (0.0..=0.85).contains(x)) && d.iter().any(|x| *x >= 0.0199), "{c:?} → {d:?}");
        }
    }

    #[test]
    fn muc_0_ve_dung_ban_1612() {
        let n = NgoaiHinh { muc: MucMau::deu(0.0), mau_mat: [0.0, 0.0, 1.0], ..NgoaiHinh::default() };
        let cu = VlDa::default();
        for b in [BoPhan::Da, BoPhan::Mat, BoPhan::Rang, BoPhan::Loi, BoPhan::Luoi, BoPhan::Mong] {
            let Some(VatLieu::Da(v)) = vat_lieu(b, &n) else { panic!("{b:?} phải là da") };
            assert_eq!((v.mau_goc, v.nham, v.ban_kinh_tan_xa), (cu.mau_goc, cu.nham, cu.ban_kinh_tan_xa), "{b:?}");
            assert!(v.vung_2.is_none_or(|x| x == (cu.mau_goc, cu.nham)), "{b:?}");
        }
        assert!(vat_lieu(BoPhan::LongMi, &n).is_none() && vat_lieu(BoPhan::LongMay, &n).is_none());
        let tat = NgoaiHinh { long_mi: false, ..NgoaiHinh::default() };
        assert!(vat_lieu(BoPhan::LongMi, &tat).is_none() && vat_lieu(BoPhan::LongMay, &tat).is_some());
    }

    #[test]
    fn ghi_doc_tep_va_truong_thieu() {
        #[derive(Serialize, Deserialize, PartialEq, Debug)]
        struct T(#[serde(with = "NgoaiHinhTep")] NgoaiHinh);
        let n = T(NgoaiHinh { mau_moi: Some([0.1, 0.2, 0.3]), long_mi: false, mau_nguc: Some([0.3, 0.1, 0.1]), long_mu: true, muc: MucMau { mat: 0.9, nguc: 0.7, ..MucMau::default() }, ..NgoaiHinh::default() });
        let s = serde_json::to_string(&n).unwrap();
        assert_eq!(serde_json::from_str::<T>(&s).unwrap(), n);
        let thieu: T = serde_json::from_str(r#"{"mau_mat":[0.1,0.1,0.1],"muc":{"da":1.0}}"#).unwrap();
        assert_eq!(thieu.0, NgoaiHinh { mau_mat: [0.1; 3], muc: MucMau { da: 1.0, ..MucMau::default() }, ..NgoaiHinh::default() });
        assert!(!thieu.0.long_mu && thieu.0.mau_nguc.is_none() && thieu.0.muc.nguc == 0.0, "tệp cũ: quầng ngực tắt, lông vùng kín tắt");
    }

    #[test]
    fn quang_nguc_va_long_mu() {
        let vung3 = |n: &NgoaiHinh| match vat_lieu(BoPhan::Da, n) {
            Some(VatLieu::Da(v)) => v.vung_3,
            _ => panic!("da"),
        };
        let n = NgoaiHinh::default();
        assert!(vung3(&n).is_none(), "muc.nguc = 0 → không có vùng 3");
        let m = |nguc| NgoaiHinh { muc: MucMau { nguc, ..n.muc }, ..n };
        let (da, theo) = (mau_theo_muc(MAU_CU, n.mau_da, n.muc.da), nguc_theo_da(n.mau_da));
        assert_eq!(vung3(&m(0.5)), Some((theo, NHAM_NGUC)));
        let chon = NgoaiHinh { mau_nguc: Some([0.3, 0.1, 0.1]), ..m(0.5) };
        assert_eq!(vung3(&chon), Some(([0.3, 0.1, 0.1], NHAM_NGUC)));
        let nhe = vung3(&m(0.25)).unwrap().0;
        assert_eq!(nhe, mau_theo_muc(da, theo, 0.25), "nền trộn là màu da hiện tại");
        assert!(vat_lieu(BoPhan::LongMu, &n).is_none(), "mặc định tắt");
        let bat = NgoaiHinh { long_mu: true, ..n };
        let Some(VatLieu::Toc(t)) = vat_lieu(BoPhan::LongMu, &bat) else { panic!("lông vùng kín phải là sợi") };
        assert_eq!(t.mau, mau_theo_muc(da, n.mau_long_may, n.muc.may));
    }
}
