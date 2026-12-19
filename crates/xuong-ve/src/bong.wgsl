// Hệ số bóng của đèn chính (XEM-4.2) — được ghép SAU chung.wgsl, TRƯỚC đoạn vật liệu (`bang_vl::ghep_wgsl`).
// Bản đồ bóng do `bong.rs` vẽ (nhóm 0: gắn 2 = hằng, 3 = độ sâu, 4 = bộ lấy mẫu so sánh — `ve_vl::bo_cuc_nhom0`).
// p: điểm thế giới (m), n: pháp tuyến tô, l: hướng tới đèn. Trả 0 (trong bóng) .. 1 (sáng đủ).

// mt: chiếu × nhìn của đèn; ts = (bật, cỡ texel m, 1/cỡ ảnh, 0).
struct BongGpu {
    mt: mat4x4<f32>,
    ts: vec4<f32>,
}
@group(0) @binding(2) var<uniform> bong_u: BongGpu;
@group(0) @binding(3) var ban_do_bong: texture_depth_2d;
@group(0) @binding(4) var lay_bong: sampler_comparison;

fn he_so_bong(p: vec3<f32>, n: vec3<f32>, l: vec3<f32>) -> f32 {
    let ts = bong_u.ts;
    if (ts.x < 0.5) {
        return 1.0;
    }
    // chống mụn bóng: dời điểm theo pháp tuyến (nhiều hơn khi mặt chếch so với đèn) và về phía đèn
    let c = clamp(abs(dot(n, l)), 0.0, 1.0);
    let q = p + n * (ts.y * (1.0 + 2.0 * sqrt(1.0 - c * c))) + l * (ts.y * 0.5);
    let k = bong_u.mt * vec4<f32>(q, 1.0);
    let uv = k.xy * vec2<f32>(0.5, -0.5) + 0.5;
    // ngoài khung bóng (ngoài hộp bao cảnh) hoặc gần đèn hơn mọi vật → không bị che
    if (any(uv < vec2<f32>(0.0)) || any(uv > vec2<f32>(1.0)) || k.z < 0.0) {
        return 1.0;
    }
    let z = min(k.z, 1.0) - 1e-4;
    // PCF 3×3, mỗi mẫu đã lọc song tuyến (bộ lấy mẫu so sánh tuyến tính)
    var s = 0.0;
    for (var dy = -1; dy <= 1; dy = dy + 1) {
        for (var dx = -1; dx <= 1; dx = dx + 1) {
            s = s + textureSampleCompareLevel(ban_do_bong, lay_bong, uv + vec2<f32>(f32(dx), f32(dy)) * ts.z, z);
        }
    }
    return s / 9.0;
}
