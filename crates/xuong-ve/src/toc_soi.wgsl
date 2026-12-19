// Tóc SỢI (XEM-5.1, `vl_toc.rs`): dải quay mặt về máy dựng ở hàm đỉnh, Kajiya-Kay 2 vệt, alpha-to-coverage.
// Lưới: @0 vị trí điểm sợi, @1 hướng sợi (đơn vị), @6 uv = (mép 0|1, vị trí dọc 0..1).
// uv.y = vị trí dọc (0..1) + 2·mã sợi (mã băm 11 bit, `toc_soi_luoi::ma_soi`): sợi mảnh hiện/ẩn theo mã sợi (không theo điểm ảnh → không lấp lánh khi xoay).
// uv.x = ± NỬA bề rộng sợi (m) ở gốc. t0 = (màu tóc tuyến tính, nhám) · t1 = (dời vệt chính, dời vệt phụ, -, -).
// Chiều cao vùng vẽ (px) = u.mat.w (0 → coi 800).

struct VaoSoi {
    @builtin(position) clip: vec4<f32>,
    @location(0) the_gioi: vec3<f32>,
    @location(1) tang: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) @interpolate(flat) t0: vec4<f32>,
    @location(4) @interpolate(flat) t1: vec4<f32>,
    @location(5) @interpolate(flat) he_so: f32,
}

@vertex
fn vs_soi(@location(0) p: vec3<f32>, @location(1) n: vec3<f32>, @location(2) t0: vec4<f32>, @location(3) t1: vec4<f32>,
          @location(6) uv: vec2<f32>) -> VaoSoi {
    var ra: VaoSoi;
    let tg = normalize(n);
    let e = normalize(u.mat.xyz - p);
    var s = cross(tg, e);
    if (dot(s, s) < 1e-8) {
        s = cross(tg, vec3<f32>(0.0, 1.0, 0.0));
        if (dot(s, s) < 1e-8) {
            s = vec3<f32>(1.0, 0.0, 0.0);
        }
    }
    s = normalize(s);
    let w_c = (u.nhin_chieu * vec4<f32>(p, 1.0)).w;
    // 1 điểm ảnh = bao nhiêu mét tại độ sâu w_c: ndc 2/cao_px · w / P11 (P11 = độ dài hàng 1 của ma trận nhìn-chiếu)
    let p11 = length(vec3<f32>(u.nhin_chieu[0][1], u.nhin_chieu[1][1], u.nhin_chieu[2][1]));
    let cao_px = select(800.0, u.mat.w, u.mat.w >= 1.0);
    let px_m = abs(w_c) * 2.0 / (cao_px * max(p11, 1e-6));
    let ma = floor(uv.y * 0.5);
    let doc = clamp(uv.y - 2.0 * ma, 0.0, 1.0);
    let be = 2.0 * abs(uv.x) * mix(1.0, 0.35, doc);
    let dung = max(be, px_m);
    let mep = select(-1.0, 1.0, uv.x >= 0.0);
    let pw = p + s * (mep * dung * 0.5);
    ra.clip = u.nhin_chieu * vec4<f32>(pw, 1.0);
    ra.the_gioi = pw;
    ra.tang = tg;
    ra.uv = vec2<f32>(mep, doc);
    ra.t0 = t0;
    ra.t1 = t1;
    // sợi mảnh hơn 1 px: vẽ rộng 1 px, giữ cả sợi nếu số ngẫu nhiên theo MÃ SỢI < bề rộng thật / bề rộng vẽ (xác suất = độ phủ thật)
    ra.he_so = select(0.0, 1.0, (ma + 0.5) * (1.0 / 2048.0) < be / dung);
    return ra;
}

// Một vệt Kajiya-Kay: sin(T, H)^mu, tắt dần phía sau sợi.
fn vet_kk(t: vec3<f32>, h: vec3<f32>, mu: f32) -> f32 {
    let th = dot(t, h);
    let sin_th = sqrt(max(1.0 - th * th, 0.0));
    return smoothstep(-1.0, 0.0, th) * pow(sin_th, mu);
}

@fragment
fn fs_soi(v: VaoSoi) -> @location(0) vec4<f32> {
    let mep = v.uv.x;
    let a = clamp((1.0 - abs(mep)) * 4.0, 0.0, 1.0);
    if (a <= 0.0 || v.he_so <= 0.0) {
        discard;
    }
    let tg = normalize(v.tang);
    let e = huong_mat(v.the_gioi);
    // pháp tuyến "trụ tròn": mép dải nghiêng ra hai bên như mặt sợi tròn
    var nf = e - tg * dot(e, tg);
    nf = normalize(nf + vec3<f32>(0.0, 1e-6, 0.0));
    let s = normalize(cross(tg, nf));
    let n = normalize(s * mep + nf * sqrt(max(1.0 - mep * mep, 0.0)));
    let mau = v.t0.rgb;
    let mu1 = mix(400.0, 16.0, v.t0.w);
    let mu2 = mu1 * 0.5;
    let t1 = normalize(tg + n * v.t1.x);
    let t2 = normalize(tg + n * v.t1.y);
    var c = anh_troi(n) * mau;
    for (var i = 0u; i < so_den(); i = i + 1u) {
        let d = tia_den(i, v.the_gioi, n);
        let kk = sqrt(max(1.0 - dot(tg, d.l) * dot(tg, d.l), 0.0));
        let lam = max((dot(n, d.l) + 0.3) / 1.3, 0.0);
        let h = normalize(d.l + e);
        let vet = vec3<f32>(0.2 * vet_kk(t1, h, mu1)) + mau * (1.5 * vet_kk(t2, h, mu2));
        c = c + d.e * (mau * (0.5 * kk + 0.5 * lam) + vet * clamp(lam * 2.0 + 0.3, 0.0, 1.0));
    }
    // gốc sợi tối hơn ngọn (che khuất da đầu)
    c = c * mix(0.55, 1.0, smoothstep(0.0, 0.5, v.uv.y));
    return ra_man_a(c, a);
}
