// Ảnh độ che sát sàn (XEM-4.3, `tiep_xuc.rs`): chiếu thẳng đứng vật xuống sàn, ghi độ che theo độ cao (trộn MAX).
// mt: chiếu (x, z) → clip; y = (y sàn, tầm cao che, 0, 0).
struct TiepGpu {
    mt: mat4x4<f32>,
    y: vec4<f32>,
}
@group(0) @binding(0) var<uniform> tu: TiepGpu;

struct Ra {
    @builtin(position) clip: vec4<f32>,
    @location(0) y: f32,
}

@vertex
fn vs(@location(0) p: vec3<f32>) -> Ra {
    var ra: Ra;
    ra.clip = tu.mt * vec4<f32>(p, 1.0);
    ra.y = p.y;
    return ra;
}

@fragment
fn fs(v: Ra) -> @location(0) vec4<f32> {
    let h = max(v.y - tu.y.x, 0.0);
    return vec4<f32>(1.0 - smoothstep(0.0, tu.y.y, h), 0.0, 0.0, 1.0);
}
