//! Nhân vật tự dựng nhiều xương / nút gạt, dùng chung cho `bang.rs` và `bang_ve.rs` (`mod nv_lon;`).

use glam::{Mat4, Vec3};
use xuong_xem::kieu::*;

/// Nhân vật tự dựng: `n` xương (mỗi xương có tối đa 3 con → cây vừa sâu vừa rộng) và `m` nút gạt.
pub fn nhan_vat_lon(n: usize, m: usize) -> NhanVat {
    let xuong = (0..n)
        .map(|i| Xuong {
            ten: format!("xuong_{i:03}"),
            cha: if i == 0 { None } else { Some((i - 1) / 3) },
            nghi: Trs { t: Vec3::new(0.0, 0.05, 0.0), ..Trs::DON_VI },
            nghich_gan: Mat4::IDENTITY,
        })
        .collect();
    let hinh = (0..m).map(|k| Hinh { ten: format!("nut_gat_{k:02}"), chi_so: vec![], delta: vec![] }).collect();
    let hoat = |ten: &str| HoatAnh { ten: ten.into(), fps: 30.0, so_khung: 60, kenh: vec![], hinh: vec![] };
    NhanVat { ten: "lon".into(), xuong, hinh, hoat_anh: vec![hoat("di_bo"), hoat("chay")], ..Default::default() }
}
