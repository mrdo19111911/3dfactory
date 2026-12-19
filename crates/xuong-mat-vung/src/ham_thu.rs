//! Test vùng hàm trên đầu giả (`ham_gia`): dựng, khe răng cửa, răng cứng, dời trước, xoay ngang, kẹp 25°, lỗi đầu vào.

use super::*;
use crate::ham_gia::dau_gia_ham;
use crate::ham_kieu::KHE_KE_HOACH;
use xuong_mat::kieu::Muc;
use xuong_mat::tron::tron;

fn w1(ds: &[(NutArkit, f32)]) -> TrongNut {
    let mut w = [0.0f32; 52];
    ds.iter().for_each(|(n, k)| w[n.chi_so()] = *k);
    w
}

/// Lưới sau trộn vùng hàm với trọng số `w`.
fn tron_ham(w: &TrongNut) -> (Vec<Vec3>, Vec<Vec3>, HinhHam) {
    let g = dau_gia_ham();
    let (ra, h) = dung_ham(&g.vao(Muc::Phim), &ThamSoHam::default()).unwrap();
    let mut out = vec![Vec3::ZERO; g.nv.dinh.len()];
    tron(&[&VungHam], &[ra], w, &g.nv.dinh, &mut out);
    (g.nv.dinh.clone(), out, h)
}

#[test]
fn dung_tren_dau_gia() {
    let g = dau_gia_ham();
    let (ra, h) = dung_ham(&g.vao(Muc::Phim), &ThamSoHam::default()).unwrap();
    assert_eq!(VungHam.ten(), VungTen::Ham);
    // 3 xương: ham.goc, ham, ham.luoi.goc (A, 2026-12-12; cũ 2).
    assert_eq!(ra.xuong.len(), 3);
    ra.da.kiem(g.nv.dinh.len(), 3).unwrap();
    assert!(h.goc_mo > 0.0 && h.goc_mo <= GOC_TOI_DA);
    // 4 dòng ham + 3 dòng trượt của ham.luoi.goc + 3 dòng đánh dấu hạ tách (B) (cũ 4).
    assert_eq!(ra.bang.dong.len(), 10);
    assert!(VungHam.dung(&xuong_mat::gia::dau_gia().vao(Muc::Phim)).is_err(), "thiếu khớp tai → lỗi");
}

#[test]
fn ha_dung_khe_va_rang_cung() {
    let (nen, out, h) = tron_ham(&w1(&[(NutArkit::JawOpen, 1.0)]));
    let m = h.mep.unwrap();
    let i_duoi = h.rang.duoi.iter().copied().find(|&i| nen[i as usize] == m.duoi).unwrap() as usize;
    let khe = m.tren.y - out[i_duoi].y;
    assert!((khe - ThamSoHam::default().khe_muc_tieu).abs() < 1e-4, "khe {khe}");
    assert!(khe > KHE_KE_HOACH[0] && khe < KHE_KE_HOACH[1]);
    let q = Quat::from_rotation_x(h.goc_mo);
    for &i in &h.rang.duoi {
        let mong = h.ban_le + q * (nen[i as usize] - h.ban_le);
        assert!(out[i as usize].distance(mong) < 1e-6, "răng dưới cứng quanh bản lề");
    }
    assert!(h.rang.tren.iter().all(|&i| out[i as usize].distance(nen[i as usize]) < 1e-6), "răng trên đứng yên");
    let tren_mat = (0..nen.len()).filter(|&i| nen[i].y > 1.6).all(|i| out[i].distance(nen[i]) < 1e-6);
    assert!(tren_mat, "nửa trên mặt không dời");
}

#[test]
fn dua_truoc_va_xoay_ngang() {
    let (nen, out, h) = tron_ham(&w1(&[(NutArkit::JawForward, 1.0)]));
    for &i in &h.rang.duoi {
        // B: trượt có hạ tách khớp ha_tach (2026-12-12; cũ: dời thuần 6 mm theo z).
        let mong = Vec3::Z * 0.006 - Vec3::Y * ThamSoHam::default().ha_tach;
        assert!((out[i as usize] - nen[i as usize] - mong).length() < 1e-6);
    }
    let (_, l, _) = tron_ham(&w1(&[(NutArkit::JawLeft, 1.0)]));
    let (_, r, _) = tron_ham(&w1(&[(NutArkit::JawRight, 1.0)]));
    let i = h.mep.map(|m| h.rang.duoi.iter().copied().find(|&i| nen[i as usize] == m.duoi).unwrap()).unwrap() as usize;
    let (a, b, c) = (nen[i] - h.ban_le, l[i] - h.ban_le, r[i] - h.ban_le);
    let goc = |u: Vec3, v: Vec3| Vec3::new(u.x, 0.0, u.z).angle_between(Vec3::new(v.x, 0.0, v.z)).to_degrees();
    assert!((goc(a, b) - 7.0).abs() < 1e-3 && (goc(a, c) - 7.0).abs() < 1e-3);
    assert!(b.x > 0.0 && c.x < 0.0, "jawLeft dời về +x (trái nhân vật)");
}

#[test]
fn ket_25_do_va_trong_so_ngoai_khoang() {
    let g = dau_gia_ham();
    let (ra, h) = dung_ham(&g.vao(Muc::Phim), &ThamSoHam::default()).unwrap();
    for w in [
        w1(&[(NutArkit::JawOpen, 3.0)]),
        w1(&[(NutArkit::JawOpen, 1.0), (NutArkit::JawLeft, 1.0)]),
        w1(&[(NutArkit::JawOpen, 1.0), (NutArkit::JawRight, 5.0), (NutArkit::JawForward, 1.0)]),
    ] {
        let mut tt = vec![Trs::DON_VI; 2];
        VungHam.lai(&ra, &w, &mut tt);
        assert!(tt[XUONG_HAM].r.to_axis_angle().1 <= GOC_TOI_DA + 1e-6);
    }
    let mut tt = vec![Trs::DON_VI; 2];
    VungHam.lai(&ra, &w1(&[(NutArkit::JawOpen, 3.0)]), &mut tt);
    assert!((tt[XUONG_HAM].r.to_axis_angle().1 - h.goc_mo).abs() < 1e-6, "w > 1 kẹp về 1");
    let ts = ThamSoHam { khe_muc_tieu: 0.2, ..Default::default() };
    assert_eq!(dung_ham(&g.vao(Muc::Phim), &ts).unwrap().1.goc_mo, GOC_TOI_DA, "khe không với tới → 25°");
}

#[test]
fn truong_ham_khop_tron_va_loi() {
    let g = dau_gia_ham();
    let w = w1(&[(NutArkit::JawOpen, 0.5), (NutArkit::JawLeft, 0.3)]);
    let d = truong_ham(&g.vao(Muc::Phim), &g.nv.dinh, &w).unwrap();
    let (nen, out, _) = tron_ham(&w);
    assert!((0..nen.len()).all(|i| (nen[i] + d[i]).distance(out[i]) < 1e-6));
    assert!(truong_ham(&g.vao(Muc::Phim), &g.nv.dinh[1..], &w).is_err());
    let mut h = dau_gia_ham();
    h.nv.dinh[0] = Vec3::NAN;
    assert!(VungHam.dung(&h.vao(Muc::Phim)).is_err());
}
