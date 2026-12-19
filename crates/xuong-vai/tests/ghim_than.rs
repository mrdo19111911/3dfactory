//! VAI-3.1: ghim váy giả vào eo thân trụ giả; thân xoay 90° (và xoay ngẫu nhiên có hạt giống) → đỉnh ghim
//! đúng đích. Dữ liệu GIẢ.

use xuong_kieu::kieu::{bam_f32, Mat4, Quat, Vec3};
use xuong_pbd::ghim::giai_ghim;
use xuong_va_cham::gia::{XorShift, SEED};
use xuong_va_cham::kc_luoi::KcLuoi;
use xuong_vai::ghim_than::{cap_nhat_ghim, chon_ghim, co_vong_kin, thu_chon_ghim, truc_than};
use xuong_vai::gia::{self, TruGiai};
use xuong_vai::ke_tam::ds_canh;
use xuong_vai::kieu::Manh;

/// Ca người kiểm VAI-3.1 vòng 1 (hạt giống mới): váy 72 × 41 đỉnh, y 0,95–1,05; chỉ cung [g0, g0 + 60°] sát thân
/// (r 0,105), ngoài cung r tăng mượt tới 0,255; đỉnh nhiễu ±1 mm, chỉ số đỉnh bị xáo trộn.
fn vay_cung(seed: u64, g0: f32) -> Manh {
    let (nv, nt) = (72usize, 41usize);
    let mut r = XorShift::moi(seed);
    let mut dinh = Vec::new();
    for k in 0..nt {
        for j in 0..nv {
            let g = std::f32::consts::TAU * j as f32 / nv as f32;
            let lech = (g - g0).rem_euclid(std::f32::consts::TAU);
            let ngoai = (lech - 60f32.to_radians()).max(0.0).min((std::f32::consts::TAU - lech).max(0.0));
            let rr = 0.105 + 0.15 * (ngoai / 1.2).min(1.0) + r.khoang(-0.001, 0.001);
            dinh.push(Vec3::new(rr * g.sin(), 0.95 + 0.1 * k as f32 / (nt - 1) as f32, rr * g.cos()));
        }
    }
    let (_, mut tam) = gia::ong(0.1, 0.1, 0.0, 1.0, nv, nt);
    // Xáo chỉ số đỉnh (hoán vị Fisher–Yates có hạt giống).
    let mut hv: Vec<u32> = (0..dinh.len() as u32).collect();
    for i in (1..hv.len()).rev() {
        hv.swap(i, (r.khoang(0.0, 1.0) * (i + 1) as f32) as usize % (i + 1));
    }
    let mut d2 = vec![Vec3::ZERO; dinh.len()];
    hv.iter().enumerate().for_each(|(i, &h)| d2[h as usize] = dinh[i]);
    tam.iter_mut().for_each(|t| *t = t.map(|i| hv[i as usize]));
    Manh { ten: "vay_cung".into(), dinh: d2, tam, ..Default::default() }
}

#[test]
fn vay_chi_cung_60_do_bao_khong_kin_roi_ghim_vong_om_than() {
    let t = gia::than_tru();
    for (s, g0) in [(0x3131_77aa_u64, 0.0f32), (0x5150_0e1d, 2.0), (0x0bad_cafe, 4.4)] {
        let vay = vay_cung(s, g0);
        let canh = ds_canh(&vay.tam);
        // Chọn theo ngưỡng 0,01 (kc tới trụ r 0,1) = đúng các đỉnh trong cung.
        let chon: Vec<bool> = vay.dinh.iter().map(|p| (Vec3::new(p.x, 0.0, p.z).length() - 0.1).abs() <= 0.01).collect();
        assert!(chon.iter().filter(|&&c| c).count() > 400, "ca thử phải có nhiều chu trình nhỏ trong cung");
        let truc = truc_than(&t.dinh, &vay.dinh, &chon, 0.01).unwrap();
        assert!(!co_vong_kin(&vay.dinh, &canh, &chon, truc), "hạt {s:x}: cung 60° phải báo KHÔNG kín");
        let g = chon_ghim(&vay, &t.mac(), &TruGiai::than(), 0.01);
        let mut cg = vec![false; vay.dinh.len()];
        g.dinh.iter().for_each(|&i| cg[i as usize] = true);
        // Ghim cuối phải ôm thân: phủ đủ 72 góc (một vòng biên đầy đủ) và kiểm quấn độc lập qua trục Y.
        let truc_y = (Vec3::new(0.0, 1.0, 0.0), Vec3::Y);
        assert!(co_vong_kin(&vay.dinh, &canh, &cg, truc_y), "hạt {s:x}: ghim không ôm thân");
        let mut o = [false; 72];
        g.dinh.iter().for_each(|&i| {
            let p = vay.dinh[i as usize];
            o[((p.x.atan2(p.z).rem_euclid(std::f32::consts::TAU) / std::f32::consts::TAU * 72.0).round() as usize) % 72] = true;
        });
        assert!(o.iter().all(|&x| x), "hạt {s:x}: góc phủ chưa đủ 360°");
        println!("hạt {s:x}: {} đỉnh ghim, ôm thân", g.dinh.len());
    }
}

#[test]
fn chu_trinh_tu_giac_nho_khong_tinh_la_vong() {
    // Một tứ giác (chu trình đồ thị) không ôm trục → false; vòng 8 đỉnh quanh trục → true.
    let q = [Vec3::new(0.1, 0.0, 0.0), Vec3::new(0.11, 0.0, 0.0), Vec3::new(0.11, 0.01, 0.0), Vec3::new(0.1, 0.01, 0.0)];
    let canh = [(0, 1), (1, 2), (2, 3), (0, 3)];
    assert!(!co_vong_kin(&q, &canh, &[true; 4], (Vec3::ZERO, Vec3::Y)));
    let v: Vec<Vec3> = (0..8).map(|k| { let g = k as f32 * 0.785; Vec3::new(g.sin(), 0.0, g.cos()) }).collect();
    let c: Vec<(u32, u32)> = (0..8u32).map(|k| (k.min((k + 1) % 8), k.max((k + 1) % 8))).collect();
    assert!(co_vong_kin(&v, &c, &[true; 8], (Vec3::ZERO, Vec3::Y)));
    assert!(!co_vong_kin(&v, &c[..7], &[true; 8], (Vec3::ZERO, Vec3::Y)), "cung hở 315° không phải vòng");
}

/// Vòng eo của `vay_non()`: vòng k = 16 → đỉnh 512..544.
const EO: std::ops::Range<u32> = 512..544;

#[test]
fn chon_dung_vong_eo_kin() {
    let (t, vay) = (gia::than_tru(), gia::vay_non());
    let g = chon_ghim(&vay, &t.mac(), &TruGiai::than(), 0.01);
    println!("ghim: {} đỉnh ({:?}..)", g.dinh.len(), g.dinh.first());
    assert_eq!(g.dinh, EO.collect::<Vec<_>>());
    let mut chon = vec![false; vay.dinh.len()];
    g.dinh.iter().for_each(|&i| chon[i as usize] = true);
    let truc = truc_than(&t.dinh, &vay.dinh, &chon, 0.01).unwrap();
    assert!(truc.1.y.abs() > 0.999, "trục thân giả phải dọc Y: {:?}", truc);
    assert!(co_vong_kin(&vay.dinh, &ds_canh(&vay.tam), &chon, truc));
    // Ngưỡng 0 → không đỉnh nào → lấy vòng biên gần thân nhất = vẫn đúng vòng eo.
    let g0 = chon_ghim(&vay, &t.mac(), &TruGiai::than(), 0.0);
    assert_eq!(g0.dinh, EO.collect::<Vec<_>>());
}

/// Ghim cứng vào thân biến đổi cứng `m`: trả (lệch đích−vị trí đúng max, lệch đỉnh sau giải ghim max).
fn lech_khi_bien_doi(m: Mat4) -> (f32, f32, u64) {
    let (t, vay) = (gia::than_tru(), gia::vay_non());
    let kc = KcLuoi::moi(&t.dinh, &t.tam);
    let g = chon_ghim(&vay, &t.mac(), &kc, 0.01);
    let than_moi: Vec<Vec3> = t.dinh.iter().map(|&p| m.transform_point3(p)).collect();
    let ghim = cap_nhat_ghim(&g, &than_moi, &t.tam, 0.0);
    let mut x = vay.dinh.clone();
    let w = vec![1.0f32; x.len()];
    let (mut lech_dich, mut lech_x) = (0.0f32, 0.0f32);
    for gh in &ghim {
        let dung = m.transform_point3(vay.dinh[gh.dinh as usize]);
        lech_dich = lech_dich.max((gh.dich - dung).length());
        let mut l = 0.0;
        assert!(giai_ghim(&mut x, &w, gh, &mut l, 1.0 / 240.0));
        lech_x = lech_x.max((x[gh.dinh as usize] - gh.dich).length());
    }
    let bit: Vec<f32> = ghim.iter().flat_map(|g| g.dich.to_array()).collect();
    (lech_dich, lech_x, bam_f32(&bit))
}

#[test]
fn than_xoay_90_do_lech_dich_0() {
    for (ten, q) in [("x", Quat::from_rotation_x(1.5707964)), ("y", Quat::from_rotation_y(1.5707964)), ("z", Quat::from_rotation_z(1.5707964))] {
        let m = Mat4::from_rotation_translation(q, Vec3::new(0.1, -0.2, 0.3));
        let (d, x, _) = lech_khi_bien_doi(m);
        println!("xoay 90° quanh {ten}: đích lệch vị trí đúng {:.2e} m; đỉnh ghim lệch đích {x}", d);
        assert_eq!(x, 0.0);
        assert!(d < 1e-5);
    }
}

#[test]
fn xoay_ngau_nhien_hat_giong_lap_lai_bit() {
    let mut r = XorShift::moi(SEED);
    for _ in 0..8 {
        let truc = r.vec3(Vec3::splat(-1.0), Vec3::splat(1.0)).normalize_or(Vec3::Y);
        let m = Mat4::from_rotation_translation(Quat::from_axis_angle(truc, r.khoang(-3.1, 3.1)), r.vec3(Vec3::splat(-0.5), Vec3::splat(0.5)));
        let (d, x, b1) = lech_khi_bien_doi(m);
        let (_, _, b2) = lech_khi_bien_doi(m);
        assert_eq!(b1, b2, "không lặp lại bit");
        assert_eq!(x, 0.0);
        assert!(d < 2e-5, "lệch {d}");
    }
}

#[test]
fn dau_vao_hong_tra_loi() {
    let (t, mut vay) = (gia::than_tru(), gia::vay_non());
    vay.dinh[5].y = f32::NAN;
    assert!(thu_chon_ghim(&vay, &t.mac(), &TruGiai::than(), 0.01).is_err());
    let g = chon_ghim(&gia::vay_non(), &t.mac(), &TruGiai::than(), 0.01);
    let mut hong = t.dinh.clone();
    hong.iter_mut().for_each(|p| p.x = f32::NAN);
    let gh = cap_nhat_ghim(&g, &hong, &t.tam, 0.0);
    assert!(gh.iter().all(|g| !g.dich.is_finite()), "đích phải lộ NaN, không che");
}
