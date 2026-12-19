// Vải (XEM-5.3, `vl_vai.rs`): hai mặt, ảnh màu + ảnh pháp tuyến vải, sheen Charlie.
// t0 = (mau_goc tuyến tính, bong_mo). Nhóm 1 (`nhom_anh_vl.rs`): anh_0 = màu, anh_1 = pháp tuyến.

@group(1) @binding(0) var anh_0: texture_2d<f32>;
@group(1) @binding(1) var anh_1: texture_2d<f32>;
@group(1) @binding(2) var lay_mau: sampler;
@group(1) @binding(3) var<uniform> co_anh: vec4<f32>;

// Pháp tuyến sau ảnh pháp: khung cotangent (Schüler) từ đạo hàm vị trí + uv quanh n0 (đã lật cho mặt sau).
fn phap_anh(n0: vec3<f32>, px: vec3<f32>, py: vec3<f32>, ux: vec2<f32>, uy: vec2<f32>, mau_phap: vec3<f32>) -> vec3<f32> {
    let py_vuong = cross(py, n0);
    let px_vuong = cross(n0, px);
    let t = py_vuong * ux.x + px_vuong * uy.x;
    let b = py_vuong * ux.y + px_vuong * uy.y;
    let m = max(dot(t, t), dot(b, b));
    if (co_anh.y < 0.5 || m < 1e-30) {
        return n0;
    }
    let k = inverseSqrt(m);
    let tn = mau_phap * 2.0 - 1.0;
    let n = t * (k * tn.x) + b * (k * tn.y) + n0 * tn.z;
    if (dot(n, n) < 1e-12) {
        return n0;
    }
    return normalize(n);
}

// π · D_charlie(r = 0,5) · V_neubelt — quy ước chung "× E × cos" (không chia π).
fn sheen(nh: f32, nl: f32, nv: f32) -> f32 {
    let sin2 = max(1.0 - nh * nh, 0.0);
    // D = (2 + 1/r) · sin^(1/r) / (2π), r = 0,5 → 4 · sin² / (2π)
    let d_pi = 2.0 * sin2;
    let vis = 1.0 / (4.0 * max(nl + nv - nl * nv, 1e-3));
    return d_pi * vis;
}

@fragment
fn fs(v: VaoVl, @builtin(front_facing) truoc: bool) -> @location(0) vec4<f32> {
    let px = dpdx(v.the_gioi);
    let py = dpdy(v.the_gioi);
    let ux = dpdx(v.uv);
    let uy = dpdy(v.uv);
    let mau_anh = textureSample(anh_0, lay_mau, v.uv).rgb;
    let mau_phap = textureSample(anh_1, lay_mau, v.uv).rgb;
    let n0 = phap_mat(v, truoc);
    let n = phap_anh(n0, px, py, ux, uy, mau_phap);
    let albedo = v.t0.rgb * select(vec3<f32>(1.0), mau_anh, co_anh.x > 0.5);
    let mau_sheen = mix(albedo, vec3<f32>(1.0), 0.5) * v.t0.w;
    let e = huong_mat(v.the_gioi);
    let nv = clamp(dot(n, e), 1e-3, 1.0);
    // ánh trời: khuếch tán + sheen viền xấp xỉ
    var s = anh_troi(n) * (albedo + mau_sheen * (0.5 * pow(1.0 - nv, 3.0)));
    for (var i = 0u; i < so_den(); i = i + 1u) {
        let d = tia_den(i, v.the_gioi, n);
        let nl = dot(n, d.l);
        if (nl > 0.0) {
            let h = normalize(d.l + e);
            s = s + d.e * nl * (albedo + mau_sheen * sheen(dot(n, h), nl, nv));
        }
    }
    return ra_man(s);
}
