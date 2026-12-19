// Nền + sàn kiểu mới (XEM-4.3) — ghép SAU chung.wgsl + bong.wgsl (`nen::ghep_wgsl`), cùng nhóm 0 với vật liệu.
// Mọi màu TUYẾN TÍNH, ra ảnh qua `ra_man` (phơi sáng → ACES → sRGB) như vật.

// tren/duoi: màu nền (tuyến tính); san: (tâm x, y sàn, tâm z, nửa cạnh); tiep: (cỡ ảnh px, bật, cỡ người k, 0);
// mt: chiếu (x, z) → ảnh độ che sát sàn (`tiep_xuc.rs`).
struct NenGpu {
    tren: vec4<f32>,
    duoi: vec4<f32>,
    san: vec4<f32>,
    tiep: vec4<f32>,
    mt: mat4x4<f32>,
}
@group(1) @binding(0) var<uniform> nen_u: NenGpu;
@group(1) @binding(1) var anh_tiep: texture_2d<f32>;
@group(1) @binding(2) var lay_tiep: sampler;

struct RaNen {
    @builtin(position) clip: vec4<f32>,
    @location(0) t: f32,
}

// Một tam giác phủ cả vùng nhìn, sâu nhất; t = 0 ở đáy, 1 ở đỉnh vùng nhìn.
@vertex
fn vs_nen(@builtin(vertex_index) i: u32) -> RaNen {
    let xy = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0;
    var ra: RaNen;
    ra.clip = vec4<f32>(xy, 1.0, 1.0);
    ra.t = xy.y * 0.5 + 0.5;
    return ra;
}

@fragment
fn fs_nen(v: RaNen) -> @location(0) vec4<f32> {
    return ra_man(mix(nen_u.duoi.rgb, nen_u.tren.rgb, clamp(v.t, 0.0, 1.0)));
}

struct RaSan {
    @builtin(position) clip: vec4<f32>,
    @location(0) p: vec3<f32>,
}

// Tấm sàn vuông 2 tam giác, tâm + nửa cạnh lấy từ `nen_u.san`.
@vertex
fn vs_san(@builtin(vertex_index) i: u32) -> RaSan {
    var g = array<vec2<f32>, 6>(vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, 1.0));
    let s = nen_u.san;
    let p = vec3<f32>(s.x + g[i].x * s.w, s.y, s.z + g[i].y * s.w);
    var ra: RaSan;
    ra.clip = u.nhin_chieu * vec4<f32>(p, 1.0);
    ra.p = p;
    return ra;
}

// Bóng tiếp xúc mềm: độ che sát sàn quanh p, lọc lều 5×5 (mỗi mẫu song tuyến, cách 1 ô) → 1 = không che.
fn tiep_xuc(p: vec3<f32>) -> f32 {
    if (nen_u.tiep.y < 0.5) {
        return 1.0;
    }
    let c = nen_u.mt * vec4<f32>(p, 1.0);
    let uv = c.xy * vec2<f32>(0.5, -0.5) + 0.5;
    let o = 1.0 / nen_u.tiep.x;
    var tong = 0.0;
    for (var dy = -2; dy <= 2; dy = dy + 1) {
        for (var dx = -2; dx <= 2; dx = dx + 1) {
            let w = f32((3 - abs(dx)) * (3 - abs(dy)));
            tong = tong + w * textureSampleLevel(anh_tiep, lay_tiep, uv + vec2<f32>(f32(dx), f32(dy)) * o, 0.0).r;
        }
    }
    return 1.0 - 0.75 * min(2.0 * tong / 81.0, 1.0);
}

// Độ phủ vạch lưới 0..1 (khử răng cưa theo fwidth), ô `o` mét, vạch rộng ≈ 1 px.
fn vach(xz: vec2<f32>, o: f32) -> f32 {
    let q = xz / o;
    let d = abs(fract(q - 0.5) - 0.5) / max(fwidth(q), vec2<f32>(1e-6));
    return 1.0 - min(min(d.x, d.y), 1.0);
}

@fragment
fn fs_san(v: RaSan) -> @location(0) vec4<f32> {
    let p = v.p;
    // vạch: mảnh mỗi 10 cm, đậm mỗi 50 cm (như lưới sàn kiểu cũ)
    let lu = max(vach(p.xz * nen_u.tiep.z, 0.1) * 0.5, vach(p.xz * nen_u.tiep.z, 0.5));
    let albedo = mix(0.45, 0.28, lu);
    let sang = khuech_tan(p, vec3<f32>(0.0, 1.0, 0.0)) * tiep_xuc(p);
    // mờ dần ở 30 % ngoài cùng để sàn hoà vào nền
    let r = max(abs(p.x - nen_u.san.x), abs(p.z - nen_u.san.z)) / nen_u.san.w;
    let a = 1.0 - smoothstep(0.7, 1.0, r);
    return ra_man_a(vec3<f32>(albedo) * sang, a);
}
