//! `mac_nghi_co_da`: mọi mảnh trả về có da, số đỉnh khớp, tổng trọng số mỗi đỉnh ≈ 1 (thân trụ giả).

mod chung_that;
mod chung_vua;

use chung_that::kho::KhoThat;
use chung_vua::mac;
use std::time::Instant;
use xuong_vai::gia::{self, TruGiai};
use xuong_vai::kieu::BoDo;
use xuong_vai::mac_nghi::{mac_nghi, mac_nghi_co_da};

#[test]
fn moi_manh_co_da_khop_dinh_tong_mot() {
    let (t, kc) = (gia::than_tru(), TruGiai::than());
    let bo = BoDo { ten: "gia".into(), manh: vec![gia::ao_tru(), gia::vay_non()], ..Default::default() };
    let (moi, _) = mac_nghi_co_da(bo.clone(), &t.mac(), &kc, None);
    assert!(!moi.manh.is_empty());
    for m in &moi.manh {
        let da = m.da.as_ref().unwrap_or_else(|| panic!("mảnh {} thiếu da", m.ten));
        assert_eq!(da.so_dinh(), m.dinh.len(), "{}", m.ten);
        for i in 0..da.so_dinh() {
            let tong: f32 = da.hang(i).1.iter().sum();
            assert!((tong - 1.0).abs() < 1e-3, "{} đỉnh {i}: tổng {tong}", m.ten);
        }
    }
    // mac_nghi cũ không đổi: không gắn da.
    let (cu, _) = mac_nghi(bo, &t.mac(), &kc, None);
    assert!(cu.manh.iter().all(|m| m.da.is_none()));
}

#[test]
#[ignore = "cần model thật: da từng mảnh sau mac_nghi"]
fn ba_bo_that_co_da_va_do_ms() {
    let t = chung_that::than_bat_buoc();
    let than = mac(&t.nv);
    let kho = KhoThat::mo();
    for b in ["vay_xanh_mu", "do_chien", "bo_cong_so"] {
        let (mut bo, cao) = kho.nap(b).expect("nạp bộ");
        bo.ten = b.into();
        let t0 = Instant::now();
        let (_, _) = mac_nghi(bo.clone(), &than, &t.kc, cao);
        let ms_cu = t0.elapsed().as_secs_f64() * 1e3;
        let t0 = Instant::now();
        let (moi, _) = mac_nghi_co_da(bo, &than, &t.kc, cao);
        let ms_moi = t0.elapsed().as_secs_f64() * 1e3;
        let co = moi.manh.iter().filter(|m| m.da.is_some()).count();
        println!("DA {b}: {co}/{} mảnh có da; mac_nghi {ms_cu:.0} ms, mac_nghi_co_da {ms_moi:.0} ms (thêm ~{:.0} ms)", moi.manh.len(), ms_moi - ms_cu);
        for m in &moi.manh {
            assert!(m.da.is_some(), "bộ {b} mảnh {} thiếu da", m.ten);
            if let Some(d) = &m.da {
                assert_eq!(d.so_dinh(), m.dinh.len(), "{}", m.ten);
                for i in 0..d.so_dinh() {
                    let tong: f32 = d.hang(i).1.iter().sum();
                    assert!((tong - 1.0).abs() < 1e-3, "{} đỉnh {i}", m.ten);
                }
            }
        }
    }
}
