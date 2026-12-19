//! Lan ràng buộc đẩy tách thành trường mượt (bước gỡ cài `go_cai`): gộp các đẩy cùng đỉnh, đối xứng hoá ràng buộc
//! qua gương, lan ĐIỀU HOÀ trên kề vùng môi trong bán kính trắc địa `r` (đỉnh bị đẩy = giá trị cố định, đỉnh cách
//! ≥ r = 0), kiểm tam giác lật. Chỉ chạy lúc dựng.

use crate::go_cai_cap::Day;
use crate::kieu::Vec3;
use crate::moi_guong::lat;
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use xuong_mat_hinh::kieu::Ke;

/// Số vòng Gauss–Seidel tối đa và hệ số nới (SOR) của phép lan điều hoà; dừng khi thay đổi lớn nhất < `DUNG_GS` (m).
const VONG_GS: usize = 400;
const NOI: f32 = 1.6;
const DUNG_GS: f32 = 1e-9;

/// Gộp các đẩy cùng đỉnh (TRUNG BÌNH: đẩy ngược chiều — ở dải hai môi dính nhau — triệt nhau thay vì cộng dồn; phần
/// thiếu do lấy trung bình thì vòng sau đẩy tiếp) rồi đối xứng hoá: cặp gương cùng có ràng buộc → trung bình với ảnh
/// gương; chỉ một bên có → bên kia nhận ảnh gương.
pub fn gop_day(n: usize, day: &[Day], guong: &[Option<u32>]) -> Vec<(u32, Vec3)> {
    let (mut t, mut so) = (vec![Vec3::ZERO; n], vec![0u32; n]);
    for &(i, h, m) in day.iter().filter(|d| (d.0 as usize) < n) {
        t[i as usize] += h * m;
        so[i as usize] += 1;
    }
    (0..n).filter(|&i| so[i] > 0).for_each(|i| t[i] /= so[i] as f32);
    let (goc, mut co) = (t.clone(), so.iter().map(|&s| s > 0).collect::<Vec<bool>>());
    for i in (0..n).filter(|&i| so[i] > 0) {
        let Some(j) = guong.get(i).copied().flatten().map(|j| j as usize).filter(|&j| j < n && j != i) else { continue };
        t[j] = if so[j] > 0 { 0.5 * (goc[j] + lat(goc[i])) } else { lat(goc[i]) };
        co[j] = true;
    }
    (0..n).filter(|&i| co[i]).map(|i| (i as u32, t[i])).collect()
}

/// Trắc địa (theo cạnh, trên dáng `p`) từ tập nguồn tới mọi đỉnh trong bán kính `r` + nguồn gần nhất (chỉ số trong
/// `nguon`); ngoài r = (∞, MAX).
fn trac_dia(ke: &Ke, p: &[Vec3], nguon: &[u32], r: f32) -> (Vec<f32>, Vec<u32>) {
    let n = p.len();
    let (mut d, mut g) = (vec![f32::INFINITY; n], vec![u32::MAX; n]);
    let mut hang = BinaryHeap::new();
    for (k, &i) in nguon.iter().enumerate() {
        d[i as usize] = 0.0;
        g[i as usize] = k as u32;
        hang.push(Reverse((0u32, i)));
    }
    while let Some(Reverse((b, i))) = hang.pop() {
        let di = f32::from_bits(b);
        if di > d[i as usize] || (i as usize) >= ke.so_dinh() {
            continue;
        }
        for &j in ke.hang(i as usize) {
            let dj = di + p[i as usize].distance(p[j as usize]);
            if dj < r && dj < d[j as usize] {
                d[j as usize] = dj;
                g[j as usize] = g[i as usize];
                hang.push(Reverse((dj.to_bits(), j)));
            }
        }
    }
    (d, g)
}

/// Lan điều hoà: đỉnh trong `co_dinh` giữ giá trị, đỉnh cách tập đó ≥ `r` (trắc địa trên kề `ke`) bằng 0, còn lại
/// thoả trung bình có trọng số 1/độ dài cạnh của hàng xóm. Khởi đầu = giá trị nguồn gần nhất × (1 − d/r).
pub fn lan_dieu_hoa(ke: &Ke, p: &[Vec3], co_dinh: &[(u32, Vec3)], r: f32) -> Vec<Vec3> {
    lan_dieu_hoa_tu(ke, p, co_dinh, r, &[])
}

/// Như `lan_dieu_hoa`, khởi đầu ấm từ nghiệm vòng trước `khoi` (khác 0) — cùng nghiệm, ít vòng Gauss–Seidel hơn.
pub fn lan_dieu_hoa_tu(ke: &Ke, p: &[Vec3], co_dinh: &[(u32, Vec3)], r: f32, khoi: &[Vec3]) -> Vec<Vec3> {
    let n = p.len();
    let nguon: Vec<u32> = co_dinh.iter().map(|c| c.0).collect();
    let (d, g) = trac_dia(ke, p, &nguon, r);
    let mut x = vec![Vec3::ZERO; n];
    let mut giu = vec![false; n];
    for i in (0..n).filter(|&i| d[i] < r) {
        x[i] = match khoi.get(i) {
            Some(v) if *v != Vec3::ZERO => *v,
            _ => co_dinh[g[i] as usize].1 * (1.0 - d[i] / r),
        };
    }
    for &(i, v) in co_dinh {
        x[i as usize] = v;
        giu[i as usize] = true;
    }
    let tu_do: Vec<usize> = (0..n.min(ke.so_dinh())).filter(|&i| d[i] < r && !giu[i]).collect();
    for _ in 0..VONG_GS {
        let mut doi = 0.0f32;
        for &i in &tu_do {
            let (mut tong, mut w) = (Vec3::ZERO, 0.0f32);
            for &j in ke.hang(i) {
                let wj = 1.0 / p[i].distance(p[j as usize]).max(1e-6);
                tong += x[j as usize] * wj;
                w += wj;
            }
            if w <= 0.0 {
                continue;
            }
            let moi = x[i] + (tong / w - x[i]) * NOI;
            doi = doi.max(moi.distance(x[i]));
            x[i] = moi;
        }
        if doi < DUNG_GS {
            break;
        }
    }
    x
}

/// Số tam giác lật (pháp tuyến đổi chiều) và góc xoay pháp tuyến lớn nhất (độ) giữa dáng `a` và `b`, trên các tam
/// giác có ít nhất một đỉnh dời.
pub fn kiem_lat(tam: &[[u32; 3]], a: &[Vec3], b: &[Vec3]) -> (usize, f32) {
    let pt = |p: &[Vec3], t: &[u32; 3]| (p[t[1] as usize] - p[t[0] as usize]).cross(p[t[2] as usize] - p[t[0] as usize]);
    let (mut lat, mut goc) = (0, 0.0f32);
    for t in tam.iter().filter(|t| t.iter().any(|&i| a[i as usize] != b[i as usize])) {
        let (na, nb) = (pt(a, t), pt(b, t));
        if na.dot(nb) <= 0.0 {
            lat += 1;
        }
        if let (Some(x), Some(y)) = (na.try_normalize(), nb.try_normalize()) {
            goc = goc.max(x.dot(y).clamp(-1.0, 1.0).acos().to_degrees());
        }
    }
    (lat, goc)
}
