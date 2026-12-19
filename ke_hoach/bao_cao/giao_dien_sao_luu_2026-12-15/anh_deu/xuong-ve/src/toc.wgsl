// Tóc thẻ (XEM-5.2, `toc_the.rs`): cắt alpha khử răng cưa + alpha-to-coverage, Kajiya-Kay 2 vệt.
// t0 = (màu tóc tuyến tính, nhám) · t1 = (dời vệt chính, dời vệt phụ, độ đậm ảnh sợi `soi` 0..1, -).
// Nhóm 1 (`nhom_anh_vl.rs`): anh_0 = ảnh sợi (RGB = sắc độ từng sợi, dùng khi soi > 0; A = độ trong), anh_1 không dùng.

@group(1) @binding(0) var anh_0: texture_2d<f32>;
@group(1) @binding(1) var anh_1: texture_2d<f32>;
@group(1) @binding(2) var lay_mau: sampler;
@group(1) @binding(3) var<uniform> co_anh: vec4<f32>;

// Hướng sợi = ∂p/∂v (thẻ chạy dọc theo v) từ đạo hàm màn hình, chiếu lên mặt phẳng tiếp tuyến của n.
// uv suy biến (lưới không uv) → hướng "xuôi xuống" (−y) chiếu lên mặt, cuối cùng trục x.
fn huong_soi(px: vec3<f32>, py: vec3<f32>, ux: vec2<f32>, uy: vec2<f32>, n: vec3<f32>) -> vec3<f32> {
    // dp = Pu·du + Pv·dv  →  Pv·(vx·uy − vy·ux) = px·uy − py·ux
    let det = ux.y * uy.x - uy.y * ux.x;
    var t = (px * uy.x - py * ux.x) * sign(det);
    t = t - n * dot(n, t);
    if (abs(det) < 1e-20 || dot(t, t) < 1e-24) {
        t = vec3<f32>(0.0, -1.0, 0.0) - n * (-n.y);
        if (dot(t, t) < 1e-8) {
            t = vec3<f32>(1.0, 0.0, 0.0) - n * n.x;
        }
    }
    return normalize(t);
}

// Một vệt Kajiya-Kay: sin(T, H)^mu, tắt dần phía sau sợi.
fn vet_kk(t: vec3<f32>, h: vec3<f32>, mu: f32) -> f32 {
    let th = dot(t, h);
    let sin_th = sqrt(max(1.0 - th * th, 0.0));
    return smoothstep(-1.0, 0.0, th) * pow(sin_th, mu);
}

// Bóng của tóc: lượt vẽ bóng không cắt alpha nên mỗi thẻ đổ bóng ĐẶC lên thẻ ngay dưới → viền đen quanh từng mảng.
// Lấy bóng ở điểm dời về phía đèn một bề dày lớp tóc (bỏ qua các lớp kề), và sợi tóc cho lọt một phần sáng.
const DAY_LOP: f32 = 0.018;
const LOT_SANG: f32 = 0.35;
const DO_SANG: vec3<f32> = vec3<f32>(0.2126, 0.7152, 0.0722);
fn den_toc(i: u32, p: vec3<f32>, n: vec3<f32>) -> TiaDen {
    let d = anh_sang.den[i];
    var t: TiaDen;
    t.l = d.vt.xyz;
    t.e = d.mau.rgb;
    if (d.vt.w > 0.5) {
        let v = d.vt.xyz - p;
        let d2 = max(dot(v, v), 1e-4);
        t.l = v * inverseSqrt(d2);
        t.e = t.e / d2;
    }
    if (d.mau.w > 0.5) {
        t.e = t.e * mix(LOT_SANG, 1.0, he_so_bong(p + t.l * DAY_LOP, n, t.l));
    }
    return t;
}

// Pháp tuyến của tóc = hướng ra ngoài của CẢ KHỐI tóc (đã ghi ở đỉnh). Chỗ nó quay lưng về mắt thì soi gương qua mặt
// phẳng màn hình: liên tục ở mép khối, còn đổi dấu cả vectơ (`phap_mat`) thì nhảy sang quay lưng về đèn → vệt đen.
fn phap_toc(v: VaoVl, truoc: bool, e: vec3<f32>) -> vec3<f32> {
    let dai = dot(v.phap, v.phap);
    let n = select(phap_mat(v, truoc), v.phap * inverseSqrt(max(dai, 1e-12)), dai > 1e-12);
    return n - 2.0 * min(dot(n, e), 0.0) * e;
}

@fragment
fn fs(v: VaoVl, @builtin(front_facing) truoc: bool) -> @location(0) vec4<f32> {
    // mọi đạo hàm + lấy mẫu ở đầu hàm (luồng điều khiển đồng nhất)
    let px = dpdx(v.the_gioi);
    let py = dpdy(v.the_gioi);
    let ux = dpdx(v.uv);
    let uy = dpdy(v.uv);
    let anh = textureSample(anh_0, lay_mau, v.uv);
    // sắc độ sợi so với màu trung bình của ảnh (mipmap nhỏ nhất) → màu tóc luôn đúng `t0`; soi → 0: về màu phẳng
    let tb = max(textureSampleLevel(anh_0, lay_mau, v.uv, 32.0).rgb, vec3<f32>(1e-3));
    let soi = select(0.0, v.t1.z, co_anh.x > 0.5);
    let sac_do = mix(vec3<f32>(1.0), anh.rgb / tb, soi);
    let a0 = select(1.0, anh.a, co_anh.x > 0.5);
    // cắt ở 0,5 nhưng giữ mép mềm ~1 px để alpha-to-coverage khử răng cưa (độc lập thứ tự vẽ)
    let sac = clamp((a0 - 0.5) / max(fwidth(a0), 1e-4) + 0.5, 0.0, 1.0);
    // ảnh bị THU NHỎ (sợi mảnh hơn 1 điểm ảnh, mipmap đã trung bình): làm sắc sẽ xoá/cắt vụn sợi → răng cưa, sọc.
    // Khi đó dùng thẳng độ phủ trung bình a0 cho alpha-to-coverage (giữ mật độ sợi), chuyển mượt theo số texel/điểm ảnh.
    let co = vec2<f32>(textureDimensions(anh_0));
    let rho = max(length(ux * co), length(uy * co));
    let a = mix(sac, a0, clamp(rho - 1.0, 0.0, 1.0));
    let e = huong_mat(v.the_gioi);
    // soi = 0: cách tô cũ (ảnh chuẩn xem_5_2)
    let n = normalize(mix(phap_mat(v, truoc), phap_toc(v, truoc, e), soi) + e * (1e-4 * soi));
    if (a <= 0.0) {
        discard;
    }
    let t = huong_soi(px, py, ux, uy, n);
    let mau = v.t0.rgb * sac_do;
    // sợi sáng/tối lệch vệt bóng khác nhau → vệt bóng vỡ thành từng sợi thay vì một dải nhẵn như nhựa
    let lech = (sac_do.g - 1.0) * 0.3;
    let nham = v.t0.w;
    let mu1 = mix(400.0, 16.0, nham);
    let mu2 = mu1 * 0.5;
    let t1 = normalize(t + n * (v.t1.x + lech));
    let t2 = normalize(t + n * (v.t1.y + lech));
    // có ảnh sợi: vệt gương yếu đi (sợi phản xạ ~4 %) thay vì dải trắng đặc; trời cũng phản xạ một phần nhỏ
    let guong = mix(0.3, 0.03, soi);
    let nhuom = mix(1.5, 0.45, soi);
    // đèn chính mạnh 3 (chưa chia π): có ảnh sợi thì hạ phần tán xạ để tóc ngoài sáng ra đúng màu đã chọn
    let tan = mix(1.0, 0.45, soi);
    // ánh trời dội qua lại giữa các sợi nên phần khuất đèn của tóc sáng hơn mặt đặc cùng màu. Nâng theo MỘT số cho cả ba
    // kênh (nâng từng kênh thì kênh tối nhất lên nhiều nhất → tóc vàng ngả xám tím), bớt sắc lam của trời, nhạt màu nhẹ
    // Hệ số nâng 3,5 chỉnh cho trời hai bán cầu yếu; ánh sáng môi trường (so.y = 1, mạnh gấp ~3 ở phía khuất) chỉ cần 1.
    let sang_mau = max(mau.r, max(mau.g, mau.b));
    let nang = select(3.5, 1.0, anh_sang.so.y > 0.5);
    let troi = mix(anh_troi(n), vec3<f32>(dot(anh_troi(n), DO_SANG)), 0.6 * soi);
    var s = troi * (mix(mau, vec3<f32>(dot(mau, DO_SANG)), 0.25 * soi) * (1.0 + nang * soi * pow(max(1.0 - sang_mau, 0.0), 4.0)) + 0.02 * soi * sac_do);
    for (var i = 0u; i < so_den(); i = i + 1u) {
        let d = den_toc(i, v.the_gioi, n);
        let nl = dot(n, d.l);
        // bọc sáng: thẻ mỏng, ánh sáng xuyên một phần
        let kt = max((nl + 0.4) / 1.4, 0.0);
        let h = normalize(d.l + e);
        let che = clamp(nl * 2.0 + 0.5, 0.0, 1.0);
        let vet = vec3<f32>(guong * vet_kk(t1, h, mu1)) + mau * (nhuom * vet_kk(t2, h, mu2));
        s = s + d.e * (mau * (tan * kt) + vet * che);
    }
    return ra_man_a(s, a);
}
