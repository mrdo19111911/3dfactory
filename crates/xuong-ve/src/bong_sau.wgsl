// Lượt chỉ độ sâu (XEM-4.2): bản đồ bóng từ đèn chính / ảnh độ sâu nhìn từ trên xuống cho bóng tiếp xúc.
@group(0) @binding(0) var<uniform> mt: mat4x4<f32>;

@vertex
fn vs(@location(0) p: vec3<f32>) -> @builtin(position) vec4<f32> {
    return mt * vec4<f32>(p, 1.0);
}
