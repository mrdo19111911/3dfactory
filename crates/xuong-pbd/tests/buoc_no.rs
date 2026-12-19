//! Tái hiện ca PHÁT NỔ người kiểm VAI-1.6 đo được (buoc_con = 1, vong ≤ 2, uốn mem = 0, tấm 0,4 m rơi
//! 0,3 m lên cầu r = 0,12 → |v|, giãn ~1e15 sau 600 khung trước gói sửa) và kiểm mọi cấu hình hợp lệ
//! không nổ. Nguyên nhân + cách sửa: `uon::KEP_UON`.

use xuong_pbd::buoc::BoGiai;
use xuong_pbd::kieu::*;
use xuong_pbd::{dung, gia, so_do};

/// Kết quả sau `so_khung`: (max |v| mọi khung, max giãn mọi khung, giãn khung cuối, tổng đếm).
fn roi_len_cau(buoc_con: u32, vong: u32, v_max: f32, so_khung: usize) -> (f32, f64, f64, DemBoQua) {
    let (dinh, tam) = gia::luoi_vuong(20, 0.4, Vec3::new(-0.2, 0.42, -0.2));
    let (mut v, k, u) = dung::dung(&dinh, &tam, 0.2);
    let cau = gia::CauGiai { tam: Vec3::ZERO, r: 0.12 };
    let ts = ThamSoVai { buoc_con, vong, van_toc_max: v_max, ..ThamSoVai::default() };
    let mut bg = BoGiai::default();
    let (mut tong, mut vmax, mut gmax, mut gcuoi) = (DemBoQua::default(), 0.0f32, 0.0f64, 0.0f64);
    for _ in 0..so_khung {
        let d = bg.buoc(&mut v, &k, &u, &[], &cau, &ts, 1.0 / 60.0).expect("không được NaN");
        tong.uon += d.uon;
        tong.kep_uon += d.kep_uon;
        tong.kep_van_toc += d.kep_van_toc;
        let s = so_do::do_vai(&v, &k, ts.trong_luc);
        assert!(!s.nan);
        gmax = gmax.max(s.gian_max);
        gcuoi = s.gian_max;
        vmax = vmax.max(v.v.iter().map(|p| p.length()).fold(0.0f32, f32::max));
    }
    (vmax, gmax, gcuoi, tong)
}

#[test]
fn khong_no_khi_buoc_con_nho() {
    // Tắt kẹp vận tốc (∞) để chứng minh riêng kẹp uốn đã đủ. Tấm trượt khỏi cầu rồi rơi tự do (không sàn):
    // 10 s có tắt dần → |v| ≲ 65 m/s. Trước gói sửa: |v|, giãn ~1e12–1e15 và tăng mãi. Sau: giãn có đỉnh
    // nhất thời lúc trượt qua cầu (1 vòng/khung không đủ giữ cạnh khi ma sát giữ đỉnh, ~19 ở 1 × 1) rồi tắt.
    for (bc, vg) in [(1, 1), (1, 2), (1, 4), (2, 1), (2, 2)] {
        let (vm, gm, gc, d) = roi_len_cau(bc, vg, f32::INFINITY, 600);
        println!("buoc_con {bc} vong {vg}: |v|max {vm:.3e}, gian_max {gm:.3e}, gian cuoi {gc:.3e}, {d:?}");
        // Giãn khung cuối của tấm đang lộn nhào rơi tự do dao động (đo 0,04–1,3): chỉ chặn `< 5` (khác ~1e15).
        assert!(vm < 70.0 && gm < 50.0 && gc < 5.0, "nổ: buoc_con {bc}, vong {vg}: |v| {vm}, giãn {gm} / {gc}");
        if (bc, vg) == (1, 1) {
            assert!(d.kep_uon > 0, "ca nổ cũ phải có kẹp uốn");
        }
    }
}

#[test]
fn khong_no_mac_dinh_kep_van_toc() {
    let (vm, gm, gc, d) = roi_len_cau(1, 1, VAN_TOC_MAX, 600);
    println!("1 x 1, van_toc_max mac dinh: |v|max {vm:.3e}, gian_max {gm:.3e}, cuoi {gc:.3e}, {d:?}");
    assert!(vm <= VAN_TOC_MAX * (1.0 + 1e-6) && gm < 50.0 && gc < 1.0 && d.kep_van_toc > 0);
}
