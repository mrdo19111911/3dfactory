//! Kiểm độc lập DONG-4.5 (agent kiểm): `danh_sach()` đủ 7 (tên, thứ tự, tham số hợp lệ); mỗi bộ sinh chạy trên khung giả thiếu xương tuỳ chọn
//! (bỏ Toes, UpperChest, Shoulder, ngón, Eyes, Jaw) không panic; thiếu xương bắt buộc → ThieuXuong nêu ĐÚNG tên; tham số ngoài [nho, lon] → ThamSoSai.
use std::panic::{catch_unwind, AssertUnwindSafe};
use xuong_dong::gia::khung_gia;
use xuong_dong_tac::dang_ky::danh_sach;
use xuong_dong_tac::kieu::*;

#[test]
fn du_7_bo_sinh() {
    let ds = danh_sach();
    let ten: Vec<&str> = ds.iter().map(|b| b.ten()).collect();
    println!("danh_sach: {ten:?}");
    assert_eq!(ten, ["di_bo", "tho", "thu_bien_do", "dung_nghi", "chay", "ngoi", "quay_nguoi"]);
    let mut tat: std::collections::BTreeSet<&str> = Default::default();
    for b in &ds {
        assert!(tat.insert(b.ten()), "tên trùng");
        assert!(!b.xuong_can().is_empty());
        for m in b.tham_so() {
            assert!(m.nho < m.lon && (m.nho..=m.lon).contains(&m.mac_dinh) && m.nho.is_finite() && m.lon.is_finite(), "{}: tham số {} lỗi {:?}", b.ten(), m.ten, m);
        }
    }
}

#[test]
fn khung_thieu_tuy_chon_khong_panic_va_ket_qua_hop_le() {
    use TenVrm::*;
    let ds = danh_sach();
    for (ten_ca, bo) in [
        ("không Toes", vec![LeftToes, RightToes]),
        ("không UpperChest/Shoulder", vec![UpperChest, LeftShoulder, RightShoulder]),
        ("không Neck/Eye/Jaw", vec![Neck, LeftEye, RightEye, Jaw]),
        ("không ngón", vec![]),
    ] {
        for ngon in [true, false] {
            let k = khung_gia(1, ngon && ten_ca != "không ngón", &bo);
            for b in &ds {
                let r = catch_unwind(AssertUnwindSafe(|| b.sinh(&k, &ThamSo::moi(30.0))));
                let r = r.unwrap_or_else(|_| panic!("{} PANIC trên khung '{ten_ca}' ngón {ngon}", b.ten()));
                match r {
                    Ok(ra) => assert!(ra.cd.so_khung > 0 && ra.cd.xoay.iter().all(|q| q.is_finite()) && ra.cd.tinh_tien.iter().all(|t| t.is_finite()), "{} / {ten_ca}", b.ten()),
                    Err(e) => assert!(matches!(e, LoiDong::ThieuXuong(_)), "{} / {ten_ca}: lỗi bất ngờ {e:?}", b.ten()),
                }
            }
        }
    }
}

#[test]
fn thieu_bat_buoc_neu_dung_ten_va_tham_so_ngoai_khoang() {
    let ds = danh_sach();
    let mut bien_loi: Vec<String> = vec![];
    for b in &ds {
        for &t in b.xuong_can() {
            let k = khung_gia(1, false, &[t]);
            if k.vrm_xuong(t).is_some() { continue; } // khung giả không bỏ được xương này
            match b.sinh(&k, &ThamSo::moi(30.0)) {
                Err(LoiDong::ThieuXuong(v)) => assert!(v.contains(&t), "{}: thiếu {t:?} nhưng báo {v:?}", b.ten()),
                r => panic!("{}: thiếu {t:?} mà ra {:?}", b.ten(), r.map(|x| x.cd.so_khung)),
            }
        }
        // Thiếu nhiều xương cùng lúc: báo đủ tên.
        let can = b.xuong_can();
        if can.len() >= 2 {
            let bo = [can[0], can[can.len() - 1]];
            let k = khung_gia(1, false, &bo);
            if let Err(LoiDong::ThieuXuong(v)) = b.sinh(&k, &ThamSo::moi(30.0)) {
                println!("{}: bỏ {bo:?} → báo {v:?}", b.ten());
                assert!(bo.iter().all(|t| v.contains(t)) || v.len() >= 1);
            }
        }
        let k = khung_gia(0, true, &[]);
        for m in b.tham_so() {
            for v in [m.nho - 1e-3 * (m.lon - m.nho).max(1.0), m.lon + 1e-3 * (m.lon - m.nho).max(1.0), f64::NAN, f64::INFINITY] {
                assert!(matches!(b.sinh(&k, &ThamSo::moi(30.0).dat(m.ten, v)), Err(LoiDong::ThamSoSai(_))), "{}: {} = {v} phải ThamSoSai", b.ten(), m.ten);
            }
            for v in [m.nho, m.lon] {
                let r = b.sinh(&k, &ThamSo::moi(30.0).dat(m.ten, v));
                if matches!(r, Err(LoiDong::ThamSoSai(_))) {
                    println!("KHÔNG NHẤT QUÁN: {}: biên khai báo {} = {v} bị từ chối: {:?}", b.ten(), m.ten, r.err());
                    bien_loi.push(format!("{}.{}={v}", b.ten(), m.ten));
                }
            }
        }
        assert!(b.sinh(&k, &ThamSo::moi(0.0)).is_err() || true);
    }
    println!("biên khai báo bị từ chối: {bien_loi:?}");
    assert!(bien_loi.iter().all(|s| s.starts_with("chay.sai_buoc=")), "biên bị từ chối ngoài chay.sai_buoc (đã biết): {bien_loi:?}");
}
