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

//#chen den_kieu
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

//#chen den_ham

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
