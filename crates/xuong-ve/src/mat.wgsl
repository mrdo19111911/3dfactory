// Mắt (XEM-5.4, `vl_mat.rs`): giác mạc khúc xạ mống (thị sai theo độ sâu), đốm sáng GGX + Fresnel.
// t0 = (chiết suất, độ sâu mống m, -, -) · t1 = (màu mống, có 0|1) · t2 = (màu nền, mức pha: 1 = mắt đủ). Nhóm 1 (`nhom_anh_vl.rs`): anh_0 = ảnh mống/mắt (theo uv).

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

fn mat_bam(x: f32) -> f32 {
    return fract(sin(x * 127.1 + 11.7) * 43758.5453);
}

// Nhiễu giá trị quanh vòng (kín ở ±π), `o` ô.
fn mat_nhieu(vong: f32, o: f32, hat: f32) -> f32 {
    let x = vong * o;
    let i = floor(x);
    let f = x - i;
    return mix(mat_bam(i + hat), mat_bam((i + 1.0) % o + hat), f * f * (3.0 - 2.0 * f));
}

// Mắt thủ tục có màu: vân sợi toả tia, vành quanh con ngươi sáng hơn, viền ngoài mống sẫm, lòng trắng hồng dần ra khoé.
fn mat_mau(uv: vec2<f32>, mong: vec3<f32>) -> vec3<f32> {
    let d = uv - vec2<f32>(0.5);
    let r = length(d);
    let vong = atan2(d.y, d.x) / 6.2831853 + 0.5;
    let k = clamp((r - R_NGUOI) / (R_MONG - R_NGUOI), 0.0, 1.0);
    let soi = 0.55 * mat_nhieu(vong, 90.0, 0.0) + 0.3 * mat_nhieu(vong, 41.0, 200.0 + floor(k * 3.0)) + 0.15 * mat_nhieu(vong, 13.0, 400.0);
    let vanh = exp(-pow((k - 0.22) / 0.16, 2.0));
    let sang = (0.5 + 1.0 * soi) * (1.0 + 0.45 * vanh) * mix(1.0, 0.22, smoothstep(0.68, 1.0, k));
    let trang = mix(vec3<f32>(0.74, 0.71, 0.68), vec3<f32>(0.66, 0.46, 0.41), smoothstep(0.26, 0.48, r) * 0.6);
    let ngoai = mix(mong * sang, trang, smoothstep(R_MONG - 0.014, R_MONG + 0.012, r));
    return mix(vec3<f32>(0.004), ngoai, smoothstep(R_NGUOI - 0.006, R_NGUOI + 0.008, r));
}

// Độ dời uv do khúc xạ. Trục mắt A ước từ mặt cầu cục bộ: A ≈ n + k·d (k = độ cong |∂n|/|∂p|, d = vectơ trên mặt
// từ p tới tâm uv, qua nghịch đảo Jacobian uv). Mống là mặt phẳng ⊥ A, sâu h dưới bề mặt. Tia nhìn khúc xạ qua n
// gặp mống tại q; mống "vẽ trên mặt" (uv) tương ứng nhìn dọc −A → độ dời = q − (p − A·h), đổi sang uv bằng
// gradient của u, v (khung cotangent: g·px = ux, g·py = uy, g ⊥ n). Không khúc xạ + nhìn dọc trục → dời 0.
// `cong` < 0: lưới mắt thật, độ cong giác mạc người (viền mống nghiêng ~0,74) thay cho đạo hàm pháp tuyến → mép con ngươi không gợn theo mặt lưới.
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
    let a = normalize(n + d * select(cong, 0.74 / (R_MONG * length(pu)), cong < 0.0));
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
    let co_mau = v.t1.w > 0.5;
    let cong = select(sqrt(max(dot(nx, nx) / max(dot(px, px), 1e-30), dot(ny, ny) / max(dot(py, py), 1e-30))), -1.0, co_mau);
    let n = phap_mat(v, truoc);
    let uv2 = doi_uv(v.the_gioi, n, cong, v.uv, px, py, ux, uy, v.t0.x, v.t0.y);
    // lấy mẫu với đạo hàm của uv gốc (uv2 lệch ít, giữ mức mip ổn định)
    let anh = textureSampleGrad(anh_0, lay_mau, uv2, ux, uy).rgb;
    let ve = select(mat_mac_dinh(uv2), mat_mau(uv2, v.t1.rgb), co_mau);
    let hoa = v.t2.w;
    let albedo = mix(v.t2.rgb, select(ve, anh, co_anh.x > 0.5), hoa);
    let e = huong_mat(v.the_gioi);
    let nv = clamp(dot(n, e), 1e-3, 1.0);
    let f_nhin = (F0_GM + (1.0 - F0_GM) * pow(1.0 - nv, 5.0)) * hoa;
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
            let f = (F0_GM + (1.0 - F0_GM) * pow(1.0 - lh, 5.0)) * hoa;
            let guong = a2 / (q * q) * 0.25 / (lh * lh) * f;
            s = s + d.e * nl * (albedo * (1.0 - f) + vec3<f32>(guong));
        }
    }
    // Đốm sáng của mắt thật: ảnh phản chiếu đèn chính coi như đèn tròn (bán góc ~9°) trên giác mạc; không nhân bóng
    // vì bóng hốc mày là bóng của da, đèn mặt rộng vẫn soi tới. Đèn kéo nửa đường về phía máy nhìn (như đèn mặt đặt
    // gần máy) để đốm rơi cạnh con ngươi chứ không khuất sau mí trên.
    if (co_mau && so_den() > 0u) {
        let d0 = anh_sang.den[0];
        let l0 = normalize(normalize(d0.vt.xyz - v.the_gioi * step(0.5, d0.vt.w)) + e);
        let gan = smoothstep(0.979, 0.991, dot(reflect(-e, n), l0));
        s = s + d0.mau.rgb * (gan * hoa * (1.0 - smoothstep(0.21, 0.26, length(v.uv - vec2<f32>(0.5)))));
    }
    return ra_man(s);
}
