//! Bán kính trung bình các lát vật chất dọc đoạn xương; r/r0 nhỏ nhất bắt lỗi "giấy gói kẹo".
//! Chuyển từ Python: `do_da.ban_kinh_cac_lat`, `do_da.ban_kinh_nho_nhat` (tính f64 bên trong).

use crate::kieu::VungKhop;
use crate::vung::{dinh_doan, doc_truc_f64, f64_gon};
use xuong_kieu::kieu::*;

/// Số lát mặc định (như Python).
pub const SO_LAT_MAC_DINH: usize = 16;

/// (đỉnh của đoạn [tu, den] thuộc họ xương `i`, chỉ số lát của từng đỉnh) — lát = ⌊(t−tu)/(den−tu)·so_lat⌋ chặn
/// `so_lat − 1`, t lấy lúc nghỉ. Chưa bỏ lát ít đỉnh (như khoá golden `vao.ban_kinh.*.{dinh,lat}`).
pub fn chia_lat(nv: &NhanVat, i: usize, so_lat: usize, tu: f32, den: f32) -> (Vec<u32>, Vec<u32>) {
    let chon = dinh_doan(nv, i, tu, den);
    if chon.is_empty() || so_lat == 0 {
        return (chon, Vec::new());
    }
    let (tu, den) = (f64_gon(tu), f64_gon(den));
    let t = doc_truc_f64(nv, i, &nv.dinh);
    let lat = chon
        .iter()
        .map(|&v| {
            let x = (t[v as usize] - tu) / (den - tu).max(1e-12) * so_lat as f64;
            (x.trunc() as i64).min(so_lat as i64 - 1).max(0) as u32
        })
        .collect();
    (chon, lat)
}

/// Bán kính một lát: khoảng cách trung bình từ đỉnh tới tâm lát, sau khi bỏ thành phần dọc `huong` (nếu có).
fn ban_kinh_lat(x: &[DVec3], tam: DVec3, huong: Option<DVec3>) -> f64 {
    let tong: f64 = x
        .iter()
        .map(|&p| {
            let d = p - tam;
            match huong {
                Some(h) => (d - h * d.dot(h)).length(),
                None => d.length(),
            }
        })
        .sum();
    tong / x.len() as f64
}

/// Bản f64 của [`ban_kinh_cac_lat`].
pub fn ban_kinh_cac_lat_f64(nv: &NhanVat, dinh_moi: &[Vec3], i: usize, so_lat: usize, tu: f32, den: f32) -> Vec<f64> {
    let (chon, lat) = chia_lat(nv, i, so_lat, tu, den);
    let nhom: Vec<Vec<DVec3>> = (0..so_lat as u32)
        .map(|k| chon.iter().zip(&lat).filter(|(_, &l)| l == k).map(|(&v, _)| dinh_moi[v as usize].as_dvec3()).collect())
        .filter(|g: &Vec<DVec3>| g.len() >= 3)
        .collect();
    let tam: Vec<DVec3> = nhom.iter().map(|g| g.iter().copied().sum::<DVec3>() / g.len() as f64).collect();
    let n = nhom.len();
    (0..n)
        .map(|k| {
            let huong = if n > 1 {
                let h = tam[(k + 1).min(n - 1)] - tam[k.saturating_sub(1)];
                let dai = h.length();
                (dai > 1e-9).then(|| h / dai)
            } else {
                None
            };
            ban_kinh_lat(&nhom[k], tam[k], huong)
        })
        .collect()
}

/// Bán kính trung bình (m) từng lát dọc đoạn [tu, den] của xương `i`; lát dưới 3 đỉnh bị bỏ.
pub fn ban_kinh_cac_lat(nv: &NhanVat, dinh_moi: &[Vec3], i: usize, so_lat: usize, tu: f32, den: f32) -> Vec<f32> {
    ban_kinh_cac_lat_f64(nv, dinh_moi, i, so_lat, tu, den).into_iter().map(|r| r as f32).collect()
}

/// Bản f64 của [`ban_kinh_nho_nhat`].
pub fn ban_kinh_nho_nhat_f64(nv: &NhanVat, dinh_moi: &[Vec3], i: usize, so_lat: usize, tu: f32, den: f32) -> f64 {
    ban_kinh_cac_lat_f64(nv, dinh_moi, i, so_lat, tu, den).into_iter().reduce(f64::min).unwrap_or(0.0)
}

/// Bán kính lát nhỏ nhất (m); 0 nếu không có lát nào.
pub fn ban_kinh_nho_nhat(nv: &NhanVat, dinh_moi: &[Vec3], i: usize, so_lat: usize, tu: f32, den: f32) -> f32 {
    ban_kinh_nho_nhat_f64(nv, dinh_moi, i, so_lat, tu, den) as f32
}

/// r/r0 (f64) của xương `i` trên đoạn [0, 1], 16 lát (như Python `bao_cao`), mẫu ≥ 1e-30.
pub fn ti_le_ban_kinh_xuong(nv: &NhanVat, dinh_moi: &[Vec3], i: usize) -> f64 {
    let r0 = ban_kinh_nho_nhat_f64(nv, &nv.dinh, i, SO_LAT_MAC_DINH, 0.0, 1.0);
    ban_kinh_nho_nhat_f64(nv, dinh_moi, i, SO_LAT_MAC_DINH, 0.0, 1.0) / r0.max(1e-30)
}

/// r/r0 của xương của vùng (đoạn [0, 1] như Python `bao_cao`), mẫu ≥ 1e-30.
pub fn ti_le_ban_kinh(nv: &NhanVat, dinh_moi: &[Vec3], vung: &VungKhop) -> f32 {
    ti_le_ban_kinh_xuong(nv, dinh_moi, vung.xuong) as f32
}
