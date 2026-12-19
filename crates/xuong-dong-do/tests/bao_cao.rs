//! DONG-7.5: ngưỡng + `do_tat_ca` + bảng báo cáo trên các clip giả có lỗi biết trước.

use xuong_dong::gia::khung_gia;
use xuong_dong_do::bao_cao::ly_do_truot;
use xuong_dong_do::gia::{ra_chim_gia, ra_doi_xung_gia, ra_gai_gia, ra_nghi_gia, ra_truot_gia, LECH_DOI_XUNG_M};
use xuong_dong_do::kieu::*;

#[test]
fn nguong_theo_ke_hoach() {
    let t = nguong_thu_tuc();
    assert_eq!((t.truot_mm, t.chim_mm, t.lap_ti_so, t.gai, t.gioi_han_do), (1.0, -0.5, 1.5, 4.0, 0.5));
    assert_eq!((t.doi_xung_mm, t.doi_xung_do), (1.0, 0.5));
    assert_eq!(nguong_nhap().truot_mm, 3.0);
    assert_eq!(nguong_cho("di_bo").gia_toc_max, 60.0);
    assert_eq!(nguong_cho("chay").gia_toc_max, 250.0);
    assert_eq!((nguong_cho("tho").gia_toc_max, nguong_cho("dung_nghi").gia_toc_max), (2.0, 2.0));
    assert!(nguong_cho("di_bo").kiem_doi_xung && nguong_cho("chay").kiem_doi_xung && !nguong_cho("tho").kiem_doi_xung);
    assert!(nguong_cho("thu_bien_do").gia_toc_max.is_infinite());
}

#[test]
fn clip_gia_pass_fail_dung() {
    let k = khung_gia(0, true, &[]);
    let n = nguong_thu_tuc();
    let ca = [
        ("nghi", ra_nghi_gia(&k, 40), vec![]),
        ("truot", ra_truot_gia(&k, 40), vec!["truot"]),
        ("chim", ra_chim_gia(&k, 40), vec!["chim"]),
        ("gai", ra_gai_gia(&k, 60), vec!["gai", "khung_bay"]) /* cả người nhảy một khung → 1 khung bay */,
    ];
    let mut bang = Vec::new();
    for (ten, ra, mong) in ca {
        let (kq, dat) = do_tat_ca(&k, &ra, &n);
        let ly_do = ly_do_truot(&kq, &n);
        println!("{ten}: {kq:?} → {ly_do:?}");
        assert_eq!(ly_do, mong, "{ten}");
        assert_eq!(dat, mong.is_empty());
        bang.push(DongBaoCao { ten: ten.into(), ket_qua: kq, dat });
    }
    let doi = Nguong { kiem_doi_xung: true, ..n.clone() };
    let cung_pha = |mut r: DongTacRa| {
        r.cd.meta.insert("lech_pha_doi_xung".into(), "0".into());
        r
    };
    let (kq, dat) = do_tat_ca(&k, &cung_pha(ra_doi_xung_gia(&k, 40, 0.0)), &doi);
    assert!(dat && kq.doi_xung_mm < 1e-3, "đối xứng giả: {kq:?}");
    let (kq, dat) = do_tat_ca(&k, &cung_pha(ra_doi_xung_gia(&k, 40, LECH_DOI_XUNG_M)), &doi);
    assert!(!dat && (kq.doi_xung_mm - 5.0).abs() < 0.01, "lệch 5 mm: {kq:?}");
    let s = bang_bao_cao(&bang);
    print!("{s}");
    assert_eq!(s.lines().count(), 5);
    assert_eq!(s.matches("FAIL").count(), 3);
    assert_eq!(s.matches("PASS").count(), 1);
}

#[test]
fn nan_khong_pass() {
    let k = khung_gia(1, false, &[]);
    let mut ra = ra_nghi_gia(&k, 10);
    let o = ra.cd.o(3, 0);
    ra.cd.tinh_tien[o].y = f32::NAN;
    let (kq, dat) = do_tat_ca(&k, &ra, &nguong_thu_tuc());
    println!("{kq:?}");
    assert!(!dat);
    let (_, dat) = do_tat_ca(&k, &ra_nghi_gia(&k, 0), &nguong_thu_tuc());
    assert!(dat, "clip rỗng: không có gì sai");
}
