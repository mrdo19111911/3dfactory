// G-12 hai lượt cho tóc DANH MỤC (`VlToc::hai_luot`). Nối sau `toc.wgsl` + hàm `to_toc` do `toc_the::them_hai_luot`
// sinh từ CHÍNH thân `fs` (một nguồn tô/đèn/Kajiya-Kay; `fs` cũ giữ từng byte). `to_toc` trả (màu đã tô, a0).

// Khớp `toc_the::NGUONG_MEP` (có test so).
const NGUONG_MEP: f32 = 0.5;

// Lượt 1 "đặc": a0 ≥ NGUONG_MEP vẽ alpha 1 (ghi độ sâu, không A2C); còn lại bỏ.
@fragment
fn fs_dac(v: VaoVl, @builtin(front_facing) truoc: bool) -> @location(0) vec4<f32> {
    let c = to_toc(v, truoc);
    if (c.a < NGUONG_MEP) {
        discard;
    }
    return ra_man_a(c.rgb, 1.0);
}

// Lượt 2 "mép": 1/255 < a0 < NGUONG_MEP trộn với f = a0 / NGUONG_MEP (liên tục tại ngưỡng); còn lại bỏ.
// Khớp `toc_the::alpha_mep`.
@fragment
fn fs_mep(v: VaoVl, @builtin(front_facing) truoc: bool) -> @location(0) vec4<f32> {
    let c = to_toc(v, truoc);
    if (c.a >= NGUONG_MEP || c.a <= 1.0 / 255.0) {
        discard;
    }
    return ra_man_a(c.rgb, c.a / NGUONG_MEP);
}
