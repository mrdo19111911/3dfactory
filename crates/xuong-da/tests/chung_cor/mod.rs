//! Mã dùng chung cho test DA-1.5/1.6/1.7: nạp Antonia 54 xương (`lbs_antonia`) và Antonia + xương phụ 174 xương
//! (`phu_antonia`: khung, da k=0, ma trận da 17 tư thế). Thiếu golden → `None` (test in "BỎ QUA" và qua).
#![allow(dead_code)]

use xuong_kieu::khung::{LopXuong, Xuong};
use xuong_kieu::kieu::{BoKhung, Da, Mat4, NhanVat, Vec3};
use xuong_vang::kieu::Vang;

fn u32s(v: &Vang, k: &str) -> Vec<u32> {
    v.i64(k).unwrap_or_else(|e| panic!("{e}")).into_iter().map(|x| x as u32).collect()
}

fn tam(v: &Vang) -> Vec<[u32; 3]> {
    u32s(v, "vao.tam").chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect()
}

/// Antonia 54 xương: lưới nghỉ + tam giác + da (không khung). Đủ cho tính tâm xoay.
pub fn antonia_54() -> Option<(NhanVat, Vec<String>, Vec<Vec<Mat4>>)> {
    let v = xuong_vang::nap::nap("da", "lbs_antonia").expect("đọc lbs_antonia")?;
    let da = Da { con_tro: u32s(&v, "vao.da.con_tro"), xuong: u32s(&v, "vao.da.xuong"), trong_so: v.f32("vao.da.trong_so").unwrap() };
    let tt = v.chuoi("vao.tu_the.ten").unwrap();
    let ma = tt.iter().map(|t| v.mat4(&format!("ra.ma_tran_da.{t}")).unwrap()).collect();
    let nv = NhanVat { ten: "antonia_54".into(), dinh: v.vec3("vao.dinh").unwrap(), tam: tam(&v), da: Some(da), ..Default::default() };
    Some((nv, tt, ma))
}

/// Antonia + xương phụ (174 xương): khung phụ, da phụ k=0, 17 tư thế (tên, ma trận da 174).
pub struct AntoniaPhu {
    pub nv: NhanVat,
    pub tu_the: Vec<String>,
    pub ma_tran_da: Vec<Vec<Mat4>>,
}

pub fn antonia_phu() -> Option<AntoniaPhu> {
    let v = xuong_vang::nap::nap("da", "phu_antonia").expect("đọc phu_antonia")?;
    let k = "ra.khung_phu";
    let (ten, cha, lop) = (v.chuoi(&format!("{k}.ten")).unwrap(), v.i64(&format!("{k}.cha")).unwrap(), v.chuoi(&format!("{k}.lop")).unwrap());
    let (nghi, dai) = (v.mat4(&format!("{k}.nghi")).unwrap(), v.f64(&format!("{k}.dai")).unwrap());
    let xs = (0..ten.len())
        .map(|i| Xuong {
            ten: ten[i].clone(),
            cha: usize::try_from(cha[i]).ok(),
            nghi: nghi[i],
            dai: dai[i] as f32,
            lop: LopXuong::tu_ten(&lop[i]).expect("lớp lạ"),
        })
        .collect();
    let khung = BoKhung::moi(xs, Vec::new()).expect("khung phụ hợp lệ");
    let da = Da { con_tro: u32s(&v, "ra.da_phu.con_tro"), xuong: u32s(&v, "ra.da_phu.xuong"), trong_so: v.f32("ra.da_phu.trong_so").unwrap() };
    let tu_the = v.chuoi("vao.tu_the.ten").unwrap();
    let ma_tran_da = tu_the.iter().map(|t| v.mat4(&format!("ra.ma_tran_da.{t}")).unwrap()).collect();
    let nv = NhanVat { ten: "antonia_phu".into(), dinh: v.vec3("vao.dinh").unwrap(), tam: tam(&v), khung, da: Some(da), ..Default::default() };
    Some(AntoniaPhu { nv, tu_the, ma_tran_da })
}

/// Lệch lớn nhất (m) giữa hai bộ đỉnh.
pub fn lech(a: &[Vec3], b: &[Vec3]) -> f32 {
    a.iter().zip(b).map(|(p, q)| (*p - *q).length()).fold(0.0, f32::max)
}

/// Số giả ngẫu nhiên tất định (LCG) trong [0, 1).
pub struct Ngau(pub u64);
impl Ngau {
    pub fn f(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 40) as f32) / (1u64 << 24) as f32
    }
}

/// Lưới ô vuông `canh × canh` (2 tam giác/ô), `so_xuong` xương, 1–4 xương/đỉnh ngẫu nhiên (Σw = 1),
/// trọng số trơn theo vị trí để có nhiều tam giác chung xương (giống da thật).
pub fn luoi_ngau(canh: usize, so_xuong: u32, hat: u64) -> NhanVat {
    let mut g = Ngau(hat);
    let s = 1.0 / canh as f32;
    let dinh: Vec<Vec3> = (0..canh * canh).map(|i| Vec3::new((i % canh) as f32 * s, (i / canh) as f32 * s, g.f() * 0.02)).collect();
    let mut tam = Vec::new();
    for y in 0..canh - 1 {
        for x in 0..canh - 1 {
            let a = (y * canh + x) as u32;
            let (b, c, d) = (a + 1, a + canh as u32, a + canh as u32 + 1);
            tam.push([a, b, d]);
            tam.push([a, d, c]);
        }
    }
    let mut da = Da { con_tro: vec![0], xuong: Vec::new(), trong_so: Vec::new() };
    for p in &dinh {
        let goc = ((p.x * 0.999 * (so_xuong - 1) as f32) as u32).min(so_xuong - 1);
        let n = 1 + (g.f() * 4.0) as u32;
        let ws: Vec<f32> = (0..n).map(|_| 0.05 + g.f()).collect();
        let tong: f32 = ws.iter().sum();
        for (j, w) in ws.iter().enumerate() {
            da.xuong.push((goc + j as u32 * (1 + (p.y * 3.0) as u32)) % so_xuong);
            da.trong_so.push(w / tong);
        }
        da.con_tro.push(da.xuong.len() as u32);
    }
    NhanVat { ten: format!("luoi_ngau_{canh}"), dinh, tam, da: Some(da), ..Default::default() }
}
