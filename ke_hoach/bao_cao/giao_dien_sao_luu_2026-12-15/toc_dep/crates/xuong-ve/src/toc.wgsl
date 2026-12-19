// Tóc thẻ (XEM-5.2, `toc_the.rs`): cắt alpha khử răng cưa + alpha-to-coverage, Kajiya-Kay 2 vệt.
// t0 = (màu tóc tuyến tính, nhám) · t1 = (dời vệt chính, dời vệt phụ, -, -).
// Nhóm 1 (`nhom_anh_vl.rs`): anh_0 = ảnh alpha (kênh A), anh_1 không dùng.

@group(1) @binding(0) var anh_0: texture_2d<f32>;
@group(1) @binding(1) var anh_1: texture_2d<f32>;
@group(1) @binding(2) var lay_mau: sampler;
@group(1) @binding(3) var<uniform> co_anh: vec4<f32>;

// Hướng sợi = ∂p/∂v (thẻ chạy dọc theo v) từ đạo hàm màn hình, chiếu lên mặt phẳng tiếp tuyến của n.
// uv suy biến (lưới không uv) → hướng "xuôi xuống" (−y) chiếu lên mặt, cuối cùng trục x.
fn huong_soi(px: vec3<f32>, py: vec3<f32>, ux: vec2<f32>, uy: vec2<f32>, n: vec3<f32>) -> vec3<f32> {
    // dp = Pu·du + Pv·dv  →  Pv·(vx·uy − vy·ux) = px·uy − py·ux
    let det = ux.y * uy.x - uy.y * ux.x;
    var t = (px * uy.x - py * ux.x) * sign(det);
    t = t - n * dot(n, t);
    if (abs(det) < 1e-20 || dot(t, t) < 1e-24) {
        t = vec3<f32>(0.0, -1.0, 0.0) - n * (-n.y);
        if (dot(t, t) < 1e-8) {
            t = vec3<f32>(1.0, 0.0, 0.0) - n * n.x;
        }
    }
    return normalize(t);
}

// Một vệt Kajiya-Kay: sin(T, H)^mu, tắt dần phía sau sợi.
fn vet_kk(t: vec3<f32>, h: vec3<f32>, mu: f32) -> f32 {
    let th = dot(t, h);
    let sin_th = sqrt(max(1.0 - th * th, 0.0));
    return smoothstep(-1.0, 0.0, th) * pow(sin_th, mu);
}

@fragment
fn fs(v: VaoVl, @builtin(front_facing) truoc: bool) -> @location(0) vec4<f32> {
    // mọi đạo hàm + lấy mẫu ở đầu hàm (luồng điều khiển đồng nhất)
    let px = dpdx(v.the_gioi);
    let py = dpdy(v.the_gioi);
    let ux = dpdx(v.uv);
    let uy = dpdy(v.uv);
    let a_anh = textureSample(anh_0, lay_mau, v.uv).a;
    let a0 = select(1.0, a_anh, co_anh.x > 0.5);
    // cắt ở 0,5 nhưng giữ mép mềm ~1 px để alpha-to-coverage khử răng cưa (độc lập thứ tự vẽ)
    let sac = clamp((a0 - 0.5) / max(fwidth(a0), 1e-4) + 0.5, 0.0, 1.0);
    // ảnh bị THU NHỎ (sợi mảnh hơn 1 điểm ảnh, mipmap đã trung bình): làm sắc sẽ xoá/cắt vụn sợi → răng cưa, sọc.
    // Khi đó dùng thẳng độ phủ trung bình a0 cho alpha-to-coverage (giữ mật độ sợi), chuyển mượt theo số texel/điểm ảnh.
    let co = vec2<f32>(textureDimensions(anh_0));
    let rho = max(length(ux * co), length(uy * co));
    let a = mix(sac, a0, clamp(rho - 1.0, 0.0, 1.0));
    let n = phap_mat(v, truoc);
    if (a <= 0.0) {
        discard;
    }
    let t = huong_soi(px, py, ux, uy, n);
    let e = huong_mat(v.the_gioi);
    let mau = v.t0.rgb;
    let nham = v.t0.w;
    let mu1 = mix(400.0, 16.0, nham);
    let mu2 = mu1 * 0.5;
    let t1 = normalize(t + n * v.t1.x);
    let t2 = normalize(t + n * v.t1.y);
    var s = anh_troi(n) * mau;
    for (var i = 0u; i < so_den(); i = i + 1u) {
        let d = tia_den(i, v.the_gioi, n);
        let nl = dot(n, d.l);
        // bọc sáng: thẻ mỏng, ánh sáng xuyên một phần
        let kt = max((nl + 0.4) / 1.4, 0.0);
        let h = normalize(d.l + e);
        let che = clamp(nl * 2.0 + 0.5, 0.0, 1.0);
        let vet = vec3<f32>(0.3 * vet_kk(t1, h, mu1)) + mau * (1.5 * vet_kk(t2, h, mu2));
        s = s + d.e * (mau * kt + vet * che);
    }
    return ra_man_a(s, a);
}
