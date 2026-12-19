use super::*;

#[test]
fn thong_ke_va_dong_doc_lai() {
    let mut d = BoDo::default();
    d.ghi_khung(0.5, 2.0, 100, 3.0, 2);
    d.ghi_khung(1.5, 4.0, 50, 0.0, 0);
    d.giay = 0.5;
    assert_eq!((d.so_khung, d.byte, d.gan_da.so), (2, 150, 2));
    assert_eq!((d.ghi_gpu.trung_binh(), d.ve.trung_binh(), d.gan_da.trung_binh()), (1.0, 3.0, 1.5));
    assert_eq!((d.ghi_gpu.lon_nhat, d.ve.lon_nhat), (1.5, 4.0));
    let dong = d.dong_tom_tat("card thử");
    assert_eq!(doc_dong(&dong), Some([4.0, 1.5, 1.0, 3.0]), "{dong}");
    assert!(doc_dong("xuong-ve: không phải dòng đo").is_none());
}

#[test]
fn chua_co_mau_ra_0() {
    let d = BoDo::default();
    assert_eq!(d.gan_da.trung_binh(), 0.0);
    let s = doc_dong(&d.dong_tom_tat("x")).expect("đọc được dòng");
    assert_eq!(s[1..], [0.0; 3]);
}

#[test]
fn trung_vi_cua_so_bo_khung_giat() {
    let mut d = BoDo::default();
    // 200 khung đều 0,3 ms vẽ, xen 3 khung giật 30 ms: trung bình thô lệch xa, số ổn định thì không
    for i in 0..200 {
        let ve = if i % 70 == 7 { 30.0 } else { 0.3 };
        d.ghi_khung(0.02, ve, 0, 0.02, 1);
    }
    assert!(d.ve.trung_binh() > 0.7, "trung bình thô {}", d.ve.trung_binh());
    let [gan, ghi, ve] = d.so_ms();
    assert!((gan - 0.02).abs() < 1e-12 && (ghi - 0.02).abs() < 1e-12 && (ve - 0.3).abs() < 1e-12, "{gan} {ghi} {ve}");
    assert_eq!(d.on_dinh.so_cua_so(), 10);
    // cửa sổ không có báo gắn da không kéo gắn da về 0
    let mut e = BoDo::default();
    (0..40).for_each(|i| e.ghi_khung(0.1, 0.1, 0, if i < 20 { 0.5 } else { 0.0 }, (i < 20) as u64));
    assert_eq!(e.so_ms()[0], 0.5);
}

#[test]
fn het_khung_bo_khoi_dong() {
    let mut d = BoDo::default();
    // mọi khung nằm trong giây khởi động → chưa có số ổn định → dòng dùng trung bình thô
    (0..30).for_each(|_| d.het_khung(1.0, 2.0, 0));
    assert_eq!(d.on_dinh.so_cua_so(), 0);
    assert_eq!(d.so_ms()[1..], [1.0, 2.0]);
    assert_eq!(d.so_khung, 30);
}

#[test]
fn dong_khong_vsync_rieng_va_doc_lai() {
    let mut d = BoDo::default();
    (0..60).for_each(|i| d.ghi_khung(0.1 + (i / 20) as f64 * 0.01, 0.3 + (i / 20) as f64 * 0.1, 0, 0.0, 0));
    d.giay = 1.0;
    let l = d.dong_khong_vsync("card");
    assert!(l.starts_with(DAU_KHONG_VSYNC) && !l.starts_with("xuong-ve: đo —"), "{l}");
    assert!(l.contains("nhỏ nhất 0.100") && l.contains("nhỏ nhất 0.300") && l.contains("3 cửa sổ"), "{l}");
    assert_eq!(doc_dong_khong_vsync(&l), Some([60.0, 0.0, 0.11, 0.4]));
    assert_eq!(doc_dong_khong_vsync(&d.dong_tom_tat("card")), None, "dòng thường không phải dòng không-vsync");
}

#[test]
fn sai_lech_tuong_doi() {
    assert_eq!(sai_lech(0.0, 0.0), 0.0);
    assert!((sai_lech(100.0, 90.0) - 0.1).abs() < 1e-12);
    assert_eq!(sai_lech(60.0, 60.0), 0.0);
}
