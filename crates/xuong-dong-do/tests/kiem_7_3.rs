//! Kiểm độc lập DONG-7.3 (agent kiểm): `do_doi_xung` (clip đối xứng giả → 0; lệch 5 mm → 5 ± 0,01; lệch hướng 2° → 2 ± 0,01°; pha 0,5, đi tới),
//! `do_gioi_han`/`ds_vuot` (vượt 10° → đúng xương, khung, độ), `sai_so_diem`. Clip tự dựng bằng xoay quanh trục x (giao hoán với phản chiếu).
use xuong_dong::gia::{khung_gia, tinh_tien_tu_doi_tg_nghi};
use xuong_dong::gioi_han::truc_khop;
use xuong_dong::gioi_han_bang::bang_gioi_han;
use xuong_dong::huong::{q_sang_f, xoay_nghi};
use xuong_dong::xoay_tg::{dat_delta, the_gioi_d};
use xuong_dong_do::doi_xung::do_doi_xung;
use xuong_dong_do::gioi_han_do::{do_gioi_han, ds_vuot};
use xuong_dong_do::kieu::*;
use xuong_dong_do::sai_so_ik::sai_so_diem;

fn x_(k: &BoKhung, t: TenVrm) -> usize {
    k.vrm_xuong(t).unwrap()
}
/// Tay trái/phải vung quanh trục x góc a(f) = 0,5·sin(2π(f + pha·F)/F) (thế giới), chân đứng yên.
fn clip_vung(k: &BoKhung, f: usize, pha_phai: f64) -> ChuyenDong {
    let mut cd = ChuyenDong::nghi(k, f, 30.0, "vung");
    for fr in 0..f {
        for (t, ph) in [(TenVrm::LeftUpperArm, 0.0), (TenVrm::RightUpperArm, pha_phai), (TenVrm::LeftUpperLeg, 0.0), (TenVrm::RightUpperLeg, pha_phai)] {
            let g = 0.5 * (std::f64::consts::TAU * (fr as f64 + ph * f as f64) / f as f64).sin();
            dat_delta(k, &mut cd, fr, x_(k, t), M3::from_rotation_x(g));
        }
    }
    cd
}

#[test]
fn doi_xung_gia_0_lech_5mm_va_huong() {
    for (hat, ngon) in [(0u64, true), (3, false)] {
        let k = khung_gia(hat, ngon, &[]);
        let cd = clip_vung(&k, 20, 0.0);
        let (mm0, do0) = do_doi_xung(&k, &cd, 0.0);
        // Lệch 5 mm: dời cả tay PHẢI 5 mm theo từng hướng (x, y, z) ở mọi khung.
        let mut m = [0.0; 3];
        for (j, d) in [V3::X, V3::Y, V3::Z].into_iter().enumerate() {
            let mut c = cd.clone();
            for f in 0..20 {
                let i = x_(&k, TenVrm::RightUpperArm);
                let o = c.o(f, i);
                c.tinh_tien[o] += tinh_tien_tu_doi_tg_nghi(&k, i, d * 0.005);
            }
            m[j] = do_doi_xung(&k, &c, 0.0).0;
        }
        // Lệch hướng 2°: xoay thêm tay phải 2° quanh z.
        let mut c = cd.clone();
        for f in 0..20 {
            let i = x_(&k, TenVrm::RightUpperArm);
            let w = M3::from_mat4(the_gioi_d(&k, &c, f)[i]);
            let r0 = xoay_nghi(&k, i);
            let _ = r0;
            dat_delta(&k, &mut c, f, i, M3::from_rotation_z(2f64.to_radians()) * (w * r0.transpose()));
        }
        let (_, dh) = do_doi_xung(&k, &c, 0.0);
        println!("hạt {hat}: đối xứng giả → {mm0:e} mm, {do0:e}°; lệch 5 mm theo x/y/z → {:.5} / {:.5} / {:.5} mm; lệch hướng 2° → {dh:.5}°", m[0], m[1], m[2]);
        assert!(mm0 < 1e-3 && do0 < 1e-3, "đối xứng giả ~ 0 (nhiễu f32)");
        assert!(m.iter().all(|x| (x - 5.0).abs() <= 0.01), "lệch 5 mm đo {m:?}");
        assert!((dh - 2.0).abs() <= 0.01, "lệch 2° đo {dh}");
    }
}

#[test]
fn doi_xung_pha_nua_va_di_toi() {
    let k = khung_gia(1, true, &[]);
    let cd = clip_vung(&k, 20, 0.5);
    let (mm, dd) = do_doi_xung(&k, &cd, 0.5);
    let (mm_sai, _) = do_doi_xung(&k, &cd, 0.0);
    println!("pha 0,5 (tại chỗ): {mm:e} mm {dd:e}°; đo nhầm lech_pha 0 → {mm_sai:.2} mm (phải lớn)");
    assert!(mm < 1e-3 && dd < 1e-3 && mm_sai > 10.0);
    // Đi tới: gốc tịnh tiến Q·f/F dọc TRUOC (lặp, tai_cho false, quang_duong_chu_ky Q) → vẫn ≈ 0 (trừ nửa quãng đường).
    let q = 0.8;
    let mut c = cd.clone();
    c.lap = true;
    c.meta.insert("tai_cho".into(), "false".into());
    c.meta.insert("quang_duong_chu_ky".into(), format!("{q}"));
    for f in 0..20 {
        let o = c.o(f, 0);
        c.tinh_tien[o] += (TRUOC * (q * f as f64 / 20.0)).as_vec3();
    }
    let (mm2, _) = do_doi_xung(&k, &c, 0.5);
    println!("đi tới Q = {q}: {mm2:.5} mm");
    assert!(mm2 < 1e-3, "đối xứng đi tới phải ≈ 0, đo {mm2} mm");
    // Clip không lặp: bỏ cặp khung vượt cuối; rỗng; NaN.
    let mut kl = cd.clone();
    kl.lap = false;
    assert!(do_doi_xung(&k, &kl, 0.5).0.is_finite());
    assert_eq!(do_doi_xung(&k, &ChuyenDong::nghi(&k, 0, 30.0, "x"), 0.5), (0.0, 0.0));
    assert_eq!(do_doi_xung(&BoKhung::rong(), &ChuyenDong::nghi(&BoKhung::rong(), 3, 30.0, "x"), 0.5), (0.0, 0.0));
    assert!(do_doi_xung(&k, &cd, f64::NAN).0.is_nan());
    let mut nan = cd.clone();
    nan.xoay[7] = glam::Quat::from_xyzw(f32::NAN, 0.0, 0.0, 1.0);
    assert!(do_doi_xung(&k, &nan, 0.5).0.is_nan(), "clip NaN không được PASS");
}

#[test]
fn vuot_10_do_dung_xuong_khung_do() {
    let k = khung_gia(2, true, &[]);
    let bang = bang_gioi_han();
    let (t, i) = (TenVrm::LeftLowerArm, x_(&k, TenVrm::LeftLowerArm));
    let gh = bang.iter().find(|g| g.ten == t).unwrap();
    let mut cd = ChuyenDong::nghi(&k, 8, 30.0, "gh");
    let tr = truc_khop(&k, i, t);
    let r0 = xoay_nghi(&k, i);
    for (f, do_) in [(3usize, gh.gap.1 + 10.0), (5, gh.gap.1 + 2.0), (6, gh.gap.0 - 7.0)] {
        let w = glam::DQuat::from_axis_angle(tr.gap, do_.to_radians());
        let v = r0.transpose() * V3::new(w.x, w.y, w.z);
        let o = cd.o(f, i);
        cd.xoay[o] = q_sang_f(glam::DQuat::from_xyzw(v.x, v.y, v.z, w.w));
    }
    let ds = ds_vuot(&k, &cd, &bang, 0.5);
    println!("ds_vuot(0,5°): {:?}", ds.iter().map(|v| (v.khung, k.vrm_cua(v.xuong).unwrap().ten(), v.do_vuot)).collect::<Vec<_>>());
    assert_eq!(ds.len(), 3);
    for (v, (f, d)) in ds.iter().zip([(3usize, 10.0), (5, 2.0), (6, 7.0)]) {
        assert!(v.xuong == i && v.khung == f && (v.do_vuot - d).abs() <= 0.01, "{v:?} mong khung {f} vượt {d}");
    }
    assert_eq!(do_gioi_han(&k, &cd, &bang, 0.5).0, 3);
    let (n5, m5) = do_gioi_han(&k, &cd, &bang, 8.0);
    assert!(n5 == 1 && (m5 - 10.0).abs() <= 0.01, "ngưỡng 8°: {n5} khung, {m5}°");
    assert_eq!(do_gioi_han(&k, &cd, &bang, 10.5), (0, 0.0));
    assert_eq!(do_gioi_han(&k, &ChuyenDong::nghi(&k, 5, 30.0, "n"), &bang, 0.5), (0, 0.0));
    assert_eq!(ds_vuot(&k, &cd, &bang, f64::NAN).len(), 3, "ngưỡng NaN = 0");
    let mut nan = ChuyenDong::nghi(&k, 4, 30.0, "n");
    nan.xoay[9] = glam::Quat::from_xyzw(f32::NAN, 0.0, 0.0, 1.0);
    assert!(do_gioi_han(&k, &nan, &bang, 0.5).0 >= 1, "NaN → báo vượt");
}

#[test]
fn sai_so_ik() {
    let k = khung_gia(0, true, &[]);
    let cd = clip_vung(&k, 12, 0.0);
    let i = x_(&k, TenVrm::LeftHand);
    let dich: Vec<V3> = (0..12).map(|f| the_gioi_d(&k, &cd, f)[i].w_axis.truncate()).collect();
    assert!(sai_so_diem(&k, &cd, i, &dich) < 1e-12);
    let lech: Vec<V3> = dich.iter().enumerate().map(|(f, d)| *d + V3::new(0.0, 0.0, if f == 4 { 0.005 } else { 0.002 })).collect();
    let e = sai_so_diem(&k, &cd, i, &lech);
    println!("sai số IK: dịch 5 mm ở khung 4, 2 mm các khung khác → {:.6} mm", e * 1e3);
    assert!((e - 0.005).abs() < 1e-9);
    assert!(sai_so_diem(&k, &cd, i, &dich[..5]).is_nan() && sai_so_diem(&k, &cd, 9999, &dich).is_nan());
    let mut d2 = dich.clone();
    d2[3] = V3::NAN;
    assert!(sai_so_diem(&k, &cd, i, &d2).is_nan());
    assert_eq!(sai_so_diem(&k, &ChuyenDong::nghi(&k, 0, 30.0, "x"), i, &[]), 0.0);
}
