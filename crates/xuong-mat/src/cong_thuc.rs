//! Công thức lái ngay: núm → tổ hợp hình L3 và/hoặc khối cứng quay quanh khớp (port `_arkit_cong_thuc.py` +
//! `arkit._cong_thuc` / `arkit.lai_ngay`). Bảng hằng viết ở hệ Python (z lên, mặt −y) cho bên TRÁI, đúng như
//! file gốc; bên phải lấy đối xứng qua x = 0 (trục-góc (a, b, c) → (a, −b, −c), tịnh tiến (x, y, z) → (−x, y, z)),
//! rồi đổi trục sang glTF (x, y, z) → (x, z, −y) khi dựng lệnh.

use xuong_kieu::kieu::{DQuat, DVec3};

use crate::bang_arkit::{ben, doi_truc, goc_ten};
use crate::kieu::{Hinh, KhopRigify, NutArkit};

/// Danh sách (tên, hệ số); tên có thể chứa `{B}` (Left/Right) hoặc `{c}` (L/R).
type Bang = &'static [(&'static str, f64)];

/// Công thức xương ở hệ Python: (tên xương ảo, nhóm, tâm = tổ hợp khớp, độ trục-góc, tịnh tiến m) ở giá trị 1.
type CtXuong = (&'static str, Bang, Bang, [f64; 3], [f64; 3]);

/// `HINH_HAI_BEN`.
const HINH_HAI_BEN: [(&str, Bang); 11] = [
    ("eyeBlink", &[("UprLidDn{B}", 1.0)]), ("eyeSquint", &[("LwrLidUp{B}", 1.0)]), ("eyeWide", &[("UprLidUp{B}", 1.0)]),
    ("mouthSmile", &[("Smile{B}", 1.0)]), ("mouthFrown", &[("Frown{B}", 1.0)]), ("mouthLowerDown", &[("LwrLipDn{B}", 1.0)]),
    ("mouthUpperUp", &[("UprLipUp{B}", 1.0)]), ("browDown", &[("BrowDown{B}", 1.0)]),
    ("browOuterUp", &[("BrowOutUp{B}", 1.0)]), ("cheekSquint", &[("Squint{B}", 1.0)]), ("noseSneer", &[("Sneer{B}", 1.0)]),
];
/// `HINH_GIUA`.
const HINH_GIUA: [(&str, Bang); 2] =
    [("browInnerUp", &[("BrowMidUp", 1.0)]), ("mouthPucker", &[("NarrowLeft", 1.0), ("NarrowRight", 1.0)])];

/// `HAM`: khối hàm dưới (thứ tự như Python — thứ tự cộng trọng số).
#[rustfmt::skip]
const HAM: Bang = &[
    ("DEF-jaw", 1.0), ("DEF-jaw.L", 1.0), ("DEF-jaw.R", 1.0), ("DEF-jaw.L.001", 1.0), ("DEF-jaw.R.001", 1.0),
    ("DEF-chin", 1.0), ("DEF-chin.001", 1.0), ("DEF-chin.L", 0.8), ("DEF-chin.R", 0.8),
    ("DEF-lip.B.L", 1.0), ("DEF-lip.B.R", 1.0), ("DEF-lip.B.L.001", 1.0), ("DEF-lip.B.R.001", 1.0),
    ("ORG-teeth.B", 1.0), ("DEF-tongue", 1.0), ("DEF-tongue.001", 1.0), ("DEF-tongue.002", 1.0),
    ("DEF-cheek.B.L", 0.35), ("DEF-cheek.B.R", 0.35), ("DEF-cheek.B.L.001", 0.1), ("DEF-cheek.B.R.001", 0.1),
];
/// `TAM_HAM`: 3/4 đường thái dương → góc hàm, trung điểm hai bên.
const TAM_HAM: Bang = &[("joint_temple.L_head", 0.125), ("joint_temple.L_tail", 0.375),
    ("joint_temple.R_head", 0.125), ("joint_temple.R_tail", 0.375)];
const LUOI: Bang = &[("DEF-tongue", 1.0), ("DEF-tongue.001", 0.6), ("DEF-tongue.002", 0.25)];
const MAT: Bang = &[("MCH-eye.{c}", 1.0), ("DEF-pupil.{c}", 1.0)];
const TAM_MAT: Bang = &[("joint_eye.{c}_head", 1.0)];
const TAM_LUOI: Bang = &[("joint_tongue_head", 1.0)];

/// `XUONG_GIUA`.
const XUONG_GIUA: [(&str, CtXuong); 3] = [
    ("jawOpen", ("ham", HAM, TAM_HAM, [22.0, 0.0, 0.0], [0.0; 3])),
    ("jawForward", ("ham", HAM, TAM_HAM, [0.0; 3], [0.0, -0.006, 0.0])),
    ("tongueOut", ("luoi", LUOI, TAM_LUOI, [0.0; 3], [0.0, -0.02, 0.0])),
];
/// `XUONG_HAI_BEN`. Quay quanh +x (Python) = nhìn XUỐNG; quanh +z = liếc về +x.
const XUONG_HAI_BEN: [(&str, CtXuong); 5] = [
    ("jaw", ("ham", HAM, TAM_HAM, [0.0, 0.0, 7.0], [0.0; 3])),
    ("eyeLookUp", ("mat.{c}", MAT, TAM_MAT, [-25.0, 0.0, 0.0], [0.0; 3])),
    ("eyeLookDown", ("mat.{c}", MAT, TAM_MAT, [30.0, 0.0, 0.0], [0.0; 3])),
    ("eyeLookOut", ("mat.{c}", MAT, TAM_MAT, [0.0, 0.0, 35.0], [0.0; 3])),
    ("eyeLookIn", ("mat.{c}", MAT, TAM_MAT, [0.0, 0.0, -35.0], [0.0; 3])),
];

/// Một khối cứng: đỉnh có trọng số w = min(1, Σ hệ số × trọng số nhóm) quay `truc_goc` quanh tâm rồi dời `doi`,
/// trộn tuyến tính theo w. Tâm = Σ hệ số × vị trí khớp (tính trên lưới được áp, xem `ap`). glTF, mét, radian.
#[derive(Clone, Debug, PartialEq)]
pub struct KhoiCung {
    pub xuong: String,
    pub nhom: Vec<(String, f64)>,
    pub tam: Vec<(String, f64)>,
    pub truc_goc: DVec3,
    pub doi: DVec3,
}

impl KhoiCung {
    /// Quaternion của `truc_goc`.
    pub fn xoay(&self) -> DQuat {
        DQuat::from_scaled_axis(self.truc_goc)
    }
}

/// Lệnh lái một núm ở một giá trị: (chỉ số hình trong `l3`, hệ số) + các khối cứng.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LenhLai {
    pub hinh: Vec<(usize, f32)>,
    pub khoi: Vec<KhoiCung>,
}

/// Công thức gốc của núm (không phụ thuộc dữ liệu, = `arkit._cong_thuc`).
#[derive(Clone, Debug, PartialEq)]
pub enum CongThuc {
    /// (tên hình L3, hệ số).
    Hinh(Vec<(String, f64)>),
    /// Khối cứng ở giá trị 1 (đã điền bên, đã đổi trục sang glTF).
    Xuong(KhoiCung),
}

fn dien(bang: Bang, b: &str, c: &str) -> Vec<(String, f64)> {
    bang.iter().map(|(t, w)| (t.replace("{B}", b).replace("{c}", c), *w)).collect()
}

fn tra<T: Copy>(bang: &[(&str, T)], goc: &str) -> Option<T> {
    bang.iter().find(|(t, _)| *t == goc).map(|(_, x)| *x)
}

/// Công thức gốc của núm `n`; None = không có công thức lái ngay.
pub fn cong_thuc_goc(n: NutArkit) -> Option<CongThuc> {
    let b = ben(n);
    let goc = goc_ten(n);
    let hau_to = match b { Some(true) => "Left", Some(false) => "Right", None => "" };
    let hinh = if b.is_some() { tra(&HINH_HAI_BEN, goc) } else { tra(&HINH_GIUA, goc) };
    if let Some(h) = hinh {
        return Some(CongThuc::Hinh(dien(h, hau_to, "")));
    }
    let (xuong, nhom, tam, do_, tt) = if b.is_some() { tra(&XUONG_HAI_BEN, goc)? } else { tra(&XUONG_GIUA, goc)? };
    let (c, d) = if b == Some(false) { ("R", -1.0) } else { ("L", 1.0) };
    let do_ben = [do_[0], d * do_[1], d * do_[2]];
    let tt_ben = [d * tt[0], tt[1], tt[2]];
    Some(CongThuc::Xuong(KhoiCung {
        xuong: xuong.replace("{c}", c),
        nhom: dien(nhom, "", c),
        tam: dien(tam, "", c),
        truc_goc: DVec3::from(doi_truc(do_ben.map(f64::to_radians))),
        doi: DVec3::from(doi_truc(tt_ben)),
    }))
}

/// Lệnh lái ngay núm `n` ở giá trị `gia_tri` (kẹp 0..1), = `arkit.lai_ngay`. None = không có công thức, hoặc
/// thiếu hình L3 / khớp mà công thức cần. (Nhóm trọng số được kiểm lúc áp: `ap::ap` báo `ThieuDuLieu`.)
pub fn cong_thuc(n: NutArkit, gia_tri: f32, l3: &[Hinh], khop: &KhopRigify) -> Option<LenhLai> {
    let g = (gia_tri as f64).clamp(0.0, 1.0);
    match cong_thuc_goc(n)? {
        CongThuc::Hinh(ds) => {
            // Python: hệ số g·w (f64) nhân với delta float32 → numpy ép hệ số về float32.
            let hinh = ds.iter().map(|(t, w)| Some((l3.iter().position(|h| &h.ten == t)?, (g * w) as f32)));
            Some(LenhLai { hinh: hinh.collect::<Option<_>>()?, khoi: vec![] })
        }
        CongThuc::Xuong(mut k) => {
            if k.tam.iter().any(|(t, _)| khop.tim(t).is_none()) {
                return None;
            }
            k.truc_goc *= g;
            k.doi *= g;
            Some(LenhLai { hinh: vec![], khoi: vec![k] })
        }
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::gia::dau_gia;

    #[test]
    fn ba_muoi_bay_nut_co_cong_thuc() {
        let co: Vec<_> = NutArkit::tat_ca().filter(|n| cong_thuc_goc(*n).is_some()).collect();
        assert_eq!(co.len(), 37);
        let Some(CongThuc::Xuong(k)) = cong_thuc_goc(NutArkit::EyeLookOutRight) else { panic!() };
        // Python (0, 0, 35°) bên trái → bên phải (0, 0, −35°) → glTF (0, −35°, 0).
        assert!((k.truc_goc - DVec3::new(0.0, -35f64.to_radians(), 0.0)).length() < 1e-15);
        assert_eq!(k.tam, vec![("joint_eye.R_head".to_string(), 1.0)]);
        let Some(CongThuc::Xuong(f)) = cong_thuc_goc(NutArkit::JawForward) else { panic!() };
        assert_eq!(f.doi, DVec3::new(0.0, 0.0, 0.006));
        assert!(cong_thuc_goc(NutArkit::CheekPuff).is_none());
    }

    #[test]
    fn lai_ngay_dau_gia() {
        let g = dau_gia();
        let l = cong_thuc(NutArkit::MouthSmileLeft, 0.5, &g.l3, &g.khop).unwrap();
        assert_eq!(l.hinh, vec![(2, 0.5)]);
        assert!(cong_thuc(NutArkit::CheekPuff, 1.0, &g.l3, &g.khop).is_none());
        assert!(cong_thuc(NutArkit::BrowDownLeft, 1.0, &g.l3, &g.khop).is_none(), "đầu giả không có BrowDownLeft");
    }
}
