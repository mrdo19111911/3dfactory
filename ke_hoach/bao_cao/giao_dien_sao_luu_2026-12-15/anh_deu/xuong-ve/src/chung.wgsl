// ĐOẠN WGSL DÙNG CHUNG của mọi ống vật liệu kiểu mới (XEM-4.1). KHÔNG dịch riêng: Rust ghép
//   chung.wgsl + bong.wgsl + <vật liệu>.wgsl   (`bang_vl::ghep_wgsl`)
// Đoạn vật liệu chỉ cần viết `@fragment fn fs(v: VaoVl, @builtin(front_facing) truoc: bool) -> @location(0) vec4<f32>`
// và trả `ra_man(mau_tuyen_tinh)`. Đỉnh dùng chung `vs_vl`.
// Màu, đèn đều TUYẾN TÍNH; `ra_man` = phơi sáng → ACES → sRGB (trùng `tong_mau.rs`).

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

// vt.w = 0: đèn hướng, vt.xyz = hướng TỚI đèn (đơn vị); vt.w = 1: đèn điểm, vt.xyz = vị trí (m).
// mau.rgb = màu × cường độ; mau.w = 1 → đèn đổ bóng (nhân `he_so_bong` của bong.wgsl).
struct DenGpu {
    vt: vec4<f32>,
    mau: vec4<f32>,
}
// troi.rgb = ánh trời bán cầu trên, troi.w = phơi sáng; dat.rgb = bán cầu dưới; so.x = số đèn.
struct AnhSang {
    troi: vec4<f32>,
    dat: vec4<f32>,
    so: vec4<f32>,
    den: array<DenGpu, 8>,
    // 9 hệ số đa thức độ rọi môi trường SH9 (`den::he_so_moi_truong`), dùng khi so.y = 1
    moi: array<vec4<f32>, 9>,
}
@group(0) @binding(1) var<uniform> anh_sang: AnhSang;

// Tham số riêng của vật (4 × vec4, do `MoTaVl::dong_goi` đóng gói) — nghĩa từng số do vật liệu tự định.
struct VaoVl {
    @builtin(position) clip: vec4<f32>,
    @location(0) the_gioi: vec3<f32>,
    @location(1) phap: vec3<f32>,
    @location(2) @interpolate(flat) t0: vec4<f32>,
    @location(3) @interpolate(flat) t1: vec4<f32>,
    @location(4) @interpolate(flat) t2: vec4<f32>,
    @location(5) @interpolate(flat) t3: vec4<f32>,
    @location(6) uv: vec2<f32>,
}

@vertex
fn vs_vl(@location(0) p: vec3<f32>, @location(1) n: vec3<f32>, @location(2) t0: vec4<f32>, @location(3) t1: vec4<f32>,
         @location(4) t2: vec4<f32>, @location(5) t3: vec4<f32>, @location(6) uv: vec2<f32>) -> VaoVl {
    var ra: VaoVl;
    ra.clip = u.nhin_chieu * vec4<f32>(p, 1.0);
    ra.the_gioi = p;
    ra.phap = n;
    ra.t0 = t0;
    ra.t1 = t1;
    ra.t2 = t2;
    ra.t3 = t3;
    ra.uv = uv;
    return ra;
}

// Hướng từ điểm tới mắt (đơn vị).
fn huong_mat(p: vec3<f32>) -> vec3<f32> {
    return normalize(u.mat.xyz - p);
}

// Pháp tuyến dùng để tô: lưới không kèm pháp tuyến (toàn 0) → pháp tuyến phẳng quay về mắt; mặt sau → lật.
fn phap_mat(v: VaoVl, truoc: bool) -> vec3<f32> {
    var phang = cross(dpdx(v.the_gioi), dpdy(v.the_gioi));
    if (dot(phang, huong_mat(v.the_gioi)) < 0.0) {
        phang = -phang;
    }
    var n = v.phap;
    if (dot(n, n) < 1e-12) {
        n = phang;
    } else if (!truoc) {
        n = -n;
    }
    return normalize(n);
}

// Ánh trời theo pháp tuyến (đã gồm albedo 1, quy ước như đèn): so.y = 1 → độ rọi môi trường SH9 (ảnh 360° phòng chụp,
// `den.rs`); còn lại → hai bán cầu.
fn anh_troi(n: vec3<f32>) -> vec3<f32> {
    if (anh_sang.so.y > 0.5) {
        let m = anh_sang.moi;
        let e = m[0].rgb + m[1].rgb * n.x + m[2].rgb * n.y + m[3].rgb * n.z + m[4].rgb * (n.x * n.y) + m[5].rgb * (n.y * n.z)
            + m[6].rgb * (n.x * n.z) + m[7].rgb * (3.0 * n.y * n.y - 1.0) + m[8].rgb * (n.x * n.x - n.z * n.z);
        return max(e, vec3<f32>(0.0));
    }
    return mix(anh_sang.dat.rgb, anh_sang.troi.rgb, n.y * 0.5 + 0.5);
}

fn so_den() -> u32 {
    return min(u32(anh_sang.so.x), 8u);
}

// Một đèn tại điểm p (pháp tuyến n, cho bóng): xyz = hướng TỚI đèn (đơn vị), w không dùng; trả về qua `tia_den`.
struct TiaDen {
    l: vec3<f32>,
    // độ rọi tới (màu × cường độ, đã chia d² với đèn điểm, đã nhân bóng)
    e: vec3<f32>,
    // hệ số bóng đã nhân vào e: 1 = không bị che (hoặc đèn không đổ bóng)
    b: f32,
}

fn tia_den(i: u32, p: vec3<f32>, n: vec3<f32>) -> TiaDen {
    let d = anh_sang.den[i];
    var t: TiaDen;
    if (d.vt.w > 0.5) {
        let v = d.vt.xyz - p;
        let d2 = max(dot(v, v), 1e-4);
        t.l = v * inverseSqrt(d2);
        t.e = d.mau.rgb / d2;
    } else {
        t.l = d.vt.xyz;
        t.e = d.mau.rgb;
    }
    t.b = 1.0;
    if (d.mau.w > 0.5) {
        t.b = he_so_bong(p, n, t.l);
        t.e = t.e * t.b;
    }
    return t;
}

// Ánh sáng môi trường: chỗ nằm trong bóng của đèn thì vật che cũng chắn phần phòng phía đèn → ánh trời giảm
// theo (1 − bóng)·cos(n, đèn)·CHE_TROI (mặt quay lưng đèn không đổi). Chỉ dùng ở `khuech_tan` (sàn, vật liệu đơn).
const CHE_TROI: f32 = 0.5;

// Khuếch tán Lambert quy ước "albedo × E × cos": tổng mọi đèn + ánh trời (chưa nhân albedo).
fn khuech_tan(p: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    let troi = anh_troi(n);
    var s = troi;
    var che = 1.0;
    for (var i = 0u; i < so_den(); i = i + 1u) {
        let t = tia_den(i, p, n);
        let c = max(dot(n, t.l), 0.0);
        s = s + c * t.e;
        che = min(che, 1.0 - CHE_TROI * (1.0 - t.b) * c);
    }
    if (anh_sang.so.y > 0.5) {
        s = s - troi * (1.0 - che);
    }
    return s;
}

// ACES xấp xỉ Narkowicz, kẹp 0..1 (trùng `tong_mau::tong_aces`). Đầu vào kẹp ≤ 1e6 (`ACES_TOI_DA`): x ≳ 1e19
// làm y·(2,51y + 0,03) tràn → ∞/∞ = NaN → điểm đen; f(1e6) đã kẹp = 1 nên ảnh thường không đổi byte nào.
fn tong_aces(x: vec3<f32>) -> vec3<f32> {
    let y = clamp(x, vec3<f32>(0.0), vec3<f32>(1e6));
    return clamp(y * (2.51 * y + 0.03) / (y * (2.43 * y + 0.59) + 0.14), vec3<f32>(0.0), vec3<f32>(1.0));
}

// Tuyến tính → sRGB chuẩn (trùng `tong_mau::ma_hoa_srgb`).
fn ma_hoa_srgb(x: vec3<f32>) -> vec3<f32> {
    let c = clamp(x, vec3<f32>(0.0), vec3<f32>(1.0));
    let thap = c * 12.92;
    let cao = 1.055 * pow(c, vec3<f32>(1.0 / 2.4)) - 0.055;
    return select(cao, thap, c <= vec3<f32>(0.0031308));
}

// Màu tuyến tính đã tính sáng → điểm ảnh đích (Unorm, tự mã hoá sRGB). Alpha giữ nguyên tham số `a`.
fn ra_man_a(mau: vec3<f32>, a: f32) -> vec4<f32> {
    return vec4<f32>(ma_hoa_srgb(tong_aces(mau * anh_sang.troi.w)), a);
}

fn ra_man(mau: vec3<f32>) -> vec4<f32> {
    return ra_man_a(mau, 1.0);
}
