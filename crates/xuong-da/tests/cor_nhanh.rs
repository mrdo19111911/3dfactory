//! Test DA-1.5 (tăng tốc tâm xoay): lệch bản thô ≤ 1e-6 m (thực tế trùng bit) trên ống giả, lưới ngẫu nhiên, mẫu
//! đỉnh Antonia; mọi số luồng trùng bit; Antonia ≤ 3 s với 8 luồng (`--release -- --ignored --nocapture`).

mod chung_cor;

use chung_cor::*;
use std::time::Instant;
use xuong_da::cor_tam::{dung_tam_giac, hang_thua, tam_mot_dinh, HangThua};
use xuong_da::gia;
use xuong_da::kieu::*;

/// (lệch lớn nhất m, số đỉnh khác bit, cờ co_tam khớp).
fn so(a: &TamXoay, b: &TamXoay) -> (f32, usize, bool) {
    let khac = a.tam.iter().zip(&b.tam).filter(|(p, q)| p.to_array().map(f32::to_bits) != q.to_array().map(f32::to_bits)).count();
    (lech(&a.tam, &b.tam), khac, a.co_tam == b.co_tam)
}

/// (1) Ống giả + lưới ngẫu nhiên: nhanh = thô (≤ 1e-6, báo số đỉnh khác bit), mọi số luồng như nhau.
#[test]
fn trung_ban_tho() {
    let ca = [gia::ong_2_xuong(), gia::ong_3_xuong(), gia::ong_cung(3), luoi_ngau(40, 12, 7), luoi_ngau(30, 5, 11)];
    for nv in ca {
        let tho = tinh_tam(&nv, SIGMA_MAC_DINH);
        for so_luong in [0usize, 1, 3, 8] {
            let nhanh = tinh_tam_nhanh(&nv, SIGMA_MAC_DINH, so_luong);
            let (l, khac, co) = so(&tho, &nhanh);
            if so_luong == 1 {
                println!("{}: lệch thô {l:e} m, {khac} đỉnh khác bit / {}", nv.ten, nv.dinh.len());
            }
            assert!(l <= 1e-6 && co, "{} {so_luong} luồng: lệch {l:e}, co_tam khớp {co}", nv.ten);
        }
    }
}

/// (2) σ ≤ 0 → mặc định; không da → tâm = đỉnh, co_tam = false (như bản thô).
#[test]
fn bien_nhu_ban_tho() {
    let nv = gia::ong_2_xuong();
    assert_eq!(tinh_tam_nhanh(&nv, 0.0, 2), tinh_tam(&nv, SIGMA_MAC_DINH));
    let mut k = nv.clone();
    k.da = None;
    assert_eq!(tinh_tam_nhanh(&k, SIGMA_MAC_DINH, 4), tinh_tam(&k, SIGMA_MAC_DINH));
}

/// Bản thô trên một mẫu đỉnh (bản thô cả lưới Antonia quá chậm): mỗi `buoc` đỉnh ≥ 2 xương lấy một.
fn tho_mau(nv: &NhanVat, buoc: usize) -> Vec<(usize, Vec3, bool)> {
    let hang: Vec<HangThua> = (0..nv.dinh.len()).map(|i| hang_thua(nv.da.as_ref(), i)).collect();
    let tg = dung_tam_giac(&nv.dinh, &nv.tam, &hang);
    let s = SIGMA_MAC_DINH as f64;
    (0..nv.dinh.len())
        .filter(|&i| hang[i].len() >= 2)
        .step_by(buoc)
        .map(|i| {
            let (c, co) = tam_mot_dinh(&hang[i], nv.dinh[i], &tg, 1.0 / (s * s));
            (i, c, co)
        })
        .collect()
}

fn so_mau(nv: &NhanVat, nhanh: &TamXoay, buoc: usize) -> (usize, f32) {
    let mau = tho_mau(nv, buoc);
    let mut l = 0f32;
    for &(i, c, co) in &mau {
        assert_eq!(nhanh.co_tam[i], co, "đỉnh {i}");
        l = l.max((nhanh.tam[i] - c).length());
    }
    (mau.len(), l)
}

/// (3) Antonia 54 xương: mẫu đỉnh trộn so bản thô ≤ 1e-6. Chậm ở debug (~ phút) → `--release -- --ignored`.
#[test]
#[ignore = "chậm ở debug (~ phút), chạy tay: --release -- --ignored"]
fn antonia_trung_tho_va_toc_do() {
    let mut ca = Vec::new();
    if let Some((nv, _, _)) = antonia_54() {
        ca.push(nv);
    }
    if let Some(a) = antonia_phu() {
        ca.push(a.nv);
    }
    for nv in &ca {
        let t = Instant::now();
        let nhanh = tinh_tam_nhanh(nv, SIGMA_MAC_DINH, 8);
        let s = t.elapsed().as_secs_f64();
        let t1 = Instant::now();
        let mot = tinh_tam_nhanh(nv, SIGMA_MAC_DINH, 1);
        let s1 = t1.elapsed().as_secs_f64();
        assert_eq!(nhanh, mot, "8 luồng ≠ 1 luồng");
        let (n_mau, l) = so_mau(nv, &nhanh, 40);
        let co = nhanh.co_tam.iter().filter(|&&c| c).count();
        println!("{}: {} đỉnh, 8 luồng {s:.3} s, 1 luồng {s1:.3} s; mẫu {n_mau} đỉnh trộn lệch thô {l:e} m; co_tam {co}", nv.ten, nv.dinh.len());
        assert!(l <= 1e-6, "lệch thô {l:e}");
        assert!(s <= 3.0, "8 luồng {s:.3} s > 3 s");
    }
}
