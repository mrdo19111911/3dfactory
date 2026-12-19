//! Thử gắn da trên nhân vật giả + lưới tự dựng (lấy mẫu hoạt ảnh: `hoat.rs`).

mod ngau;

use glam::{Quat, Vec3};
use ngau::{luoi_ngau, tu_the_ngau};
use xuong_xem::da::{gan_da, gan_da_voi, phap_tuyen, the_gioi, BoDem};
use xuong_xem::gia::{nhan_vat_gia, BAN_KINH, CAO, CUOI, KHUYU};
use xuong_xem::kieu::*;

#[test]
fn nghi_trung_luoi_goc() {
    let nv = nhan_vat_gia(16, 27);
    let mut ra = LuoiRa::default();
    gan_da(&nv, &nv.tu_the_nghi(), &mut ra);
    assert_eq!(ra.dinh.len(), nv.dinh.len());
    assert_eq!(ra.phap.len(), nv.dinh.len());
    for (a, b) in ra.dinh.iter().zip(&nv.dinh) {
        assert!((*a - *b).length() < 1e-6, "{a} != {b}");
    }
}

#[test]
fn gap_khuyu_90_do() {
    let (so_vong, so_tang) = (16, 27);
    let nv = nhan_vat_gia(so_vong, so_tang);
    let mut tt = nv.tu_the_nghi();
    tt.cuc_bo[1].r = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
    let mut ra = LuoiRa::default();
    gan_da(&nv, &tt, &mut ra);
    // vòng cuối nghe trọn xương bàn tay → quay 90° quanh trục z đi qua khuỷu
    let khuyu = Vec3::new(KHUYU, CAO, 0.0);
    for i in (so_tang - 1) * so_vong..so_tang * so_vong {
        let d = nv.dinh[i] - khuyu;
        let dung = khuyu + Vec3::new(-d.y, d.x, d.z);
        assert!((ra.dinh[i] - dung).length() < 1e-5, "đỉnh {i}: {} != {dung}", ra.dinh[i]);
    }
    // đỉnh đầu tiên của vòng cuối (góc 0): gốc (CUOI, CAO + R, 0)
    let p = ra.dinh[(so_tang - 1) * so_vong];
    assert!((p - Vec3::new(KHUYU - BAN_KINH, CAO + (CUOI - KHUYU), 0.0)).length() < 1e-5, "{p}");
    // phần trước khuỷu (x ≤ 0.25) đứng yên
    for (a, b) in ra.dinh.iter().zip(&nv.dinh).filter(|(_, b)| b.x <= KHUYU - 0.05) {
        assert!((*a - *b).length() < 1e-6);
    }
}

#[test]
fn nut_gat_doi_dung_delta() {
    let nv = nhan_vat_gia(12, 14);
    let mut tt = nv.tu_the_nghi();
    tt.hinh[0] = 1.0;
    let mut ra = LuoiRa::default();
    gan_da(&nv, &tt, &mut ra);
    let h = &nv.hinh[0];
    assert!(!h.chi_so.is_empty());
    let mut dich = nv.dinh.clone();
    for (&i, &d) in h.chi_so.iter().zip(&h.delta) {
        dich[i as usize] += d;
    }
    for (a, b) in ra.dinh.iter().zip(&dich) {
        assert!((*a - *b).length() < 1e-6, "{a} != {b}");
    }
    tt.hinh[0] = 0.5;
    gan_da(&nv, &tt, &mut ra);
    let i = h.chi_so[0] as usize;
    assert!((ra.dinh[i] - (nv.dinh[i] + h.delta[0] * 0.5)).length() < 1e-6);
}

#[test]
fn phap_tuyen_chia_ra_ngoai() {
    let nv = nhan_vat_gia(16, 27);
    let mut ra = LuoiRa::default();
    gan_da(&nv, &nv.tu_the_nghi(), &mut ra);
    for (p, n) in ra.dinh.iter().zip(&ra.phap) {
        let tia = Vec3::new(0.0, p.y - CAO, p.z).normalize();
        assert!((n.length() - 1.0).abs() < 1e-5);
        assert!(n.dot(tia) > 0.95, "pháp {n} không chĩa ra ngoài tại {p}");
    }
}

#[test]
fn phap_tuyen_suy_bien_la_y() {
    let dinh = vec![Vec3::ZERO, Vec3::X, Vec3::Z, Vec3::ONE];
    let mut phap = Vec::new();
    phap_tuyen(&dinh, &[[0, 2, 1], [0, 1, 99]], &mut phap);
    assert_eq!(phap, vec![Vec3::Y; 4]); // mặt (0,2,1) có pháp +y; đỉnh 3 không thuộc mặt nào
}

#[test]
fn muoi_hai_xuong_moi_dinh() {
    let nv = luoi_ngau(200, 300, 20, 12, 3, 40);
    let da = nv.da.as_ref().unwrap();
    assert_eq!(da.nhieu_nhat(), 12);
    let tt = tu_the_ngau(&nv, 7);
    // thế giới tính tay: nhân dọc chuỗi cha
    let tg = the_gioi(&nv, &tt);
    for (i, x) in nv.xuong.iter().enumerate() {
        let (mut m, mut c) = (tt.cuc_bo[i].ma_tran(), x.cha);
        while let Some(k) = c {
            m = tt.cuc_bo[k].ma_tran() * m;
            c = nv.xuong[k].cha;
        }
        assert!(m.abs_diff_eq(tg[i], 1e-4), "xương {i}");
    }
    let mut ra = LuoiRa::default();
    gan_da(&nv, &tt, &mut ra);
    let mut goc = nv.dinh.clone();
    for (h, &w) in nv.hinh.iter().zip(&tt.hinh) {
        for (&i, &d) in h.chi_so.iter().zip(&h.delta) {
            goc[i as usize] += d * w;
        }
    }
    for (i, p) in goc.iter().enumerate() {
        let mut tong = Vec3::ZERO;
        for j in da.con_tro[i] as usize..da.con_tro[i + 1] as usize {
            let b = da.xuong[j] as usize;
            tong += da.trong_so[j] * (tg[b] * nv.xuong[b].nghich_gan).transform_point3(*p);
        }
        assert!((ra.dinh[i] - tong).length() < 1e-4, "đỉnh {i}: {} != {tong}", ra.dinh[i]);
    }
}

#[test]
fn tu_the_lech_co_khong_panic() {
    let mut nv = nhan_vat_gia(8, 10);
    let mut ra = LuoiRa::default();
    gan_da(&nv, &TuThe::default(), &mut ra); // thiếu hết → như tư thế nghỉ
    for (a, b) in ra.dinh.iter().zip(&nv.dinh) {
        assert!((*a - *b).length() < 1e-6);
    }
    let thua = TuThe { cuc_bo: vec![Trs::DON_VI; 9], hinh: vec![0.5; 9] };
    gan_da(&nv, &thua, &mut ra);
    assert_eq!(ra.dinh.len(), nv.dinh.len());
    // đỉnh không có xương nào giữ nguyên; lưới không có da cũng vậy
    let da = nv.da.as_mut().unwrap();
    let n0 = da.con_tro[1];
    da.xuong.drain(..n0 as usize);
    da.trong_so.drain(..n0 as usize);
    for c in da.con_tro.iter_mut().skip(1) {
        *c -= n0;
    }
    let mut tt = nv.tu_the_nghi();
    tt.cuc_bo[0].t += Vec3::new(1.0, 2.0, 3.0);
    gan_da(&nv, &tt, &mut ra);
    assert_eq!(ra.dinh[0], nv.dinh[0]);
    assert!((ra.dinh[1] - nv.dinh[1] - Vec3::new(1.0, 2.0, 3.0)).length() < 1e-5);
    nv.da = None;
    gan_da(&nv, &tt, &mut ra);
    assert_eq!(ra.dinh, nv.dinh);
}

/// Đo thời gian: cargo test -p xuong-xem --release --test da -- --ignored --nocapture
#[test]
#[ignore]
fn do_thoi_gian() {
    let nv = luoi_ngau(36_000, 72_000, 94, 12, 24, 4_000);
    let tt: Vec<TuThe> = (0..8).map(|k| tu_the_ngau(&nv, 100 + k)).collect();
    let (mut bd, mut ra) = (BoDem::default(), LuoiRa::default());
    gan_da_voi(&nv, &tt[0], &mut bd, &mut ra);
    let so = 300;
    let t0 = std::time::Instant::now();
    for k in 0..so {
        gan_da_voi(&nv, &tt[k % tt.len()], &mut bd, &mut ra);
    }
    let ms = t0.elapsed().as_secs_f64() * 1e3 / so as f64;
    let t1 = std::time::Instant::now();
    for _ in 0..so {
        phap_tuyen(&ra.dinh, &nv.tam, &mut ra.phap);
    }
    let ms_phap = t1.elapsed().as_secs_f64() * 1e3 / so as f64;
    let tong: Vec3 = ra.dinh.iter().copied().sum();
    println!("gan_da: {ms:.3} ms/khung (trong đó pháp tuyến {ms_phap:.3} ms) — 36 000 đỉnh, 72 000 tam giác, 94 xương, 12 xương/đỉnh, 24 nút gạt × 4 000 đỉnh; tổng kiểm {tong}");
}
