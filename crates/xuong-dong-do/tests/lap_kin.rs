//! Test DONG-7.2 — đo lặp kín (T-lap ≤ 1,5).

use xuong_dong::gia::{con_lac_gia, khung_gia};
use xuong_dong_do::gia::ra_nghi_gia;
use xuong_dong_do::kieu::*;
use xuong_dong_do::lap_kin::ti_so_lap_mang;

const NGUONG_LAP: f64 = 1.5;

/// Con lắc cánh tay trái đủ MỘT chu kỳ trong `so_khung` khung (30 fps), đánh dấu lặp kín.
fn con_lac_kin(k: &BoKhung, so_khung: usize, them: usize) -> ChuyenDong {
    let i = k.vrm_xuong(TenVrm::LeftUpperArm).unwrap();
    let mut cd = con_lac_gia(k, i, 0.5, 30.0 / so_khung as f64, so_khung + them, 30.0);
    cd.lap = true;
    cd
}

/// Giữ `n` khung đầu.
fn cat(cd: &ChuyenDong, n: usize) -> ChuyenDong {
    let mut c = cd.clone();
    let o = n * c.so_xuong;
    c.so_khung = n;
    c.xoay.truncate(o);
    c.tinh_tien.truncate(o);
    c
}

#[test]
fn clip_kin_pass_cat_lech_fail() {
    let k = khung_gia(0, true, &[]);
    let kin = con_lac_kin(&k, 30, 0);
    let r_kin = do_lap(&k, &kin);
    let bo_cuoi = do_lap(&k, &cat(&kin, 29));
    let lap_dau = do_lap(&k, &con_lac_kin(&k, 30, 1));
    eprintln!("lap: kin = {r_kin:.4}, bo khung cuoi = {bo_cuoi:.4}, lap lai khung dau = {lap_dau:.4}");
    assert!(r_kin <= NGUONG_LAP, "clip kín {r_kin}");
    assert!(bo_cuoi > NGUONG_LAP, "bỏ khung cuối {bo_cuoi}");
    assert!(lap_dau > NGUONG_LAP, "lặp lại khung đầu {lap_dau}");
}

#[test]
fn van_toc_bat_khung_dau_lap_lai() {
    // Lặp lại khung đầu: bước vị trí ở mối nối = 0, chỉ sai phân bậc hai bắt được.
    let k = khung_gia(0, true, &[]);
    let cd = con_lac_kin(&k, 30, 1);
    let p = vi_tri_khop(&k, &cd);
    let (r_p, r_v) = ti_so_lap_mang(&p, k.so_xuong(), V3::ZERO);
    eprintln!("lap lai khung dau: r_p = {r_p:.4}, r_v = {r_v:.4}");
    assert!(r_p <= NGUONG_LAP);
    assert!(r_v > NGUONG_LAP);
}

#[test]
fn clip_khong_lap_tra_0() {
    let k = khung_gia(0, true, &[]);
    let mut cd = cat(&con_lac_kin(&k, 30, 0), 20);
    cd.lap = false;
    assert_eq!(do_lap(&k, &cd), 0.0);
}

#[test]
fn dung_nghi_va_clip_ngan() {
    let k = khung_gia(0, false, &[]);
    for n in [0, 1, 2, 3, 10] {
        let r = do_lap(&k, &ra_nghi_gia(&k, n).cd);
        assert_eq!(r, 0.0, "{n} khung");
    }
    for n in [1, 2] {
        let r = do_lap(&k, &con_lac_kin(&k, n, 0));
        assert!(r.is_finite(), "con lắc {n} khung: {r}");
    }
}

/// Đi tới: gốc trôi đều theo TRUOC + con lắc kín. Có `tai_cho=false` (có/không quãng đường) → PASS;
/// coi như tại chỗ → FAIL (mối nối nhảy lùi cả quãng).
#[test]
fn di_toi_tru_quang_duong() {
    let k = khung_gia(0, true, &[]);
    let (f, v) = (30usize, 1.2f64);
    let mut cd = con_lac_kin(&k, f, 0);
    for i in 0..f {
        let o = cd.o(i, 0);
        cd.tinh_tien[o] = glam::Vec3::new(0.0, 0.0, (v * i as f64 / 30.0) as f32);
    }
    let tai_cho = do_lap(&k, &cd);
    cd.meta.insert("tai_cho".into(), "false".into());
    let uoc = do_lap(&k, &cd);
    cd.meta.insert("quang_duong_chu_ky".into(), format!("{}", v * f as f64 / 30.0));
    let co_qd = do_lap(&k, &cd);
    eprintln!("di toi: tai_cho = {tai_cho:.3}, uoc = {uoc:.4}, co quang duong = {co_qd:.4}");
    assert!(tai_cho > NGUONG_LAP);
    assert!(uoc <= NGUONG_LAP);
    assert!(co_qd <= NGUONG_LAP);
}

#[test]
fn mang_thuan_vong_tron() {
    // Một điểm chạy đều trên vòng tròn N khung: kín ⇒ r_p ≈ 1, r_v ≈ 1.
    let n = 24;
    let p: Vec<V3> =
        (0..n).map(|f| (std::f64::consts::TAU * f as f64 / n as f64).sin_cos()).map(|(s, c)| V3::new(c, 0.0, s)).collect();
    let (r_p, r_v) = ti_so_lap_mang(&p, 1, V3::ZERO);
    assert!((r_p - 1.0).abs() < 1e-9 && (r_v - 1.0).abs() < 1e-9, "{r_p} {r_v}");
    let (r_p, _) = ti_so_lap_mang(&p[..n - 1], 1, V3::ZERO);
    assert!(r_p > NGUONG_LAP);
}
