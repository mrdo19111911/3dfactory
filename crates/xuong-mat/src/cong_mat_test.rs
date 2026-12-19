//! Cổng MAT-10.1, phần ủy quyền: các phép đo trên MẶT THẬT (Antonia) hiện chỉ nằm trong `tests/` của các crate MAT con,
//! không gọi được từ thư viện. Cổng chạy đúng các test đó bằng `cargo test` (mã thoát = đạt/trượt) và gom vào bảng.
//! Mỗi `YTest` = một ý của lời MAT-10.1. Nhóm `Ham`, `PhoiHop` mặc định TẮT (chờ tầng hàm / MAT-6.3 sửa xong); bật bằng
//! cờ `--bat ham,phoi_hop` của `do_mat`.

use crate::cong_mat::{ChiSo, SoDo};
use crate::cong_mat_chay::{chay_crate, tach_dau_ra, KqFile};
#[cfg(test)]
use crate::cong_mat_chay::KqTest;

mod bang;
mod ton;

pub use bang::{bang_y_test, Nhom, YTest};
pub use ton::{bang_ton, chay_ton, in_ton, ket_luan_ton, KqTon, Ton};

/// Kết luận một ý từ kết quả các file test của nó (`kq` = các file đã chạy của crate; `loi_chung` = lý do cả crate hỏng).
pub fn ket_luan_y(y: &YTest, kq: &[KqFile], loi_chung: Option<&str>) -> ChiSo {
    let ten_y = format!("{}::{}", y.goi, y.test.join("+"));
    let cua_y: Vec<&KqFile> = y.test.iter().filter_map(|t| kq.iter().find(|k| k.ten == *t)).collect();
    if cua_y.len() < y.test.len() {
        return match loi_chung {
            Some(l) => ChiSo::dat_truot(y.muc, y.ten, false, format!("{ten_y}: {l}")),
            None => ChiSo::chua_chay(y.muc, y.ten, &format!("{ten_y}: không thấy kết quả file test (không chạy)")),
        };
    }
    let (qua, hong): (u32, u32) = cua_y.iter().fold((0, 0), |a, k| (a.0 + k.qua, a.1 + k.hong));
    let ten_hong: Vec<&str> = cua_y.iter().flat_map(|k| k.ten_hong.iter().map(String::as_str)).collect();
    let so_do: Vec<SoDo> = cua_y.iter().flat_map(|k| k.so_do.iter().cloned()).collect();
    let sap = cua_y.iter().any(|k| !k.co_ket_qua);
    let (dat, ghi) = if sap {
        (false, format!("{ten_y}: binary không in `test result` (sập/hết giờ)"))
    } else if hong > 0 {
        (false, format!("{ten_y}: {qua} qua, {hong} hỏng: {}", ten_hong.join(", ")))
    } else if qua == 0 {
        return ChiSo::chua_chay(y.muc, y.ten, &format!("{ten_y}: 0 test chạy (toàn #[ignore]?)"));
    } else {
        (true, format!("{ten_y}: {qua} test qua, {} số đo DO", so_do.len()))
    };
    let mut c = ChiSo::dat_truot(y.muc, y.ten, dat, ghi);
    c.so_do = so_do;
    c
}

/// Chạy gộp theo crate: mỗi crate một lệnh `cargo test` (nhiều `--test`), trả ChiSo theo đúng thứ tự `ys`.
pub fn chay_nhom(ys: &[YTest], release: bool) -> Vec<ChiSo> {
    let mut goi: Vec<&str> = Vec::new();
    for y in ys {
        if !goi.contains(&y.goi) {
            goi.push(y.goi);
        }
    }
    let mut kq_goi: Vec<(&str, Vec<KqFile>, Option<String>)> = Vec::new();
    for g in goi {
        let mut tests: Vec<&str> = ys.iter().filter(|y| y.goi == g).flat_map(|y| y.test.iter().copied()).collect();
        tests.sort_unstable();
        tests.dedup();
        eprintln!("... cargo test -p {g} ({} file test)", tests.len());
        let (kq, loi) = match chay_crate(g, &tests, release) {
            Err(e) => (Vec::new(), Some(e)),
            Ok((out, ok)) => {
                let kq = tach_dau_ra(&out);
                let loi = if out.contains("could not compile") {
                    Some("KHÔNG BIÊN DỊCH được".to_string())
                } else if !ok && kq.is_empty() {
                    Some("cargo thoát lỗi, không chạy được test".to_string())
                } else {
                    None
                };
                (kq, loi)
            }
        };
        kq_goi.push((g, kq, loi));
    }
    ys.iter()
        .map(|y| {
            match kq_goi.iter().find(|k| k.0 == y.goi) {
                Some((_, kq, loi)) => ket_luan_y(y, kq, loi.as_deref()),
                None => ChiSo::chua_chay(y.muc, y.ten, "crate chưa được chạy"),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bang_khong_trung_va_du_nhom() {
        let b = bang_y_test();
        assert!(b.iter().any(|y| y.nhom == Nhom::Ham) && b.iter().any(|y| y.nhom == Nhom::PhoiHop));
        for (i, a) in b.iter().enumerate() {
            assert!(!a.test.is_empty() && a.goi.starts_with("xuong-mat"));
            assert!(b[i + 1..].iter().all(|c| !(c.goi == a.goi && c.test == a.test)), "trùng {}::{:?}", a.goi, a.test);
        }
    }

    fn kq(ten: &str, qua: u32, hong: u32) -> KqFile {
        KqFile { ten: ten.into(), qua, hong, co_ket_qua: true, so_do: vec![SoDo { khoa: "k".into(), so: 1.0, don_vi: "mm".into() }], ..Default::default() }
    }

    #[test]
    fn ket_luan_dat_truot_chua_chay() {
        let y = &bang_y_test()[0];
        let c = ket_luan_y(y, &[kq("doi_xung_that", 1, 0)], None);
        assert_eq!((c.trang_thai.clone(), c.so_do.len()), (crate::cong_mat::TrangThai::Dat, 1));
        assert_eq!(ket_luan_y(y, &[kq("doi_xung_that", 1, 1)], None).trang_thai, crate::cong_mat::TrangThai::Truot);
        assert_eq!(ket_luan_y(y, &[kq("doi_xung_that", 0, 0)], None).nhan(), "CHƯA CHẠY");
        assert_eq!(ket_luan_y(y, &[], None).nhan(), "CHƯA CHẠY");
        assert_eq!(ket_luan_y(y, &[], Some("KHÔNG BIÊN DỊCH được")).nhan(), "TRƯỢT");
    }

    #[test]
    fn ton_bang_va_ket_luan() {
        let b = bang_ton();
        assert_eq!(b.len(), 3);
        assert!(b.iter().all(|t| !t.ten.starts_with("ham_")));
        let k = |ten: &str, xanh| KqTest { file: "mi_xuyen_that".into(), ten: ten.into(), xanh, so_do: vec![SoDo { khoa: "w".into(), so: 0.2, don_vi: "mm".into() }] };
        let r = ket_luan_ton(&b[2], &[k("mi_khong_xuyen_w_nho", Some(true))], None);
        assert_eq!((r.trang.as_str(), r.so_do.len()), ("xanh", 1));
        assert_eq!(ket_luan_ton(&b[1], &[k("mi_ngau_nhien_co_nghia", Some(false))], None).trang, "đỏ");
        assert_eq!(ket_luan_ton(&b[0], &[], None).trang, "chưa có test");
        assert!(ket_luan_ton(&b[0], &[], Some("x")).trang.starts_with("lỗi"));
        assert!(in_ton(&[r]).contains("TỒN ngoài lời (không tính cổng)"));
    }
}
