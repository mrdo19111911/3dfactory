//! DA-3.6 (lat.rs), DA-3.9 (gian.rs), DA-3.10 (nep.rs): đáp số giải tích, bất biến, lưới nghỉ, đáp án Python.

use super::chung::*;
use xuong_do_da::gian::*;
use xuong_do_da::lat::*;
use xuong_do_da::nep::*;
use xuong_do_da::gia;
use xuong_kieu::kieu::*;

fn f64s_cua(d: &[Vec3]) -> Vec<DVec3> {
    d.iter().map(|p| p.as_dvec3()).collect()
}

/// Mặt nạ lật tự viết: n0·n1 < 0 (R = I), f64, từ f32.
fn lat_don_vi(nghi: &[Vec3], moi: &[Vec3], tam: &[[u32; 3]]) -> Vec<bool> {
    let n = |d: &[Vec3], t: &[u32; 3]| {
        let [a, b, c] = t.map(|i| d[i as usize].as_dvec3());
        (b - a).cross(c - a)
    };
    tam.iter().map(|t| n(nghi, t).dot(n(moi, t)) < 0.0).collect()
}

#[test]
fn lat_gia_bo_lat_va_ong_gap() {
    let (nghi, moi, tam) = gia::bo_lat();
    let nv = NhanVat { dinh: nghi.clone(), tam: tam.clone(), ..Default::default() };
    let m = mat_na_lat(&nv, &[], &moi, &tam);
    let chi_so: Vec<usize> = (0..m.len()).filter(|&i| m[i]).collect();
    assert_eq!(chi_so, vec![1, 4, 6]);
    assert_eq!(dem_lat(&nv, &[], &moi, &tam), gia::SO_TAM_LAT as u32);
    assert_eq!(m, lat_don_vi(&nghi, &moi, &tam));
    // ống gập 90° (R = I): tự đếm bằng phép thử riêng
    let o = gia::ong_gap_90(0.04, 0.4, 48, 20);
    let nv = NhanVat { dinh: o.nghi.clone(), tam: o.tam.clone(), ..Default::default() };
    let tu_dem = lat_don_vi(&o.nghi, &o.gap, &o.tam).iter().filter(|&&b| b).count();
    println!("ống gập 90°: tự đếm {tu_dem} lật, crate {}, hằng gia.rs {}", dem_lat(&nv, &[], &o.gap, &o.tam), gia::ONG_GAP_90_LAT);
    assert_eq!(dem_lat(&nv, &[], &o.gap, &o.tam) as usize, tu_dem);
    assert_eq!(tu_dem, gia::ONG_GAP_90_LAT);
    assert_eq!(dem_lat(&nv, &[], &o.nghi, &o.tam), 0);
    // so NGẶT: n1 ⟂ n0 đúng → không lật
    let a = vec![Vec3::ZERO, Vec3::X, Vec3::Y];
    let b = vec![Vec3::ZERO, Vec3::X, Vec3::Z];
    let nv = NhanVat { dinh: a, tam: vec![[0, 1, 2]], ..Default::default() };
    assert_eq!(dem_lat(&nv, &[], &b, &[[0, 1, 2]]), 0);
}

#[test]
fn lat_antonia_nghi_cung_guong() {
    let v = mo("do_khuyu_nghi");
    let (nghi, tam, da) = (dvec3s(&v, "vao.dinh_nghi"), tam_cua(&v), da_tu(&v, "vao.tat.da"));
    let n = nghi.len();
    let n0 = phap_mat_f64(&nghi, &tam);
    let suy_bien = n0.iter().filter(|x| x.length() == 0.0).count();
    // (1) nghỉ → 0 lật (M = I)
    let id = vec![DMat4::IDENTITY; 54];
    let x = xoay_tron_f64(Some(&da), n, &id);
    assert_eq!(mat_na_lat_f64(&nghi, &x, &nghi, &tam).iter().filter(|&&b| b).count(), 0);
    // (2) chuyển cứng + M = chính phép xoay đó → 0 lật; (3) M = phản xạ gương (det −1) → mọi tam giác không suy biến lật
    for hat in 1..=4u64 {
        let c = cung_ngau(hat, 20.0);
        let moi: Vec<DVec3> = nghi.iter().map(|&p| c.transform_point3(p)).collect();
        let x = xoay_tron_f64(Some(&da), n, &vec![c; 54]);
        let so_lat = mat_na_lat_f64(&nghi, &x, &moi, &tam).iter().filter(|&&b| b).count();
        println!("chuyển cứng hạt {hat}: {so_lat} lật (tam giác diện tích 0 ở nghỉ: {suy_bien})");
        assert_eq!(so_lat, 0, "chuyển cứng phải 0 lật");
    }
    let s = DMat4::from_scale(DVec3::new(-1.0, 1.0, 1.0));
    let (x, moi): (_, Vec<DVec3>) = (xoay_tron_f64(Some(&da), n, &vec![s; 54]), nghi.iter().map(|&p| s.transform_point3(p)).collect());
    let so_lat = mat_na_lat_f64(&nghi, &x, &moi, &tam).iter().filter(|&&b| b).count();
    let khac0 = n0.iter().filter(|x| x.length() > 0.0).count();
    println!("gương: {so_lat} lật / {khac0} tam giác có diện tích > 0 (tổng {})", tam.len());
    assert!(so_lat + 5 >= khac0 && so_lat <= khac0, "mong ≈ mọi tam giác lật");
}

#[test]
fn vang_tat_lat() {
    let (mut dem, mut sai, mut f32_lech) = (0, Vec::new(), 0);
    for ca in CA {
        let v = mo(&format!("do_{ca}"));
        let (nghi, tam, da) = (dvec3s(&v, "vao.dinh_nghi"), tam_cua(&v), da_tu(&v, "vao.tat.da"));
        let (moi, m) = (dvec3s(&v, "vao.tat.dinh_moi"), mat4s(&v, "vao.tat.ma_tran_da"));
        let x = xoay_tron_f64(Some(&da), nghi.len(), &m);
        let nv = nhan_vat(&v, "tat");
        let (moi32, m32): (Vec<Vec3>, Vec<Mat4>) = (moi.iter().map(|p| p.as_vec3()).collect(), m.iter().map(|x| x.as_mat4()).collect());
        for g in ten_nhom(&v) {
            let tg = tam_nhom(&tam, &v, &g);
            let ra = mat_na_lat_f64(&nghi, &x, &moi, &tg);
            let vang = mat_na(&v, &format!("ra.tat.nhom.{g}.mat_na_lat"));
            dem += 1;
            if ra != vang || ra.iter().filter(|&&b| b).count() as i64 != so(&v, &format!("ra.tat.nhom.{g}.lat")) as i64 {
                sai.push(format!("{ca}/{g}"));
            }
            if dem_lat(&nv, &m32, &moi32, &tg) as i64 != so(&v, &format!("ra.tat.nhom.{g}.lat")) as i64 {
                f32_lech += 1;
            }
        }
    }
    println!("DA-3.6 vàng TẮT: {dem} nhóm, {} lệch mặt nạ (đường f32 lệch số đếm ở {f32_lech} nhóm)", sai.len());
    assert!(dem >= 30 && sai.is_empty(), "{sai:?}");
}

// ---------------- DA-3.9 giãn ----------------

#[test]
fn gian_giai_tich_ty_le_va_nguong_ngat() {
    let (d, t) = soup(3, 400, 0, 0.5);
    let nghi = f64s_cua(&d);
    for (s2, gian, bep) in [(1.0, 0, 0), (1.999999, 0, 0), (2.000001, 400, 0), (0.500001, 0, 0), (0.499999, 0, 400), (7.0, 400, 0)] {
        let s = f64::sqrt(s2);
        let moi: Vec<DVec3> = nghi.iter().map(|&p| p * s + DVec3::new(1.0, -2.0, 3.0)).collect();
        let c = chi_tiet_gian_f64(&nghi, &moi, &t);
        assert!(c.ti_le_dt.iter().all(|&x| (x / s2 - 1.0).abs() < 1e-9), "s²={s2}");
        assert!(c.ti_le_canh.iter().flatten().all(|&x| (x / s - 1.0).abs() < 1e-9));
        let k = c.tong_ket();
        assert_eq!((k.gian_tren_2, k.bep_duoi_05), (gian, bep), "s²={s2}");
    }
    // so NGẶT trên tỉ lệ diện tích: đúng 2 → không giãn, đúng 0,5 → không bẹp
    let a = vec![DVec3::ZERO, DVec3::X, DVec3::Y];
    for (b, gian, bep) in [(vec![DVec3::ZERO, DVec3::X * 2.0, DVec3::Y], 0, 0), (vec![DVec3::ZERO, DVec3::X * 0.5, DVec3::Y], 0, 0)] {
        let k = chi_tiet_gian_f64(&a, &b, &[[0, 1, 2]]).tong_ket();
        assert_eq!((k.gian_tren_2, k.bep_duoi_05), (gian, bep));
    }
    // chuyển cứng không đổi; tam giác nghỉ diện tích 0 → tỉ lệ rất lớn (giãn), không panic
    let c = cung_ngau(11, 5.0);
    let moi: Vec<DVec3> = nghi.iter().map(|&p| c.transform_point3(p)).collect();
    let k = chi_tiet_gian_f64(&nghi, &moi, &t).tong_ket();
    assert_eq!((k.gian_tren_2, k.bep_duoi_05), (0, 0));
    assert!((k.dt_min - 1.0).abs() < 1e-5 && (k.canh_max - 1.0).abs() < 1e-5);
    let suy = vec![DVec3::ZERO, DVec3::X, DVec3::X * 2.0];
    let k = chi_tiet_gian_f64(&suy, &a, &[[0, 1, 2]]).tong_ket();
    assert_eq!(k.gian_tren_2, 1);
    // đường f32 = đường f64
    let k32 = do_gian(&d, &d, &t);
    assert_eq!((k32.gian_tren_2, k32.bep_duoi_05), (0, 0));
}

#[test]
fn vang_tat_gian() {
    let (mut dem, mut lon, mut loi) = (0, 0.0f64, String::new());
    for ca in CA {
        let v = mo(&format!("do_{ca}"));
        let (nghi, tam, moi) = (dvec3s(&v, "vao.dinh_nghi"), tam_cua(&v), dvec3s(&v, "vao.tat.dinh_moi"));
        for g in ten_nhom(&v) {
            let tg = tam_nhom(&tam, &v, &g);
            let c = chi_tiet_gian_f64(&nghi, &moi, &tg);
            let k = |s: &str| format!("ra.tat.nhom.{g}.{s}");
            let (dt, canh) = (f64s(&v, &k("ti_le_dien_tich")), f64s(&v, &k("ti_le_canh")));
            assert_eq!(c.ti_le_dt.len(), dt.len(), "{ca}/{g}");
            let dev = c.ti_le_dt.iter().zip(&dt).map(|(a, b)| (a / b - 1.0).abs()).chain(c.ti_le_canh.iter().flatten().zip(&canh).map(|(a, b)| (a / b - 1.0).abs())).fold(0.0, f64::max);
            if dev > lon {
                (lon, loi) = (dev, format!("{ca}/{g}"));
            }
            assert_eq!(c.mat_na_gian, mat_na(&v, &k("mat_na_gian")), "{ca}/{g} mặt nạ giãn");
            assert_eq!(c.mat_na_bep, mat_na(&v, &k("mat_na_bep")), "{ca}/{g} mặt nạ bẹp");
            let t = c.tong_ket();
            assert_eq!((t.gian_tren_2 as f64, t.bep_duoi_05 as f64), (so(&v, &k("gian")), so(&v, &k("bep"))));
            assert!((t.canh_max as f64 / so(&v, &k("canh_max")) - 1.0).abs() < 1e-6 && (t.canh_min as f64 / so(&v, &k("canh_min")) - 1.0).abs() < 1e-6);
            dem += 1;
        }
    }
    println!("DA-3.9 vàng TẮT: {dem} nhóm, lệch tương đối lớn nhất {lon:.3e} ({loi})");
    assert!(dem >= 30 && lon < 1e-9);
}

// ---------------- DA-3.10 nếp gắt ----------------

/// Hai tam giác chung cạnh (0,0,0)–(1,0,0), nhị diện `deg` độ (0 = phẳng).
fn hai_tam(deg: f64) -> Vec<DVec3> {
    let t = deg.to_radians();
    vec![DVec3::ZERO, DVec3::X, DVec3::Y, DVec3::new(0.0, -t.cos(), t.sin())]
}

#[test]
fn nep_nhi_dien_va_nguong() {
    let tam = [[0u32, 1, 2], [1, 0, 3]];
    for deg in [0.0, 10.0, 29.9, 45.0, 59.9, 60.1, 90.0, 120.0, 179.0, 180.0] {
        let g = nhi_dien_f64(&hai_tam(deg), &tam);
        assert_eq!(g.len(), 1);
        assert_eq!(g[0].0, (0, 1));
        assert!((g[0].1 - deg).abs() < 1e-5, "{deg}: {}", g[0].1);
    }
    for (nghi, moi, mong) in [(0.0, 59.9, 0), (0.0, 60.1, 1), (29.0, 90.0, 1), (31.0, 90.0, 0), (80.0, 120.0, 0), (0.0, 0.0, 0)] {
        let k = nep_gat_f64(&hai_tam(nghi), &hai_tam(moi), &tam);
        assert_eq!(k.so, mong, "nghỉ {nghi} → mới {moi}");
        assert_eq!(k.canh.len(), mong as usize);
    }
    // cạnh bội 3 tam giác: k − 1 = 2 mục; không cạnh trong → NaN
    let d = vec![DVec3::ZERO, DVec3::X, DVec3::Y, DVec3::Z, -DVec3::Y];
    assert_eq!(cap_canh_trong(&[[0, 1, 2], [1, 0, 3], [0, 1, 4]]).len(), 2);
    assert!(nep_gat_f64(&d, &d, &[[0, 1, 2]]).nhi_dien_max.is_nan());
}

#[test]
fn nep_luoi_gap_doi_dem_dung() {
    // lưới m×m ô, gập 90° quanh đường x = m/2: đúng m cạnh trên đường gập có nhị diện 90°
    let m = 8usize;
    let (mut nghi, mut tam) = (Vec::new(), Vec::new());
    for j in 0..=m {
        for i in 0..=m {
            nghi.push(DVec3::new(i as f64, j as f64, 0.0));
        }
    }
    for j in 0..m {
        for i in 0..m {
            let a = (j * (m + 1) + i) as u32;
            let (b, c, d) = (a + 1, a + m as u32 + 1, a + m as u32 + 2);
            tam.push([a, b, d]);
            tam.push([a, d, c]);
        }
    }
    let moi: Vec<DVec3> = nghi.iter().map(|p| if p.x > m as f64 / 2.0 { DVec3::new(m as f64 / 2.0, p.y, p.x - m as f64 / 2.0) } else { *p }).collect();
    let k = nep_gat_f64(&nghi, &moi, &tam);
    println!("lưới gập: {} nếp, nhị diện max {:.3}°", k.so, k.nhi_dien_max);
    assert_eq!(k.so as usize, m);
    assert!(k.canh.iter().all(|&(a, b)| nghi[a as usize].x == m as f64 / 2.0 && nghi[b as usize].x == m as f64 / 2.0));
    assert!((k.nhi_dien_max - 90.0).abs() < 1e-9);
    assert_eq!(nep_moi(&[], &[], &[]), 0);
}

#[test]
fn vang_tat_nep_va_nghi_khong_nep() {
    let mut dem = 0;
    for ca in CA {
        let v = mo(&format!("do_{ca}"));
        let (nghi, tam, moi) = (dvec3s(&v, "vao.dinh_nghi"), tam_cua(&v), dvec3s(&v, "vao.tat.dinh_moi"));
        if ca == "khuyu_nghi" {
            assert_eq!(nep_gat_f64(&nghi, &nghi, &tam).so, 0, "lưới nghỉ không nếp mới");
        }
        for g in ten_nhom(&v) {
            let tg = tam_nhom(&tam, &v, &g);
            let k = nep_gat_f64(&nghi, &moi, &tg);
            let kk = |s: &str| format!("ra.tat.nhom.{g}.{s}");
            assert_eq!(k.so as f64, so(&v, &kk("nep_moi")), "{ca}/{g} số nếp");
            assert_eq!(k.canh, cap(&v, &kk("nep_canh")), "{ca}/{g} cạnh nếp");
            let m = so(&v, &kk("nhi_dien_max"));
            assert!((k.nhi_dien_max - m).abs() < 1e-7, "{ca}/{g}: {} vs {m}", k.nhi_dien_max);
            dem += 1;
        }
    }
    println!("DA-3.10 vàng TẮT: {dem} nhóm trùng số nếp, danh sách cạnh nếp và nhị diện max");
    assert!(dem >= 30);
}
