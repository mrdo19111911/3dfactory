//! Kiểm ĐỘC LẬP XEM-6.1 (agent kiểm, không phải tác giả). Chạy: cargo test -p xuong-ve --test kiem_xem_6_1 -- --nocapture
//! Đáp án tự tính: nhân tay `MayQuay::nhin_chieu()` (đổi sang f64) ra NDC → px; chọn đoạn vét cạn; tia–tam giác f64.
use glam::{DVec2, DVec3, Vec2, Vec3};
use xuong_ve::kieu::{doan_gan_nhat, tia, tia_tam_giac, Doan, MayQuay, Tia};
/// xorshift64 hạt cố định (khác hạt của tác giả).
struct Xs(u64);
impl Xs {
    fn f(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 }
    fn k(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.f() }
}
/// Máy ngẫu nhiên + vùng lệch gốc. `khop` → ti_le = rộng/cao; không thì ti_le lệch (vẫn phải nhất quán).
fn may_ngau(r: &mut Xs, khop: bool) -> (MayQuay, [u32; 4]) {
    let mut m = MayQuay::default();
    (m.huong, m.nghieng) = (r.k(0.0, 6.28) as f32, r.k(-1.45, 1.45) as f32);
    (m.tam, m.khoang_cach) = (Vec3::new(r.k(-20.0, 20.0) as f32, r.k(-5.0, 5.0) as f32, r.k(-20.0, 20.0) as f32), r.k(0.3, 25.0) as f32);
    let v = [r.k(0.0, 700.0) as u32, r.k(0.0, 300.0) as u32, r.k(200.0, 2000.0) as u32, r.k(150.0, 1400.0) as u32];
    m.ti_le = if khop { v[2] as f32 / v[3] as f32 } else { r.k(0.5, 3.0) as f32 };
    (m, v)
}
/// Chiếu tay f64, không cắt: (px, w clip).
fn chieu_tho(m: &MayQuay, p: DVec3, v: [u32; 4]) -> (DVec2, f64) {
    let c = m.nhin_chieu().as_dmat4() * p.extend(1.0); // nhân tay ra clip, chia w → NDC
    let (x, y) = (c.x / c.w, c.y / c.w);
    (DVec2::new(v[0] as f64 + (x + 1.0) * 0.5 * v[2] as f64, v[1] as f64 + (1.0 - y) * 0.5 * v[3] as f64), c.w)
}
fn chieu(m: &MayQuay, p: DVec3, v: [u32; 4]) -> Option<(DVec2, f64)> { Some(chieu_tho(m, p, v)).filter(|x| x.1 >= m.gan_xa().0 as f64) }
/// Điểm trước máy, độ sâu [1,5·near, 0,9·far], lệch ngang/dọc ±`mo` lần nửa khung.
fn diem_truoc(m: &MayQuay, r: &mut Xs, mo: f64) -> DVec3 {
    let ((ph, le, lu), (g, x)) = (m.truc(), m.gan_xa());
    let z = r.k(g as f64 * 1.5, x as f64 * 0.9); let t = (35f64.to_radians() * 0.5).tan() * z; // góc nhìn dọc 35° theo đặc tả
    m.mat().as_dvec3() - lu.as_dvec3() * z + ph.as_dvec3() * (r.k(-mo, mo) * t * m.ti_le as f64) + le.as_dvec3() * (r.k(-mo, mo) * t)
}
#[test]
fn k1_giua_k2_khu_hoi_goc() {
    let mut r = Xs(0x61c0_ffee_0451_9e37);
    let (mut l1, mut l2, mut l3, mut n) = (0f64, 0f64, 0f64, 0);
    for i in 0..40 {
        let (m, v) = may_ngau(&mut r, i % 4 != 3);
        let giua = Vec2::new(v[0] as f32 + v[2] as f32 * 0.5, v[1] as f32 + v[3] as f32 * 0.5);
        l1 = l1.max((tia(&m, giua, v).huong.as_dvec3() - (m.tam.as_dvec3() - m.mat().as_dvec3()).normalize()).length());
        for _ in 0..50 {
            let p = diem_truoc(&m, &mut r, 1.0); let t = tia(&m, chieu(&m, p, v).unwrap().0.as_vec2(), v);
            assert!((t.huong.length() - 1.0).abs() < 1e-5);
            (l2, n) = (l2.max((p - t.goc.as_dvec3()).cross(t.huong.as_dvec3().normalize()).length()), n + 1);
        }
        for (cx, cy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            let goc = DVec2::new((v[0] + cx * v[2]) as f64, (v[1] + cy * v[3]) as f64);
            let t = tia(&m, goc.as_vec2(), v); // tia qua góc phải chiếu ngược ra đúng góc
            l3 = l3.max((chieu(&m, t.goc.as_dvec3() + t.huong.as_dvec3() * m.khoang_cach as f64, v).unwrap().0 - goc).length());
        }
    }
    println!("K1 giữa: lệch max {l1:e}; K2 khứ hồi {n} điểm: max {l2:e} m; 4 góc × 40 máy: lệch max {l3:e} px");
    assert!(l1 < 1e-5 && l2 <= 1e-3 && l3 <= 0.01);
}
/// Vét cạn 1 đoạn: (px nhỏ nhất, w ở đó), chỉ phần w ≥ near. 600 mẫu + tinh chỉnh vàng quanh mẫu tốt nhất.
fn vet(m: &MayQuay, d: &Doan, chuot: DVec2, v: [u32; 4]) -> Option<(f64, f64)> {
    let (a, b) = (d.0.as_dvec3(), d.1.as_dvec3());
    let f = |s: f64| chieu(m, a + (b - a) * s, v).map(|(p, w)| ((p - chuot).length(), w));
    let kc = |s: f64| f(s).map_or(f64::INFINITY, |x| x.0);
    const N: usize = 600;
    let i = (0..=N).filter(|&i| kc(i as f64 / N as f64).is_finite()).min_by(|&x, &y| kc(x as f64 / N as f64).total_cmp(&kc(y as f64 / N as f64)))?;
    let (mut lo, mut hi) = (i.saturating_sub(1) as f64 / N as f64, (i + 1).min(N) as f64 / N as f64);
    for _ in 0..80 { let (x1, x2) = (lo + (hi - lo) * 0.382, lo + (hi - lo) * 0.618); if kc(x1) < kc(x2) { hi = x2 } else { lo = x1 } }
    f([(lo + hi) * 0.5, i as f64 / N as f64].into_iter().min_by(|a, b| kc(*a).total_cmp(&kc(*b))).unwrap())
}
/// Đáp án mong đợi theo luật hoà trong doc `chon.rs` (HOA_PX = 1): Err(lý do) nếu ca mơ hồ (sát biên số học).
fn mong(m: &MayQuay, ds: &[Doan], chuot: DVec2, nguong: f64, v: [u32; 4]) -> Result<Option<usize>, &'static str> {
    let x: Vec<_> = ds.iter().map(|d| vet(m, d, chuot, v)).collect();
    let kmin = x.iter().flatten().map(|a| a.0).fold(f64::INFINITY, f64::min);
    if (kmin - nguong).abs() < 0.02 { return Err("sát ngưỡng") } else if kmin > nguong { return Ok(None) }
    let han = (kmin + 1.0).min(nguong);
    if x.iter().flatten().any(|a| (a.0 - han).abs() < 0.02) { return Err("sát biên hoà 1 px"); }
    let mut ung: Vec<(f64, usize)> = x.iter().enumerate().filter_map(|(i, a)| a.filter(|a| a.0 <= han).map(|a| (a.1, i))).collect();
    ung.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    if ung.len() > 1 && (ung[1].0 - ung[0].0).abs() < 1e-4 * ung[0].0 { return Err("hoà độ sâu"); }
    Ok(Some(ung[0].1))
}
fn doan_ngau(m: &MayQuay, r: &mut Xs, n: usize) -> Vec<Doan> { (0..n).map(|_| (diem_truoc(m, r, 1.1).as_vec3(), diem_truoc(m, r, 1.1).as_vec3(), [1.0; 3])).collect() }
#[test]
fn k3_chon_doan() {
    let mut r = Xs(0x0bad_5eed_7e57_0061);
    let ((mut dung, mut lan, mut trung_dich, mut ngau_khop, mut ngau_none, mut ngau_tong), mut mo_ho) = ((0, 0, 0, 0, 0, 0), vec![]);
    while lan < 100 {
        let (m, v) = may_ngau(&mut r, true);
        let (ds, dich) = (doan_ngau(&m, &mut r, 50), (r.f() * 50.0) as usize);
        // bấm ngẫu nhiên vào 5 đoạn đầu (thường xa mọi đoạn → None)
        let c = DVec2::new(r.k(v[0] as f64, (v[0] + v[2]) as f64), r.k(v[1] as f64, (v[1] + v[3]) as f64));
        if let Ok(k) = mong(&m, &ds[..5], c, 6.0, v) {
            (ngau_none, ngau_tong) = (ngau_none + k.is_none() as usize, ngau_tong + 1);
            ngau_khop += (doan_gan_nhat(&tia(&m, c.as_vec2(), v), &ds[..5], 6.0, &m, v) == k) as usize;
        }
        let chuot = chieu(&m, (ds[dich].0.as_dvec3() + ds[dich].1.as_dvec3()) * 0.5, v).unwrap().0;
        let Ok(k) = mong(&m, &ds, chuot, 6.0, v).map_err(|e| mo_ho.push(e)) else { continue };
        (lan, trung_dich) = (lan + 1, trung_dich + (k == Some(dich)) as usize);
        let tt = doan_gan_nhat(&tia(&m, chuot.as_vec2(), v), &ds, 6.0, &m, v);
        if tt == k { dung += 1 } else { println!("K3 lệch: mong {k:?}, được {tt:?}") }
    }
    println!("K3: đúng {dung}/100 (mong == đích {trung_dich}); mơ hồ loại {} {:?}; bấm ngẫu nhiên khớp {ngau_khop}/{ngau_tong} (None {ngau_none})", mo_ho.len(), mo_ho);
    assert!(dung == 100 && ngau_khop == ngau_tong);
}
#[test]
fn k3_sau_lung_va_cat_mat_phang() {
    let mut r = Xs(0x5a17_b0b0_6106_d00d);
    let (mut sai_sau, mut cat_dung, mut cat_none, mut cat_none_dung) = (0, 0, 0, 0);
    for _ in 0..100 {
        let (m, v) = may_ngau(&mut r, true);
        let (mat, mut ds) = (m.mat().as_dvec3(), doan_ngau(&m, &mut r, 25));
        let phan: Vec<Doan> = ds.iter().map(|d| ((2.0 * mat - d.0.as_dvec3()).as_vec3(), (2.0 * mat - d.1.as_dvec3()).as_vec3(), d.2)).collect();
        ds.extend(phan.iter().copied());
        let i = (r.f() * 50.0) as usize; // bấm vào ảnh của đoạn trước hoặc ảnh ẢO (chiếu không cắt) của đoạn phản chiếu
        let chuot = chieu_tho(&m, (ds[i].0.as_dvec3() + ds[i].1.as_dvec3()) * 0.5, v).0;
        let t = tia(&m, chuot.as_vec2(), v);
        sai_sau += doan_gan_nhat(&t, &ds, 6.0, &m, v).is_some_and(|k| k >= 25) as usize + doan_gan_nhat(&t, &phan, 1e6, &m, v).is_some() as usize;
        // đoạn cắt qua mặt phẳng máy: A trước, B sau lưng
        let (a, b) = (diem_truoc(&m, &mut r, 0.8), 2.0 * mat - diem_truoc(&m, &mut r, 0.8));
        let d: Doan = (a.as_vec3(), b.as_vec3(), [1.0; 3]);
        let (wa, wb) = (chieu_tho(&m, a, v).1, chieu_tho(&m, b, v).1);
        let c = chieu(&m, a + (b - a) * (0.25 * wa / (wa - wb)), v).unwrap().0;
        cat_dung += (doan_gan_nhat(&tia(&m, c.as_vec2(), v), &[d], 3.0, &m, v) == Some(0)) as usize;
        let cb = chieu_tho(&m, b, v).0;
        if mong(&m, &[d], cb, 3.0, v) == Ok(None) {
            (cat_none, cat_none_dung) = (cat_none + 1, cat_none_dung + doan_gan_nhat(&tia(&m, cb.as_vec2(), v), &[d], 3.0, &m, v).is_none() as usize);
        }
    }
    println!("K3 sau lưng: chọn nhầm {sai_sau}/200; cắt mặt phẳng: phần trước chọn được {cat_dung}/100, bấm ảnh ảo đầu sau → None {cat_none_dung}/{cat_none}");
    assert!(sai_sau == 0 && cat_dung == 100 && cat_none_dung == cat_none);
}
/// Tia–tam giác độc lập f64 (mặt phẳng + toạ độ trọng tâm): (gần nhất chắc chắn, gần nhất kể cả sát mép ±1e-5).
fn tg_doc_lap(o: DVec3, d: DVec3, dinh: &[Vec3], tam: &[[u32; 3]]) -> (Option<(usize, f64)>, Option<(usize, f64)>, Vec<(usize, f64)>) {
    let (mut chac, mut long, mut ds) = (None::<(usize, f64)>, None::<(usize, f64)>, vec![]);
    for (i, tg) in tam.iter().enumerate() {
        let [a, b, c] = tg.map(|k| dinh[k as usize].as_dvec3());
        let (n, mau) = ((b - a).cross(c - a), (b - a).cross(c - a).dot(d));
        if n.length() < 1e-12 || mau.abs() < 1e-9 * n.length() { continue; }
        let t = n.dot(a - o) / mau;
        let (p, n2) = (o + d * t, n.length_squared());
        let (wa, wb) = (n.dot((c - b).cross(p - b)) / n2, n.dot((a - c).cross(p - c)) / n2);
        let mn = wa.min(wb).min(1.0 - wa - wb);
        if t <= 1e-9 || mn < -1e-5 { continue; } // trượt hẳn hoặc ở sau gốc tia
        ds.push((i, t)); if long.map_or(true, |x| t < x.1) { long = Some((i, t)); }
        if mn > 1e-5 && chac.map_or(true, |x: (usize, f64)| t < x.1) { chac = Some((i, t)); }
    }
    (chac, long, ds)
}
#[test]
fn k4_tia_tam_giac() {
    let mut r = Xs(0x7a1a_6e00_0614_2bad);
    let (mut dinh, mut tam) = (vec![], vec![]);
    for i in 0..210u32 {
        let c = DVec3::new(r.k(-1.0, 1.0), r.k(-1.0, 1.0), r.k(-1.0, 1.0));
        let mut q = || c + DVec3::new(r.k(-0.2, 0.2), r.k(-0.2, 0.2), r.k(-0.2, 0.2));
        let (a, b) = (q(), q());
        let c3 = if i % 21 == 0 { a * 0.3 + b * 0.7 } else { q() }; // 10 tam giác suy biến (thẳng hàng)
        dinh.extend([a, b, c3].map(|x| x.as_vec3()));
        tam.push([3 * i, 3 * i + 1, 3 * i + 2]);
    }
    let (mut khop, mut mo_ho, mut trung, mut none) = (0, 0, 0, 0);
    for j in 0..2000 {
        let o = DVec3::new(r.k(-1.0, 1.0), r.k(-1.0, 1.0), r.k(-1.0, 1.0)) * if j % 2 == 0 { 4.0 } else { 1.0 }; // nửa gốc trong lưới
        let d = (DVec3::new(r.k(-1.2, 1.2), r.k(-1.2, 1.2), r.k(-1.2, 1.2)) - o).normalize();
        let t = Tia { goc: o.as_vec3(), huong: d.as_vec3() };
        let ((chac, long, ds), kq) = (tg_doc_lap(t.goc.as_dvec3(), t.huong.as_dvec3().normalize(), &dinh, &tam), tia_tam_giac(&t, &dinh, &tam));
        let ok = match kq { None => chac.is_none(), // Some: phải là tam giác trúng thật, t khớp, không có tam giác chắc chắn nào gần hơn
            Some((i, k)) => ds.iter().any(|&(x, tx)| x == i && (tx - k as f64).abs() <= 1e-4) && chac.map_or(true, |c| k as f64 <= c.1 + 1e-4) };
        let chinh_xac = match (kq, long) { (None, None) => true, (Some((i, k)), Some((li, lt))) => i == li || (k as f64 - lt).abs() <= 1e-4, _ => false };
        (khop, mo_ho, trung, none) = (khop + (ok && chinh_xac) as usize, mo_ho + (ok && !chinh_xac) as usize, trung + kq.is_some() as usize, none + kq.is_none() as usize);
        assert!(ok, "tia {j}: được {kq:?}, chắc {chac:?}, lỏng {long:?}");
    }
    println!("K4: 2000 tia × {} tam giác: khớp hẳn {khop}, mơ hồ sát mép {mo_ho}, trúng {trung}, None {none}", tam.len());
    assert_eq!(khop + mo_ho, 2000);
}
#[test]
fn k5_ca_hong_khong_panic() {
    let (m, mut hong) = (MayQuay::default(), MayQuay::default());
    hong.khoang_cach = f32::NAN;
    let (d, dn): (Doan, Doan) = ((Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.2, 1.1, 0.0), [1.0; 3]), (Vec3::NAN, Vec3::INFINITY, [1.0; 3]));
    let px = [Vec2::new(500.0, 300.0), Vec2::NAN, Vec2::INFINITY, Vec2::new(-1e30, 1e30)];
    let vung = [[0, 0, 0, 600], [0, 0, 800, 0], [0, 0, 0, 0], [10, 10, 800, 600], [u32::MAX, u32::MAX, u32::MAX, u32::MAX]];
    for may in [&m, &hong] {
        for &p in &px {
            for &v in &vung {
                let t = tia(may, p, v);
                let hong_vao = v[2] == 0 || v[3] == 0 || !p.is_finite();
                assert!(may != &m || !hong_vao || (t.huong + m.truc().2).length() < 1e-6, "vùng rỗng/px hỏng phải ra tia giữa");
                for ng in [-1.0, f32::NAN, f32::INFINITY, 0.0, 10.0] { let _ = (doan_gan_nhat(&t, &[d, dn], ng, may, v), doan_gan_nhat(&t, &[], ng, may, v)); }
                assert_eq!((doan_gan_nhat(&t, &[d], -1.0, may, v), doan_gan_nhat(&t, &[d], f32::NAN, may, v)), (None, None));
            }
        }
    }
    let t = Tia { goc: Vec3::new(0.0, 0.0, 5.0), huong: Vec3::NEG_Z };
    let dinh = [Vec3::new(-1.0, -1.0, 0.0), Vec3::new(1.0, -1.0, 0.0), Vec3::new(0.0, 1.0, 0.0), Vec3::NAN];
    assert_eq!((tia_tam_giac(&t, &[], &[]), tia_tam_giac(&t, &dinh, &[]), tia_tam_giac(&t, &dinh, &[[0, 1, 99], [0, 0, 0], [0, 1, 3], [u32::MAX, 0, 1]])), (None, None, None));
    let (tn, t0) = (Tia { goc: Vec3::NAN, huong: Vec3::NEG_Z }, Tia { goc: t.goc, huong: Vec3::ZERO }); // gốc NaN, hướng 0
    assert_eq!((tia_tam_giac(&tn, &dinh, &[[0, 1, 2]]), tia_tam_giac(&t0, &dinh, &[[0, 1, 2]])), (None, None));
    assert!(matches!(tia_tam_giac(&t, &dinh, &[[0, 1, 99], [0, 1, 2]]), Some((1, k)) if (k - 5.0).abs() < 1e-5));
    println!("K5: không panic với vùng 0, px NaN/vô cực, đoạn NaN, máy NaN, ngưỡng âm/NaN/vô cực, chỉ số lạ, tam giác suy biến");
}
