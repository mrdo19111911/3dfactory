//! Lưới thử tự sinh và phép kiểm dùng chung cho các tệp test.
#![allow(dead_code)]
use glam::Vec3;
use std::collections::HashMap;
use xuong_chia::{lap_bang, BangChia, ThamSo};

pub type Luoi = (Vec<Vec3>, Vec<[u32; 3]>);

/// Khối 20 mặt bán kính 1, quấn ngược kim đồng hồ nhìn từ ngoài.
pub fn ico() -> Luoi {
    let t = (1.0 + 5f32.sqrt()) / 2.0;
    let p = [
        [-1.0, t, 0.0], [1.0, t, 0.0], [-1.0, -t, 0.0], [1.0, -t, 0.0],
        [0.0, -1.0, t], [0.0, 1.0, t], [0.0, -1.0, -t], [0.0, 1.0, -t],
        [t, 0.0, -1.0], [t, 0.0, 1.0], [-t, 0.0, -1.0], [-t, 0.0, 1.0],
    ];
    let f = vec![
        [0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11], [1, 5, 9], [5, 11, 4], [11, 10, 2], [10, 7, 6],
        [7, 1, 8], [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9], [4, 9, 5], [2, 4, 11], [6, 2, 10],
        [8, 6, 7], [9, 8, 1],
    ];
    (p.iter().map(|v| Vec3::from_array(*v).normalize()).collect(), f)
}

/// Chia đều 4 (trung điểm chiếu lên cầu đơn vị) `lan` lần.
pub fn cau(lan: usize) -> Luoi {
    let (mut p, mut f) = ico();
    for _ in 0..lan {
        let mut giua: HashMap<(u32, u32), u32> = HashMap::new();
        let mut f2 = Vec::new();
        for m in &f {
            let mut x = [0u32; 3];
            for k in 0..3 {
                let (a, b) = (m[k].min(m[(k + 1) % 3]), m[k].max(m[(k + 1) % 3]));
                x[k] = *giua.entry((a, b)).or_insert_with(|| {
                    p.push(((p[a as usize] + p[b as usize]) * 0.5).normalize());
                    p.len() as u32 - 1
                });
            }
            f2.extend([[m[0], x[0], x[2]], [x[0], m[1], x[1]], [x[2], x[1], m[2]], [x[0], x[1], x[2]]]);
        }
        f = f2;
    }
    (p, f)
}

/// Lưới ô n×n trên [0,1]², z = h(x, y).
pub fn o_vuong(n: usize, h: impl Fn(f32, f32) -> f32) -> Luoi {
    let mut p = Vec::new();
    for j in 0..=n {
        for i in 0..=n {
            let (x, y) = (i as f32 / n as f32, j as f32 / n as f32);
            p.push(Vec3::new(x, y, h(x, y)));
        }
    }
    let id = |i: usize, j: usize| (j * (n + 1) + i) as u32;
    let mut f = Vec::new();
    for j in 0..n {
        for i in 0..n {
            f.push([id(i, j), id(i + 1, j), id(i + 1, j + 1)]);
            f.push([id(i, j), id(i + 1, j + 1), id(i, j + 1)]);
        }
    }
    (p, f)
}

/// Lập bảng và đặt đỉnh (pháp tuyến tô bóng = 0).
pub fn chia(l: &Luoi, ts: &ThamSo) -> (BangChia, Vec<Vec3>) {
    let b = lap_bang(&l.0, &l.1, ts);
    let (mut p, mut n) = (Vec::new(), Vec::new());
    b.dat_dinh(&l.0, &vec![Vec3::ZERO; l.0.len()], &mut p, &mut n);
    (b, p)
}

pub fn ts(goc_do: f32, so_luot: u8) -> ThamSo {
    ThamSo { goc_do, so_luot, ..ThamSo::default() }
}

/// Đếm cạnh (hàn theo bit vị trí): (số cạnh có 1 tam giác, có 2, có ≥3, số cạnh có hướng lặp lại).
pub fn dem_canh(p: &[Vec3], tam: &[[u32; 3]]) -> (usize, usize, usize, usize) {
    let mut id: HashMap<[u32; 3], u32> = HashMap::new();
    let w: Vec<u32> = p.iter().map(|v| {
        let n = id.len() as u32;
        *id.entry(v.to_array().map(f32::to_bits)).or_insert(n)
    }).collect();
    let mut canh: HashMap<(u32, u32), usize> = HashMap::new();
    let mut huong: HashMap<(u32, u32), usize> = HashMap::new();
    for m in tam {
        for k in 0..3 {
            let (a, b) = (w[m[k] as usize], w[m[(k + 1) % 3] as usize]);
            *canh.entry((a.min(b), a.max(b))).or_default() += 1;
            *huong.entry((a, b)).or_default() += 1;
        }
    }
    let c = |k: usize| canh.values().filter(|&&x| x == k).count();
    (c(1), c(2), canh.values().filter(|&&x| x >= 3).count(), huong.values().filter(|&&x| x > 1).count())
}

pub fn phap(p: &[Vec3], m: &[u32; 3]) -> Vec3 {
    let [a, b, c] = m.map(|i| p[i as usize]);
    (b - a).cross(c - a)
}

/// Góc nhỏ nhất (độ) của các tam giác.
pub fn goc_nho_nhat(p: &[Vec3], tam: &[[u32; 3]]) -> f32 {
    let mut g = 180f32;
    for m in tam {
        let q = m.map(|i| p[i as usize]);
        for k in 0..3 {
            let (u, v) = (q[(k + 1) % 3] - q[k], q[(k + 2) % 3] - q[k]);
            g = g.min(u.angle_between(v).to_degrees());
        }
    }
    g
}

/// e lớn nhất (thước đo của chế độ xem) trên lưới.
pub fn e_lon_nhat(p: &[Vec3], tam: &[[u32; 3]]) -> f32 {
    let b = xuong_chia::lech::BangKe::dung(p, tam);
    let mut t = xuong_chia::lech::Tinh::default();
    t.chay(p, tam, &b);
    t.e.iter().copied().filter(|e| e.is_finite()).fold(0.0, f32::max)
}
