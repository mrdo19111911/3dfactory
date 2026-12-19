//! DA-3.5 (ban_kinh.rs): bán kính lát — ống giải tích (thon, xoay, bóp) và đáp án Python.

use super::chung::*;
use std::f64::consts::TAU;
use xuong_do_da::ban_kinh::*;
use xuong_do_da::kieu::VungKhop;
use xuong_kieu::kieu::*;


/// Ống trục y của xương 0 (nghi = `nghi`, dai = 1): 64 vòng ở y = (k+0,5)/64, vòng k có bán kính `rho(k)` và `n_k`
/// đỉnh. Trả (NhanVat, bán kính từng vòng).
fn ong(nghi: DMat4, rho: &dyn Fn(usize) -> f64, n_k: &dyn Fn(usize) -> usize) -> (NhanVat, Vec<f64>) {
    let (mut d, mut rr) = (Vec::new(), Vec::new());
    for k in 0..64 {
        let y = (k as f64 + 0.5) / 64.0;
        for i in 0..n_k(k) {
            let g = TAU * i as f64 / n_k(k) as f64 + 0.3 * k as f64;
            d.push(nghi.transform_point3(DVec3::new(rho(k) * g.cos(), y, rho(k) * g.sin())).as_vec3());
        }
        rr.push(rho(k));
    }
    let n = d.len();
    let khung = BoKhung::moi(vec![Xuong { ten: "x".into(), cha: None, nghi: nghi.as_mat4(), dai: 1.0, lop: LopXuong::Chinh }], vec![]).unwrap();
    let da = Da { con_tro: (0..=n as u32).collect(), xuong: vec![0; n], trong_so: vec![1.0; n] };
    (NhanVat { dinh: d, khung, da: Some(da), ..Default::default() }, rr)
}

#[test]
fn ban_kinh_ong_thon_va_boc_kep() {
    for nghi in [DMat4::IDENTITY, cung_ngau(5, 2.0)] {
        let (nv, rr) = ong(nghi, &|k| 0.03 + 0.02 * k as f64 / 63.0, &|_| 12);
        let r = ban_kinh_cac_lat(&nv, &nv.dinh, 0, 16, 0.0, 1.0);
        assert_eq!(r.len(), 16);
        for m in 0..16 {
            let mong = rr[4 * m..4 * m + 4].iter().sum::<f64>() / 4.0;
            assert!((r[m] as f64 - mong).abs() < 2e-6, "lát {m}: {} vs {mong}", r[m]);
        }
        // bóp riêng lát 5 (vòng 20..24) còn 0,1 lần bán kính: dựng ống thứ hai cùng số đỉnh
        let (nv2, _) = ong(nghi, &|k| (0.03 + 0.02 * k as f64 / 63.0) * if (20..24).contains(&k) { 0.1 } else { 1.0 }, &|_| 12);
        let (r0, r1) = (ban_kinh_nho_nhat(&nv, &nv.dinh, 0, 16, 0.0, 1.0), ban_kinh_nho_nhat(&nv, &nv2.dinh, 0, 16, 0.0, 1.0));
        let tl = ti_le_ban_kinh(&nv, &nv2.dinh, &VungKhop::moi(0));
        println!("bóp lát 5: r0 = {r0}, r1 = {r1}, r/r0 = {tl}");
        let r5: f64 = (20..24).map(|k| (0.03 + 0.02 * k as f64 / 63.0) * 0.1).sum::<f64>() / 4.0;
        assert!((r1 as f64 - r5).abs() < 2e-6 && (tl as f64 - r5 / r0 as f64).abs() < 1e-4, "{r1} {r5} {tl}");
        // chuyển cứng không đổi
        let cung: Vec<Vec3> = nv.dinh.iter().map(|p| cung_ngau(99, 30.0).transform_point3(p.as_dvec3()).as_vec3()).collect();
        assert!((ti_le_ban_kinh(&nv, &cung, &VungKhop::moi(0)) - 1.0).abs() < 5e-3);
    }
}

#[test]
fn lat_it_dinh_bi_bo_va_ranh_gioi() {
    // lát 7 chỉ 2 đỉnh/vòng × 1 vòng → bỏ; các lát khác có 4 vòng × 12
    let (nv, _) = ong(DMat4::IDENTITY, &|_| 0.05, &|k| if k / 4 == 7 && k % 4 == 0 { 2 } else if k / 4 == 7 { 0 } else { 12 });
    assert_eq!(ban_kinh_cac_lat(&nv, &nv.dinh, 0, 16, 0.0, 1.0).len(), 15);
    // dải ngoài ống / so_lat = 0 / đoạn rỗng
    assert!(ban_kinh_cac_lat(&nv, &nv.dinh, 0, 16, 5.0, 6.0).is_empty());
    assert!(ban_kinh_cac_lat(&nv, &nv.dinh, 0, 0, 0.0, 1.0).is_empty());
    assert_eq!(ban_kinh_nho_nhat(&nv, &nv.dinh, 0, 16, 5.0, 6.0), 0.0);
    // một lát duy nhất: không có hướng → khoảng cách 3D tới tâm
    let (nv1, _) = ong(DMat4::IDENTITY, &|_| 0.05, &|_| 12);
    let r = ban_kinh_cac_lat(&nv1, &nv1.dinh, 0, 1, 0.0, 1.0);
    assert_eq!(r.len(), 1);
    assert!(r[0] > 0.05, "một lát: có cả độ lệch dọc trục, {r:?}");
}

#[test]
fn vang_tat_ban_kinh() {
    let (mut dem, mut lon, mut loi) = (0, 0.0f64, String::new());
    for ca in CA {
        let v = mo(&format!("do_{ca}"));
        let nv = nhan_vat(&v, "tat");
        let moi = v.vec3("vao.tat.dinh_moi").unwrap();
        let ten: Vec<String> = v.khoa().into_iter().filter_map(|k| k.strip_prefix("ra.tat.ban_kinh.")?.strip_suffix(".r").map(String::from)).collect();
        assert!(!ten.is_empty());
        for t in ten {
            let k = |s: &str| format!("vao.ban_kinh.{t}.tat.{s}");
            let i = so(&v, &k("xuong")) as usize;
            let (dinh, lat) = chia_lat(&nv, i, 16, 0.0, 1.0);
            assert_eq!(dinh, u32s(&v, &k("dinh")), "{ca}/{t}: tập đỉnh");
            assert_eq!(lat, u32s(&v, &k("lat")), "{ca}/{t}: chỉ số lát");
            let r0 = ban_kinh_nho_nhat_f64(&nv, &nv.dinh, i, 16, 0.0, 1.0);
            let r1 = ban_kinh_nho_nhat_f64(&nv, &moi, i, 16, 0.0, 1.0);
            for (a, b, ten) in [(r0, so(&v, &format!("ra.tat.ban_kinh.{t}.r0")), "r0"), (r1, so(&v, &format!("ra.tat.ban_kinh.{t}.r1")), "r1"), (r1 / r0, so(&v, &format!("ra.tat.ban_kinh.{t}.r")), "r")] {
                let l = (a / b - 1.0).abs();
                dem += 1;
                if l > lon {
                    (lon, loi) = (l, format!("{ca}/{t}.{ten}: {a:.9} vs {b:.9}"));
                }
            }
        }
    }
    println!("DA-3.5 vàng TẮT: {dem} số, lệch tương đối lớn nhất {lon:.3e} ({loi})");
    assert!(dem >= 3 * 19 && lon <= 1e-4, "{lon} {loi}");
}
