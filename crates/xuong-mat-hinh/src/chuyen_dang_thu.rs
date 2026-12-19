//! Test MAT-2.5: eyeBlink giả (dựng trên mặt gốc) chuyển sang 5 dáng thử → khe mắt ≤ 0,3 mm, không xuyên bờ
//! đối diện; mặt gốc lệch L3 < 0,05 mm.

use super::*;
use crate::gia_dang::{chop_gia, dau_gia_dang, DangThu};
use crate::gia_mi::MotMi;
use crate::khep_do::{do_xuyen, khe_lon_nhat};
use crate::kieu::Quat;

/// Khe của L3 giả ở mặt gốc (mí trên đi 0,8).
const KHE_L3: f32 = 0.00005;

fn ap(dinh: &[Vec3], h: &Hinh) -> Vec<Vec3> {
    let mut d = dinh.to_vec();
    for (&i, v) in h.chi_so.iter().zip(&h.delta) {
        d[i as usize] += *v;
    }
    d
}

/// Khe có dấu (mét) lớn nhất / nhỏ nhất của các cặp: âm = bờ trên đã vượt xuống dưới bờ dưới (đè).
/// Dấu theo hướng dưới → trên của dáng mở `mo`.
fn khe_co_dau(mo: &[Vec3], dong: &[Vec3], mi: &[MotMi]) -> (f32, f32) {
    let (mut lon, mut nho) = (f32::MIN, f32::MAX);
    for m in mi {
        for (&a, &b) in m.cap.tren.iter().zip(&m.cap.duoi) {
            let (a, b) = (a as usize, b as usize);
            let k = (dong[a] - dong[b]).dot((mo[a] - mo[b]).normalize());
            lon = lon.max(k);
            nho = nho.min(k);
        }
    }
    (lon, nho)
}

fn rang_buoc(mi: &[MotMi]) -> Vec<RangBuocKhep> {
    mi.iter().map(|m| RangBuocKhep::mi(m.cap.clone(), m.tam)).collect()
}

#[test]
fn quay_khung_quay_delta() {
    let g = KhungDinh { t: Vec3::X, b: Vec3::Y, n: Vec3::Z };
    let q = Quat::from_rotation_z(0.5);
    let m = KhungDinh { t: q * Vec3::X, b: q * Vec3::Y, n: Vec3::Z };
    let h = Hinh { ten: "a".into(), chi_so: vec![0], delta: vec![Vec3::new(0.001, 0.0, 0.0)] };
    let r = chuyen_dang(&h, &[g], &[m]);
    assert!(r.delta[0].abs_diff_eq(q * h.delta[0], 1e-9));
    assert_eq!(chuyen_dang(&h, &[g], &[g]), h);
}

#[test]
fn chop_5_dang_thu() {
    let (goc, tam, mi_goc) = dau_gia_dang(DangThu::Goc);
    let l3 = chop_gia(&goc, &mi_goc, KHE_L3, 0.8);
    let khe_l3 = mi_goc.iter().map(|m| khe_lon_nhat(&ap(&goc, &l3), &m.cap)).fold(0.0, f32::max);
    println!("L3 giả ở mặt gốc: {} đỉnh, khe {:.4} mm", l3.chi_so.len(), khe_l3 * 1e3);
    assert!(khe_l3 < 0.0001);
    for dang in DangThu::TAT_CA {
        let (moi, tam_moi, mi) = dau_gia_dang(dang);
        assert_eq!((moi.len(), &tam_moi), (goc.len(), &tam));
        let tho = ap(&moi, &chuyen_dang_khep(&l3, &goc, &moi, &tam, &[]).unwrap());
        let h = chuyen_dang_khep(&l3, &goc, &moi, &tam, &rang_buoc(&mi)).unwrap();
        let ra = ap(&moi, &h);
        let (ho, de) = khe_co_dau(&moi, &tho, &mi);
        let (lon, nho) = khe_co_dau(&moi, &ra, &mi);
        let khe_tho = mi.iter().map(|m| khe_lon_nhat(&tho, &m.cap)).fold(0.0, f32::max);
        let khe = mi.iter().map(|m| khe_lon_nhat(&ra, &m.cap)).fold(0.0, f32::max);
        let xuyen = mi.iter().map(|m| do_xuyen(&moi, &ra, &m.cap, &m.tren, &m.duoi)).fold(0.0, f32::max);
        let ly_tuong = ap(&moi, &chop_gia(&moi, &mi, KHE_L3, 0.8));
        let lech_lt = ra.iter().zip(&ly_tuong).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max);
        println!(
            "{dang:?}: chỉ khung: khe có dấu {:+.3}…{:+.3} mm (khe max {:.3}) → khép: {:+.4}…{:+.4} mm, khe max {:.4} mm, \
             xuyên {:.4} mm, {} đỉnh, lệch chớp lý tưởng của dáng max {:.3} mm",
            de * 1e3, ho * 1e3, khe_tho * 1e3, nho * 1e3, lon * 1e3, khe * 1e3, xuyen * 1e3, h.chi_so.len(), lech_lt * 1e3
        );
        assert!(khe <= 0.0003, "{dang:?}: khe {khe}");
        assert!(nho >= -0.00005, "{dang:?}: đè {nho}");
        assert!(xuyen <= 0.00005, "{dang:?}: xuyên {xuyen}");
        assert!(h.chi_so.windows(2).all(|w| w[0] < w[1]));
    }
}

#[test]
fn mat_goc_lech_l3_duoi_005mm() {
    let (goc, tam, mi) = dau_gia_dang(DangThu::Goc);
    let l3 = chop_gia(&goc, &mi, KHE_L3, 0.8);
    let h = chuyen_dang_khep(&l3, &goc, &goc, &tam, &rang_buoc(&mi)).unwrap();
    assert_eq!(h.chi_so, l3.chi_so);
    let lech = h.delta.iter().zip(&l3.delta).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max);
    println!("mặt gốc: lệch L3 max {:.2e} mm", lech * 1e3);
    assert!(lech < 0.00005, "{lech}");
}

#[test]
fn dau_vao_xau_bao_loi() {
    let (goc, tam, mi) = dau_gia_dang(DangThu::Goc);
    let l3 = chop_gia(&goc, &mi, KHE_L3, 0.8);
    let rb = rang_buoc(&mi);
    let loi = |h: &Hinh, g: &[Vec3], m: &[Vec3], t: &[[u32; 3]]| chuyen_dang_khep(h, g, m, t, &rb).unwrap_err();
    assert!(matches!(loi(&l3, &goc[1..], &goc, &tam), LoiHinh::KichThuoc { .. }));
    let ngan = Hinh { delta: l3.delta[1..].to_vec(), ..l3.clone() };
    assert!(matches!(loi(&ngan, &goc, &goc, &tam), LoiHinh::KichThuoc { .. }));
    let xa = Hinh { chi_so: vec![goc.len() as u32], delta: vec![Vec3::X], ten: "x".into() };
    assert!(matches!(loi(&xa, &goc, &goc, &tam), LoiHinh::KichThuoc { .. }));
    assert!(matches!(loi(&l3, &goc, &goc, &[[0, 1, goc.len() as u32]]), LoiHinh::KichThuoc { .. }));
    let mut nan = goc.clone();
    nan[5].x = f32::NAN;
    assert!(matches!(loi(&l3, &goc, &nan, &tam), LoiHinh::KhongHuuHan(_)));
    let mut h_nan = l3.clone();
    h_nan.delta[0].z = f32::INFINITY;
    assert!(matches!(loi(&h_nan, &goc, &goc, &tam), LoiHinh::KhongHuuHan(_)));
    // Lỗi của khep_lan đi ra ngoài.
    let sai = [RangBuocKhep { cap: CapKhep::default(), ch: rb[0].ch }];
    assert!(chuyen_dang_khep(&l3, &goc, &goc, &tam, &sai).is_err());
}
