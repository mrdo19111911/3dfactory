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
#[ignore = "dữ liệu thật"]
fn do_67() {
    let c = chung::chuan_bi();
    let ts = chung::tham_so();
    println!("tham số {ts:?}; trường đầu mẫu {:.1} ms", c.ms_kc_m);
    let s = do67::chay(&c, &ts);
    ghi("do.tsv", &s);
}

#[test]
#[ignore = "dữ liệu thật + GPU, ảnh ẩn"]
fn anh_6() {
    let c = chung::chuan_bi();
    let ids = ["mh_ponytail01", "mh_braid01", "mh_short04", "mh_culturalibre_hair_05", "mh_hazel_hair", "mh_bob02"];
    let loc = chung::bien("OM_KIEU");
    let ids: Vec<&str> = ids.into_iter().filter(|i| loc.as_ref().is_none_or(|b| b.split(',').any(|x| i.contains(x)))).collect();
    anh::chay(&c, &chung::tham_so(), &ids, &xuong_app::ghep::goc_du_an().join("xuong/_log/dot_1812h/om_dau/anh"));
}
