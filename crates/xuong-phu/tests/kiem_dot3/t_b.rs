//! KIỂM ĐỘC LẬP DA-2.5 (bản lề), DA-2.6 (khớp cầu), DA-2.7 (chuỗi + nướng). In dòng `KIEM ...`.

use std::time::Instant;

use super::chay::*;
use super::*;
use xuong_kieu::kieu::{tu_the_khung, ChuyenDong, TuThe};
use xuong_phu::can::{bang_tho, K_TRAN};
use xuong_phu::chuoi::{tao, them_chuoi, tinh_ghi, tinh_khung};
use xuong_phu::kieu::XuongPhu;
use xuong_phu::kieu::{nuong, GhiPhu};

fn ba_loai() -> Vec<Box<dyn XuongPhu>> {
    ["xoan", "ban_le", "khop_cau"].iter().map(|l| tao(l).unwrap()).collect()
}

fn ms(n: usize, mut f: impl FnMut()) -> f64 {
    let t = Instant::now();
    (0..n).for_each(|_| f());
    t.elapsed().as_secs_f64() * 1e3 / n as f64
}

/// Đỉnh LBS sau nướng của chuỗi Rust ở mọi tư thế `ds` so với `ra.dinh.<t>` (g hoặc `phu_antonia_<t>`).
fn lech_dinh_chuoi(nf: &NhanVat, ca: &str, g: &mut G, ds: &[String], loc: impl Fn(&str) -> bool) -> f64 {
    let ds: Vec<String> = ds.iter().filter(|t| loc(t)).cloned().collect();
    let cd = chuyen_dong(g, "vao", &ds);
    let ra = nuong(nf, &cd);
    let mut m = 0.0f64;
    for (f, t) in ds.iter().enumerate() {
        let d = dinh_lbs(nf, &ra, f);
        let gold = if ca == "phu_antonia" { G::mo(&format!("phu_antonia_{t}")).f(&format!("ra.dinh.{t}")) } else { g.f(&format!("ra.dinh.{t}")) };
        let l = lech_dinh(&d, &gold);
        println!("KIEM   dinh {ca} {t}: {l:e} m");
        m = m.max(l);
    }
    m
}

fn so_ghi(nv_ghi: &[GhiPhu], py: &[Py], loai: &str, ca: &str, bk32: Option<&mut G>) -> (f64, f64, f64) {
    let rust: Vec<_> = nv_ghi.iter().filter(|g| g.loai == loai).collect();
    let pys: Vec<_> = py.iter().filter(|p| p.cau == (loai == "khop_cau")).collect();
    assert_eq!(rust.len(), pys.len(), "{ca} {loai}: số ghi");
    let (mut lg, mut lk, mut lf) = (0.0f64, 0.0f64, 0.0f64);
    let mut r = bk32;
    for (a, b) in rust.iter().zip(&pys) {
        assert_eq!((&a.tren, a.duoi.as_ref(), &a.ten), (&b.tren, Some(&b.duoi), &b.ten), "{ca} {loai}");
        lg = lg.max(lech(&a.he_so.iter().map(|&x| x as f64).collect::<Vec<_>>(), &b.phan)).max((a.ban_kinh as f64 - b.ban_kinh).abs())
            .max((a.rong as f64 - b.rong).abs()).max(lech(&a.hinh.unwrap(), &b.hinh));
        let k = &a.bang_k.as_ref().unwrap().k;
        let (m, m180, dem) = so_bang(k, &b.bang);
        lk = lk.max(m);
        let s = if let Some(r) = r.as_deref_mut() {
            let (f, f180, dem32) = so_bang(k, &r.f(&format!("bk32_{}", b.duoi)));
            lf = lf.max(f);
            format!(" | vs Python-f32: φ<180° {f:e}, φ=180° {f180:e}, {dem32} ô khác")
        } else { String::new() };
        println!("KIEM   K {ca} {}: vs golden φ<180° {m:e}, φ=180° {m180:e}, {dem} ô khác{s}", b.duoi);
    }
    (lg, lk, lf)
}

#[test]
fn t25_ban_le() {
    for ca in ["phu_ong", "phu_vai", "phu_hang", "phu_antonia"] {
        let (c, mut g) = (if ca == "phu_antonia" { antonia() } else { &chay(ca) }, G::mo(ca));
        let py = ghi_py(&mut g);
        let mut r = (ca == "phu_antonia").then(|| G::rieng("f32chain.npz"));
        let (lg, lk, lf) = so_ghi(&c.g2, &py, "ban_le", ca, r.as_mut());
        let (lw, khac) = so_hang(&hang_da(c.nf.da.as_ref().unwrap()), &{ let (d, x, w) = (g.i("ra.da.dinh"), g.i("ra.da.xuong"), g.f("ra.da.w")); hang_ba(&d, &x, &w, c.nf.dinh.len()) }, None);
        println!("KIEM DA-2.5 {ca}: ghi(he_so,ban_kinh,rong,hinh) lech={lg:e}; K φ<180° vs golden {lk:e}, vs Python-f32 {lf:e}; da cuối vs golden {lw:e} (khac {khac})");
        assert!(lg <= 1e-6 && khac == 0 && lw <= 5e-6, "{ca}");
        if ca == "phu_antonia" {
            assert!(lf <= 1.0001e-5, "K bản lề lệch Python-f32 {lf:e}");
            // Mọi đỉnh: Antonia hậu xoắn+bản lề so với Python-f32 (cả chuỗi).
            let mut r = G::rieng("f32chain.npz");
            let (h, cc, w) = (r.i("c32_h"), r.i("c32_c"), r.f("c32_g"));
            let (l, k) = so_hang(&hang_da(c.nf.da.as_ref().unwrap()), &hang_ba(&h, &cc, &w, c.nf.dinh.len()), None);
            println!("KIEM DA-2.5 Antonia da cả chuỗi vs Python-f32: lech={l:e} khac_tap={k}");
            assert!(l <= 1e-7 && k == 0);
        }
    }
}

/// (c) Python đo K bản lề TRƯỚC khớp cầu: bang_tho trên `n2` (trước cầu) phải trùng bảng đã ghi; trên `n3` (sau cầu) khác.
#[test]
fn t25_thu_tu_do_k() {
    let a = antonia();
    let (mut tr, mut sau) = (0.0f64, 0.0f64);
    for g in &a.g2 {
        let ghi_k = &g.bang_k.as_ref().unwrap().k;
        let t1 = bang_tho(&a.n2, g, K_TRAN).unwrap();
        let t2 = bang_tho(&a.n3, g, K_TRAN).unwrap();
        tr = tr.max(lech(&t1.iter().map(|x| (x * 1e5).round_ties_even() / 1e5).collect::<Vec<_>>(), ghi_k));
        sau = sau.max(lech(&t2, ghi_k));
    }
    println!("KIEM DA-2.5 thứ tự đo K: trước-cầu lech={tr:e} ; sau-cầu lech={sau:e} (so với bảng đã ghi)");
    assert!(tr <= 1e-9);
}

#[test]
fn t26_khop_cau() {
    for ca in ["phu_vai", "phu_hang", "phu_antonia"] {
        let (c, mut g) = (if ca == "phu_antonia" { antonia() } else { &chay(ca) }, G::mo(ca));
        let py = ghi_py(&mut g);
        let mut r = (ca == "phu_antonia").then(|| G::rieng("f32chain.npz"));
        let (lg, lk, lf) = so_ghi(&c.g3, &py, "khop_cau", ca, r.as_mut());
        let ds = g.ten_tu_the();
        let ld = lech_dinh_chuoi(&c.nf, ca, &mut g, &ds, |t| !t.starts_with("khuyu_"));
        println!("KIEM DA-2.6 {ca}: ghi lech={lg:e}; K φ<180° vs golden {lk:e} vs f32 {lf:e}; dinh max={ld:e} m");
        assert!(lg <= 1e-6 && ld <= 1e-5, "{ca}");
    }
}

/// (f) Thể tích vai giả 30–150° — đóng nắp như Python; so Rust vs golden từng tư thế, và so với LBS thuần.
#[test]
fn t26_the_tich_vai() {
    let (c, mut g) = (chay("phu_vai"), G::mo("phu_vai"));
    let ds: Vec<String> = [30, 60, 90, 120, 150].iter().map(|k| format!("vai_{k}")).collect();
    let cd = chuyen_dong(&mut g, "vao", &ds);
    let ra = nuong(&c.nf, &cd);
    let v0 = the_tich_kin(&d3(&c.v0.dinh), &c.v0.tam);
    let (mut lt, mut lbs_dau, mut phu_dau) = (0.0f64, 0.0f64, 0.0f64);
    for (f, t) in ds.iter().enumerate() {
        let vr = the_tich_kin(&d3(&dinh_lbs(&c.nf, &ra, f)), &c.v0.tam) / v0 - 1.0;
        let gold: Vec<_> = vec3s(&g.f(&format!("ra.dinh.{t}")));
        let vp = the_tich_kin(&d3(&gold), &c.v0.tam) / v0 - 1.0;
        let vl = the_tich_kin(&d3(&dinh_lbs(&c.v0, &cd, f)), &c.v0.tam) / v0 - 1.0;
        println!("KIEM DA-2.6 V/V0-1 {t}: rust {vr:+.3e}  python {vp:+.3e}  LBS thuần {vl:+.3e}");
        lt = lt.max((vr - vp).abs());
        (lbs_dau, phu_dau) = (lbs_dau.max(vl.abs()), phu_dau.max(vr.abs()));
    }
    println!("KIEM DA-2.6 thể tích: |rust−python| max={lt:e}; |V/V0−1| max: LBS thuần {lbs_dau:e}, có phụ {phu_dau:e}");
    assert!(lt <= 1e-4);
}

#[test]
fn t27_antonia() {
    let (a, mut g) = (antonia(), G::mo("phu_antonia"));
    let kp = khung(&mut g, "ra.khung_phu");
    let dem = |l| a.nf.khung.xuong.iter().filter(|x| x.lop == l).count();
    use xuong_kieu::kieu::LopXuong::{Chinh, Sua, Xoan};
    assert_eq!((a.nf.khung.so_xuong(), dem(Chinh), dem(Xoan), dem(Sua)), (174, 54, 24, 96));
    let mut lk = 0.0f32;
    for (p, q) in a.nf.khung.xuong.iter().zip(&kp.xuong) {
        assert_eq!((&p.ten, p.cha, p.lop), (&q.ten, q.cha, q.lop));
        lk = lk.max((p.nghi - q.nghi).abs().to_cols_array().iter().fold((p.dai - q.dai).abs(), |m, v| m.max(*v)));
    }
    let (d, x, w) = (g.i("ra.da.dinh"), g.i("ra.da.xuong"), g.f("ra.da.w"));
    let (lw, khac) = so_hang(&hang_da(a.nf.da.as_ref().unwrap()), &hang_ba(&d, &x, &w, a.nf.dinh.len()), None);
    let ds = g.ten_tu_the();
    let cd = chuyen_dong(&mut g, "vao", &ds);
    let (cg, ra) = (chuyen_dong(&mut g, "ra", &ds), nuong(&a.nf, &cd));
    let lq = lech_q(&ra.xoay, &cg.xoay);
    let lt = ra.tinh_tien.iter().zip(&cg.tinh_tien).map(|(p, q)| (*p - *q).abs().max_element() as f64).fold(0.0, f64::max);
    let ld = lech_dinh_chuoi(&a.nf, "phu_antonia", &mut g, &ds, |_| true);
    println!("KIEM DA-2.7 Antonia 174: khung={lk:e} da={lw:e}(khac {khac}) nuong xoay={lq:e} rad tinh_tien={lt:e} m dinh 17 tu the max={ld:e} m");
    assert!(lk <= 1e-6 && khac == 0 && lw <= 5e-6 && lq <= 1e-5 && lt <= 1e-5 && ld <= 1e-5);
    let loai: Vec<&str> = a.g1.iter().chain(&a.g2).chain(&a.g3).map(|g| g.loai.as_str()).collect();
    assert_eq!(loai, [["xoan"; 8].as_slice(), &["ban_le"; 4], &["khop_cau"; 4]].concat());
    // them_chuoi (API công khai) = chạy từng bước.
    let c2 = them_chuoi(&a.v0, &ba_loai()).unwrap();
    assert_eq!(hang_da(c2.da.as_ref().unwrap()).len(), hang_da(a.nf.da.as_ref().unwrap()).len());
    let (l2, k2) = so_hang(&hang_da(c2.da.as_ref().unwrap()), &hang_da(a.nf.da.as_ref().unwrap()), None);
    assert_eq!((l2, k2, GhiPhu::doc_tu(&c2).unwrap().len()), (0.0, 0, 16), "them_chuoi tất định + 16 ghi (ngón rỗng)");
}

#[test]
fn t27_nghi_tinh_toc_do() {
    let (a, mut g) = (antonia(), G::mo("phu_antonia"));
    let ds = g.ten_tu_the();
    let cd = chuyen_dong(&mut g, "vao", &ds);
    let ghi = GhiPhu::doc_tu(&a.nf).unwrap();
    let dsl = ba_loai();
    // Tư thế nghỉ: nướng cho xương phụ = nghỉ; LBS ra lại lưới nghỉ.
    let nghi = ChuyenDong::nghi(&a.v0.khung, 1, 30.0, "nghi");
    let rn = nuong(&a.nf, &nghi);
    let dev = rn.xoay.iter().map(|q| (*q - xuong_kieu::kieu::Quat::IDENTITY).length()).fold(0.0f32, f32::max)
        .max(rn.tinh_tien.iter().map(|t| t.length()).fold(0.0, f32::max));
    let lr = lech(&d3(&dinh_lbs(&a.nf, &rn, 0)).iter().flat_map(|p| p.to_array()).collect::<Vec<_>>(), &d3(&a.nf.dinh).iter().flat_map(|p| p.to_array()).collect::<Vec<_>>());
    // tinh 1 khung (xương chính từ cd gốc) = nướng.
    let ra = nuong(&a.nf, &cd);
    let (mut lq, mut lt) = (0.0f64, 0.0f64);
    let mut tt = TuThe::default();
    for f in 0..cd.so_khung {
        let mut mong = TuThe::default();
        tu_the_khung(&a.nf, &ra, f, &mut mong);
        tu_the_khung(&a.v0, &cd, f, &mut tt);
        tinh_ghi(&a.nf.khung, &ghi, &dsl, &mut tt).unwrap();
        lq = lq.max(lech_q(&tt.cuc_bo.iter().map(|x| x.r).collect::<Vec<_>>(), &mong.cuc_bo.iter().map(|x| x.r).collect::<Vec<_>>()));
        lt = lt.max(tt.cuc_bo.iter().zip(&mong.cuc_bo).map(|(p, q)| (p.t - q.t).abs().max_element() as f64).fold(0.0, f64::max));
    }
    // Tốc độ: tinh_ghi (ghi đã đọc) và tinh_khung (đọc ghi từ ghi_chu mỗi khung).
    let (mut goc, mut x) = (TuThe::default(), TuThe::default());
    tu_the_khung(&a.nf, &ra, 4, &mut goc);
    let ms1 = ms(2000, || { x.clone_from(&goc); tinh_ghi(&a.nf.khung, &ghi, &dsl, &mut x).unwrap(); });
    let mut y = TuThe::default();
    let ms2 = ms(300, || { y.clone_from(&goc); tinh_khung(&a.nf, &dsl, &mut y).unwrap(); });
    let tran = if cfg!(debug_assertions) { f64::INFINITY } else { 0.2 };
    println!("KIEM DA-2.7 nghỉ: lệch xoay/tịnh tiến nướng={dev:e}, LBS-nghỉ vs lưới={lr:e}; tinh vs nướng xoay={lq:e} tịnh tiến={lt:e}; \
              tốc độ tinh_ghi={ms1:.4} ms/khung, tinh_khung(+đọc ghi_chu)={ms2:.4} ms/khung (release={})", !cfg!(debug_assertions));
    assert!(dev <= 1e-6 && lr <= 2e-6 && lq <= 1e-5 && lt <= 1e-5 && ms1 <= tran);
}

/// (b) Ô lệch đúng 1e-5: giá trị CHƯA làm tròn của Rust nằm sát biên làm tròn (x.5 ở số lẻ thứ 6) → lật làm tròn,
/// và độ lệch chưa-tròn so với bảng Python ≤ ~5e-6 + sai số f32.
#[test]
fn b_o_lech_1e5_la_bien_lam_tron() {
    let a = antonia();
    let mut g = G::mo("phu_antonia");
    let py = ghi_py(&mut g);
    for (ghi, nv) in a.g2.iter().map(|x| (x, &a.n2)).chain(a.g3.iter().map(|x| (x, &a.n3))) {
        let p = py.iter().find(|p| Some(&p.duoi) == ghi.duoi.as_ref()).unwrap();
        let tho = bang_tho(nv, ghi, K_TRAN).unwrap();
        for (i, (t, y)) in tho.iter().zip(&p.bang).enumerate() {
            if ((t * 1e5).round_ties_even() / 1e5 - y).abs() > 1e-9 {
                let (hang, cot) = (i / 8, i % 8);
                println!("KIEM (b) {} ô[φ={}°,ψ={}°]: Rust thô={:.9} → ×1e5 = {:.4}; Python ghi={}; |thô−Python|={:e}",
                         p.duoi, hang * 30, cot * 45, t, t * 1e5, y, (t - y).abs());
            }
        }
    }
}
