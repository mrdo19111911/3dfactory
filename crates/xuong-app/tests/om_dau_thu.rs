//! THỬ bước "ôm theo đầu" (G-8) ngoài mã sản phẩm. Hàm thuần ở `om_dau/nan.rs` (chép được vào `xuong-toc/src/can_dau_mau.rs`).
//! Hình giả (nhanh): `cargo test --offline --profile thu -p xuong-app --test om_dau_thu -- hinh_gia`
//! Dữ liệu thật (#[ignore], Antonia + danh mục `toc_tep/danh_muc.toml`):
//!   bước 0  `... --test om_dau_thu -- --ignored --nocapture buoc0`   → `_log/dot_1812h/om_dau/buoc0.txt`
//!   bước 3  `... --test om_dau_thu -- --ignored --nocapture do_67`   → `OM_RA` (mặc định `_log/dot_1812h/om_dau/do.tsv`)
//!   bước 5  `... --test om_dau_thu -- --ignored --nocapture anh_6`   → `_log/dot_1812h/om_dau/anh/`; tờ ghép: `python _log/dot_1812h/om_dau/ghep_to.py`
//! Biến: `OM_GAN`, `OM_XA`, `OM_KEP`, `OM_KHOP_GAN`, `OM_KHOP_XA` (mm); `OM_KIEU` lọc id; `OM_THAN` = "thanh=giá,…" (dáng thân); `OM_LIET_KE` in thanh "head".
#[path = "om_dau/anh.rs"]
mod anh;
#[path = "om_dau/buoc0.rs"]
mod buoc0;
#[path = "om_dau/chung.rs"]
mod chung;
#[path = "om_dau/do67.rs"]
mod do67;
#[path = "om_dau/nan.rs"]
mod nan;
#[allow(dead_code)]
#[path = "thung_toc.rs"]
mod thung;
#[path = "om_dau/xuyen_tam.rs"]
mod xuyen_tam;
#[path = "om_dau/do_f.rs"]
mod do_f;
#[path = "om_dau/do_xt.rs"]
mod do_xt;
#[path = "sinh_chan_toc_chung/mod.rs"]
mod scc;
#[path = "om_dau/do_ho_fit.rs"]
mod do_ho_fit;
#[path = "om_dau/cong_g9.rs"]
mod cong_g9;
#[path = "om_dau/cat_tai.rs"]
mod cat_tai;
#[path = "om_dau/khop_tai.rs"]
mod khop_tai;
#[allow(dead_code)]
#[path = "../../../ke_hoach/bao_cao/giao_dien_sao_luu_2026-12-15/g9_cong/crates/xuong-app/tests/om_dau/xuyen_tam.rs"]
mod xuyen_tam_thu;

use nan::{nan_theo_dau, truong_lech, ThamSoNan};
use xuong_kieu::kieu::Vec3;
use xuong_va_cham::kc_hop::KcHop;
use xuong_va_cham::kieu::TruongKc;

/// Elip-xoit bán trục `r` (lưới vĩ / kinh tuyến, mặt quay ra ngoài).
fn elip(r: Vec3, n: usize) -> (KcHop, Vec<Vec3>) {
    let mut d = Vec::new();
    for i in 0..=n {
        for j in 0..2 * n {
            let (th, ph) = (std::f32::consts::PI * i as f32 / n as f32, std::f32::consts::PI * j as f32 / n as f32);
            d.push(Vec3::new(th.sin() * ph.cos(), th.cos(), th.sin() * ph.sin()) * r);
        }
    }
    let id = |i: usize, j: usize| (i * 2 * n + j % (2 * n)) as u32;
    let mut t = Vec::new();
    for i in 0..n {
        for j in 0..2 * n {
            for mut tg in [[id(i, j), id(i + 1, j), id(i + 1, j + 1)], [id(i, j), id(i + 1, j + 1), id(i, j + 1)]] {
                let [a, b, c] = tg.map(|k| d[k as usize]);
                if (b - a).cross(c - a).dot(a + b + c) < 0.0 { tg.swap(1, 2) }
                t.push(tg);
            }
        }
    }
    (KcHop::moi(&d, &t, 1e-7), d)
}

/// Như `elip` nhưng trả lưới (đỉnh, tam giác).
fn elip_luoi(r: Vec3, n: usize) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let (kc, d) = elip(r, n);
    drop(kc);
    let id = |i: usize, j: usize| (i * 2 * n + j % (2 * n)) as u32;
    let mut t = Vec::new();
    for i in 0..n {
        for j in 0..2 * n {
            for mut tg in [[id(i, j), id(i + 1, j), id(i + 1, j + 1)], [id(i, j), id(i + 1, j + 1), id(i, j + 1)]] {
                let [a, b, c] = tg.map(|k| d[k as usize]);
                if (b - a).cross(c - a).dot(a + b + c) < 0.0 { tg.swap(1, 2) }
                t.push(tg);
            }
        }
    }
    (d, t)
}

/// Điểm tóc giả: nửa trên, cao −2…140 mm trên mặt cầu bán kính 0,09 (tất định).
fn diem() -> Vec<Vec3> {
    let mut v = Vec::new();
    for k in 0..4000u32 {
        let (u, w, h) = ((k as f32 * 0.618_034).fract(), (k as f32 * 0.754_877).fract(), (k as f32 * 0.569_840).fract());
        let (th, ph) = (u * 1.4, w * std::f32::consts::TAU);
        v.push(Vec3::new(th.sin() * ph.cos(), th.cos(), th.sin() * ph.sin()) * (0.088 + h * 0.142));
    }
    v
}

#[test]
#[ignore = "G-8 đã bị G-9 thay (GIAO_DIEN_TOC_TEP.md G-9); giữ làm hồ sơ"]
fn hinh_gia_cau_sang_elip() {
    let ((mau, _), (dich, dd)) = (elip(Vec3::splat(0.09), 48), elip(Vec3::new(0.095, 0.083, 0.1), 48));
    let ts = ThamSoNan::default();
    let tl = truong_lech(&mau, (Vec3::splat(-0.09), Vec3::splat(0.09)), &dd, &ts);
    let goc = diem();
    let mut p = goc.clone();
    let so = nan_theo_dau(&mut p, &tl, &dich, &ts);
    let (mut gan, mut xa) = (0, 0);
    for (a, b) in goc.iter().zip(&p) {
        let dm = mau.kc(*a).0;
        if dm <= ts.gan {
            let lech = (dich.kc(*b).0 - dm).abs();
            assert!(lech <= 0.0005, "đỉnh gần da lệch {:.3} mm (d_m {:.1} mm)", lech * 1e3, dm * 1e3);
            gan += 1;
        }
        if dich.kc(*a).0 >= ts.xa {
            assert_eq!(a, b, "đỉnh cách da đích ≥ XA bị dời");
            xa += 1;
        }
    }
    println!("{so:?}; {gan} đỉnh gần, {xa} đỉnh xa");
    assert!(gan > 500 && xa > 500 && so.so_dinh > gan);
}

#[test]
#[ignore = "G-8 đã bị G-9 thay (GIAO_DIEN_TOC_TEP.md G-9); giữ làm hồ sơ"]
fn hinh_gia_trung_bit_khi_cung_dau() {
    let (mau, d) = elip(Vec3::new(0.095, 0.083, 0.1), 48);
    let ts = ThamSoNan::default();
    let tl = truong_lech(&mau, (Vec3::splat(-0.1), Vec3::splat(0.1)), &d, &ts);
    let mut p = diem();
    let so = nan_theo_dau(&mut p, &tl, &mau, &ts);
    assert!(p.iter().zip(diem()).all(|(a, b)| a.to_array().map(f32::to_bits) == b.to_array().map(f32::to_bits)));
    assert_eq!(so.so_dinh, 0);
}

fn ghi(ten: &str, s: &str) {
    let p = std::env::var("OM_RA").map(std::path::PathBuf::from).unwrap_or_else(|_| xuong_app::ghep::goc_du_an().join("xuong/_log/dot_1812h/om_dau").join(ten));
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(&p, s).unwrap();
    println!("→ {}", p.display());
}

#[test]
#[ignore = "dữ liệu thật"]
fn buoc0() {
    let c = chung::chuan_bi();
    let s = buoc0::chay(&c);
    println!("{s}");
    ghi("buoc0.txt", &s);
}

#[test]
#[ignore = "G-8 đã bị G-9 thay (GIAO_DIEN_TOC_TEP.md G-9); giữ làm hồ sơ"]
fn do_67() {
    let c = chung::chuan_bi();
    let ts = chung::tham_so();
    println!("tham số {ts:?}; trường đầu mẫu {:.1} ms", c.ms_kc_m);
    let s = do67::chay(&c, &ts);
    ghi("do.tsv", &s);
}

#[test]
#[ignore = "G-8 đã bị G-9 thay (GIAO_DIEN_TOC_TEP.md G-9); giữ làm hồ sơ"]
fn anh_6() {
    let c = chung::chuan_bi();
    let ids = ["mh_ponytail01", "mh_braid01", "mh_short04", "mh_culturalibre_hair_05", "mh_hazel_hair", "mh_bob02"];
    let loc = chung::bien("OM_KIEU");
    let ids: Vec<&str> = ids.into_iter().filter(|i| loc.as_ref().is_none_or(|b| b.split(',').any(|x| i.contains(x)))).collect();
    anh::chay(&c, &chung::tham_so(), &ids, &xuong_app::ghep::goc_du_an().join("xuong/_log/dot_1812h/om_dau/anh"));
}

// ---------------- "chồng theo mắt + chiếu xuyên tâm" (om_dau/xuyen_tam.rs) ----------------
// Hình giả: `... --test om_dau_thu -- hinh_gia_xt`; dữ liệu thật: `... --test om_dau_thu -- --ignored --nocapture do_xt`
// → `_log/dot_1812h/om_dau/do_xt_<biến thể>.tsv` + `do_xt_f.txt` (D1, D5, thời gian dựng bảng).

#[test]
fn hinh_gia_xt_cau_sang_elip() {
    use xuyen_tam::{BangXuyenTam, ThamSoXt};
    let ((mau, _), (dich, _)) = (elip(Vec3::splat(0.09), 48), elip(Vec3::new(0.095, 0.083, 0.1), 48));
    // lưới mịn (bước 2°, σ 4°) = Default của bản thử cũ; ngưỡng 0,5 mm giữ nguyên (G-9 cổng (a))
    let ts = ThamSoXt { buoc_do: 2.0, sigma_do: 4.0, ..ThamSoXt::default() };
    let t0 = std::time::Instant::now();
    let b = BangXuyenTam::dung(&mau, &dich, Vec3::ZERO, &ts);
    println!("dựng {:.0} ms, hợp lệ {:?}", t0.elapsed().as_secs_f64() * 1e3, b.hop_le);
    let goc = diem();
    let mut p = goc.clone();
    let so = b.ap(&mut p);
    let (mut gan, mut xa, mut te) = (0, 0, 0.0f32);
    for (a, q) in goc.iter().zip(&p) {
        let dm = mau.kc(*a).0;
        if dm <= ts.gan {
            te = te.max((dich.kc(*q).0 - dm).abs());
            gan += 1;
        }
        if a.length() - 0.09 >= ts.xa {
            assert_eq!(a, q, "đỉnh cao ≥ XA trên da mẫu bị dời");
            xa += 1;
        }
    }
    println!("{so:?}; {gan} đỉnh gần (lệch |d_d − d_m| lớn nhất {:.3} mm), {xa} đỉnh xa", te * 1e3);
    assert!(te <= 0.0005, "lệch {:.3} mm", te * 1e3);
    assert!(gan > 500 && xa > 500 && so.so_dinh > gan);
}

#[test]
fn hinh_gia_xt_trung_bit_khi_cung_dau() {
    use xuyen_tam::{BangXuyenTam, ThamSoXt};
    let (mau, _) = elip(Vec3::new(0.095, 0.083, 0.1), 48);
    let b = BangXuyenTam::dung(&mau, &mau, Vec3::new(0.0, 0.01, 0.0), &ThamSoXt { buoc_do: 2.0, sigma_do: 4.0, ..ThamSoXt::default() });
    let mut p = diem();
    let so = b.ap(&mut p);
    assert!(p.iter().zip(diem()).all(|(a, b)| a.to_array().map(f32::to_bits) == b.to_array().map(f32::to_bits)));
    assert_eq!(so.so_dinh, 0);
}

#[test]
#[ignore = "dữ liệu thật"]
fn do_xt() {
    use do_xt::Bien;
    use xuyen_tam::{BangXuyenTam, ThamSoXt};
    let c = chung::chuan_bi();
    let mc = do_f::moc(&c);
    let mut f = do_f::d5(&c, &mc);
    let mau = xuyen_tam::Doi(&c.kc_m, Vec3::Y * mc.dy);
    let bang = |sig: f32, gan: f32, xa: f32, o: Vec3, ben: f32| {
        let buoc_do = if ben < 0.0 { 3.0 } else { 2.0 };
        let ts = ThamSoXt { sigma_do: sig, gan: gan * 1e-3, xa: xa * 1e-3, sigma_tho_do: ben.abs(), buoc_do, ..ThamSoXt::default() };
        let t0 = std::time::Instant::now();
        let b = BangXuyenTam::dung(&mau, &c.kc, o, &ts);
        (b, t0.elapsed().as_secs_f64() * 1e3)
    };
    let mut ds = Vec::new();
    let ds_bt = [
        ("s4_40_80", 4.0, 40.0, 80.0, mc.tam_cau, 12.0), ("s8_40_80", 8.0, 40.0, 80.0, mc.tam_cau, 12.0), ("s4_60_150", 4.0, 60.0, 150.0, mc.tam_cau, 12.0),
        ("s8_60_150", 8.0, 60.0, 150.0, mc.tam_cau, 12.0), ("s4_40_80_Omat", 4.0, 40.0, 80.0, mc.tam_mat, 12.0), ("s4_40_80_khongben", 4.0, 40.0, 80.0, mc.tam_cau, 0.0),
        ("s8_40_80_luoi3", 8.0, 40.0, 80.0, mc.tam_cau, -12.0),
    ];
    for (ten, sig, gan, xa, o, ben) in ds_bt {
        let (b, ms) = bang(sig, gan, xa, o, ben);
        f += &format!("bang {ten}: dung {ms:.0} ms (profile thu), nut hop le {:?}\n", b.hop_le);
        ds.push((ten.to_string(), b));
    }
    f += "D1\tbien_the\tvung\tn\tTB_co_dau_mm\ttv_mm\tp90_mm\tmax_mm\n";
    f += &do_f::d1(&c, &mc, "truoc", 0.0, None);
    f += &do_f::d1(&c, &mc, "mat", mc.dy, None);
    for (ten, b) in &ds {
        f += &do_f::d1(&c, &mc, ten, mc.dy, Some(b));
    }
    println!("{f}");
    ghi("do_xt_f.txt", &f);
    if chung::bien("OM_CHI_F").is_some() { return }
    let mut bts: Vec<(String, Bien)> = vec![("T".into(), Bien::T), ("S".into(), Bien::S), ("mat".into(), Bien::Mat)];
    bts.extend(ds.iter().map(|(t, b)| (t.clone(), Bien::Xt(b))));
    let ra = do_xt::chay(&c, &mc, &chung::tham_so(), &bts);
    for ((ten, _), s) in bts.iter().zip(ra) {
        ghi(&format!("do_xt_{ten}.tsv"), &s);
    }
}

#[test]
#[ignore = "dữ liệu thật + GPU, ảnh ẩn"]
fn anh_xt() {
    use xuyen_tam::{BangXuyenTam, ThamSoXt};
    let c = chung::chuan_bi();
    let mc = do_f::moc(&c);
    let dy = Vec3::Y * mc.dy;
    let bx = BangXuyenTam::dung(&xuyen_tam::Doi(&c.kc_m, dy), &c.kc, mc.tam_cau, &ThamSoXt { sigma_do: 8.0, buoc_do: 3.0, ..ThamSoXt::default() });
    let day = |mut p: Vec<Vec3>| { xuong_toc::do_can::day_va_do(&mut p, &c.kc, 1e-3); p };
    let hien = |g: &[Vec3]| day(g.to_vec());
    let moi = |g: &[Vec3]| { let mut p: Vec<Vec3> = g.iter().map(|q| *q + dy).collect(); bx.ap(&mut p); day(p) };
    let mac = ["mh_long01", "mh_short04", "mh_cortu_straight_bangs", "mh_ponytail01", "mh_elvs_braid_bun", "mh_elvs_short_side_do"];
    let loc = chung::bien("OM_KIEU");
    let ids: Vec<&str> = loc.as_deref().map_or(mac.to_vec(), |l| l.split(',').collect());
    let thu = chung::bien("OM_ANH_THU").unwrap_or("anh_xt".into());
    anh::chay_ds(&c, &ids, &xuong_app::ghep::goc_du_an().join("xuong/_log/dot_1812h/om_dau").join(thu), &[("hien_nay", &hien), ("moi", &moi)]);
}

/// Thân khác (`OM_THAN` = "thanh=giá,…", nhãn `OM_NHAN`): bản đề xuất s8 lưới 3 so với T trên CÙNG thân. `OM_LIET_KE_THANH` = in thanh đầu / mặt rồi dừng.
#[test]
#[ignore = "dữ liệu thật"]
fn do_xt_than() {
    use do_xt::Bien;
    use xuyen_tam::{BangXuyenTam, ThamSoXt};
    if chung::bien("OM_LIET_KE_THANH").is_some() {
        let goc = xuong_app::ghep::goc_du_an();
        let ncm = xuong_nguon::doc_ncm::nap(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).unwrap();
        for (i, t) in ncm.thanh.ten.iter().enumerate().filter(|(_, t)| ["face", "head", "forehead", "skull"].iter().any(|k| t.to_lowercase().contains(k))) {
            println!("THANH {t} [{}..{}]", ncm.thanh.nho_nhat[i], ncm.thanh.lon_nhat[i]);
        }
        return;
    }
    let nhan = chung::bien("OM_NHAN").unwrap_or("goc".into());
    let c = chung::chuan_bi();
    let mc = do_f::moc(&c);
    let t0 = std::time::Instant::now();
    let b = BangXuyenTam::dung(&xuyen_tam::Doi(&c.kc_m, Vec3::Y * mc.dy), &c.kc, mc.tam_cau, &ThamSoXt { sigma_do: 8.0, buoc_do: 3.0, ..ThamSoXt::default() });
    let mut f = format!("than {nhan}: dy {:+.1} mm, mat_nv {:.4}, dung bang {:.0} ms, nut hop le {:?}\n", mc.dy * 1e3, mc.mat_nv, t0.elapsed().as_secs_f64() * 1e3, b.hop_le);
    f += &do_f::d1(&c, &mc, "truoc", 0.0, None);
    f += &do_f::d1(&c, &mc, "xt", mc.dy, Some(&b));
    println!("{f}");
    ghi(&format!("than/{nhan}_f.txt"), &f);
    let bts = vec![("T".to_string(), Bien::T), ("xt".to_string(), Bien::Xt(&b))];
    for ((ten, _), s) in bts.iter().zip(do_xt::chay(&c, &mc, &chung::tham_so(), &bts)) {
        ghi(&format!("than/{nhan}_{ten}.tsv"), &s);
    }
}

/// Tự kiểm thước ho_fit: đầu mẫu ≡ da nhân vật, f = id, cùng tóc ⇒ ho_fit = 0 đúng.
#[test]
fn hinh_gia_ho_fit_bang_0() {
    use do_ho_fit::{diem_mau, ho_fit, TocFit};
    let (dp, dt) = elip_luoi(Vec3::splat(0.09), 48);
    let kc = KcHop::moi(&dp, &dt, 1e-7);
    let (tp, tt) = elip_luoi(Vec3::splat(0.1), 48);
    let tt: Vec<[u32; 3]> = tt.into_iter().filter(|t| t.iter().all(|&k| tp[k as usize].y > -0.02)).collect();
    let toc = TocFit::moi(&tp, &[], &tt, -0.2);
    let ds = diem_mau(&dp, &dt, Vec3::ZERO, 0.045, -0.06);
    let che: Vec<bool> = ds.iter().map(|(p, n, _, _)| toc.che(*p, *n, None)).collect();
    let k = ho_fit(&ds, &che, &kc, &|p| p, &toc, None);
    println!("{k:?}, {} điểm, {} che", ds.len(), che.iter().filter(|x| **x).count());
    assert!(k.che_a > 0.0 && k.che_b > k.che_a);
    assert_eq!((k.fit_a, k.fit_b), (0.0, 0.0));
}

/// Thước ho_fit trên 67 kiểu × {T, s8 lưới 3}; thân theo `OM_THAN` / nhãn `OM_NHAN` → `do_ho_fit_<nhãn>_<T|xt>.tsv`.
#[test]
#[ignore = "dữ liệu thật"]
fn do_ho_fit() {
    use do_ho_fit::{diem_mau, ho_fit, TocFit};
    use xuong_app::ghep::toc_that::KhoTocThat;
    use xuong_app::kieu_ghep::KhoToc;
    use xuyen_tam::{BangXuyenTam, ThamSoXt};
    let nhan = chung::bien("OM_NHAN").unwrap_or("goc".into());
    let c = chung::chuan_bi();
    let mc = do_f::moc(&c);
    let dy = Vec3::Y * mc.dy;
    let bx = BangXuyenTam::dung(&xuyen_tam::Doi(&c.kc_m, dy), &c.kc, mc.tam_cau, &ThamSoXt { sigma_do: 8.0, buoc_do: 3.0, ..ThamSoXt::default() });
    let top_m = c.dm_m.dinh.iter().fold(f32::MIN, |a, p| a.max(p.y));
    let y_a = mc.mat_m + 0.5 * (top_m - mc.mat_m);
    let ds = diem_mau(&c.dm_m.dinh, &c.dm_m.tam, mc.tam_cau, y_a, mc.cam.1);
    println!("than {nhan}: mat mau {:.4}, dinh mau {top_m:.4}, nguong vung a {y_a:.4}; {} diem mau ({} vung a)", mc.mat_m, ds.len(), ds.iter().filter(|d| d.3).count());
    let mut k = KhoTocThat::moi(c.goc.clone());
    *k.tep().unwrap().write().unwrap() = c.b.clone();
    let loc = chung::bien("OM_KIEU");
    let cot = "id\tho_mau_a%\tfit_a%\tfit_b%\tche_a_cm2\tche_b_cm2\n";
    let (mut st, mut sx) = (cot.to_string(), cot.to_string());
    let y_min = mc.cam.1 - 0.05;
    for t in c.b.toc.iter().filter(|t| t.dau_mau.is_some() && loc.as_ref().is_none_or(|b| b.split(',').any(|x| t.id.contains(x)))) {
        k.dung(&t.id, &c.nv).expect("dựng");
        let anh = k.anh(&t.id);
        let a = anh.as_ref().map(|a| &a.anh);
        let raw = xuong_toc::nguon_toc::the_tu_nhom(&xuong_glb::kieu::doc_tep(&c.goc.join(&t.tep)).unwrap().nhan_vat, |_| true);
        let g = xuong_toc::nguon_toc::ap_ma_tran(&raw.luoi, c.m);
        let toc_m = TocFit::moi(&g.dinh, &raw.uv, &g.tam, y_min);
        let che: Vec<bool> = ds.iter().map(|(p, n, _, _)| toc_m.che(*p, *n, a)).collect();
        let mut pt = g.dinh.clone();
        xuong_toc::do_can::day_va_do(&mut pt, &c.kc, 1e-3);
        let mut px: Vec<Vec3> = g.dinh.iter().map(|q| *q + dy).collect();
        bx.ap(&mut px);
        xuong_toc::do_can::day_va_do(&mut px, &c.kc, 1e-3);
        let f_xt = |p: Vec3| { let mut v = [p + dy]; bx.ap(&mut v); v[0] };
        for (s, p, f) in [(&mut st, &pt, &(|p: Vec3| p) as &dyn Fn(Vec3) -> Vec3), (&mut sx, &px, &f_xt as &dyn Fn(Vec3) -> Vec3)] {
            let toc = TocFit::moi(p, &raw.uv, &g.tam, y_min - 0.05);
            let r = ho_fit(&ds, &che, &c.kc, f, &toc, a);
            *s += &format!("{}\t{:.2}\t{:.2}\t{:.2}\t{:.1}\t{:.1}\n", t.id, r.ho_mau, r.fit_a, r.fit_b, r.che_a * 1e4, r.che_b * 1e4);
        }
    }
    ghi(&format!("do_ho_fit_{nhan}_T.tsv"), &st);
    ghi(&format!("do_ho_fit_{nhan}_xt.tsv"), &sx);
}
