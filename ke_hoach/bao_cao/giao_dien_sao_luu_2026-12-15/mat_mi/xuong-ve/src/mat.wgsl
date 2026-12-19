// Mắt (XEM-5.4, `vl_mat.rs`): giác mạc khúc xạ mống (thị sai theo độ sâu), đốm sáng GGX + Fresnel.
// t0 = (chiết suất, độ sâu mống m, -, -). Nhóm 1 (`nhom_anh_vl.rs`): anh_0 = ảnh mống/mắt (theo uv).

@group(1) @binding(0) var anh_0: texture_2d<f32>;
@group(1) @binding(1) var anh_1: texture_2d<f32>;
@group(1) @binding(2) var lay_mau: sampler;
@group(1) @binding(3) var<uniform> co_anh: vec4<f32>;

const R_MONG: f32 = 0.2;
const R_NGUOI: f32 = 0.08;
// α của GGX giác mạc (rất nhẵn) và F0 (chiết suất ≈ 1,376)
const ALPHA_GM: f32 = 0.02;
const F0_GM: f32 = 0.025;

// Mắt thủ tục khi thiếu ảnh: lòng trắng, mống có vân toả tia, con ngươi đen (màu tuyến tính).
fn mat_mac_dinh(uv: vec2<f32>) -> vec3<f32> {
    let d = uv - vec2<f32>(0.5);
    let r = length(d);
    let goc = atan2(d.y, d.x);
    let van = 0.75 + 0.25 * sin(goc * 37.0) * sin(goc * 11.0 + r * 60.0);
    let mong = mix(vec3<f32>(0.05, 0.12, 0.2), vec3<f32>(0.25, 0.17, 0.08), smoothstep(R_NGUOI, R_MONG, r)) * van;
    let long_trang = vec3<f32>(0.75, 0.72, 0.68);
    let ngoai = mix(mong, long_trang, smoothstep(R_MONG - 0.008, R_MONG + 0.008, r));
    return mix(vec3<f32>(0.004), ngoai, smoothstep(R_NGUOI - 0.006, R_NGUOI + 0.006, r));
}

// Độ dời uv do khúc xạ. Trục mắt A ước từ mặt cầu cục bộ: A ≈ n + k·d (k = độ cong |∂n|/|∂p|, d = vectơ trên mặt
// từ p tới tâm uv, qua nghịch đảo Jacobian uv). Mống là mặt phẳng ⊥ A, sâu h dưới bề mặt. Tia nhìn khúc xạ qua n
// gặp mống tại q; mống "vẽ trên mặt" (uv) tương ứng nhìn dọc −A → độ dời = q − (p − A·h), đổi sang uv bằng
// gradient của u, v (khung cotangent: g·px = ux, g·py = uy, g ⊥ n). Không khúc xạ + nhìn dọc trục → dời 0.
fn doi_uv(p: vec3<f32>, n: vec3<f32>, cong: f32, uv: vec2<f32>, px: vec3<f32>, py: vec3<f32>, ux: vec2<f32>, uy: vec2<f32>, ior: f32, sau: f32) -> vec2<f32> {
    let py_vuong = cross(py, n);
    let px_vuong = cross(n, px);
    let mau_so = dot(px, py_vuong);
    let det = ux.x * uy.y - ux.y * uy.x;
    let rr = length(uv - vec2<f32>(0.5)) / R_MONG;
    let h = sau * max(1.0 - rr * rr, 0.0);
    if (abs(mau_so) < 1e-30 || abs(det) < 1e-30 || h <= 0.0) {
        return uv;
    }
    let gu = (py_vuong * ux.x + px_vuong * uy.x) / mau_so;
    let gv = (py_vuong * ux.y + px_vuong * uy.y) / mau_so;
    // ∂p/∂u, ∂p/∂v (nghịch đảo Jacobian) → vectơ tới tâm uv
    let pu = (px * uy.y - py * ux.y) / det;
    let pv = (py * ux.x - px * uy.x) / det;
    let d = -(pu * (uv.x - 0.5) + pv * (uv.y - 0.5));
    let a = normalize(n + d * cong);
    let tia = refract(-huong_mat(p), n, 1.0 / ior);
    let doi = tia * (h / max(-dot(tia, a), 0.2)) + a * h;
    return uv + vec2<f32>(dot(gu, doi), dot(gv, doi));
}

@fragment
fn fs(v: VaoVl, @builtin(front_facing) truoc: bool) -> @location(0) vec4<f32> {
    let px = dpdx(v.the_gioi);
    let py = dpdy(v.the_gioi);
    let ux = dpdx(v.uv);
    let uy = dpdy(v.uv);
    let nx = dpdx(v.phap);
    let ny = dpdy(v.phap);
    let cong = sqrt(max(dot(nx, nx) / max(dot(px, px), 1e-30), dot(ny, ny) / max(dot(py, py), 1e-30)));
    let n = phap_mat(v, truoc);
    let uv2 = doi_uv(v.the_gioi, n, cong, v.uv, px, py, ux, uy, v.t0.x, v.t0.y);
    // lấy mẫu với đạo hàm của uv gốc (uv2 lệch ít, giữ mức mip ổn định)
    let anh = textureSampleGrad(anh_0, lay_mau, uv2, ux, uy).rgb;
    let albedo = select(mat_mac_dinh(uv2), anh, co_anh.x > 0.5);
    let e = huong_mat(v.the_gioi);
    let nv = clamp(dot(n, e), 1e-3, 1.0);
    let f_nhin = F0_GM + (1.0 - F0_GM) * pow(1.0 - nv, 5.0);
    let a2 = ALPHA_GM * ALPHA_GM;
    // phản chiếu ánh trời + khuếch tán ánh trời (phần đi xuyên giác mạc)
    var s = anh_troi(n) * albedo * (1.0 - f_nhin) + anh_troi(reflect(-e, n)) * f_nhin;
    for (var i = 0u; i < so_den(); i = i + 1u) {
        let d = tia_den(i, v.the_gioi, n);
        let nl = dot(n, d.l);
        if (nl > 0.0) {
            let h = normalize(d.l + e);
            let nh = max(dot(n, h), 0.0);
            let lh = max(dot(d.l, h), 1e-3);
            let q = nh * nh * (a2 - 1.0) + 1.0;
            // π · D_GGX · V_Kelemen · F  (quy ước "× E × cos")
            let f = F0_GM + (1.0 - F0_GM) * pow(1.0 - lh, 5.0);
            let guong = a2 / (q * q) * 0.25 / (lh * lh) * f;
            s = s + d.e * nl * (albedo * (1.0 - f) + vec3<f32>(guong));
        }
    }
    return ra_man(s);
}
