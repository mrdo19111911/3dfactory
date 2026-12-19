//! Test đơn vị của `dong_hoc` (không cần file golden) + đo thời gian `the_gioi` 800 xương (`#[ignore]`).

use super::*;
use crate::gia::{chuyen_dong_gia, nhan_vat_gia};
use crate::khung::{LopXuong, Xuong};
use glam::Quat;

fn gan(a: Mat4, b: Mat4, sai: f32) -> bool {
    a.abs_diff_eq(b, sai)
}

#[test]
fn nghi_cuc_bo_cua_ong_gia() {
    let nv = nhan_vat_gia(12, 25);
    let n = nghi_cuc_bo(&nv.khung);
    assert_eq!(n.len(), 4);
    // Xương con nằm thẳng hàng với cha: không xoay, đầu con = đuôi cha (trục Y cục bộ của cha).
    for (b, dai_cha) in [(1usize, 0.1f32), (2, 0.30), (3, 0.25)] {
        assert!(n[b].t.abs_diff_eq(Vec3::new(0.0, dai_cha, 0.0), 1e-6), "xương {b}: {:?}", n[b].t);
        assert!(n[b].r.abs_diff_eq(Quat::IDENTITY, 1e-6));
        assert!(n[b].r.w >= 0.0);
    }
    assert!(n[0].t.abs_diff_eq(Vec3::new(-0.1, 1.2, 0.0), 1e-6));
}

#[test]
fn tu_the_nghi_cho_lai_ma_tran_nghi_va_da_don_vi() {
    let nv = nhan_vat_gia(12, 25);
    let mut tg = Vec::new();
    the_gioi(&nv.khung, &nv.tu_the_nghi(), &mut tg);
    for (w, x) in tg.iter().zip(&nv.khung.xuong) {
        assert!(gan(*w, x.nghi, 1e-6));
    }
    let mut m = Vec::new();
    ma_tran_da(&nv.khung, &tg, &mut m);
    assert!(m.iter().all(|m| gan(*m, Mat4::IDENTITY, 1e-6)));
}

#[test]
fn the_gioi_chuyen_dong_khop_tung_khung() {
    let nv = nhan_vat_gia(12, 25);
    let cd = chuyen_dong_gia(&nv, 16);
    let mut tat_ca = Vec::new();
    the_gioi_chuyen_dong(&nv.khung, &cd, &mut tat_ca);
    assert_eq!(tat_ca.len(), 16 * 4);
    let (mut tt, mut w) = (TuThe::default(), Vec::new());
    for f in 0..16 {
        tu_the_khung(&nv, &cd, f, &mut tt);
        assert_eq!(tt.hinh, vec![cd.hinh[0].1[f]]);
        the_gioi(&nv.khung, &tt, &mut w);
        for b in 0..4 {
            assert_eq!(w[b], tat_ca[cd.o(f, b)]);
        }
    }
    // Khung 0 = nghỉ: cổ tay ở (0,55; 1,2; 0).
    tu_the_khung(&nv, &cd, 0, &mut tt);
    the_gioi(&nv.khung, &tt, &mut w);
    assert!(w[3].w_axis.truncate().abs_diff_eq(Vec3::new(0.55, 1.2, 0.0), 1e-6));
    // Gập khuỷu đúng 90° quanh Z cục bộ cẳng tay: Y cục bộ (+x glTF) → −X cục bộ = +y glTF.
    let mut cd90 = ChuyenDong::nghi(&nv.khung, 1, 30.0, "gap");
    cd90.xoay[2] = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
    tu_the_khung(&nv, &cd90, 0, &mut tt);
    the_gioi(&nv.khung, &tt, &mut w);
    assert!(w[3].w_axis.truncate().abs_diff_eq(Vec3::new(0.30, 1.45, 0.0), 1e-6), "{:?}", w[3].w_axis);
}

/// Cây 800 xương ngẫu nhiên (cha bất kỳ phía trước), xoay nhỏ.
fn khung_800() -> (BoKhung, TuThe) {
    let mut hat = 12345u64;
    let mut ngau = move || {
        hat = hat.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((hat >> 33) as f32 / (1u64 << 31) as f32) - 0.5
    };
    let mut xuong: Vec<Xuong> = Vec::new();
    let mut cuc_bo = Vec::new();
    for i in 0..800usize {
        let cha = if i == 0 { None } else { Some(((ngau() + 0.5) * i as f32) as usize % i) };
        let r = Quat::from_scaled_axis(Vec3::new(ngau(), ngau(), ngau()));
        let t = Vec3::new(ngau(), ngau() + 0.6, ngau()) * 0.1;
        let trs = Trs { t, r, s: Vec3::ONE };
        let nghi = match cha {
            Some(c) => xuong[c].nghi * trs.ma_tran(),
            None => trs.ma_tran(),
        };
        xuong.push(Xuong { ten: format!("x{i}"), cha, nghi, dai: 0.05, lop: LopXuong::Chinh });
        cuc_bo.push(trs);
    }
    (BoKhung::moi(xuong, vec![]).unwrap(), TuThe { cuc_bo, hinh: vec![] })
}

#[test]
#[ignore]
fn do_the_gioi_800_xuong() {
    let (k, tt) = khung_800();
    let mut ra = Vec::with_capacity(800);
    the_gioi(&k, &tt, &mut ra);
    // Tự kiểm: tư thế = nghỉ nên the_gioi = nghi.
    assert!(ra.iter().zip(&k.xuong).all(|(w, x)| w.abs_diff_eq(x.nghi, 1e-4)));
    let lan = 20_000;
    let bd = std::time::Instant::now();
    for _ in 0..lan {
        the_gioi(&k, std::hint::black_box(&tt), &mut ra);
        std::hint::black_box(&ra);
    }
    let us = bd.elapsed().as_secs_f64() * 1e6 / lan as f64;
    println!("ĐO the_gioi 800 xương: {us:.2} µs/lần (ngưỡng ≤ 50 µs)");
    assert!(us <= 50.0, "the_gioi 800 xương {us:.2} µs > 50 µs");
}
