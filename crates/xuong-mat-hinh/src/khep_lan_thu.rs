//! Test MAT-2.4: đầu giả có vỏ mí khe 8 mm → khe ≤ 0,2 mm, xuyên bờ đối diện ≤ 0,05 mm; miệng giả tịnh tiến.

use super::*;
use crate::gia::dau_gia;
use crate::gia_mi::{dau_gia_mi, NHAN_CAU};
use crate::khep_do::{do_xuyen, khe_lon_nhat};

/// Khép cả hai mí, trả dáng mới.
fn khep_hai_mi(quay: bool) -> (Vec<Vec3>, Vec<Vec3>, Vec<crate::gia_mi::MotMi>, Vec<KetQuaKhep>) {
    let (d, t, mi) = dau_gia_mi(0.008);
    let ke = Ke::tu_tam(&t, d.len());
    let mut out = d.clone();
    let kq = mi
        .iter()
        .map(|m| {
            let ch = CauHinhKhep { tam_xoay: quay.then_some(m.tam), ..CauHinhKhep::default() };
            khep_lan(&d, &ke, &m.cap, &ch, &mut out).unwrap()
        })
        .collect();
    (d, out, mi, kq)
}

#[test]
fn mi_8mm_khep_quay_quanh_nhan_cau() {
    let (d, out, mi, kq) = khep_hai_mi(true);
    let so_dau = dau_gia().0.len();
    assert!(out[..so_dau] == d[..so_dau], "đầu ngoài mí bị đụng");
    for (m, k) in mi.iter().zip(&kq) {
        let khe0 = khe_lon_nhat(&d, &m.cap);
        let khe = khe_lon_nhat(&out, &m.cap);
        let xuyen = do_xuyen(&d, &out, &m.cap, &m.tren, &m.duoi);
        let lech_cau = m.tren.iter().chain(&m.duoi).map(|&v| (out[v as usize].distance(m.tam) - m.ban_kinh).abs()).fold(0.0, f32::max);
        println!(
            "mí quay: khe {:.3} → {:.4} mm (báo {:.4}), xuyên {:.5} mm, {} đỉnh dời, lệch bán kính vỏ {:.1e} m",
            khe0 * 1e3, khe * 1e3, k.khe_lon_nhat * 1e3, xuyen * 1e3, k.so_dinh_dong, lech_cau
        );
        assert!((khe0 - 0.008).abs() < 1e-5);
        assert!(khe <= 0.0002 && (khe - k.khe_lon_nhat).abs() < 1e-6, "{khe}");
        assert!(xuyen <= 0.00005, "{xuyen}");
        assert!(lech_cau < 1e-6, "{lech_cau}");
        assert!(k.so_dinh_dong > m.cap.tren.len() * 2);
    }
    // Không đỉnh mí nào vào trong nhãn cầu.
    for (m, &(c, r)) in mi.iter().zip(&NHAN_CAU) {
        assert!(m.tren.iter().chain(&m.duoi).all(|&v| out[v as usize].distance(c) > r));
    }
}

#[test]
fn mi_8mm_khep_tinh_tien() {
    let (d, out, mi, kq) = khep_hai_mi(false);
    for (m, k) in mi.iter().zip(&kq) {
        let xuyen = do_xuyen(&d, &out, &m.cap, &m.tren, &m.duoi);
        let gan_cau = m.tren.iter().chain(&m.duoi).map(|&v| out[v as usize].distance(m.tam)).fold(f32::INFINITY, f32::min);
        println!("mí tịnh tiến: khe {:.4} mm, xuyên {:.5} mm, gần tâm cầu nhất {:.3} mm", k.khe_lon_nhat * 1e3, xuyen * 1e3, gan_cau * 1e3);
        assert!(k.khe_lon_nhat <= 0.0002 && xuyen <= 0.00005);
    }
}

#[test]
fn mieng_gia_tinh_tien() {
    let (d, t) = dau_gia();
    let ke = Ke::tu_tam(&t, d.len());
    let v = |i: usize, j: usize| (1 + (i - 1) * 48 + j % 48) as u32;
    let cot = [47usize, 0, 1, 2];
    let cap = CapKhep { tren: cot.iter().map(|&j| v(15, j)).collect(), duoi: cot.iter().map(|&j| v(16, j)).collect() };
    let ch = CauHinhKhep { ty_le_tren: 0.5, ban_kinh_lan: 0.02, ..CauHinhKhep::default() };
    // Đo xuyên trong vùng lan (đỉnh sau gáy xa đường khép, hướng "lên" ở miệng không áp cho chúng).
    let nguon: Vec<u32> = cap.tren.iter().chain(&cap.duoi).copied().collect();
    let kc = crate::trac_dia::khoang_cach(&d, &ke, &nguon, ch.ban_kinh_lan);
    let ben = |hang: std::ops::RangeInclusive<usize>| -> Vec<u32> {
        hang.flat_map(|i| (0..48).map(move |j| v(i, j))).filter(|&k| kc[k as usize].is_finite()).collect()
    };
    let (tren, duoi) = (ben(1..=15), ben(16..=24));
    let mut out = d.clone();
    let k = khep_lan(&d, &ke, &cap, &ch, &mut out).unwrap();
    let xuyen = do_xuyen(&d, &out, &cap, &tren, &duoi);
    println!("miệng: khe {:.2} → {:.4} mm, xuyên {:.5} mm ({} đỉnh đo), {} đỉnh dời", khe_lon_nhat(&d, &cap) * 1e3, k.khe_lon_nhat * 1e3, xuyen * 1e3, tren.len() + duoi.len(), k.so_dinh_dong);
    assert!(k.khe_lon_nhat <= 0.0002 && xuyen <= 0.00005);
}

#[test]
fn da_kin_va_loi() {
    let (d, t, mi) = dau_gia_mi(0.00005);
    let ke = Ke::tu_tam(&t, d.len());
    let mut out = d.clone();
    let ch = CauHinhKhep { tam_xoay: Some(mi[0].tam), ..CauHinhKhep::default() };
    let k = khep_lan(&d, &ke, &mi[0].cap, &ch, &mut out).unwrap();
    assert_eq!((k.so_dinh_dong, out == d), (0, true));
    let lech = CapKhep { tren: vec![0, 1], duoi: vec![2] };
    assert!(matches!(khep_lan(&d, &ke, &lech, &ch, &mut out), Err(LoiHinh::KichThuoc { .. })));
    assert!(matches!(khep_lan(&d, &ke, &CapKhep::default(), &ch, &mut out), Err(LoiHinh::Rong(_))));
    let xa = CapKhep { tren: vec![0], duoi: vec![d.len() as u32] };
    assert!(khep_lan(&d, &ke, &xa, &ch, &mut out).is_err());
}

/// MAT-2.5: mí đã đè 2 mm (chớp quá tay). Không dấu: khe về 0,1 mm nhưng vẫn đè; có dấu: gỡ đè, không xuyên.
#[test]
fn co_huong_go_de() {
    let (d, t, mi) = dau_gia_mi(0.008);
    let ke = Ke::tu_tam(&t, d.len());
    let h = crate::gia_dang::chop_gia(&d, &mi, -0.002, 0.8);
    let mut de = d.clone();
    for (&i, v) in h.chi_so.iter().zip(&h.delta) {
        de[i as usize] += *v;
    }
    let m = &mi[0];
    let tren_duoi = |p: &[Vec3]| m.cap.tren.iter().zip(&m.cap.duoi).map(|(&a, &b)| (p[a as usize] - p[b as usize]).dot(Vec3::Y)).fold(f32::MAX, f32::min);
    assert!(tren_duoi(&de) < -0.0015);
    for quay in [true, false] {
        let ch = CauHinhKhep { tam_xoay: quay.then_some(m.tam), ..CauHinhKhep::default() };
        let mut khong_dau = de.clone();
        khep_lan(&de, &ke, &m.cap, &ch, &mut khong_dau).unwrap();
        let mut co_dau = de.clone();
        let k = khep_lan_co_huong(&de, &ke, &m.cap, &ch, &d, &mut co_dau).unwrap();
        let xuyen = do_xuyen(&d, &co_dau, &m.cap, &m.tren, &m.duoi);
        println!("đè 2 mm, quay {quay}: không dấu còn {:.3} mm; có dấu {:+.4} mm, khe {:.4} mm, xuyên {:.4} mm", tren_duoi(&khong_dau) * 1e3, tren_duoi(&co_dau) * 1e3, k.khe_lon_nhat * 1e3, xuyen * 1e3);
        assert!(tren_duoi(&khong_dau) < -0.00005);
        assert!(tren_duoi(&co_dau) > 0.0 && k.khe_lon_nhat <= 0.0002 && xuyen <= 0.00005);
    }
    let mut out = d.clone();
    let ch = CauHinhKhep::default();
    assert!(matches!(khep_lan_co_huong(&d, &ke, &m.cap, &ch, &d[..3], &mut out), Err(LoiHinh::KichThuoc { .. })));
}

/// Ghi chú người kiểm MAT-2.4: tham số NaN/∞ phải trả Err (trước: Ok với khe báo 0 sai, hoặc out NaN), out giữ nguyên.
#[test]
fn tham_so_khong_huu_han_bao_loi() {
    let (d, t, mi) = dau_gia_mi(0.008);
    let ke = Ke::tu_tam(&t, d.len());
    let goc = CauHinhKhep { tam_xoay: Some(mi[0].tam), ..CauHinhKhep::default() };
    let ca = [
        CauHinhKhep { tam_xoay: Some(Vec3::new(f32::NAN, 0.0, 0.0)), ..goc },
        CauHinhKhep { tam_xoay: Some(Vec3::splat(f32::INFINITY)), ..goc },
        CauHinhKhep { khe: f32::NAN, ..goc },
        CauHinhKhep { khe: f32::INFINITY, ..goc },
        CauHinhKhep { ty_le_tren: f32::NAN, ..goc },
        CauHinhKhep { ty_le_tren: f32::NEG_INFINITY, ..goc },
        CauHinhKhep { ban_kinh_lan: f32::NAN, ..goc },
        CauHinhKhep { khe: f32::NAN, tam_xoay: None, ..goc },
    ];
    for ch in ca {
        let mut out = d.clone();
        let r = khep_lan(&d, &ke, &mi[0].cap, &ch, &mut out);
        assert!(matches!(r, Err(LoiHinh::KhongHuuHan(_))), "{ch:?} → {r:?}");
        assert!(out == d);
    }
    // Đỉnh của cặp NaN.
    let mut xau = d.clone();
    xau[mi[0].cap.tren[3] as usize].y = f32::NAN;
    let mut out = d.clone();
    assert!(matches!(khep_lan(&xau, &ke, &mi[0].cap, &goc, &mut out), Err(LoiHinh::KhongHuuHan(_))));
    // Bán kính lan +∞ vẫn hợp lệ (lan cả thành phần liên thông).
    let mut out = d.clone();
    assert!(khep_lan(&d, &ke, &mi[0].cap, &CauHinhKhep { ban_kinh_lan: f32::INFINITY, ..goc }, &mut out).is_ok());
}

/// MAT-2.5: dời bờ ≳ 0,9 · bán kính lan không còn là lỗi — vẫn khép, trả Ok và bật cờ `doi_vuot_lan`.
#[test]
fn doi_bo_qua_ban_kinh_lan_bat_co() {
    for quay in [true, false] {
        for (khe_mm, vuot) in [(8.0f32, false), (8.7, false), (9.5, true), (14.0, true)] {
            let (d, t, mi) = dau_gia_mi(khe_mm * 1e-3);
            let ke = Ke::tu_tam(&t, d.len());
            let ch = CauHinhKhep { tam_xoay: quay.then_some(mi[0].tam), ..CauHinhKhep::default() };
            let mut out = d.clone();
            let k = khep_lan(&d, &ke, &mi[0].cap, &ch, &mut out).unwrap();
            println!("khe {khe_mm} mm, quay {quay}: {k:?}");
            assert_eq!(k.doi_vuot_lan, vuot, "khe {khe_mm} mm quay {quay}: {k:?}");
            assert_eq!(k.doi_vuot_lan, k.ty_le_doi_lan >= DOI_TOI_DA_THEO_LAN);
            assert!(k.khe_lon_nhat < 1e-3 && out != d, "khe {khe_mm} mm quay {quay}: {k:?}");
        }
    }
    // Bán kính lan ≤ 0 (không lan, chỉ dời đỉnh cặp): tỉ lệ 0, không cờ.
    let (d, t, mi) = dau_gia_mi(0.014);
    let ke = Ke::tu_tam(&t, d.len());
    let mut out = d.clone();
    let ch = CauHinhKhep { tam_xoay: Some(mi[0].tam), ban_kinh_lan: 0.0, ..CauHinhKhep::default() };
    let k = khep_lan(&d, &ke, &mi[0].cap, &ch, &mut out).unwrap();
    assert!(!k.doi_vuot_lan && k.ty_le_doi_lan == 0.0);
}

/// Khe 10 mm với cấu hình mặc định (lan 8 mm, mí trên đi 0,8 → dời ≈ 8 mm, tỉ lệ dời/lan ≈ 1,0):
/// trước đây Err VuotNguong, nay Ok + cờ.
#[test]
fn khe_10mm_ty_le_1_tra_ok() {
    for quay in [true, false] {
        let (d, t, mi) = dau_gia_mi(0.010);
        let ke = Ke::tu_tam(&t, d.len());
        let ch = CauHinhKhep { tam_xoay: quay.then_some(mi[0].tam), ..CauHinhKhep::default() };
        let mut out = d.clone();
        let k = khep_lan(&d, &ke, &mi[0].cap, &ch, &mut out).unwrap();
        println!("khe 10 mm, quay {quay}: {k:?}");
        assert!(k.doi_vuot_lan && (k.ty_le_doi_lan - 1.0).abs() < 0.1, "{k:?}");
        assert!(k.khe_lon_nhat < 1e-3 && out.iter().all(|p| p.is_finite()));
    }
}
