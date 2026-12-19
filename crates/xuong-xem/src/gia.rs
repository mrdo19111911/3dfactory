//! Nhân vật giả: ống cánh tay 3 xương (vai → khuỷu → cổ tay) dọc trục x, có một nút gạt "phinh" và một hoạt ảnh gập khuỷu.
//! Dùng để thử mọi module mà không cần file thật.

use crate::kieu::*;
use glam::{Mat4, Quat, Vec3};

pub const KHUYU: f32 = 0.30;
pub const CO_TAY: f32 = 0.55;
pub const CUOI: f32 = 0.65;
pub const BAN_KINH: f32 = 0.04;
pub const CAO: f32 = 1.2;

pub fn nhan_vat_gia(so_vong: usize, so_tang: usize) -> NhanVat {
    let mut dinh = Vec::new();
    for t in 0..so_tang {
        let x = CUOI * t as f32 / (so_tang - 1) as f32;
        for v in 0..so_vong {
            let g = std::f32::consts::TAU * v as f32 / so_vong as f32;
            dinh.push(Vec3::new(x, CAO + BAN_KINH * g.cos(), BAN_KINH * g.sin()));
        }
    }
    let mut tam = Vec::new();
    for t in 0..so_tang - 1 {
        for v in 0..so_vong {
            let (a, b) = ((t * so_vong + v) as u32, (t * so_vong + (v + 1) % so_vong) as u32);
            let n = so_vong as u32;
            // quấn ngược chiều kim đồng hồ nhìn từ ngoài → pháp tuyến chĩa ra ngoài ống
            tam.push([a, b, a + n]);
            tam.push([b, b + n, a + n]);
        }
    }
    let goc = [Vec3::new(0.0, CAO, 0.0), Vec3::new(KHUYU, CAO, 0.0), Vec3::new(CO_TAY, CAO, 0.0)];
    let ten = ["canh_tay", "cang_tay", "ban_tay"];
    let xuong: Vec<Xuong> = (0..3)
        .map(|i| Xuong {
            ten: ten[i].into(),
            cha: if i == 0 { None } else { Some(i - 1) },
            nghi: Trs { t: if i == 0 { goc[0] } else { goc[i] - goc[i - 1] }, ..Trs::DON_VI },
            nghich_gan: Mat4::from_translation(-goc[i]),
        })
        .collect();
    // trọng số: trộn tuyến tính trong ±5 cm quanh mỗi khớp
    let (mut con_tro, mut xs, mut ws) = (vec![0u32], Vec::new(), Vec::new());
    for p in &dinh {
        let a = ((p.x - (KHUYU - 0.05)) / 0.10).clamp(0.0, 1.0);
        let b = ((p.x - (CO_TAY - 0.05)) / 0.10).clamp(0.0, 1.0);
        for (i, w) in [(0u32, 1.0 - a), (1, a * (1.0 - b)), (2, a * b)] {
            if w > 0.0 {
                xs.push(i);
                ws.push(w);
            }
        }
        con_tro.push(xs.len() as u32);
    }
    let chi_so: Vec<u32> = (0..dinh.len() as u32).filter(|&i| (dinh[i as usize].x - 0.15).abs() < 0.1).collect();
    let delta = chi_so.iter().map(|&i| (dinh[i as usize] - Vec3::new(dinh[i as usize].x, CAO, 0.0)) * 0.5).collect();
    let so_khung = 30;
    let goc_gap = |k: usize| 0.5 * (1.0 - (std::f32::consts::TAU * k as f32 / so_khung as f32).cos()) * 1.6;
    let hoat = HoatAnh {
        ten: "gap_khuyu".into(),
        fps: 30.0,
        so_khung,
        kenh: vec![KenhXuong { xuong: 1, t: None, r: Some((0..so_khung).map(|k| Quat::from_rotation_z(goc_gap(k))).collect()), s: None }],
        hinh: vec![(0, (0..so_khung).map(|k| goc_gap(k) / 1.6).collect())],
    };
    NhanVat {
        ten: "gia".into(),
        dinh,
        tam,
        xuong,
        da: Some(Da { con_tro, xuong: xs, trong_so: ws }),
        hinh: vec![Hinh { ten: "phinh".into(), chi_so, delta }],
        hoat_anh: vec![hoat],
    }
}
