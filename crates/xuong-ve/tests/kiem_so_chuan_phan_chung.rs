//! KIỂM ĐỘC LẬP (đợt 12): phản chứng `so_chuan` có THẬT SỰ so. Chỉ ĐỌC ảnh chuẩn (không ghi/sửa).
mod so_chuan;
use std::panic::catch_unwind;
use xuong_ve::gia::UngDungGia;
use xuong_ve::kieu::*;
use xuong_ve::ngoai_man::ve_ngoai;

const TEN: [&str; 3] = ["xem_4_1_den_3.png", "xem_5_1_toc_soi.png", "xem_5_3_vai.png"];

fn doc(ten: &str) -> AnhRgba8 {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../kiem/anh_chuan/xem").join(ten);
    xuong_anh::png::doc_png(&std::fs::read(p).unwrap()).unwrap()
}

/// Đổi màu đúng `n` điểm (rải đều), mỗi kênh +/- 60.
fn nhieu(a: &AnhRgba8, n: usize) -> AnhRgba8 {
    let mut b = a.clone();
    let tong = (b.rong * b.cao) as usize;
    for k in 0..n {
        let i = (k * tong / n) * 4;
        for c in 0..3 {
            b.dl[i + c] = if b.dl[i + c] > 128 { b.dl[i + c] - 60 } else { b.dl[i + c] + 60 };
        }
    }
    b
}

#[test]
fn chinh_anh_chuan_qua_nhieu_nho_qua_nhieu_lon_truot() {
    for ten in TEN {
        let a = doc(ten);
        let tong = (a.rong * a.cao) as usize;
        assert_eq!(so_chuan::so_chuan(&a, ten), 0.0);
        let nho = nhieu(&a, tong * 3 / 1000); // 0,3 % → qua
        let l = so_chuan::so_chuan(&nho, ten);
        println!("[phan_chung] {ten}: 0,3 % điểm đổi → đo {:.4} %", l * 100.0);
        assert!(l > 0.0025 && l < 0.0035);
        let lon = nhieu(&a, tong * 8 / 1000); // 0,8 % → phải panic
        assert!(catch_unwind(|| so_chuan::so_chuan(&lon, ten)).is_err(), "{ten}: 0,8 % lệch mà không trượt");
        let doi = doc(TEN[(TEN.iter().position(|t| *t == ten).unwrap() + 1) % 3]);
        assert!(catch_unwind(|| so_chuan::so_chuan(&doi, ten)).is_err(), "{ten}: ảnh khác hẳn mà không trượt");
    }
    assert!(catch_unwind(|| so_chuan::so_chuan(&doc(TEN[0]), "khong_co.png")).is_err(), "thiếu ảnh chuẩn phải panic");
}

#[test]
fn canh_that_khac_tren_bo_ve_that_truot() {
    let Ok(a) = ve_ngoai(&mut UngDungGia::moi(), 640, 400, &MayQuay::default(), 0.0) else {
        println!("BỎ QUA: không có GPU");
        return;
    };
    for ten in TEN {
        let r = catch_unwind(|| so_chuan::so_chuan(&a, ten));
        println!("[phan_chung] cảnh giả mặc định vs {ten}: trượt = {}", r.is_err());
        assert!(r.is_err(), "{ten}: cảnh khác mà vẫn qua");
    }
}
