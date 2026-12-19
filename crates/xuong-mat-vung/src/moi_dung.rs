//! Dựng hình môi (MAT-5.6) một lần trên lưới nghỉ, chia thành từng bước: mốc → đỉnh da, khung miệng, chia trên/dưới
//! theo trắc địa (hai môi chỉ nối nhau ở khoé nên trắc địa tách rõ), cổng vùng 3D + mặt nạ elip, cặp khép + trắc địa
//! tới đường khép, mép khép (Press/Close). Mọi đại lượng là hàm của lưới nghỉ nên đổi dáng thì dựng lại được.

use crate::kieu::{CapKhep, LoiMat, Vec3};
use crate::moi_guong::{doi_xung_vo_huong, GH_GUONG};
use crate::moi_kieu::{em, HinhMoi, MocMoi, ThamSoMoi};
use crate::go_cai_khep::khep_hinh;
use crate::moi_mep::mep_khep;
use xuong_mat::doi_xung::cap_guong;
use xuong_mat::kieu::KhopRigify;
use xuong_mat_hinh::kieu::Ke;
use xuong_mat_hinh::trac_dia::khoang_cach;

/// Giới hạn trắc địa khi chia trên/dưới và khi đo tới đường khép (phần rộng miệng).
const GH_CHIA: f32 = 1.6;
const GH_KHEP: f32 = 0.72;

/// Mốc môi từ khớp rigify; thử lần lượt tên rigify chuẩn rồi tên xương giả (`xuong_mat::gia`).
pub fn moc_tu_khop(khop: &KhopRigify, dinh: &[Vec3]) -> Result<MocMoi, LoiMat> {
    let tim = |ten: &[&str]| -> Result<Vec3, LoiMat> {
        let k = ten.iter().find_map(|t| khop.tim(t)).ok_or_else(|| LoiMat::ThieuDuLieu(format!("khớp môi {}", ten[0])))?;
        k.kiem(dinh.len())?;
        Ok(k.vi_tri(dinh))
    };
    Ok(MocMoi {
        khoe: [tim(&["joint_lip.T.L.001_tail", "joint_lips.L_head"])?, tim(&["joint_lip.T.R.001_tail", "joint_lips.R_head"])?],
        giua_tren: tim(&["joint_lip.T.L_head", "joint_lip.T_head"])?,
        giua_duoi: tim(&["joint_lip.B.L_head", "joint_lip.B_head"])?,
        nua_tren: [tim(&["joint_lip.T.L_tail", "joint_lip.T.L_head"])?, tim(&["joint_lip.T.R_tail", "joint_lip.T.R_head"])?],
        nua_duoi: [tim(&["joint_lip.B.L_tail", "joint_lip.B.L_head"])?, tim(&["joint_lip.B.R_tail", "joint_lip.B.R_head"])?],
    })
}

/// Đỉnh da gần `p` nhất.
fn gan(dinh: &[Vec3], da: &[bool], p: Vec3) -> Result<u32, LoiMat> {
    (0..dinh.len())
        .filter(|&i| da[i])
        .min_by(|&a, &b| dinh[a].distance_squared(p).total_cmp(&dinh[b].distance_squared(p)))
        .map(|i| i as u32)
        .ok_or_else(|| LoiMat::ThieuDuLieu("da môi rỗng".into()))
}

/// Bước 1: mốc → đỉnh da (khoé, giữa, nửa) điền vào `h`.
fn dat_moc(h: &mut HinhMoi, dinh: &[Vec3], moc: &MocMoi) -> Result<(), LoiMat> {
    let g = |p: Vec3| gan(dinh, &h.da, p);
    (h.khoe, h.giua_tren, h.giua_duoi) = ([g(moc.khoe[0])?, g(moc.khoe[1])?], g(moc.giua_tren)?, g(moc.giua_duoi)?);
    (h.nua_tren, h.nua_duoi) = ([g(moc.nua_tren[0])?, g(moc.nua_tren[1])?], [g(moc.nua_duoi[0])?, g(moc.nua_duoi[1])?]);
    Ok(())
}

/// Bước 2: khung miệng (tâm = trung điểm khoé, trục ngang–lên–trước) và toạ độ u; trả cao v (m) từng đỉnh.
fn dat_khung(h: &mut HinhMoi, dinh: &[Vec3]) -> Result<Vec<f32>, LoiMat> {
    let (pl, pr) = (dinh[h.khoe[0] as usize], dinh[h.khoe[1] as usize]);
    let ex = (pl - pr).try_normalize().ok_or_else(|| LoiMat::Khac("hai khoé miệng trùng nhau".into()))?;
    let ey = (Vec3::Y - ex * ex.y).try_normalize().ok_or_else(|| LoiMat::Khac("khoé miệng thẳng đứng".into()))?;
    (h.tam, h.truc, h.rong) = ((pl + pr) * 0.5, [ex, ey, ex.cross(ey)], pl.distance(pr));
    h.u = dinh.iter().map(|p| (*p - h.tam).dot(ex) / (0.5 * h.rong)).collect();
    Ok(dinh.iter().map(|p| (*p - h.tam).dot(ey)).collect())
}

/// Bước 3: chia trên/dưới theo trắc địa tới giữa gờ trên/dưới (đối xứng hoá với đỉnh gương).
fn dat_chia(h: &mut HinhMoi, dinh: &[Vec3], ts: &ThamSoMoi) {
    let (mut d_t, mut d_b) = (khoang_cach(dinh, &h.ke, &[h.giua_tren], GH_CHIA * h.rong), khoang_cach(dinh, &h.ke, &[h.giua_duoi], GH_CHIA * h.rong));
    doi_xung_vo_huong(&mut d_t, &h.guong);
    doi_xung_vo_huong(&mut d_b, &h.guong);
    h.tren = d_t.iter().zip(&d_b).map(|(a, b)| a < b).collect();
    h.t = d_t.iter().zip(&d_b).map(|(&a, &b)| chia(a, b, ts.mem_tren)).collect();
}

/// Bước 4: cổng vùng 3D quanh tâm miệng × mặt nạ elip trong khung miệng.
fn dat_mat_na(h: &mut HinhMoi, dinh: &[Vec3], v: &[f32], ts: &ThamSoMoi) {
    let mem = (ts.vung_ngoai - ts.vung_trong).max(1e-6);
    h.vung = dinh.iter().zip(&h.da).map(|(p, &da)| if da { em((ts.vung_ngoai - p.distance(h.tam)) / mem) } else { 0.0 }).collect();
    h.m = (0..dinh.len()).map(|i| h.vung[i] * mat_na_elip(h.u[i] * 0.5 * h.rong, v[i], h.rong, ts.doc_w, ts)).collect();
}

/// Bước 5: cặp khép, đường miệng s, trắc địa tới đường khép.
fn dat_khep(h: &mut HinhMoi, dinh: &[Vec3], v: &[f32], ts: &ThamSoMoi) {
    h.cap = cap_khep(dinh, &h.da, &h.tren, &h.u, v, h.rong, ts.gan_khep);
    let u = &h.u;
    let v_s = match h.cap.tren.iter().zip(&h.cap.duoi).min_by(|a, b| u[*a.0 as usize].abs().total_cmp(&u[*b.0 as usize].abs())) {
        Some((&a, &b)) => 0.5 * (v[a as usize] + v[b as usize]),
        None => 0.5 * (v[h.giua_tren as usize] + v[h.giua_duoi as usize]),
    };
    h.s = (0..dinh.len()).map(|i| v[i] - v_s * (1.0 - u[i].clamp(-1.0, 1.0).powi(2))).collect();
    let nguon: Vec<u32> = h.cap.tren.iter().chain(&h.cap.duoi).copied().collect();
    h.d_khep = if nguon.is_empty() { h.s.iter().map(|x| x.abs()).collect() } else { khoang_cach(dinh, &h.ke, &nguon, GH_KHEP * h.rong) };
    doi_xung_vo_huong(&mut h.d_khep, &h.guong);
}

/// Dựng hình môi trên `dinh` với tam giác DA `tam_da` (không gồm răng/lưỡi/mắt); `ts` theo phần rộng miệng.
pub fn dung_hinh_moi(dinh: &[Vec3], tam_da: &[[u32; 3]], moc: &MocMoi, ts: &ThamSoMoi) -> Result<HinhMoi, LoiMat> {
    let n = dinh.len();
    if let Some(&i) = tam_da.iter().flatten().find(|&&i| i as usize >= n) {
        return Err(LoiMat::KichThuoc { vat: "tam giác da".into(), can: i as usize + 1, co: n });
    }
    let mut h = HinhMoi { da: vec![false; n], ke: Ke::tu_tam(tam_da, n), guong: cap_guong(dinh, GH_GUONG), ..Default::default() };
    tam_da.iter().flatten().for_each(|&i| h.da[i as usize] = true);
    dat_moc(&mut h, dinh, moc)?;
    let v = dat_khung(&mut h, dinh)?;
    h.ts = ts.theo_rong(h.rong);
    let ts = &h.ts.clone();
    dat_chia(&mut h, dinh, ts);
    dat_mat_na(&mut h, dinh, &v, ts);
    dat_khep(&mut h, dinh, &v, ts);
    h.mep = mep_khep(&h, dinh, tam_da, ts.gan_dong.max(ts.gan_khep));
    h.kc_mep = khoang_cach(dinh, &h.ke, &h.mep.dinh, ts.dong_lan);
    // Khép khe sẵn có bằng lõi gỡ cài ở chế độ khép (lưới nghỉ đã gỡ cài, 2026-12-11); không còn chỗ cài răng lược
    // nên ép dọc tương đối của Press không phải tắt ở đâu (`tu_do` = 1).
    h.khep = khep_hinh(&h, dinh, tam_da);
    h.tu_do = vec![1.0; n];
    Ok(h)
}

/// Phần môi trên từ hai trắc địa (∞ = không tới được).
fn chia(dt: f32, db: f32, mem: f32) -> f32 {
    match (dt.is_finite(), db.is_finite()) {
        (true, true) => em(0.5 + (db - dt) / mem),
        (true, false) => 1.0,
        (false, true) => 0.0,
        (false, false) => 0.5,
    }
}

/// Mặt nạ elip (x, y mét trong khung miệng): 1 trong ρ ≤ 0,7, về 0 ở ρ = 1,3 (biên mềm).
pub fn mat_na_elip(x: f32, y: f32, rong: f32, doc_w: f32, ts: &ThamSoMoi) -> f32 {
    let rho = ((x / (ts.ngang_w * rong)).powi(2) + (y / (doc_w * rong)).powi(2)).sqrt();
    em((1.3 - rho) / 0.6)
}

/// Cặp khép: mỗi đỉnh môi trên (trong hộp miệng) có đỉnh môi dưới gần nhất cách < `gan`.
pub fn cap_khep(dinh: &[Vec3], co: &[bool], tren: &[bool], u: &[f32], v: &[f32], rong: f32, gan: f32) -> CapKhep {
    let hop = |i: usize| co[i] && u[i].abs() < 1.072 && v[i].abs() < 0.27 * rong;
    let (it, ib): (Vec<usize>, Vec<usize>) = (0..dinh.len()).filter(|&i| hop(i)).partition(|&i| tren[i]);
    let mut cap = CapKhep::default();
    for &a in &it {
        let tot = ib.iter().map(|&b| (b, dinh[a].distance(dinh[b]))).min_by(|x, y| x.1.total_cmp(&y.1));
        if let Some((b, _)) = tot.filter(|x| x.1 < gan) {
            cap.tren.push(a as u32);
            cap.duoi.push(b as u32);
        }
    }
    cap
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::gia_moi::moi_gia;

    #[test]
    fn dung_tren_moi_gia() {
        let g = moi_gia();
        let h = dung_hinh_moi(&g.dinh, &g.tam, &g.moc, &ThamSoMoi::default()).unwrap();
        assert!((h.rong - 0.05).abs() < 1e-3, "{}", h.rong);
        assert!(h.truc[0].x > 0.99 && h.truc[2].z > 0.99);
        assert!(!h.cap.tren.is_empty(), "môi giả khép nên phải có cặp");
        assert!(!h.mep.dinh.is_empty() && h.mep.tren.iter().any(|&t| t) && h.mep.tren.iter().any(|&t| !t));
        assert!(h.tren[h.giua_tren as usize] && !h.tren[h.giua_duoi as usize]);
        assert!(h.t[h.giua_tren as usize] > 0.99 && h.t[h.giua_duoi as usize] < 0.01);
        assert!((h.u[h.khoe[0] as usize] - 1.0).abs() < 1e-4 && (h.u[h.khoe[1] as usize] + 1.0).abs() < 1e-4);
        assert!(h.m[h.giua_tren as usize] > 0.99);
        // Cổng vùng: đỉnh cách tâm > vung_ngoai có mặt nạ 0.
        assert!((0..g.dinh.len()).all(|i| g.dinh[i].distance(h.tam) < 0.04 || (h.m[i] == 0.0 && h.vung[i] == 0.0)));
        assert!(dung_hinh_moi(&g.dinh, &[[0, 1, 999_999]], &g.moc, &ThamSoMoi::default()).is_err());
    }
}
