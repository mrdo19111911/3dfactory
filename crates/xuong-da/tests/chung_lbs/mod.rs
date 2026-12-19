//! Mã dùng chung cho test LBS (DA-1.2/1.9): nạp đáp án Antonia `xuong/vang/da/lbs_antonia*.npz`, lưới giả lớn.
//! Thiếu đáp án → `None` (test in "BỎ QUA" và qua), như quy ước `xuong_vang::nap`.
#![allow(dead_code)]

pub mod cu;

use xuong_da::kieu::{Da, Mat4, Vec3};
use xuong_vang::kieu::Vang;

/// Người thật Antonia (đã đổi trục glTF): lưới nghỉ f32, da CSR, 17 tư thế với ma trận da + đỉnh đáp án f64.
pub struct Antonia {
    pub dinh: Vec<Vec3>,
    pub tam: Vec<[u32; 3]>,
    pub da: Da,
    pub tu_the: Vec<String>,
    pub ma_tran_da: Vec<Vec<Mat4>>,
}

/// Ép mảng nguyên của golden về u32.
fn u32s(v: &Vang, k: &str) -> Vec<u32> {
    v.i64(k).unwrap_or_else(|e| panic!("{e}")).into_iter().map(|x| x as u32).collect()
}

/// Nạp `da/lbs_antonia.npz` (không gồm đỉnh đáp án — đọc riêng bằng `dinh_vang`).
pub fn nap_antonia() -> Option<Antonia> {
    let v = xuong_vang::nap::nap("da", "lbs_antonia").expect("đọc lbs_antonia")?;
    let tam = u32s(&v, "vao.tam").chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
    let da = Da { con_tro: u32s(&v, "vao.da.con_tro"), xuong: u32s(&v, "vao.da.xuong"), trong_so: v.f32("vao.da.trong_so").unwrap() };
    let tu_the = v.chuoi("vao.tu_the.ten").unwrap();
    let ma_tran_da = tu_the.iter().map(|t| v.mat4(&format!("ra.ma_tran_da.{t}")).unwrap()).collect();
    assert!(v.mo_ta().contains("tach_tu_the"), "_mo_ta thiếu tach_tu_the");
    Some(Antonia { dinh: v.vec3("vao.dinh").unwrap(), tam, da, tu_the, ma_tran_da })
}

/// Đỉnh đáp án f64 của tư thế `tt` (file tách `lbs_antonia_<tt>.npz`, khoá `ra.dinh.<tt>`), dạng [x, y, z].
pub fn dinh_vang(tt: &str) -> Option<Vec<[f64; 3]>> {
    let v = xuong_vang::nap::nap("da", &format!("lbs_antonia_{tt}")).expect("đọc tư thế")?;
    let f = v.f64(&format!("ra.dinh.{tt}")).unwrap();
    Some(f.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect())
}

/// (max, RMS) khoảng cách Euclid (m, tính f64) giữa kết quả f32 và đáp án f64.
pub fn lech(thuc: &[Vec3], vang: &[[f64; 3]]) -> (f64, f64) {
    assert_eq!(thuc.len(), vang.len());
    let (mut max, mut tong) = (0f64, 0f64);
    for (a, b) in thuc.iter().zip(vang) {
        let d = [a.x as f64 - b[0], a.y as f64 - b[1], a.z as f64 - b[2]];
        let l2 = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
        max = max.max(l2.sqrt());
        tong += l2;
    }
    (max, (tong / thuc.len().max(1) as f64).sqrt())
}

/// Số giả ngẫu nhiên tất định (LCG), trả [0, 1).
pub struct Ngau(pub u64);
impl Ngau {
    pub fn f(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 40) as f32) / (1u64 << 24) as f32
    }
    pub fn n(&mut self, tran: usize) -> usize {
        ((self.f() * tran as f32) as usize).min(tran - 1)
    }
}

/// Lưới giả dạng lưới ô vuông `canh × canh` đỉnh (tam giác 2/ô, gần giống lưới thật về độ cục bộ bộ nhớ),
/// `so_xuong` xương, 1–4 xương/đỉnh (Σw = 1), và `so_xuong` ma trận da xoay + dời giả.
pub fn luoi_gia(canh: usize, so_xuong: usize) -> (Vec<Vec3>, Vec<[u32; 3]>, Da, Vec<Mat4>) {
    let mut g = Ngau(2026);
    let s = 1.0 / canh as f32;
    let dinh: Vec<Vec3> = (0..canh * canh).map(|i| Vec3::new((i % canh) as f32 * s, (i / canh) as f32 * s, g.f() * 0.01)).collect();
    let mut tam = Vec::with_capacity(2 * canh * canh);
    for y in 0..canh - 1 {
        for x in 0..canh - 1 {
            let a = (y * canh + x) as u32;
            let (b, c, d) = (a + 1, a + canh as u32, a + canh as u32 + 1);
            tam.push([a, b, d]);
            tam.push([a, d, c]);
        }
    }
    let mut da = Da { con_tro: vec![0], ..Default::default() };
    for _ in 0..dinh.len() {
        let k = 1 + g.n(4);
        let ws: Vec<f32> = (0..k).map(|_| g.f() + 0.05).collect();
        let tong: f32 = ws.iter().sum();
        for w in ws {
            da.xuong.push(g.n(so_xuong) as u32);
            da.trong_so.push(w / tong);
        }
        da.con_tro.push(da.xuong.len() as u32);
    }
    let ma = (0..so_xuong)
        .map(|_| {
            let q = glam::Quat::from_euler(glam::EulerRot::XYZ, g.f() - 0.5, g.f() - 0.5, g.f() - 0.5);
            Mat4::from_rotation_translation(q, Vec3::new(g.f(), g.f(), g.f()) * 0.2)
        })
        .collect();
    (dinh, tam, da, ma)
}
