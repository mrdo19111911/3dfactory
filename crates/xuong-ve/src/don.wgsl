// Vật liệu mặc định kiểu mới: Lambert màu đặc (albedo = t0.rgb) + ánh trời + mọi đèn.
// Mọi loại `VatLieu` chưa có shader riêng dùng đoạn này (xem `bang_vl::DON`).
@fragment
fn fs(v: VaoVl, @builtin(front_facing) truoc: bool) -> @location(0) vec4<f32> {
    let n = phap_mat(v, truoc);
    return ra_man(v.t0.rgb * khuech_tan(v.the_gioi, n));
}
