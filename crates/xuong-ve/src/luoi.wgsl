// Tô vật: ánh sáng trời + đèn chính + đèn phụ (như crate cũ), vẽ hai mặt, màu theo vật (thể hiện).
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

struct Ra {
    @builtin(position) clip: vec4<f32>,
    @location(0) the_gioi: vec3<f32>,
    @location(1) phap: vec3<f32>,
    @location(2) mau: vec3<f32>,
}

@vertex
fn vs(@location(0) p: vec3<f32>, @location(1) n: vec3<f32>, @location(2) mau: vec4<f32>) -> Ra {
    var ra: Ra;
    ra.clip = u.nhin_chieu * vec4<f32>(p, 1.0);
    ra.the_gioi = p;
    ra.phap = n;
    ra.mau = mau.rgb;
    return ra;
}

@fragment
fn fs(v: Ra, @builtin(front_facing) truoc: bool) -> @location(0) vec4<f32> {
    let ve_mat = normalize(u.mat.xyz - v.the_gioi);
    // pháp tuyến phẳng từ đạo hàm, dùng khi lưới không kèm pháp tuyến (toàn 0)
    var phang = cross(dpdx(v.the_gioi), dpdy(v.the_gioi));
    if (dot(phang, ve_mat) < 0.0) {
        phang = -phang;
    }
    var n = v.phap;
    if (dot(n, n) < 1e-12) {
        n = phang;
    } else if (!truoc) {
        n = -n;
    }
    n = normalize(n);

    // màu vật là RGB tuyến tính (vật liệu da mặc định của crate cũ = pow((0.80, 0.62, 0.52), 2.2))
    let troi = mix(vec3<f32>(0.20, 0.17, 0.15), vec3<f32>(0.50, 0.55, 0.62), n.y * 0.5 + 0.5);
    let chinh = max(dot(n, u.den_chinh.xyz), 0.0) * vec3<f32>(0.80, 0.76, 0.70);
    let phu = max(dot(n, u.den_phu.xyz), 0.0) * vec3<f32>(0.16, 0.19, 0.24);
    let mau = v.mau * (troi + chinh + phu);
    return vec4<f32>(pow(mau, vec3<f32>(1.0 / 2.2)), 1.0);
}
