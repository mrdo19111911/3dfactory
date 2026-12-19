// Đường thẳng: `vs_mau` cho đoạn có màu riêng (sàn, xương), `vs_canh` cho cạnh tam giác (màu chung).
struct Chung {
    nhin_chieu: mat4x4<f32>,
    mat: vec4<f32>,
    den_chinh: vec4<f32>,
    den_phu: vec4<f32>,
    mau_canh: vec4<f32>,
    nen_tren: vec4<f32>,
    nen_duoi: vec4<f32>,
}
@group(0) @binding(0) var<uniform> u: Chung;

struct Ra {
    @builtin(position) clip: vec4<f32>,
    @location(0) mau: vec3<f32>,
}

@vertex
fn vs_mau(@location(0) p: vec3<f32>, @location(1) mau: vec3<f32>) -> Ra {
    var ra: Ra;
    ra.clip = u.nhin_chieu * vec4<f32>(p, 1.0);
    ra.mau = mau;
    return ra;
}

@vertex
fn vs_canh(@location(0) p: vec3<f32>) -> Ra {
    var ra: Ra;
    ra.clip = u.nhin_chieu * vec4<f32>(p, 1.0);
    ra.mau = u.mau_canh.rgb;
    return ra;
}

// Nền dải màu dọc: một tam giác phủ cả vùng nhìn, sâu nhất (vẽ đầu tiên, không ghi độ sâu).
@vertex
fn vs_nen(@builtin(vertex_index) i: u32) -> Ra {
    let xy = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0;
    var ra: Ra;
    ra.clip = vec4<f32>(xy, 1.0, 1.0);
    // màu đã mã hoá sRGB trên CPU; nội suy theo y màn hình
    ra.mau = mix(u.nen_duoi.rgb, u.nen_tren.rgb, xy.y * 0.5 + 0.5);
    return ra;
}

@fragment
fn fs(v: Ra) -> @location(0) vec4<f32> {
    return vec4<f32>(v.mau, 1.0);
}
