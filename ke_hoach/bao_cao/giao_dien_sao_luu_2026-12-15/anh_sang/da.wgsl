// Vật liệu da (XEM-3.3) — ghép sau chung.wgsl + bong.wgsl (xem `vl_da.rs` cho nghĩa tham số).
// t0 = (mau_goc.rgb, nham) · t1 = (tỉ lệ ρ theo kênh rgb, bán kính tán xạ m) · t2 = (màu thứ hai, có 0|1), t3.x = nhám
// thứ hai: trộn theo uv.x (môi trên da). Vùng 3 (quầng ngực, trộn theo uv.y sau vùng 2): t3.y = nhám (0 = tắt),
// t3.z/t3.w/t2.w = màu r/g/b (t2.w chỉ mang b khi vùng 3 bật; cờ vùng 2 khi đó lấy từ t3.x > 0).
// Khuếch tán: bảng tiền tích phân D(N·L, a) với a = ρ_c · độ cong, độ cong = |Δn| / |Δp| giữa hai điểm ảnh kề
// (đạo hàm màn hình của pháp tuyến đỉnh) + bọc sáng nhẹ. Gương: GGX (F0 da 0,028). Quy ước "albedo × E × cos".

struct BangDa {
    // x = có ảnh màu, y = có ảnh pháp tuyến, z = a lớn nhất của bảng, w = 0
    co: vec4<f32>,
    bang: array<vec4<f32>, 537>,
}
@group(1) @binding(0) var da_anh_mau: texture_2d<f32>;
@group(1) @binding(1) var da_anh_phap: texture_2d<f32>;
@group(1) @binding(2) var da_lay: sampler;
@group(1) @binding(3) var<uniform> da: BangDa;

const DA_W: u32 = 65u;
const DA_H: u32 = 33u;
// độ bọc sáng ở kênh loang xa nhất (N·L' = (N·L + w)/(1 + w))
const DA_BOC: f32 = 0.2;
const DA_F0: f32 = 0.028;
const DA_PI: f32 = 3.14159265;

fn da_o(i: u32) -> f32 {
    return da.bang[i >> 2u][i & 3u];
}

// Tra bảng song tuyến (trùng `vl_da::bang::tra`).
fn da_bang(ndl: f32, a: f32) -> f32 {
    let x = clamp(ndl * 0.5 + 0.5, 0.0, 1.0) * f32(DA_W - 1u);
    let y = sqrt(clamp(a / da.co.z, 0.0, 1.0)) * f32(DA_H - 1u);
    let i0 = min(u32(x), DA_W - 2u);
    let j0 = min(u32(y), DA_H - 2u);
    let fx = x - f32(i0);
    let k = j0 * DA_W + i0;
    let h0 = mix(da_o(k), da_o(k + 1u), fx);
    let h1 = mix(da_o(k + DA_W), da_o(k + DA_W + 1u), fx);
    return mix(h0, h1, y - f32(j0));
}

// Khuếch tán tán xạ của một đèn theo kênh: a3 = ρ_c·độ cong, w3 = bọc sáng.
fn da_khuech_tan(ndl: f32, a3: vec3<f32>, w3: vec3<f32>) -> vec3<f32> {
    let x = (vec3<f32>(ndl) + w3) / (vec3<f32>(1.0) + w3);
    return vec3<f32>(da_bang(x.r, a3.r), da_bang(x.g, a3.g), da_bang(x.b, a3.b));
}

// GGX + Smith tương quan + Schlick, đã nhân π (quy ước không chia π) và N·L.
fn da_guong(n: vec3<f32>, v: vec3<f32>, l: vec3<f32>, al: f32) -> f32 {
    let nl = max(dot(n, l), 0.0);
    if (nl <= 0.0) {
        return 0.0;
    }
    let h = normalize(l + v);
    let nh = max(dot(n, h), 0.0);
    let nv = max(dot(n, v), 1e-4);
    let a2 = al * al;
    let q = nh * nh * (a2 - 1.0) + 1.0;
    let d = a2 / (DA_PI * q * q);
    let vis = 0.5 / (nl * sqrt(nv * nv * (1.0 - a2) + a2) + nv * sqrt(nl * nl * (1.0 - a2) + a2));
    let f = DA_F0 + (1.0 - DA_F0) * pow(1.0 - max(dot(v, h), 0.0), 5.0);
    return DA_PI * d * vis * f * nl;
}

// Khung tiếp tuyến từ đạo hàm màn hình (cotangent frame). uv SUY BIẾN (đạo hàm uv chỉ là nhiễu làm tròn so với
// độ lớn uv, hoặc hai hướng uv song song) hay kết quả hỏng (NaN/0) → giữ pháp tuyến `n` (đỉnh, hoặc hình học).
fn da_phap_anh(n: vec3<f32>, p: vec3<f32>, uv: vec2<f32>, nt: vec3<f32>) -> vec3<f32> {
    let dp1 = dpdx(p);
    let dp2 = dpdy(p);
    let du1 = dpdx(uv);
    let du2 = dpdy(uv);
    let p2 = cross(dp2, n);
    let p1 = cross(n, dp1);
    let t = p2 * du1.x + p1 * du2.x;
    let b = p2 * du1.y + p1 * du2.y;
    let m = max(dot(t, t), dot(b, b));
    // ngưỡng TƯƠNG ĐỐI: |Δuv| phải vượt xa ulp của uv (nội suy uv hằng vẫn ra nhiễu ~1e-7·|uv|) và hai hướng
    // uv không song song (định thức Jacobi uv so với độ lớn)
    let s = dot(du1, du1) + dot(du2, du2);
    let nguong = 1e-5 * max(max(abs(uv.x), abs(uv.y)), 1.0);
    let det = du1.x * du2.y - du1.y * du2.x;
    let tot = s > nguong * nguong && abs(det) > 1e-3 * s && m > 1e-30;
    let k = inverseSqrt(max(m, 1e-30));
    let ra = t * (nt.x * k) + b * (nt.y * k) + n * nt.z;
    let l2 = dot(ra, ra);
    // l2 NaN → so sánh sai → rơi về n
    return select(n, ra * inverseSqrt(max(l2, 1e-30)), tot && l2 > 1e-12);
}

// Pháp tuyến tô của da: mặt TRƯỚC như `phap_mat`. Mặt SAU (cull_mode None): với lưới kín chỉ lộ ra ở mép bóng
// (mẫu MSAA ở viền mà mặt trước không phủ) — lật cả pháp tuyến (-n) làm mặt khuất hướng về đèn → chấm sáng li ti dọc
// mép tối. Thay bằng phản xạ qua mặt phẳng vuông góc hướng nhìn: n − 2·min(n·e, 0)·e (luôn quay về mắt, giữ thành
// phần tiếp tuyến: ở viền ≈ pháp tuyến thật; nhìn thẳng mặt sau tấm mỏng ≡ -n).
fn da_phap_mat(v: VaoVl, truoc: bool) -> vec3<f32> {
    let n = v.phap;
    if (truoc || dot(n, n) < 1e-12) {
        return phap_mat(v, truoc);
    }
    let e = huong_mat(v.the_gioi);
    let nn = normalize(n);
    return normalize(nn - e * (2.0 * min(dot(nn, e), 0.0)));
}

@fragment
fn fs(v: VaoVl, @builtin(front_facing) truoc: bool) -> @location(0) vec4<f32> {
    let n0 = da_phap_mat(v, truoc);
    // độ cong (1/m) từ pháp tuyến đỉnh; mọi đạo hàm + lấy mẫu ở luồng điều khiển đồng nhất
    // lấy NHỎ HƠN của hai hướng màn hình: ở mép bóng (điểm ảnh phụ ngoài lưới) một hướng hay vọt → vệt xám ở viền
    let cx = length(dpdx(v.phap)) / max(length(dpdx(v.the_gioi)), 1e-6);
    let cy = length(dpdy(v.phap)) / max(length(dpdy(v.the_gioi)), 1e-6);
    let cong = min(cx, cy);
    let mau_anh = textureSample(da_anh_mau, da_lay, v.uv).rgb;
    let nt = textureSample(da_anh_phap, da_lay, v.uv).xyz * 2.0 - vec3<f32>(1.0);
    let n_anh = da_phap_anh(n0, v.the_gioi, v.uv, nt);
    let n = select(n0, n_anh, da.co.y > 0.5);
    // vùng 2 bật ⇔ t3.x > 0 (nhám đã kẹp ≥ 0,03; tắt = 0); vùng 3 bật ⇔ t3.y > 0, màu = (t3.z, t3.w, t2.w)
    let k2 = clamp(v.uv.x, 0.0, 1.0) * select(0.0, 1.0, v.t3.x > 0.0);
    var mau_v = mix(v.t0.rgb, v.t2.rgb, k2);
    var nham = mix(v.t0.w, v.t3.x, k2);
    if (v.t3.y > 0.0) {
        let k3 = clamp(v.uv.y, 0.0, 1.0);
        mau_v = mix(mau_v, vec3<f32>(v.t3.z, v.t3.w, v.t2.w), k3);
        nham = mix(nham, v.t3.y, k3);
    }
    let albedo = mau_v * select(vec3<f32>(1.0), mau_anh, da.co.x > 0.5);
    let al = nham * nham;
    let rho = v.t1.rgb * v.t1.w;
    let a3 = rho * cong;
    let w3 = select(vec3<f32>(0.0), v.t1.rgb * DA_BOC, v.t1.w > 0.0);
    let vm = huong_mat(v.the_gioi);
    var kt = albedo * anh_troi(n);
    var g = vec3<f32>(0.0);
    for (var i = 0u; i < so_den(); i = i + 1u) {
        let t = tia_den(i, v.the_gioi, n);
        let ndl = dot(n, t.l);
        kt = kt + albedo * da_khuech_tan(ndl, a3, w3) * t.e;
        g = g + da_guong(n, vm, t.l, al) * t.e;
    }
    return ra_man(kt + g);
}
