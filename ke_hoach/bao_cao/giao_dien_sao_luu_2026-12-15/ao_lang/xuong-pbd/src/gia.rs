//! Dữ liệu giả để thử vải độc lập (VAI-0.1): lưới vuông tam giác hoá đều, dải 20×20 cm, chuỗi hạt,
//! tấm gập 90°, lưới ~5k đỉnh, và hai trường khoảng cách giải tích (không cần xuong-va-cham chạy thật).

use crate::kieu::{RangBuocKeo, RangBuocUon, TruongKc, Vai, Vec3};

/// Số ô mỗi cạnh của dải chuẩn (21×21 đỉnh) và cạnh dải (mét).
pub const DAI_SO_O: usize = 20;
pub const DAI_CANH: f32 = 0.2;

/// Lưới vuông `so_o`×`so_o` ô cạnh `canh` (mét) nằm trong mặt XZ (y = goc.y), góc dưới tại `goc`.
/// Đỉnh i·(so_o+1) + j ở goc + (j·h, 0, i·h) (j dọc +x, i dọc +z, h = canh/so_o).
/// Mỗi ô (a = i·(so_o+1)+j, b = a+1, c = a+so_o+1, e = c+1) → [a, c, b], [b, c, e]: đường chéo b–c CÙNG CHIỀU
/// mọi ô; pháp tuyến +y. Dải 20 ô: 441 đỉnh, 800 tam giác, 1240 cạnh, 1160 cặp tam giác kề.
pub fn luoi_vuong(so_o: usize, canh: f32, goc: Vec3) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let n = so_o + 1;
    let h = canh / so_o as f32;
    let mut dinh = Vec::with_capacity(n * n);
    for i in 0..n {
        for j in 0..n {
            dinh.push(goc + Vec3::new(j as f32 * h, 0.0, i as f32 * h));
        }
    }
    let mut tam = Vec::with_capacity(2 * so_o * so_o);
    for i in 0..so_o {
        for j in 0..so_o {
            let a = (i * n + j) as u32;
            let (b, c) = (a + 1, a + n as u32);
            tam.push([a, c, b]);
            tam.push([b, c, c + 1]);
        }
    }
    (dinh, tam)
}

/// Dải chuẩn 20×20 cm, 21×21 đỉnh, góc tại gốc toạ độ, mặt XZ.
pub fn dai_20cm() -> (Vec<Vec3>, Vec<[u32; 3]>) {
    luoi_vuong(DAI_SO_O, DAI_CANH, Vec3::ZERO)
}

/// Lưới đo tốc độ: 70×70 ô cạnh 1 m → 71² = 5041 đỉnh, 9800 tam giác.
pub fn luoi_5k() -> (Vec<Vec3>, Vec<[u32; 3]>) {
    luoi_vuong(70, 1.0, Vec3::ZERO)
}

/// Chuỗi `so_hat` hạt dọc +x từ gốc, cách nhau `dai_doan`; hạt 0 cố định (w = 0), các hạt khác 10 g
/// (w = 100). Ràng buộc kéo i–(i+1), l0 = dai_doan, mem = 0, theo thứ tự i tăng.
pub fn chuoi_hat(so_hat: usize, dai_doan: f32) -> (Vai, Vec<RangBuocKeo>) {
    let x: Vec<Vec3> = (0..so_hat).map(|i| Vec3::new(i as f32 * dai_doan, 0.0, 0.0)).collect();
    let w = (0..so_hat).map(|i| if i == 0 { 0.0 } else { 100.0 }).collect();
    let k = (1..so_hat)
        .map(|i| RangBuocKeo { a: i as u32 - 1, b: i as u32, l0: dai_doan, mem: 0.0 })
        .collect();
    (Vai { v: vec![Vec3::ZERO; so_hat], x, w }, k)
}

/// Tấm gập 90°: 2 tam giác cạnh 10 cm chung cạnh 0–1 (dọc +z). Tam giác 1 = [0, 1, 2] nằm mặt XZ (phía +x,
/// pháp tuyến +y), tam giác 2 = [1, 0, 3] dựng đứng mặt YZ (phía +y). Góc nhị diện CÓ DẤU hiện tại = +π/2
/// (d nằm về phía pháp tuyến của tam giác 1). Ràng buộc uốn p = [0, 1, 2, 3], goc0 = 0 (muốn về phẳng),
/// mem = 0. Vai: v = 0, w = 1 mọi đỉnh.
pub fn tam_gap_90() -> (Vai, Vec<[u32; 3]>, RangBuocUon) {
    let x = tam_gap(std::f32::consts::FRAC_PI_2);
    let u = RangBuocUon { p: [0, 1, 2, 3], goc0: 0.0, mem: 0.0 };
    (Vai { x, v: vec![Vec3::ZERO; 4], w: vec![1.0; 4] }, vec![[0, 1, 2], [1, 0, 3]], u)
}

/// Bốn đỉnh của tấm gập góc có dấu `phi` (rad): như `tam_gap_90` nhưng đỉnh 3 =
/// (−0.1·cos φ, 0.1·sin φ, 0.05). φ = 0 → phẳng, +π/2 → dựng lên (+y), −π/2 → cụp xuống (−y).
pub fn tam_gap(phi: f32) -> Vec<Vec3> {
    vec![
        Vec3::ZERO,
        Vec3::new(0.0, 0.0, 0.1),
        Vec3::new(0.1, 0.0, 0.05),
        Vec3::new(-0.1 * phi.cos(), 0.1 * phi.sin(), 0.05),
    ]
}

/// Tấm phẳng tương ứng (đỉnh 3 ở (−0.1, 0, 0.05) đúng từng bit): góc nhị diện = 0.
pub fn tam_phang() -> Vec<Vec3> {
    let mut x = tam_gap(0.0);
    x[3] = Vec3::new(-0.1, 0.0, 0.05);
    x
}

/// Cầu giải tích: kc = |p − tam| − r, pháp tuyến (p − tam)/|p − tam| (p trùng tâm → +y).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CauGiai {
    pub tam: Vec3,
    pub r: f32,
}

impl TruongKc for CauGiai {
    fn kc(&self, p: Vec3) -> (f32, Vec3) {
        let d = p - self.tam;
        let l = d.length();
        if l < 1e-12 {
            return (-self.r, Vec3::Y);
        }
        (l - self.r, d / l)
    }
}

/// Trường không có vật: kc = 1e9 mọi nơi (không va chạm), pháp tuyến +y.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KhongVat;

impl TruongKc for KhongVat {
    fn kc(&self, _p: Vec3) -> (f32, Vec3) {
        (1e9, Vec3::Y)
    }
}
