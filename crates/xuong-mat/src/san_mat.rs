//! Sàn/hướng/kiểm cho mí, nhãn cầu, mày, má, mũi, hàm (xem `san_do` cho quy ước). Hệ glTF: y lên, +z trước,
//! Left = +x (s = +1). `goc` = lưới gốc của phép dời (nghỉ), `dang` = lưới ở w = 1.

use crate::kieu::{LoiMat, NutArkit};
use crate::san_do::{BoDoSan, SoDoSan};
use xuong_kieu::kieu::Vec3;

const MM: f32 = 1e3;

pub(crate) fn kq(nut: NutArkit, do_gi: &'static str, gt: f32, san: f32, cos: f32, kiem_gi: &'static str, kiem: f32, kn: (f32, bool)) -> SoDoSan {
    SoDoSan { nut, do_gi, don_vi: "mm", gia_tri: gt * MM, san: san * MM, tran: None, cos, kiem_gi, kiem, kiem_nguong: kn }
}

pub(crate) fn ben_cua(nut: NutArkit) -> usize {
    usize::from(nut.ten().ends_with("Right"))
}

/// Mí: Blink, Wide, Squint.
pub fn mi(bo: &BoDoSan, nut: NutArkit, goc: &[Vec3], dang: &[Vec3]) -> Result<SoDoSan, LoiMat> {
    use NutArkit::*;
    let b = ben_cua(nut);
    let (h, r) = (bo.kt.cao_khe_mat[b], bo.r_mat());
    let (tren, duoi) = (bo.dinh_ben(b, "mi_tren_giua")?, bo.dinh_ben(b, "mi_duoi_giua")?);
    // Khe = chiều CAO khe mắt (y mí trên − y mí dưới, ≥ 0), không phải khoảng cách 3D hai mốc: mốc mí trên/dưới của
    // NGUON không cùng cột (Antonia lệch x 1,2 / 1,9 mm, không gương hai bên) và mí có bề dày (lệch z), nên khi
    // khép kín khoảng cách 3D vẫn còn 1,33 / 2,42 mm trong khi khe nhìn thẳng theo cột (cách MAT-5.2) ≤ 0,08 mm.
    let khe = |x: &[Vec3]| (x[tren as usize].y - x[duoi as usize].y).max(0.0);
    Ok(match nut {
        EyeBlinkLeft | EyeBlinkRight => {
            let (d, c) = bo.doi_lan_can(goc, dang, tren, r, -Vec3::Y);
            kq(nut, "mí trên xuống", d, 0.8 * h, c, "khe mắt còn (mm)", khe(dang) * MM, (0.03 * h * MM, false))
        }
        EyeWideLeft | EyeWideRight => {
            let (d, c) = bo.doi_lan_can(goc, dang, tren, r, Vec3::Y);
            kq(nut, "mí trên lên", d, 0.2 * h, c, "khe mắt / khe nghỉ", khe(dang) / khe(goc), (1.15, true))
        }
        _ => {
            let (d, c) = bo.doi_lan_can(goc, dang, duoi, r, Vec3::Y);
            kq(nut, "mí dưới lên", d, 0.15 * h, c, "khe mắt / khe nghỉ", khe(dang) / khe(goc), (0.9, false))
        }
    })
}

/// Nhãn cầu: góc quay của đỉnh trước nhất (đồng tử) quanh trọng tâm cầu; kiểm cứng (khoảng cách tới đồng tử giữ nguyên).
pub fn nhin(bo: &BoDoSan, nut: NutArkit, goc: &[Vec3], dang: &[Vec3]) -> Result<SoDoSan, LoiMat> {
    let b = ben_cua(nut);
    let s = if b == 0 { 1.0 } else { -1.0 };
    let cau: Vec<usize> = (0..goc.len()).filter(|&k| bo.vao.la_mat[k] && bo.vao.nen[k].x * s > 0.0).collect();
    let p = *cau.iter().max_by(|&&a, &&c| goc[a].z.total_cmp(&goc[c].z)).ok_or_else(|| LoiMat::ThieuDuLieu("lưới mắt".into()))?;
    let tam = |x: &[Vec3]| cau.iter().map(|&k| x[k]).sum::<Vec3>() / cau.len() as f32;
    let (c0, c1) = (tam(goc), tam(dang));
    let goc_do = (goc[p] - c0).normalize().dot((dang[p] - c1).normalize()).clamp(-1.0, 1.0).acos().to_degrees();
    let t = nut.ten();
    let (theta, huong) = if t.contains("Up") {
        (25.0, Vec3::Y)
    } else if t.contains("Down") {
        (30.0, -Vec3::Y)
    } else if t.contains("Out") {
        (35.0, Vec3::X * s)
    } else {
        (35.0, -Vec3::X * s)
    };
    let cos = (dang[p] - goc[p]).normalize_or_zero().dot(huong);
    let cung = cau.iter().map(|&k| ((dang[k] - dang[p]).length() - (goc[k] - goc[p]).length()).abs()).fold(0.0, f32::max);
    Ok(SoDoSan { nut, do_gi: "góc nhãn cầu", don_vi: "°", gia_tri: goc_do, san: theta - 0.5, tran: Some(theta + 0.5), cos,
        kiem_gi: "lệch cứng max (mm)", kiem: cung * MM, kiem_nguong: (0.01, false) })
}

/// Mày: InnerUp (hai bên, lấy bên kém), OuterUp, Down.
pub fn may(bo: &BoDoSan, nut: NutArkit, goc: &[Vec3], dang: &[Vec3]) -> Result<SoDoSan, LoiMat> {
    use NutArkit::*;
    let r = bo.r_mat();
    let len = |b: usize, m: &str| -> Result<(f32, f32), LoiMat> { Ok(bo.doi_lan_can(goc, dang, bo.dinh_ben(b, m)?, r, Vec3::Y)) };
    Ok(match nut {
        BrowInnerUp => {
            let mut x = kq(nut, "đầu mày lên", f32::MAX, 0.0, 1.0, "đầu / đuôi mày lên", f32::MAX, (1.5, true));
            for b in 0..2 {
                let ((d, c), (e, _)) = (len(b, "dau_may")?, len(b, "duoi_may")?);
                x.gia_tri = x.gia_tri.min(d * MM);
                x.san = x.san.max(0.13 * bo.kt.rong_khe_mat[b] * MM);
                x.cos = x.cos.min(c);
                x.kiem = x.kiem.min((d / e.max(1e-7)).min(99.0));
            }
            x
        }
        BrowOuterUpLeft | BrowOuterUpRight => {
            let b = ben_cua(nut);
            let ((d, c), (e, _)) = (len(b, "duoi_may")?, len(b, "dau_may")?);
            kq(nut, "đuôi mày lên", d, 0.13 * bo.kt.rong_khe_mat[b], c, "đuôi / đầu mày lên", (d / e.max(1e-7)).min(99.0), (1.5, true))
        }
        _ => {
            let b = ben_cua(nut);
            let (dm, mt) = (bo.dinh_ben(b, "dau_may")?, bo.dinh_ben(b, "mi_tren_giua")?);
            let (d, c) = bo.doi_lan_can(goc, dang, dm, r, -Vec3::Y);
            let con = (dang[dm as usize].y - dang[mt as usize].y) / bo.kt.may_mi[b];
            kq(nut, "đầu mày xuống", d, 0.13 * bo.kt.rong_khe_mat[b], c, "mày–mí còn / nghỉ", con, (0.5, true))
        }
    })
}

/// Má (Squint, Puff) và mũi (Sneer).
pub fn ma_mui(bo: &BoDoSan, nut: NutArkit, goc: &[Vec3], dang: &[Vec3]) -> Result<SoDoSan, LoiMat> {
    use NutArkit::*;
    let r = bo.r_mat();
    let b = ben_cua(nut);
    Ok(match nut {
        CheekSquintLeft | CheekSquintRight => {
            let (d, c) = bo.doi_lan_can(goc, dang, bo.dinh_ben(b, "ma_tren")?, r, Vec3::Y);
            let md = bo.dinh_ben(b, "mi_duoi_giua")? as usize;
            kq(nut, "má lên", d, 0.15 * bo.kt.cao_khe_mat[b], c, "mí dưới dời y (mm)", (dang[md].y - goc[md].y) * MM, (0.0, true))
        }
        CheekPuff => {
            // Hướng = pháp tuyến da tại mốc má dưới (MAT-1.5: "má phồng theo pháp tuyến"), chiều ra xa trung điểm hai
            // mốc má dưới (trong khoang miệng). Bản đầu dùng (p − stomion) chiếu xz: stomion nằm TRƯỚC má ~45 mm nên
            // hướng đó chúc ra sau, lệch pháp tuyến má ~62° → cả má phồng đúng cũng trượt hướng.
            let giua = 0.5 * (bo.p(0, "ma_duoi")? + bo.p(1, "ma_duoi")?);
            let mut x = kq(nut, "má phồng theo pháp tuyến", f32::MAX, 0.1 * bo.kt.rong_mieng, 1.0, "khe môi đổi (mm)", 0.0, (0.01 * bo.kt.rong_mieng * MM, false));
            for b in 0..2 {
                let i = bo.dinh_ben(b, "ma_duoi")?;
                let (d, c) = bo.doi_lan_can(goc, dang, i, r, bo.phap_cuc_bo(i, r, giua));
                x.gia_tri = x.gia_tri.min(d * MM);
                x.cos = x.cos.min(c);
            }
            let khe = |v: &[Vec3]| -> Result<f32, LoiMat> { Ok(v[bo.dinh("moi_tren_giua")? as usize].distance(v[bo.dinh("moi_duoi_giua")? as usize])) };
            x.kiem = (khe(dang)? - khe(goc)?).abs() * MM;
            x
        }
        _ => {
            let (d, c) = bo.doi_lan_can(goc, dang, bo.dinh_ben(b, "canh_mui")?, r, Vec3::Y);
            let (e, _) = bo.doi_lan_can(goc, dang, bo.dinh_ben(1 - b, "canh_mui")?, r, Vec3::Y);
            kq(nut, "cánh mũi lên", d, 0.07 * bo.kt.rong_mui, c, "bên kia / bên này", e / d.max(1e-7), (0.5, false))
        }
    })
}

/// Hàm: dời mép răng cửa dưới (mm, khớp MAT-5.7) hoặc góc ngang quanh bản lề.
pub fn ham(bo: &BoDoSan, nut: NutArkit, goc: &[Vec3], dang: &[Vec3]) -> Result<SoDoSan, LoiMat> {
    use NutArkit::*;
    let h = bo.vao.ham.ok_or_else(|| LoiMat::ThieuDuLieu("bản lề / răng cửa".into()))?;
    let (bl, i) = (h.ban_le, h.rang_duoi as usize);
    let (a, c) = (goc[i], dang[i]);
    let d = c - a;
    let s = if nut == JawRight { -1.0 } else { 1.0 };
    let mk = |do_gi, gt: f32, san: f32, tran, cos, kiem_gi, kiem, kn| SoDoSan { nut, do_gi, don_vi: if nut == JawLeft || nut == JawRight { "°" } else { "mm" }, gia_tri: gt, san, tran, cos, kiem_gi, kiem, kiem_nguong: kn };
    Ok(match nut {
        JawOpen => {
            // Khe đứng răng cửa = y mép trên − y mép dưới (định nghĩa của MAT-5.7 `khe_o_goc`).
            let khe = (dang[h.rang_tren as usize].y - c.y) * MM;
            let g = (a - bl).normalize().dot((c - bl).normalize()).clamp(-1.0, 1.0).acos().to_degrees();
            mk("khe đứng răng cửa", khe, 22.0, Some(30.0), d.normalize_or_zero().dot(-Vec3::Y), "góc mở (°)", g, (25.0, false))
        }
        JawForward => mk("răng cửa ra trước", d.z * MM, 6.0, None, d.normalize_or_zero().dot(Vec3::Z), "|dời y| / dời z", d.y.abs() / d.z.max(1e-7), (0.81, false)), // trần cũ 0,2 → 0,81 (người dùng duyệt 2026-12-12, "Có, 0,81 / 0,47"; trước đó 0,8: hàm hạ tách khớp cắn)
        _ => {
            let ngang = |v: Vec3| Vec3::new(v.x - bl.x, 0.0, v.z - bl.z).normalize_or_zero();
            let g = ngang(a).dot(ngang(c)).clamp(-1.0, 1.0).acos().to_degrees();
            mk("hàm xoay ngang", g, 7.0, None, d.normalize_or_zero().dot(Vec3::X * s), "|dời y| / |dời x|", d.y.abs() / d.x.abs().max(1e-7), (0.47, false)) // trần cũ 0,2 → 0,47 (người dùng duyệt 2026-12-12, "Có, 0,81 / 0,47"; trước đó 0,46)
        }
    })
}
