//! DONG-4.5: `danh_sach()` đủ 7 (đúng thứ tự, tên không trùng); mọi bộ sinh chạy trên khung thiếu xương tuỳ chọn
//! không panic; thiếu một xương bắt buộc → `ThieuXuong` nêu đúng tên đó; tham số ngoài [nho, lon], NaN, tên lạ,
//! fps ≤ 0 → `ThamSoSai`.

use std::panic::{catch_unwind, AssertUnwindSafe};

use xuong_dong::gia::khung_gia;
use xuong_dong_tac::gia::cac_khung_gia;
use xuong_dong_tac::kieu::*;

#[test]
fn du_bay_dung_thu_tu() {
    let ten: Vec<&str> = danh_sach().iter().map(|b| b.ten()).collect();
    assert_eq!(ten, ["di_bo", "tho", "thu_bien_do", "dung_nghi", "chay", "ngoi", "quay_nguoi"]);
}

#[test]
fn khung_thieu_tuy_chon_khong_panic() {
    use TenVrm::*;
    let mut ds = cac_khung_gia();
    ds.push(("thieu_nhieu", khung_gia(4, true, &[LeftToes, RightToes, LeftShoulder, RightShoulder, Neck, UpperChest])));
    ds.push(("thieu_mot_ben", khung_gia(6, false, &[LeftToes, RightShoulder])));
    for (ten, k) in &ds {
        for b in danh_sach() {
            let r = catch_unwind(AssertUnwindSafe(|| b.sinh(k, &ThamSo::moi(30.0))));
            let r = r.unwrap_or_else(|_| panic!("{ten}/{}: PANIC", b.ten()));
            let ra = r.unwrap_or_else(|e| panic!("{ten}/{}: {e}", b.ten()));
            assert_eq!(ra.cd.so_xuong, k.so_xuong());
            assert!(ra.cd.xoay.iter().all(|q| q.is_finite()) && ra.cd.tinh_tien.iter().all(|t| t.is_finite()), "{ten}/{}", b.ten());
        }
    }
}

#[test]
fn thieu_bat_buoc_neu_dung_ten() {
    for b in danh_sach() {
        for &t in b.xuong_can() {
            if t == TenVrm::Hips {
                continue; // bỏ gốc thì khung giả không còn cây hợp lệ — `can` vẫn báo Hips (kiểm ở dưới bằng tra trực tiếp)
            }
            let k = khung_gia(0, true, &[t]);
            let r = catch_unwind(AssertUnwindSafe(|| b.sinh(&k, &ThamSo::moi(30.0)))).unwrap_or_else(|_| panic!("{}/{t:?}: PANIC", b.ten()));
            assert_eq!(r.err(), Some(LoiDong::ThieuXuong(vec![t])), "{} thiếu {t:?}", b.ten());
        }
    }
    assert_eq!(can(&BoKhung::rong(), &[TenVrm::Hips], "x"), Err(LoiDong::ThieuXuong(vec![TenVrm::Hips])));
}

#[test]
fn tham_so_sai() {
    let k = &cac_khung_gia()[0].1;
    for b in danh_sach() {
        for m in b.tham_so() {
            for x in [m.lon + 0.5 * (m.lon - m.nho) + 1.0, m.nho - 0.5 * (m.lon - m.nho) - 1.0, f64::NAN, f64::INFINITY] {
                let r = b.sinh(k, &ThamSo::moi(30.0).dat(m.ten, x));
                assert!(matches!(r, Err(LoiDong::ThamSoSai(_))), "{}.{} = {x}: {:?}", b.ten(), m.ten, r.err());
            }
            assert!(m.nho <= m.mac_dinh && m.mac_dinh <= m.lon, "{}.{} mặc định ngoài khoảng", b.ten(), m.ten);
        }
        assert!(matches!(b.sinh(k, &ThamSo::moi(30.0).dat("la_la", 1.0)), Err(LoiDong::ThamSoSai(_))), "{}: tên lạ", b.ten());
        for fps in [0.0, -30.0, f64::NAN] {
            assert!(matches!(b.sinh(k, &ThamSo::moi(fps)), Err(LoiDong::ThamSoSai(_))), "{}: fps {fps}", b.ten());
        }
    }
}
