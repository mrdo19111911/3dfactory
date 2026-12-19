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
