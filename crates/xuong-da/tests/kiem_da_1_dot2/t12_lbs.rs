//! DA-1.2 (LBS).
use super::chung::*;
use glam::{DMat4, DVec3, Mat4, Quat, Vec3};
use std::time::Instant;
use xuong_da::kieu::*;
use xuong_da::lbs::{gan_tu_the, BoDemLbs};
use xuong_kieu::kieu::{Hinh, LopXuong, Trs, TuThe, Xuong};

#[test]
fn t12_dap_an_antonia() {
    let (dinh, _, da, ten, ma) = antonia();
    assert_eq!((dinh.len(), ten.len()), (36_030, 17));
    let (mut mx, mut rm, mut mx_f64, mut mx_xem) = (0f64, 0f64, 0f64, 0f64);
    for (t, m) in ten.iter().zip(&ma) {
        let g = xuong_vang::nap::nap("da", &format!("lbs_antonia_{t}")).unwrap().expect("thiếu tư thế");
        let f = g.f64(&format!("ra.dinh.{t}")).unwrap();
        let vang: Vec<DVec3> = f.chunks_exact(3).map(|c| DVec3::new(c[0], c[1], c[2])).collect();
        let mut g = GanLbs::default();
        g.chuan_bi(&NhanVat { dinh: dinh.clone(), da: Some(da.clone()), ..Default::default() });
        let mut ra = vec![Vec3::NAN; dinh.len()];
        g.gan(m, &dinh, &mut ra);
        let d: Vec<f64> = ra.iter().zip(&vang).map(|(p, q)| (p.as_dvec3() - *q).length()).collect();
        mx = mx.max(d.iter().cloned().fold(0.0, f64::max));
        rm = rm.max((d.iter().map(|x| x * x).sum::<f64>() / d.len() as f64).sqrt());
        mx_f64 = mx_f64.max(lech64(&ra, &lbs64(&da, m, &dinh)));
        assert_eq!(bits(&ra), bits(&xem_gan(&da, m, &dinh)), "{t}: khác bit bản xem cũ (tự chép)");
        mx_xem = mx_xem.max(lech(&ra, &xem_gan(&da, m, &dinh)));
    }
    println!("T12 Antonia 17 tư thế: max {mx:.3e} m, RMS lớn nhất {rm:.3e} m, lệch f64 tự tính {mx_f64:.3e}, lệch bản xem {mx_xem:.1e}");
    assert!(mx <= 2e-5 && rm <= 5e-6);
}
#[test]
fn t12_trung_bit_xem_cu_ngau_nhien() {
    let mut r = R(7);
    let (dinh, _, mut da, _) = { let (d, t, a) = luoi(5000, 40, 8, &mut r); (d, t, a, 0) };
    let ma = mats(40, &mut r);
    // chèn hàng rỗng: đỉnh 3 và 4 rỗng
    let rong = |da: &mut Da, i: usize| { let (a, b) = (da.con_tro[i] as usize, da.con_tro[i + 1] as usize); da.trong_so[a..b].fill(0.0); };
    rong(&mut da, 3);
    assert_eq!(bits(&gan_lbs(&da, &ma, &dinh)), bits(&xem_gan(&da, &ma, &dinh)));
}
#[test]
fn t12_tinh_chat_toan() {
    let mut r = R(11);
    // (a) 1 xương/đỉnh = biến đổi cứng R·p + t (f64)
    let (dinh, _, da) = luoi(3000, 6, 1, &mut r);
    let cung: Vec<DMat4> = (0..6).map(|_| r.cung()).collect();
    let ma: Vec<Mat4> = cung.iter().map(|m| m.as_mat4()).collect();
    let ex: Vec<DVec3> = (0..dinh.len()).map(|i| cung[da.hang(i).0[0] as usize].transform_point3(dinh[i].as_dvec3())).collect();
    let l = lech64(&gan_lbs(&da, &ma, &dinh), &ex);
    println!("T12 biến đổi cứng 1 xương: {l:.3e} m");
    assert!(l <= 1e-6);
    // (b) mọi xương cùng ma trận, Σw = 1 → M·p
    let (dinh, _, da) = luoi(3000, 5, 5, &mut r);
    let m = r.cung();
    let l = lech64(&gan_lbs(&da, &vec![m.as_mat4(); 5], &dinh), &dinh.iter().map(|p| m.transform_point3(p.as_dvec3())).collect::<Vec<_>>());
    println!("T12 cùng ma trận: {l:.3e} m");
    assert!(l <= 1e-6);
    // (c) trộn thật vs f64 Σ w·M·p
    let (dinh, _, da) = luoi(3000, 8, 4, &mut r);
    let ma = mats(8, &mut r);
    let l = lech64(&gan_lbs(&da, &ma, &dinh), &lbs64(&da, &ma, &dinh));
    println!("T12 trộn 1–4 xương vs f64: {l:.3e} m");
    assert!(l <= 1e-6);
    // (d) hàng rỗng / xương ngoài / vượt số hàng giữ nguyên; xương ngoài lẫn xương trong thì bỏ xương ngoài
    let da = Da { con_tro: vec![0, 0, 1, 3], xuong: vec![9, 9, 0], trong_so: vec![1.0, 0.5, 0.5] };
    let d = [Vec3::ONE, Vec3::X, Vec3::Y, Vec3::Z];
    let o = gan_lbs(&da, &[Mat4::from_translation(Vec3::X)], &d);
    assert_eq!((o[0], o[1], o[3]), (Vec3::ONE, Vec3::X, Vec3::Z));
    assert!((o[2] - Vec3::new(0.5, 0.5, 0.0)).length() < 1e-6, "{:?}", o[2]); // 0,5·(Y+X) + 0 (xương 9 bị bỏ, không chia lại)
}
fn chuoi_gia(r: &mut R) -> (NhanVat, Vec<DMat4>) {
    let w: Vec<DMat4> = (0..3).map(|_| r.cung()).collect();
    let xs = w.iter().enumerate().map(|(i, m)| Xuong { ten: format!("x{i}"), cha: i.checked_sub(1), nghi: m.as_mat4(), dai: 0.1, lop: LopXuong::Chinh }).collect();
    let (dinh, tam, da) = luoi(300, 3, 3, r);
    let h = |c: Vec<u32>, r: &mut R| Hinh { ten: "h".into(), delta: c.iter().map(|_| r.v() * 0.1).collect(), chi_so: c };
    let hinh = vec![h(vec![0, 5, 9999, 100], r), h(vec![1, 2], r)];
    (NhanVat { dinh, tam, da: Some(da), hinh, khung: BoKhung::moi(xs, vec![]).unwrap(), ..Default::default() }, w)
}
#[test]
fn t12_gan_tu_the_day_du() {
    let mut r = R(21);
    let (nv, _) = chuoi_gia(&mut r);
    let nghi: Vec<DMat4> = nv.khung.xuong.iter().map(|x| x.nghi.as_dmat4()).collect();
    let rest = xuong_kieu::kieu::nghi_cuc_bo(&nv.khung);
    let trs = |i: usize| Trs { t: rest[i].t + r_vec(i), r: rest[i].r * Quat::from_rotation_z(0.3 * (i + 1) as f32), s: Vec3::ONE };
    fn r_vec(i: usize) -> Vec3 { Vec3::new(0.05 * i as f32, -0.02, 0.03) }
    let tt = TuThe { cuc_bo: vec![trs(0), trs(1)], hinh: vec![0.7, 0.0] }; // thiếu xương 2 → lấy nghỉ; hình thứ 2 = 0
    let (mut bd, mut ra) = (BoDemLbs::default(), Vec::new());
    gan_tu_the(&nv, &tt, &mut bd, &mut ra);
    // đáp số f64 tự tính
    let loc = |i: usize| { let t = trs(i); DMat4::from_scale_rotation_translation(t.s.as_dvec3(), t.r.as_dquat(), t.t.as_dvec3()) };
    let w0 = loc(0);
    let w1 = w0 * loc(1);
    let w2 = w1 * nghi[1].inverse() * nghi[2];
    let m: Vec<Mat4> = [w0, w1, w2].iter().zip(&nghi).map(|(w, n)| (*w * n.inverse()).as_mat4()).collect();
    let mut d = nv.dinh.clone();
    for (&i, &dl) in nv.hinh[0].chi_so.iter().zip(&nv.hinh[0].delta) { if let Some(p) = d.get_mut(i as usize) { *p += dl * 0.7; } }
    let l = lech64(&ra, &lbs64(nv.da.as_ref().unwrap(), &m, &d));
    println!("T12 gan_tu_the (nút gạt + FK + da) vs f64 tự tính: {l:.3e} m");
    assert!(l <= 2e-6 && ra.len() == nv.dinh.len());
    // không da → chỉ nút gạt
    let mut kd = nv.clone(); kd.da = None;
    gan_tu_the(&kd, &tt, &mut bd, &mut ra);
    assert_eq!(bits(&ra), bits(&d));
}
#[test]
#[ignore = "đo tốc độ LBS, chạy tay: --release -- --ignored --nocapture"]
fn t12_toc_do() {
    let (dinh, _, da, _, ma) = antonia();
    let mut ra = vec![Vec3::ZERO; dinh.len()];
    lbs_csr(&da, &ma[0], &dinh, &mut ra);
    let t = Instant::now();
    for k in 0..3000 { lbs_csr(&da, &ma[k % 17], &dinh, &mut ra); }
    let ms = t.elapsed().as_secs_f64() * 1e3 / 3000.0;
    println!("T12 tốc độ: LBS Antonia 36 030 đỉnh, 1 luồng: {ms:.4} ms/khung (ngưỡng 2 ms)");
    assert!(ms <= 2.0);
}
