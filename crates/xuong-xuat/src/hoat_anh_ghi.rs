//! Ghi một `HoatAnhXuat` vào `BoDem` → JSON `animation` glTF (Python: `_glb_hoat_anh._kenh` + `them_hoat_anh`).
//! Một accessor thời gian chung (SCALAR, có min/max), mỗi kênh một sampler LINEAR; thứ tự kênh như Python:
//! rotation (xương tăng) → translation → weights.

use crate::kieu::{HoatAnhXuat, LoiXuat};
use serde_json::{json, Value};
use xuong_glb::kieu::{BoDem, KieuPhan};

fn loi_glb(ten: &str, e: impl std::fmt::Display) -> LoiXuat {
    LoiXuat::Glb(format!("hoạt ảnh '{ten}': {e}"))
}

/// Trạng thái ghi một animation: trục thời gian chung + các sampler/channel đã thêm.
struct Ghi<'a> {
    dem: &'a mut BoDem,
    vao: u32,
    ten: &'a str,
    samplers: Vec<Value>,
    channels: Vec<Value>,
}

impl Ghi<'_> {
    fn kenh(&mut self, gia_tri: &[f32], kieu: KieuPhan, nut: u32, loai: &str) -> Result<(), LoiXuat> {
        let out = self.dem.them_f32(gia_tri, kieu, None, false).map_err(|e| loi_glb(self.ten, e))?;
        self.samplers.push(json!({ "input": self.vao, "output": out, "interpolation": "LINEAR" }));
        let s = self.samplers.len() - 1;
        self.channels.push(json!({ "sampler": s, "target": { "node": nut, "path": loai } }));
        Ok(())
    }
}

/// XUAT-2.8 (thêm) — ghi animation vào `dem`, trả JSON {"name", "samplers", "channels"}. `nut_luoi` = nút đích kênh
/// weights. Kênh dài khác số khung, weights không chia hết số khung, animation rỗng → `DauVaoSai`.
pub fn ghi(dem: &mut BoDem, ha: &HoatAnhXuat, nut_luoi: u32) -> Result<Value, LoiXuat> {
    let f = ha.thoi_gian.len();
    let sai = |m: String| Err(LoiXuat::DauVaoSai(format!("hoạt ảnh '{}': {m}", ha.ten)));
    if f == 0 {
        return sai("không có khung".into());
    }
    if ha.xoay.is_empty() && ha.tinh_tien.is_empty() && ha.hinh.is_none() {
        return sai("không có kênh nào (glTF cấm animation rỗng)".into());
    }
    if let Some((b, _)) = ha.xoay.iter().find(|(_, q)| q.len() != f) {
        return sai(format!("kênh xoay xương {b} dài khác {f} khung"));
    }
    if let Some((b, _)) = ha.tinh_tien.iter().find(|(_, t)| t.len() != f) {
        return sai(format!("kênh tịnh tiến xương {b} dài khác {f} khung"));
    }
    if ha.hinh.as_ref().is_some_and(|w| w.is_empty() || !w.len().is_multiple_of(f)) {
        return sai(format!("kênh weights không chia hết {f} khung"));
    }
    let vao = dem.them_f32(&ha.thoi_gian, KieuPhan::Scalar, None, true).map_err(|e| loi_glb(&ha.ten, e))?;
    let so_kenh = ha.xoay.len() + ha.tinh_tien.len() + ha.hinh.is_some() as usize;
    let mut g = Ghi { dem, vao, ten: &ha.ten, samplers: Vec::with_capacity(so_kenh), channels: Vec::with_capacity(so_kenh) };
    let mut phang: Vec<f32> = Vec::with_capacity(4 * f);
    for (b, q) in &ha.xoay {
        phang.clear();
        phang.extend(q.iter().flat_map(|x| x.to_array()));
        g.kenh(&phang, KieuPhan::Vec4, *b, "rotation")?;
    }
    for (b, t) in &ha.tinh_tien {
        phang.clear();
        phang.extend(t.iter().flat_map(|x| x.to_array()));
        g.kenh(&phang, KieuPhan::Vec3, *b, "translation")?;
    }
    if let Some(w) = &ha.hinh {
        g.kenh(w, KieuPhan::Scalar, nut_luoi, "weights")?;
    }
    Ok(json!({ "name": ha.ten, "samplers": g.samplers, "channels": g.channels }))
}
