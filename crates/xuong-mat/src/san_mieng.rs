//! Sàn/hướng/kiểm cho môi, khoé miệng, lưỡi (xem `san_do`). W = rộng miệng nghỉ. Núm ngữ cảnh (mouthClose,
//! tongueOut): `goc` = lưới ở jawOpen = 1, `dang` = jawOpen = 1 + núm = 1.

use crate::kieu::{LoiMat, NutArkit};
use crate::san_do::BoDoSan;
use crate::san_do::SoDoSan;
use crate::san_mat::{ben_cua, kq};
use xuong_kieu::kieu::Vec3;

const MM: f32 = 1e3;

/// Khoé miệng: Smile, Frown, Dimple, Stretch (một bên).
pub fn khoe(bo: &BoDoSan, nut: NutArkit, goc: &[Vec3], dang: &[Vec3]) -> Result<SoDoSan, LoiMat> {
    use NutArkit::*;
    let (b, w, r) = (ben_cua(nut), bo.kt.rong_mieng, bo.r_moi());
    let s = if b == 0 { 1.0 } else { -1.0 };
    let (k, k2) = (bo.dinh_ben(b, "khoe_mieng")?, bo.dinh_ben(1 - b, "khoe_mieng")?);
    let dk = dang[k as usize] - goc[k as usize];
    let rong = |x: &[Vec3]| x[k as usize].distance(x[k2 as usize]);
    Ok(match nut {
        MouthSmileLeft | MouthSmileRight => {
            let (d, c) = bo.doi_lan_can(goc, dang, k, r, Vec3::new(s, 1.0, 0.0));
            kq(nut, "khoé lên–ra", d, 0.12 * w, c, "khoé dời y (mm)", dk.y * MM, (0.0, true))
        }
        MouthFrownLeft | MouthFrownRight => {
            let (d, c) = bo.doi_lan_can(goc, dang, k, r, -Vec3::Y);
            let (e, _) = bo.doi_lan_can(goc, dang, k2, r, -Vec3::Y);
            kq(nut, "khoé xuống", d, 0.06 * w, c, "khoé kia / khoé này", e / d.max(1e-7), (0.5, false))
        }
        MouthDimpleLeft | MouthDimpleRight => {
            let (d, c) = bo.doi_lan_can(goc, dang, k, r, Vec3::new(s, 0.0, -1.0));
            kq(nut, "khoé lùi–ra", d, 0.06 * w, c, "|dời y| / |dời| khoé", dk.y.abs() / dk.length().max(1e-7), (0.5, false))
        }
        _ => {
            let (d, c) = bo.doi_lan_can(goc, dang, k, r, Vec3::new(s, -1.0, 0.0));
            kq(nut, "khoé ra–xuống", d, 0.08 * w, c, "rộng miệng tăng (mm)", (rong(dang) - rong(goc)) * MM, (0.0, true))
        }
    })
}

/// Cả miệng: Pucker, Funnel, Left/Right, Roll, Shrug.
pub fn mieng(bo: &BoDoSan, nut: NutArkit, goc: &[Vec3], dang: &[Vec3]) -> Result<SoDoSan, LoiMat> {
    use NutArkit::*;
    let (w, r) = (bo.kt.rong_mieng, bo.r_moi());
    let (mt, md, st) = (bo.dinh("moi_tren_giua")?, bo.dinh("moi_duoi_giua")?, bo.dinh("stomion")?);
    let (kt, kp) = (bo.dinh_ben(0, "khoe_mieng")?, bo.dinh_ben(1, "khoe_mieng")?);
    let d = |i: u32| dang[i as usize] - goc[i as usize];
    let khe = |x: &[Vec3]| x[mt as usize].distance(x[md as usize]);
    let rong = |x: &[Vec3]| x[kt as usize].distance(x[kp as usize]);
    let nen = bo.vao.nen;
    Ok(match nut {
        MouthPucker => {
            let ((a, ca), (e, ce)) = (bo.doi_lan_can(goc, dang, kt, r, -Vec3::X), bo.doi_lan_can(goc, dang, kp, r, Vec3::X));
            kq(nut, "khoé thu vào (bên kém)", a.min(e), 0.12 * w, ca.min(ce), "môi giữa ra trước (mm)", d(mt).z * MM, (0.0, true))
        }
        MouthFunnel => {
            let cos = (d(mt) + d(md)).normalize_or_zero().dot(Vec3::Z);
            kq(nut, "khe môi giữa mở thêm", khe(dang) - khe(goc), 0.117 * w, cos, "rộng miệng đổi (mm)", (rong(dang) - rong(goc)) * MM, (0.0, false))
        }
        MouthLeft | MouthRight => {
            let s = if nut == MouthLeft { 1.0 } else { -1.0 };
            let ((a, ca), (e, ce)) = (bo.doi_lan_can(goc, dang, mt, r, Vec3::X * s), bo.doi_lan_can(goc, dang, md, r, Vec3::X * s));
            kq(nut, "môi giữa dời ngang", a.min(e), 0.1 * w, ca.min(ce), "hai khoé cùng chiều (mm, bên kém)", (d(kt).x * s).min(d(kp).x * s) * MM, (0.0, true))
        }
        MouthRollLower | MouthRollUpper => {
            let (i, h) = if nut == MouthRollLower { (md, Vec3::new(0.0, 1.0, -1.0)) } else { (mt, Vec3::new(0.0, -1.0, -1.0)) };
            let hv = nen[i as usize].distance(nen[st as usize]);
            let (a, c) = bo.doi_lan_can(goc, dang, i, r, h);
            kq(nut, "môi đỏ cuộn vào", a, 0.6 * hv, c, "môi giữa dời z (mm)", d(i).z * MM, (0.0, false))
        }
        MouthShrugLower => {
            let (a, c) = bo.doi_lan_can(goc, dang, md, r, Vec3::Y);
            let pg = bo.dinh("pogonion")?;
            kq(nut, "môi dưới lên", a, 0.06 * w, c, "cằm dời y (mm)", d(pg).y * MM, (0.0, true))
        }
        _ => {
            let (a, c) = bo.doi_lan_can(goc, dang, mt, r, Vec3::Y);
            let sn = bo.dinh("subnasale")?;
            kq(nut, "môi trên lên", a, 0.06 * w, c, "môi lên hơn chân mũi (mm)", (d(mt).y - d(sn).y) * MM, (0.0, true))
        }
    })
}

/// Một bên môi: Press, LowerDown, UpperUp.
pub fn ben_moi(bo: &BoDoSan, nut: NutArkit, goc: &[Vec3], dang: &[Vec3]) -> Result<SoDoSan, LoiMat> {
    use NutArkit::*;
    let (b, w, r) = (ben_cua(nut), bo.kt.rong_mieng, bo.r_moi());
    let (t, u) = (bo.dinh_ben(b, "moi_tren")?, bo.dinh_ben(b, "moi_duoi")?);
    let d = |i: u32| dang[i as usize] - goc[i as usize];
    Ok(match nut {
        MouthPressLeft | MouthPressRight => {
            // Ép dẹt = CHIỀU CAO môi (y mốc trên − y mốc dưới) giảm, như "Press dẹt" của MAT-5.6 (cao theo trục dọc
            // miệng) và như khe mắt MAT-7.2: hai mốc gờ môi không cùng cột (môi trên nhô trước môi dưới theo z), nên
            // khoảng cách 3D chỉ giảm một phần của độ ép dọc (Δ√(h² + l²) < Δh) — đo sai đại lượng.
            let cao = |x: &[Vec3]| x[t as usize].y - x[u as usize].y;
            let cos = (d(u) - d(t)).normalize_or_zero().dot(Vec3::Y);
            kq(nut, "môi ép dẹt (cao trên–dưới giảm)", cao(goc) - cao(dang), 0.02 * w, cos, "môi trên còn cao hơn môi dưới (mm)", cao(dang) * MM, (0.0, true))
        }
        MouthLowerDownLeft | MouthLowerDownRight => {
            let (a, c) = bo.doi_lan_can(goc, dang, u, r, -Vec3::Y);
            kq(nut, "môi dưới xuống", a, 0.08 * w, c, "môi trên dời y (mm)", d(t).y * MM, (-0.02 * w * MM, true))
        }
        _ => {
            let (a, c) = bo.doi_lan_can(goc, dang, t, r, Vec3::Y);
            kq(nut, "môi trên lên", a, 0.08 * w, c, "môi dưới dời y (mm)", d(u).y * MM, (0.02 * w * MM, false))
        }
    })
}

/// Núm ngữ cảnh trên jawOpen = 1: mouthClose (khép về khe nghỉ), tongueOut (đầu lưỡi qua môi).
pub fn ngu_canh(bo: &BoDoSan, nut: NutArkit, goc: &[Vec3], dang: &[Vec3]) -> Result<SoDoSan, LoiMat> {
    let w = bo.kt.rong_mieng;
    let (mt, md, st) = (bo.dinh("moi_tren_giua")? as usize, bo.dinh("moi_duoi_giua")? as usize, bo.dinh("stomion")? as usize);
    let khe = |x: &[Vec3]| x[mt].distance(x[md]);
    if nut == NutArkit::MouthClose {
        let (kj, kc, k0) = (khe(goc), khe(dang), khe(bo.vao.nen));
        let cos = ((dang[md] - goc[md]) - (dang[mt] - goc[mt])).normalize_or_zero().dot(Vec3::Y);
        // Kiểm HAI chiều: khe sau khép lệch khe nghỉ không quá 1 % rộng miệng (khép quá tay → môi chồng nhau cũng trượt).
        return Ok(kq(nut, "môi khép lại (từ dáng há)", kj - kc, kj - k0 - 0.01 * w, cos, "|khe còn − khe nghỉ| (mm)", (kc - k0).abs() * MM, (0.01 * w * MM, false)));
    }
    let luoi: Vec<usize> = (0..dang.len()).filter(|&k| bo.vao.la_luoi[k]).collect();
    let dinh = *luoi.iter().max_by(|&&a, &&b| dang[a].z.total_cmp(&dang[b].z)).ok_or_else(|| LoiMat::ThieuDuLieu("lưới lưỡi".into()))?;
    let moi_z = dang[mt].z.max(dang[md].z);
    let tong: Vec3 = luoi.iter().map(|&k| dang[k] - goc[k]).sum();
    let lech = (dang[dinh].x - bo.vao.nen[st].x).abs() * MM;
    Ok(kq(nut, "đầu lưỡi qua môi", dang[dinh].z - moi_z, 0.3 * w, tong.normalize_or_zero().dot(Vec3::Z), "đầu lưỡi lệch giữa (mm)", lech, (0.05 * w * MM, false)))
}
