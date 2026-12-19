//! Test DONG-0.3: khung người giả (đối xứng, số xương, bỏ xương, roll), con lắc, nạp khung golden.

use glam::{DMat4, Vec3};
use xuong_dong::gia::*;
use xuong_dong::kieu::*;
use xuong_kieu::kieu::the_gioi_chuyen_dong;

fn guong(v: V3) -> V3 {
    V3::new(-v.x, v.y, v.z)
}

#[test]
fn so_xuong_dung_python() {
    assert_eq!(khung_gia(0, true, &[]).so_xuong(), 53);
    assert_eq!(khung_gia(0, false, &[]).so_xuong(), 23);
    let k = khung_gia(3, true, &[]);
    assert_eq!(k.ten_vrm.len(), 52);
    assert_eq!(k.xuong[0].ten, "dat");
    assert!(k.xuong[0].cha.is_none() && k.vrm_cua(0).is_none());
    assert_eq!(k.vrm_xuong(TenVrm::Hips), Some(1));
    assert_eq!(k.vrm_xuong(TenVrm::LeftThumbMetacarpal).map(|i| k.xuong[i].ten.as_str()), Some("ngon_cai_1_T"));
    assert!(k.ten_vrm.windows(2).all(|w| w[0].0 < w[1].0), "ten_vrm theo thứ tự bảng VRM");
}

/// Đối xứng qua x = 0, đo trên f64 (trước khi ép): ≤ 1e-12; trên BoKhung f32: ≤ 1e-6.
#[test]
fn doi_xung_qua_x() {
    for co_ngon in [true, false] {
        let h = hang_khung_gia(co_ngon, &[]);
        let k = khung_gia(5, co_ngon, &[]);
        let mut so_cap = 0;
        for (i, a) in h.iter().enumerate() {
            let Some(v) = a.vrm.filter(|v| v.ben() == Some(Ben::Trai)) else { continue };
            let j = h.iter().position(|b| b.vrm == Some(v.doi_ben())).unwrap();
            assert!((guong(a.dau) - h[j].dau).length() <= 1e-12 && (guong(a.duoi) - h[j].duoi).length() <= 1e-12);
            let g = |p: Vec3| Vec3::new(-p.x, p.y, p.z);
            assert!((g(k.dau(i)) - k.dau(j)).length() <= 1e-6 && (g(k.duoi(i)) - k.duoi(j)).length() <= 1e-6);
            so_cap += 1;
        }
        assert_eq!(so_cap, if co_ngon { 23 } else { 8 });
        for a in h.iter().filter(|a| a.vrm.map_or(false, |v| v.ben().is_none())) {
            assert!(a.dau.x.abs() <= 1e-12 && a.duoi.x.abs() <= 1e-12, "trục giữa nằm trên x = 0");
        }
    }
}

#[test]
fn bo_xuong_noi_len_to_tien() {
    use TenVrm::*;
    let k = khung_gia(2, true, &[LeftToes, RightToes, LeftShoulder, RightShoulder, Neck]);
    assert_eq!(k.so_xuong(), 53 - 5);
    let cha = |t: TenVrm| k.xuong[k.vrm_xuong(t).unwrap()].cha.and_then(|c| k.vrm_cua(c));
    assert_eq!(cha(Head), Some(UpperChest));
    assert_eq!(cha(LeftUpperArm), Some(UpperChest));
    assert_eq!(cha(RightUpperArm), Some(UpperChest));
    assert!(k.vrm_xuong(LeftToes).is_none() && k.vrm_xuong(Neck).is_none());
    // Bỏ một chuỗi liền: Foot + LowerLeg → Toes nối lên UpperLeg; bỏ hips → spine và chân nối lên gốc `dat`.
    let k2 = khung_gia(2, false, &[LeftFoot, LeftLowerLeg, Hips]);
    let i = k2.vrm_xuong(LeftToes).unwrap();
    assert_eq!(k2.xuong[i].cha.and_then(|c| k2.vrm_cua(c)), Some(LeftUpperLeg));
    assert_eq!(k2.xuong[k2.vrm_xuong(Spine).unwrap()].cha, Some(0));
    assert_eq!(k2.xuong[k2.vrm_xuong(RightUpperLeg).unwrap()].cha, Some(0));
}

#[test]
fn doi_hat_chi_doi_roll() {
    let (a, b) = (khung_gia(0, true, &[]), khung_gia(12345, true, &[]));
    let mut khac_roll = 0;
    for i in 0..a.so_xuong() {
        assert!((a.dau(i) - b.dau(i)).length() <= 1e-6 && (a.duoi(i) - b.duoi(i)).length() <= 1e-6);
        if (a.xuong[i].nghi.z_axis - b.xuong[i].nghi.z_axis).length() > 1e-3 {
            khac_roll += 1;
        }
    }
    assert!(khac_roll > a.so_xuong() / 2, "roll phải thật sự khác ({khac_roll})");
    assert_eq!(khung_gia(7, true, &[]), khung_gia(7, true, &[]), "cùng hạt → cùng khung");
}

#[test]
fn con_lac_khop_nghiem_giai_tich() {
    let k = khung_gia(4, false, &[]);
    let i = k.vrm_xuong(TenVrm::LeftUpperArm).unwrap();
    let (a, w, fps) = (0.6, 1.5, 30.0);
    let cd = con_lac_gia(&k, i, a, w, 40, fps);
    cd.kiem(&k).unwrap();
    let mut tg = Vec::new();
    the_gioi_chuyen_dong(&k, &cd, &mut tg);
    let y0 = k.xuong[i].nghi.y_axis.truncate().as_dvec3();
    for f in 0..40 {
        let y = tg[cd.o(f, i)].y_axis.truncate().as_dvec3().normalize();
        let goc = y.cross(y0).length().atan2(y.dot(y0));
        assert!((goc - goc_con_lac(a, w, f, fps).abs()).abs() <= 1e-4, "khung {f}: {goc}");
    }
}

/// Nạp `vang/dong/khung_gia.npz`: hàng f64 của Rust trùng đầu/đuôi golden < 1e-9 m; tên, cha, tên VRM trùng;
/// BoKhung dựng từ golden (ép f32) và khung giả Rust (f32) trùng đầu/đuôi golden ≤ 1e-6 m.
#[test]
fn nap_khung_golden() {
    let Some(v) = xuong_vang::nap::nap("dong", "khung_gia").unwrap() else { return };
    for (ca, co_ngon, bo) in [
        ("h0_ngon", true, vec![]),
        ("h1_ngon", true, vec![]),
        ("h0_khong", false, vec![]),
        ("h1_khong", false, vec![]),
        ("h0_thieu", false, vec![TenVrm::LeftToes, TenVrm::RightToes, TenVrm::LeftShoulder, TenVrm::RightShoulder]),
    ] {
        let k = |s: &str| format!("ra.{ca}.{s}");
        let bo_vang = v.chuoi(&format!("vao.{ca}.bo")).unwrap().join(",");
        let bo_ta: Vec<&str> = bo.iter().map(|t| t.ten()).collect();
        assert_eq!(bo_vang, bo_ta.join(","), "{ca}: bo");
        assert_eq!(v.f64(&format!("vao.{ca}.co_ngon")).unwrap()[0] != 0.0, co_ngon);
        let ten = v.chuoi(&k("ten")).unwrap();
        let cha: Vec<Option<usize>> = v.i64(&k("cha")).unwrap().iter().map(|&c| (c >= 0).then_some(c as usize)).collect();
        let (dau, duoi) = (v.f64(&k("dau")).unwrap(), v.f64(&k("duoi")).unwrap());
        let tv: Vec<(TenVrm, usize)> = v.chuoi(&k("vrm_ten")).unwrap().iter().zip(v.i64(&k("vrm_xuong")).unwrap())
            .map(|(t, i)| (TenVrm::tu_ten(t).unwrap(), i as usize)).collect();
        let h = hang_khung_gia(co_ngon, &bo);
        assert_eq!(h.len(), ten.len(), "{ca}: số xương");
        let p = |a: &[f64], i: usize| V3::new(a[3 * i], a[3 * i + 1], a[3 * i + 2]);
        for (i, x) in h.iter().enumerate() {
            assert_eq!((&x.ten, x.cha), (&ten[i], cha[i]), "{ca}: xương {i}");
            assert_eq!(x.vrm, tv.iter().find(|(_, j)| *j == i).map(|(t, _)| *t), "{ca}: vrm {i}");
            let (e1, e2) = ((x.dau - p(&dau, i)).length(), (x.duoi - p(&duoi, i)).length());
            assert!(e1 < 1e-9 && e2 < 1e-9, "{ca} {}: lệch {e1:e} / {e2:e}", x.ten);
        }
        let nghi_hang = v.f64(&k("nghi")).unwrap();
        let nghi: Vec<DMat4> =
            nghi_hang.chunks(16).map(|m| DMat4::from_cols_array(&m.try_into().unwrap()).transpose()).collect();
        let kg = khung_tu_nghi(&ten, &cha, &nghi, &v.f64(&k("dai")).unwrap(), &tv).unwrap();
        let kr = khung_gia(1, co_ngon, &bo);
        for i in 0..ten.len() {
            for kk in [&kg, &kr] {
                let e = (kk.dau(i).as_dvec3() - p(&dau, i)).length().max((kk.duoi(i).as_dvec3() - p(&duoi, i)).length());
                assert!(e <= 1e-6, "{ca} xương {i}: lệch f32 {e:e}");
            }
        }
    }
}
