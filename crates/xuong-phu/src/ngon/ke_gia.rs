//! Dữ liệu giả cho XƯƠNG KẼ NGÓN (`ke.rs`, `ke_gan.rs`): khung tay tổng hợp nhỏ, tên vô nghĩa (luật chỉ theo cấu trúc).
//! Khung: cẳng `c` (dài 0,25) → bàn `b` (0,08, trục +Y) → 3 chuỗi 2 đốt (0,03) ở x = −0,04 / 0 / 0,02 (kẽ A–B rộng
//! gấp đôi kẽ B–C). Lưới: tấm lưới phẳng z = 0, x ∈ [−0,05; 0,03], y ∈ [0; 0,14]; trọng số: bàn 1 − u (u tăng dần
//! quanh y = 0,08), phần ngón u chia cho hai chuỗi kề theo x (tuyến tính giữa hai cột), trong chuỗi chia đốt 1/đốt 2
//! quanh y = 0,11 ⇒ đỉnh ở kẽ dính HAI chuỗi như da kẽ thật.

use glam::{Mat4, Vec3};
use xuong_kieu::kieu::{BoKhung, Da, LopXuong, NhanVat, Xuong};

/// Cột x của 3 chuỗi.
pub const COT: [f32; 3] = [-0.04, 0.0, 0.02];
/// Số nút lưới theo x, y.
pub const LUOI: (usize, usize) = (17, 15);

fn xuong(ten: &str, cha: Option<usize>, dau: Vec3, dai: f32) -> Xuong {
    Xuong { ten: ten.into(), cha, nghi: Mat4::from_translation(dau), dai, lop: LopXuong::Chinh }
}

/// Khung: 0 `c`, 1 `b`, rồi mỗi chuỗi k: `n{k}1`, `n{k}2`.
pub fn khung_ke_gia() -> BoKhung {
    let mut x = vec![xuong("c", None, Vec3::new(0.0, -0.25, 0.0), 0.25), xuong("b", Some(0), Vec3::ZERO, 0.08)];
    for (k, &cx) in COT.iter().enumerate() {
        let i = x.len();
        x.push(xuong(&format!("n{k}1"), Some(1), Vec3::new(cx, 0.08, 0.0), 0.03));
        x.push(xuong(&format!("n{k}2"), Some(i), Vec3::new(cx, 0.11, 0.0), 0.03));
    }
    BoKhung::moi(x, Vec::new()).expect("khung giả")
}

fn muot(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Hàng trọng số (xương, w) của điểm (x, y), Σ = 1.
fn hang(x: f32, y: f32) -> Vec<(u32, f32)> {
    let u = muot((y - 0.06) / 0.04);
    let d2 = muot((y - 0.10) / 0.02);
    let k = COT.iter().rposition(|&c| c <= x).unwrap_or(0).min(COT.len() - 2);
    let s = ((x - COT[k]) / (COT[k + 1] - COT[k])).clamp(0.0, 1.0);
    let mut r = vec![(1u32, 1.0 - u)];
    for (kk, w) in [(k, 1.0 - s), (k + 1, s)] {
        let goc = 2 + 2 * kk as u32;
        r.push((goc, u * w * (1.0 - d2)));
        r.push((goc + 1, u * w * d2));
    }
    r.retain(|e| e.1 > 0.0);
    r.sort_by(|a, b| b.1.total_cmp(&a.1));
    r
}

/// Nhân vật giả: khung `khung_ke_gia`, tấm lưới `LUOI` nút (2 tam giác mỗi ô), da như đầu file.
pub fn tay_ke_gia() -> NhanVat {
    let (nx, ny) = LUOI;
    let mut dinh = Vec::with_capacity(nx * ny);
    let mut da = Da { con_tro: vec![0], xuong: Vec::new(), trong_so: Vec::new() };
    for j in 0..ny {
        for i in 0..nx {
            let p = Vec3::new(-0.05 + 0.08 * i as f32 / (nx - 1) as f32, 0.14 * j as f32 / (ny - 1) as f32, 0.0);
            for (c, w) in hang(p.x, p.y) {
                da.xuong.push(c);
                da.trong_so.push(w);
            }
            da.con_tro.push(da.xuong.len() as u32);
            dinh.push(p);
        }
    }
    let mut tam = Vec::new();
    for j in 0..ny - 1 {
        for i in 0..nx - 1 {
            let o = (j * nx + i) as u32;
            let (a, b, c, d) = (o, o + 1, o + nx as u32, o + nx as u32 + 1);
            tam.extend([[a, b, d], [a, d, c]]);
        }
    }
    NhanVat { ten: "tay_ke_gia".into(), dinh, tam, khung: khung_ke_gia(), da: Some(da), ..Default::default() }
}
