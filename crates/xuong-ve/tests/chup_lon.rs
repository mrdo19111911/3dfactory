//! XEM-7.1: chụp PNG cỡ lớn ngoài màn hình. Không có GPU → in "BỎ QUA" và qua.
//! Ngưỡng thời gian (4K ≤ 1 s) chỉ khẳng định ở bản tối ưu: `cargo test --release -p xuong-ve --offline --test chup_lon`.
//! Ảnh thử ghi vào `xuong/kiem/anh_moi/xem_7_1/`.

use std::path::PathBuf;
use std::time::Instant;

use xuong_ve::chup_lon::{chup_png, la_png};
use xuong_ve::gia::UngDungGia;
use xuong_ve::kieu::MayQuay;
use xuong_ve::ngoai_man::{gpu_chung, ve_ngoai};

fn thu_muc_ra() -> PathBuf {
    let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../kiem/anh_moi/xem_7_1");
    std::fs::create_dir_all(&d).expect("tạo thư mục ảnh thử");
    d
}

#[test]
fn nhan_duoi_png() {
    assert!(la_png("a/b.PNG".as_ref()) && la_png("x.png".as_ref()));
    assert!(!la_png("x.bmp".as_ref()) && !la_png("png".as_ref()));
}

#[test]
fn chup_4k_dung_co_nhanh_va_trung_ve_ngoai() {
    if let Err(e) = gpu_chung() {
        return println!("BỎ QUA: không có GPU ({e})");
    }
    let (rong, cao, may) = (3840u32, 2160u32, MayQuay::default());
    let duong = thu_muc_ra().join("chup_3840x2160.png");
    // lần đầu có thể gồm dịch ống dẫn / cấp ảnh đích 4K → đo lần thứ hai (đúng như chụp trong ứng dụng đang chạy)
    chup_png(&mut UngDungGia::moi(), rong, cao, &may, 1.0 / 60.0, &duong).unwrap();
    let t = Instant::now();
    let a = chup_png(&mut UngDungGia::moi(), rong, cao, &may, 1.0 / 60.0, &duong).unwrap();
    let ms = t.elapsed().as_secs_f64() * 1e3;
    let ban = if cfg!(debug_assertions) { "debug" } else { "tối ưu" };
    println!("[chup_lon] 3840×2160 PNG (vẽ + đọc về + mã hoá + ghi): {ms:.0} ms ({ban}), {} byte", std::fs::metadata(&duong).unwrap().len());
    let doc = xuong_anh::png::doc_png(&std::fs::read(&duong).unwrap()).unwrap();
    assert_eq!((doc.rong, doc.cao), (rong, cao), "ảnh PNG phải đúng cỡ");
    assert!(a.dl == doc.dl, "PNG đọc lại phải trùng ảnh trả về");
    let b = ve_ngoai(&mut UngDungGia::moi(), rong, cao, &may, 1.0 / 60.0).unwrap();
    let so = xuong_anh::so::so_anh(&doc, &b, 0).unwrap();
    println!("[chup_lon] lệch so với ve_ngoai cùng cỡ: {:.4} % điểm", so.ti_le_lech * 100.0);
    assert_eq!(so.so_diem_lech, 0, "PNG phải trùng ve_ngoai cùng cỡ từng byte");
    if !cfg!(debug_assertions) {
        assert!(ms <= 1000.0, "chụp 4K {ms:.0} ms > 1 s");
    }
}
