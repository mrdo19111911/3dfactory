//! Số f32 → JSON gọn, dùng chung cho các module dựng JSON của crate.

use glam::Vec3;
use serde_json::{json, Value};

/// Số f32 → JSON theo dạng thập phân ngắn nhất của f32 (0.02 chứ không phải 0.019999999552965164).
pub(crate) fn so(x: f32) -> Value {
    json!(x.to_string().parse::<f64>().unwrap_or(f64::from(x)))
}

/// Vec3 → mảng JSON `[x, y, z]`.
pub(crate) fn vec3(v: Vec3) -> Value {
    json!([so(v.x), so(v.y), so(v.z)])
}
