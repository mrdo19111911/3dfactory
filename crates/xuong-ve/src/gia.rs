//! Dữ liệu giả để mọi mục của `xuong-ve` test được KHÔNG cần GPU và KHÔNG cần miền khác (XEM-1.0).
//! - `luoi_gia()`: 5 vật đủ 5 loại vật liệu (ống nhấp nhô, khối cầu da, dải tóc, tấm vải, mắt cầu), tất định.
//! - `BoVeGia`: cài `BoVe` không GPU, đếm lời gọi + byte ghi.  `UngDungGia`: cài `UngDung` trên `luoi_gia()`.
//! - `anh_gia()`: ảnh bàn cờ.
//! Hệ trục glTF (m, y lên); cảnh nằm trên sàn y = 0, trong hộp ≈ [-0.7, 0.7] × [0, 1] × [-0.5, 0.3].

use std::f32::consts::{PI, TAU};

use crate::kieu::{AnhRgba8, LuoiVe, VatLieu, Vec2, Vec3, VlDa, VlMat, VlToc, VlVai};

#[path = "gia_ung_dung.rs"]
mod ung_dung;
pub use ung_dung::{BoVeGia, UngDungGia};

/// Số ô lưới tham số mặc định (quanh, dọc).
const NU: u32 = 24;
const NV: u32 = 16;

/// Mặt tham số: (u, v) ∈ [0,1]² → (vị trí, pháp tuyến đơn vị).
type MatThamSo<'a> = &'a dyn Fn(f32, f32) -> (Vec3, Vec3);

/// Điểm + pháp tuyến của lưới (nu+1)×(nv+1); đỉnh `j·(nu+1) + i` ứng với (u = i/nu, v = j/nv).
fn diem_luoi(nu: u32, nv: u32, f: MatThamSo) -> (Vec<Vec3>, Vec<Vec3>) {
    let mut vi_tri = Vec::with_capacity(((nu + 1) * (nv + 1)) as usize);
    let mut phap = Vec::with_capacity(vi_tri.capacity());
    for j in 0..=nv {
        for i in 0..=nu {
            let (p, n) = f(i as f32 / nu as f32, j as f32 / nv as f32);
            vi_tri.push(p);
            phap.push(n);
        }
    }
    (vi_tri, phap)
}

/// Dựng lưới tham số: bỏ tam giác suy biến (ở cực), xoay chiều tam giác cho khớp pháp tuyến đỉnh.
fn luoi_tham_so(nu: u32, nv: u32, f: MatThamSo, dong: bool) -> LuoiVe {
    let (vi_tri, phap) = diem_luoi(nu, nv, f);
    let uv = (0..=nv).flat_map(|j| (0..=nu).map(move |i| Vec2::new(i as f32 / nu as f32, j as f32 / nv as f32))).collect();
    let mut tam = Vec::new();
    for j in 0..nv {
        for i in 0..nu {
            let a = j * (nu + 1) + i;
            let (b, c, d) = (a + 1, a + nu + 2, a + nu + 1);
            for [x, y, z] in [[a, b, c], [a, c, d]] {
                let (p0, p1, p2) = (vi_tri[x as usize], vi_tri[y as usize], vi_tri[z as usize]);
                let e = (p1 - p0).cross(p2 - p0);
                if e.length() < 1e-9 {
                    continue;
                }
                let n = phap[x as usize] + phap[y as usize] + phap[z as usize];
                tam.push(if e.dot(n) >= 0.0 { [x, y, z] } else { [x, z, y] });
            }
        }
    }
    LuoiVe { vi_tri, phap, uv: Some(uv), tam, dong }
}

/// Ống thẳng đứng ở x = −0,6, cao 0,6 m, bán kính 0,08 m nhấp nhô theo sóng chạy theo thời gian `t` (giây).
fn ong(u: f32, v: f32, t: f32) -> (Vec3, Vec3) {
    let (s, c) = (TAU * u).sin_cos();
    let y = 0.6 * v;
    let k = TAU * 3.0 / 0.6;
    let pha = k * y - 2.0 * t;
    let r = 0.08 * (1.0 + 0.2 * pha.sin());
    let dr = 0.08 * 0.2 * k * pha.cos();
    (Vec3::new(-0.6 + r * s, y, r * c), Vec3::new(s, -dr, c).normalize())
}

/// Đỉnh + pháp tuyến của ống nhấp nhô ở thời điểm `t` (cùng thứ tự đỉnh với lưới đầu của `luoi_gia()`).
pub fn ong_dinh(t: f32) -> (Vec<Vec3>, Vec<Vec3>) {
    diem_luoi(NU, NV, &|u, v| ong(u, v, t))
}

/// Cầu tâm `c`, bán kính `r` (m); v = 0 ở cực trên.
fn cau(c: Vec3, r: f32) -> impl Fn(f32, f32) -> (Vec3, Vec3) {
    move |u, v| {
        let (st, ct) = (TAU * u).sin_cos();
        let (sp, cp) = (PI * v).sin_cos();
        let d = Vec3::new(sp * st, cp, sp * ct);
        (c + d * r, d)
    }
}

/// Dải tóc rủ từ y = 0,9 xuống 0,3, rộng 0,08 m, cong nhẹ về +z; mặt trước hướng +z.
fn dai_toc(u: f32, v: f32) -> (Vec3, Vec3) {
    let dz = 0.05 * PI * (PI * v).cos();
    (Vec3::new(0.45 + 0.08 * u, 0.9 - 0.6 * v, 0.15 + 0.05 * (PI * v).sin()), Vec3::new(0.0, 0.08 * dz, 0.048).normalize())
}

/// Tấm vải treo sau cảnh (z ≈ −0,5), gợn sóng theo x; mặt trước hướng +z.
fn tam_vai(u: f32, v: f32) -> (Vec3, Vec3) {
    let a = 0.03 * 6.0 * PI * (6.0 * PI * u).cos();
    (Vec3::new(-0.4 + 0.8 * u, 1.0 - 0.7 * v, -0.5 + 0.03 * (6.0 * PI * u).sin()), Vec3::new(-0.7 * a, 0.0, 0.56).normalize())
}

/// 5 vật đủ 5 loại vật liệu, theo thứ tự: ống nhấp nhô (`Don`, `dong = true`), khối cầu da (`Da`),
/// dải tóc (`Toc`), tấm vải (`Vai`), mắt cầu (`Mat`). Mọi lưới có pháp tuyến đơn vị hướng ra ngoài + UV.
pub fn luoi_gia() -> Vec<(LuoiVe, VatLieu)> {
    vec![
        (luoi_tham_so(NU, NV, &|u, v| ong(u, v, 0.0), true), VatLieu::Don([0.2, 0.6, 0.9])),
        (luoi_tham_so(NU, NV, &cau(Vec3::new(0.0, 0.3, 0.0), 0.25), false), VatLieu::Da(VlDa::default())),
        (luoi_tham_so(2, 12, &dai_toc, false), VatLieu::Toc(VlToc::default())),
        (luoi_tham_so(NU, 8, &tam_vai, false), VatLieu::Vai(VlVai::default())),
        (luoi_tham_so(NU, NV, &cau(Vec3::new(0.0, 0.38, 0.24), 0.03), false), VatLieu::Mat(VlMat::default())),
    ]
}

/// Ảnh bàn cờ `rong × cao` sRGB, ô 8 px (sáng 230 / tối 40), alpha 255.
pub fn anh_gia(rong: u32, cao: u32) -> AnhRgba8 {
    let mut dl = Vec::with_capacity((rong * cao * 4) as usize);
    for y in 0..cao {
        for x in 0..rong {
            let g = if (x / 8 + y / 8) % 2 == 0 { 230 } else { 40 };
            dl.extend_from_slice(&[g, g, g, 255]);
        }
    }
    AnhRgba8 { rong, cao, dl, srgb: true }
}

#[cfg(test)]
#[path = "gia_thu.rs"]
mod thu;
