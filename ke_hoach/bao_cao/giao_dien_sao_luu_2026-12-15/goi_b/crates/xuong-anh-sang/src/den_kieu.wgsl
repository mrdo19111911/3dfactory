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
