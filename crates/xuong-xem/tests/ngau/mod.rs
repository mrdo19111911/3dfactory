//! Dữ liệu ngẫu nhiên tất định dùng chung cho các file thử (`mod ngau;`).
#![allow(dead_code)]

use glam::{Mat4, Quat, Vec3};
use xuong_xem::kieu::*;

/// Số ngẫu nhiên tất định (LCG), trả 0..1.
pub struct Ngau(pub u64);

impl Ngau {
    pub fn f(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 40) as f32) / (1u64 << 24) as f32
    }
    pub fn n(&mut self, tran: usize) -> usize {
        ((self.f() * tran as f32) as usize).min(tran - 1)
    }
    pub fn v(&mut self) -> Vec3 {
        Vec3::new(self.f() - 0.5, self.f() - 0.5, self.f() - 0.5)
    }
}

/// Lưới ngẫu nhiên: `nd` đỉnh, `nt` tam giác, `nx` xương, `moi` xương mỗi đỉnh, `nh` nút gạt (mỗi nút `co_hinh` đỉnh).
pub fn luoi_ngau(nd: usize, nt: usize, nx: usize, moi: usize, nh: usize, co_hinh: usize) -> NhanVat {
    let mut g = Ngau(12345);
    let dinh: Vec<Vec3> = (0..nd).map(|_| g.v() * 2.0).collect();
    let tam = (0..nt).map(|_| [g.n(nd) as u32, g.n(nd) as u32, g.n(nd) as u32]).collect();
    let mut tg: Vec<Mat4> = Vec::new();
    let mut xuong = Vec::new();
    for i in 0..nx {
        let cha = if i == 0 { None } else { Some(g.n(i)) };
        let nghi = Trs { t: g.v() * 0.3, r: Quat::from_euler(glam::EulerRot::XYZ, g.f(), g.f(), g.f()), s: Vec3::ONE };
        let m = cha.map_or(Mat4::IDENTITY, |c| tg[c]) * nghi.ma_tran();
        tg.push(m);
        xuong.push(Xuong { ten: format!("x{i}"), cha, nghi, nghich_gan: m.inverse() });
    }
    let mut da = Da { con_tro: vec![0], ..Default::default() };
    for _ in 0..nd {
        let ws: Vec<f32> = (0..moi).map(|_| g.f() + 0.01).collect();
        let tong: f32 = ws.iter().sum();
        for w in ws {
            da.xuong.push(g.n(nx) as u32);
            da.trong_so.push(w / tong);
        }
        da.con_tro.push(da.xuong.len() as u32);
    }
    let hinh = (0..nh)
        .map(|k| Hinh { ten: format!("h{k}"), chi_so: (0..co_hinh).map(|_| g.n(nd) as u32).collect(), delta: (0..co_hinh).map(|_| g.v() * 0.05).collect() })
        .collect();
    NhanVat { ten: "ngau".into(), dinh, tam, xuong, da: Some(da), hinh, hoat_anh: Vec::new() }
}

/// Tư thế ngẫu nhiên: xoay thêm mỗi xương, bật mọi nút gạt.
pub fn tu_the_ngau(nv: &NhanVat, hat: u64) -> TuThe {
    let mut g = Ngau(hat);
    let mut tt = nv.tu_the_nghi();
    for cb in &mut tt.cuc_bo {
        cb.r = (cb.r * Quat::from_euler(glam::EulerRot::XYZ, g.f() - 0.5, g.f() - 0.5, g.f() - 0.5)).normalize();
        cb.t += g.v() * 0.05;
    }
    for h in &mut tt.hinh {
        *h = g.f() + 0.1;
    }
    tt
}
