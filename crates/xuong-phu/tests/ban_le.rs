//! DA-2.5 — xương sửa khớp bản lề (khuỷu, gối): hàm vòng × múi, nướng/tính 1 khung độc lập trên khung có phụ của
//! Python, và chuỗi Rust (xoắn → bản lề → khớp cầu) so golden: khung, da, ghi, bảng K, đỉnh ở khuỷu/gối 45–140°.
//! So CHÍNH với `phu_*_f32.npz` (đầu vào ép f32, ngưỡng gốc 02_da.md); PHỤ với `phu_*.npz` (đầu vào f64, da nới 5e-6).
//! Chạy: `cargo test -p xuong-phu --release --test ban_le -- --nocapture`.

mod chung_b;

use chung_b::*;
use xuong_kieu::kieu::{tu_the_khung, ChuyenDong, DQuat, DVec3, Quat, TuThe};
use xuong_phu::ban_le::{o_vong, phan_vong, trong_so_vong, SO_VONG};
use xuong_phu::ban_le_tinh::{luy_thua64, nuong_sua_voi, tinh_sua, tra_bang, HeSo};
use xuong_phu::can::{bang_tho, K_TRAN};
use xuong_phu::kieu::BangK;

#[test]
fn ham_vong() {
    assert_eq!(phan_vong(3), [0.25f32; 4].iter().chain(&[0.5; 4]).chain(&[0.75; 4]).copied().collect::<Vec<_>>());
    let (w_t, w_d) = ([1.0, 0.6, 0.0, 0.3], [0.0, 0.4, 1.0, 0.3]);
    let w = trong_so_vong(&w_t, &w_d, &[-0.3, 0.0, 0.3, 0.05], 0.1, SO_VONG, false);
    for (v, h) in w.chunks(SO_VONG + 2).enumerate() {
        assert!((h.iter().sum::<f64>() - (w_t[v] + w_d[v])).abs() < 1e-12, "Σ hàng {v}");
    }
    assert_eq!(w[0], 1.0); // ngoài dải phía trên: giữ họ trên
    assert!((w[2 * 5 + 4] - 1.0).abs() < 1e-12); // ngoài dải phía dưới: họ dưới
    // Giữa dải (t = 0, u = 1): e = ½ → toàn bộ ở vòng 2.
    assert!((w[5 + 2] - 1.0).abs() < 1e-12);
    let bb = o_vong(&w, SO_VONG, &[[0.25; 4]; 4], 10);
    assert_eq!(bb.cot.iter().filter(|&&c| c >= 10).count(), bb.cot.len());
    assert!(bb.hang.windows(2).all(|p| p[0] <= p[1]));
}

#[test]
fn luy_thua_va_tra_bang() {
    let q = DQuat::from_axis_angle(DVec3::X, 1.2);
    assert!(luy_thua64(q, 0.5).abs_diff_eq(DQuat::from_axis_angle(DVec3::X, 0.6), 1e-14));
    assert!(luy_thua64(-q, 0.25).abs_diff_eq(DQuat::from_axis_angle(DVec3::X, 0.3), 1e-14));
    let k: Vec<f64> = (0..56).map(|i| i as f64).collect();
    let b = BangK::moi(7, 8, k).unwrap();
    let pi = std::f64::consts::PI;
    assert!((tra_bang(&b, pi / 6.0, 0.0) - 8.0).abs() < 1e-12);
    assert!((tra_bang(&b, pi / 4.0, pi / 8.0) - 12.5).abs() < 1e-12); // giữa hàng 1–2, giữa cột 0–1
    assert!((tra_bang(&b, 4.0, 2.0 * pi - pi / 8.0) - (48.0 + 7.0 * 0.5 + 0.0 * 0.5)).abs() < 1e-12); // kẹp φ, vòng ψ
}

/// Nướng + tính 1 khung trên khung có phụ CỦA PYTHON (không phụ thuộc trong_so/xoắn): kênh múi bản lề trùng golden.
#[test]
fn nuong_doc_lap_trung_vang() {
    for (ca, _) in ["phu_ong", "phu_vai", "phu_hang", "phu_antonia"].iter().flat_map(|c| hai_ban(c)) {
        let v = nap(&ca);
        let (kg, nvp, ds) = (khung(&v, "vao.khung"), nhan_vat(&v, true), tu_the(&v));
        let cd = chuyen_dong(&v, "vao", &ds);
        let mut ra = ChuyenDong::nghi(&nvp.khung, ds.len(), 30.0, "ra");
        let mut chon = vec![];
        for g in ghi_sua(&v).iter().filter(|g| g.loai == "ban_le") {
            nuong_sua_voi(g, &kg, &nvp.khung, &cd, &mut ra, HeSo::Bang, false).unwrap();
            chon.extend(g.ten.iter().map(|t| nvp.khung.vi_tri(t).unwrap()));
        }
        let (lq, lt) = so_kenh(&ra, &v, &ds, &chon);
        // tinh 1 khung: tư thế đủ xương từ golden ra.*, đặt lại múi về nghỉ rồi tính.
        let cd_ra = chuyen_dong(&v, "ra", &ds);
        let mut lech_tinh = 0.0f32;
        for f in 0..ds.len() {
            let mut tt = TuThe::default();
            tu_the_khung(&nvp, &cd_ra, f, &mut tt);
            let dung = tt.clone();
            chon.iter().for_each(|&j| tt.cuc_bo[j].r = Quat::IDENTITY);
            for g in ghi_sua(&v).iter().filter(|g| g.loai == "ban_le") {
                tinh_sua(g, &nvp.khung, &mut tt, false).unwrap();
            }
            for &j in &chon {
                let (a, b) = (tt.cuc_bo[j], dung.cuc_bo[j]);
                lech_tinh = lech_tinh.max((a.t - b.t).length()).max((a.r - if a.r.dot(b.r) < 0.0 { -b.r } else { b.r }).length());
            }
        }
        println!("DO ban_le nuong {ca}: xoay {lq:e}, tinh_tien {lt:e} m; tinh 1 khung {lech_tinh:e}");
        assert!(lq <= 1e-6 && lt <= 1e-6 && lech_tinh <= 2e-6);
    }
}

/// Chuỗi Rust trên `vao.*` (cần trong_so/xoắn của nhóm A): khung, da, ghi bản lề, bảng K, đỉnh.
#[test]
fn chuoi_trung_vang() {
    let mut dinh_max = 0.0f64;
    for (ca, f32) in ["phu_ong", "phu_vai", "phu_hang", "phu_antonia"].iter().flat_map(|c| hai_ban(c)) {
        let v = nap(&ca);
        let c = chay_chuoi(&v);
        let lk = so_khung(&c.cuoi.khung, &v);
        let (lw, khac) = so_da(c.cuoi.da.as_ref().unwrap(), &v);
        let vang: Vec<_> = ghi_sua(&v).into_iter().filter(|g| g.loai == "ban_le").collect();
        let rust: Vec<_> = c.ghi.iter().filter(|g| g.loai == "ban_le").collect();
        assert_eq!(rust.len(), vang.len(), "{ca}: số khớp bản lề");
        let (mut lg, mut lb, mut lat, mut s180, mut lca) = (0.0f64, 0.0f64, 0, 0, 0.0f64);
        for (a, b) in rust.iter().zip(&vang) {
            assert_eq!((&a.tren, &a.duoi, &a.ten, &a.he_so, a.hinh), (&b.tren, &b.duoi, &b.ten, &b.he_so, b.hinh));
            lg = lg.max(((a.ban_kinh - b.ban_kinh).abs()).max((a.rong - b.rong).abs()) as f64);
            let tho = bang_tho(&c.sau_ban_le, a, K_TRAN).unwrap();
            let (m, l, s) = so_bang(&tho, b.bang_k.as_ref().unwrap());
            (lb, lat, s180) = (lb.max(m), lat + l, s180 + s.len());
            lca = lca.max(so_bang_ca(&tho, b.bang_k.as_ref().unwrap()));
        }
        println!("DO ban_le chuoi {ca}: khung {lk:e}, da w {lw:e} ({khac} đỉnh khác tập), ban_kinh/rong {lg:e}, \
                  bang_k {lb:e} (+{lat} ô lật làm tròn, {s180} ô φ=180°; mọi ô kể cả φ=180° {lca:e})");
        // da: CHÍNH (`_f32`, đầu vào ép f32 như NhanVat) 1e-6 của 02_da.md. PHỤ (đầu vào f64) 5e-6: đỉnh làm tròn f32
        // (~1e-7 m) → w lệch ~1e-7/r ≈ 2e-6 ở vùng dốc (cos², kẹp dải) — không phải lỗi thuật toán
        // (kiem/bien_ban/DA-2.5.toml: Rust lệch 0 so Python ép f32).
        let nguong_da = if f32 { 1e-6 } else { 5e-6 };
        assert!(lk <= 1e-6 && lw <= nguong_da && khac == 0 && lg <= 1e-6 && lb <= 1e-6, "{ca}: da {lw:e} bang_k {lb:e}");
        // Bản f32: hàng φ = 180° cũng trùng (không còn ô suy biến); chỉ còn ô lật làm tròn 5 số lẻ (thô lệch ≤ 6e-6).
        assert!(!f32 || s180 == 0, "{ca}: {s180} ô φ=180° khác golden f32");
        dinh_max = dinh_max.max(so_dinh_chuoi(&ca, &v, &c));
    }
    println!("DO ban_le TONG dinh max = {dinh_max:e} m");
}

/// Đỉnh LBS sau nướng (chuỗi Rust) so golden; Antonia chỉ các tư thế khuỷu/gối (đáp án đỉnh ở tệp riêng).
fn so_dinh_chuoi(ca: &str, v: &xuong_vang::kieu::Vang, c: &Chuoi) -> f64 {
    let antonia = ca.starts_with("phu_antonia");
    let ds: Vec<String> = tu_the(v).into_iter().filter(|t| !antonia || t.starts_with("khuyu_") || t == "goi_120")
        .collect();
    let cd = xuong_phu::kieu::nuong(&c.cuoi, &chuyen_dong(v, "vao", &ds));
    let mut m = 0.0f64;
    for (f, t) in ds.iter().enumerate() {
        let d = dinh_lbs(&c.cuoi, &cd, f);
        let l = if antonia { lech_dinh(&d, &nap(&format!("{ca}_{t}")), t) } else { lech_dinh(&d, v, t) };
        println!("DO ban_le dinh {ca} {t}: {l:e} m");
        assert!(l <= 1e-5, "{ca} {t}: đỉnh lệch {l:e} m");
        m = m.max(l);
    }
    m
}
