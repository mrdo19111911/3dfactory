//! Kiểm độc lập XEM-8.1 (`bo_do.rs`): dòng log đủ 4 số (khung/giây, ms gắn da, ms ghi GPU, ms vẽ); 2 lần chạy 10 s
//! lệch ≤ 10 %. Hai nửa:
//! - thuần (không GPU, không cửa sổ): bộ đếm, định dạng dòng, đọc lại, ca biên (NaN, 0 mẫu, nhiều luồng báo gắn da).
//! - số đo THẬT: đọc dòng `xuong-ve: đo — …` do `tests/do_khung.rs` in ở cửa sổ ẨN (bản tối ưu, 10 s/lần, cả vsync lẫn
//!   không vsync) được người kiểm lưu ở `kiem/anh_moi/tests/dl/do_min5.txt` (vòng 2: 6 lần của luot_test_1 + các cặp đo thêm
//!   bằng `kiem_dot5/chay_do_them.sh`; log cũ vòng 1 ở kiem_dot4 đã lỗi thời vì đổi cách đo `DoOnDinh`)
//!   rồi chấm từng cặp lần chạy liên tiếp (1-2, 3-4, 5-6) trên cả 4 số.
//!   CÁCH LẤY SỐ (người dùng quyết, ngưỡng 10 % giữ nguyên): một "lần chạy thật" = `SO_LUOT_MIN` (5) lượt 10 s liên
//!   tiếp (log `tests/dl/do_min5.txt`, sinh bởi `tests/dl/chay_do_min5.sh`); mỗi số THỜI GIAN (ms gắn da / ghi GPU / vẽ)
//!   lấy lượt NHANH NHẤT (min), khung/giây lấy lượt cao nhất (cũng là lượt nhanh nhất); rồi so 2 lần như cũ.

use xuong_ve::bo_do::{bao_gan_da, doc_dong, sai_lech, BoDo, ThongKe};

#[test]
fn dong_tom_tat_du_4_so_va_doc_lai() {
    let mut d = BoDo::default();
    for i in 0..100 {
        d.ghi_khung(0.01 * i as f64, 1.0 + (i % 5) as f64, 24 * i, if i % 2 == 0 { 0.5 } else { 0.0 }, (i % 2 == 0) as u64);
    }
    d.giay = 1.6667;
    let dong = d.dong_tom_tat("RTX thử (Vulkan)");
    println!("[8.1] {dong}");
    let [fps, gan, ghi, ve] = doc_dong(&dong).expect("đọc được 4 số");
    assert!((fps - 60.0).abs() < 0.1, "{fps}");
    assert!((gan - 0.5).abs() < 1e-9, "gắn da trung bình theo LẦN báo, không theo khung: {gan}");
    assert!((ghi - 0.495).abs() < 1e-9 && (ve - 3.0).abs() < 1e-9, "{ghi} {ve}");
    assert_eq!(d.byte, (0..100).map(|i| 24 * i).sum::<u64>());
    // không có mẫu: 0, không NaN, vẫn đủ 4 số
    let r = BoDo::default();
    let z = doc_dong(&r.dong_tom_tat("x")).expect("dòng trống vẫn đọc được");
    assert!(z.iter().all(|v| v.is_finite()), "{z:?}");
    assert_eq!(r.khung_giay(), 0.0);
    // dòng sai/cắt cụt: None, không panic
    for s in ["", "xuong-ve: đo — ", "xuong-ve: đo — 5 khung/giây", "khung/giây gắn da ghi GPU vẽ", &dong[..dong.len() / 2]] {
        let _ = std::panic::catch_unwind(|| doc_dong(s)).expect("doc_dong panic");
    }
    assert!(doc_dong("khung/giây · gắn da x ms · ghi GPU 1 ms · vẽ 1 ms").is_none());
}

#[test]
fn thong_ke_bien_va_da_luong_bao_gan_da() {
    let mut t = ThongKe::default();
    t.them_n(10.0, 0);
    assert_eq!((t.so, t.trung_binh()), (0, 0.0));
    t.them_n(f64::NAN, 1);
    t.them(2.0);
    println!("[8.1] ThongKe sau NaN: tong {} so {} lon_nhat {}", t.tong, t.so, t.lon_nhat);
    // báo gắn da từ 8 luồng × 1000 lần 0,01 ms rồi bộ đo nhận: tổng 80 ms ± 1 %, 8000 lần
    let hs: Vec<_> = (0..8).map(|_| std::thread::spawn(|| (0..1000).for_each(|_| bao_gan_da(0.01)))).collect();
    hs.into_iter().for_each(|h| h.join().unwrap());
    bao_gan_da(-5.0); // âm → 0
    bao_gan_da(f64::NAN); // NaN → 0
    let mut d = BoDo::default();
    d.het_khung(0.0, 0.0, 0);
    assert_eq!(d.gan_da.so, 8002);
    assert!((d.gan_da.tong - 80.0).abs() < 0.8, "tổng gắn da {}", d.gan_da.tong);
    // lấy xong thì đặt lại về 0
    let mut d2 = BoDo::default();
    d2.het_khung(0.0, 0.0, 0);
    assert_eq!(d2.gan_da.so, 0);
}

#[test]
fn sai_lech_tuong_doi_bien() {
    assert_eq!(sai_lech(0.0, 0.0), 0.0);
    assert_eq!(sai_lech(1.0, 0.0), 1.0);
    assert!((sai_lech(100.0, 90.0) - 0.1).abs() < 1e-12 && sai_lech(90.0, 100.0) == sai_lech(100.0, 90.0));
}

/// Số lượt đo mỗi "lần chạy thật"; số thời gian của lần = min của các lượt.
const SO_LUOT_MIN: usize = 5;

/// Gộp `SO_LUOT_MIN` lượt thành một lần: ms = min, khung/giây = max.
fn gop_min(luot: &[[f64; 4]]) -> [f64; 4] {
    let mut r = luot[0];
    for l in &luot[1..] {
        r[0] = r[0].max(l[0]);
        for j in 1..4 {
            r[j] = r[j].min(l[j]);
        }
    }
    r
}

/// Đọc log: (không vsync?, 4 số) của từng lượt, theo thứ tự.
fn doc_log() -> Vec<(bool, [f64; 4])> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/dl/do_min5.txt");
    let txt = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("không đọc được {}: {e} — chạy bash crates/xuong-ve/tests/dl/chay_do_min5.sh (thư mục xuong)", p.display()));
    let (mut khong_vsync, mut ra) = (false, vec![]);
    for l in txt.lines() {
        if l.starts_with("== luot") {
            khong_vsync = l.contains("khong vsync");
        } else if l.starts_with("xuong-ve: đo —") {
            ra.push((khong_vsync, doc_dong(l).unwrap_or_else(|| panic!("không đọc được 4 số: {l}"))));
        }
    }
    ra
}

#[test]
fn hai_lan_chay_that_lech_toi_da_10_phan_tram() {
    let so = doc_log();
    let mut hong = vec![];
    for kieu in [false, true] {
        let ten = if kieu { "không vsync" } else { "vsync" };
        let v: Vec<[f64; 4]> = so.iter().filter(|(k, _)| *k == kieu).map(|(_, s)| *s).collect();
        assert!(v.len() >= 2 * SO_LUOT_MIN, "cần ≥ 2 lần × {SO_LUOT_MIN} lượt cho kiểu {ten}, có {}", v.len());
        let lan: Vec<[f64; 4]> = v.chunks_exact(SO_LUOT_MIN).map(|c| {
            println!("[8.1] {ten} lượt (khung/giây, gắn da, ghi GPU, vẽ): {c:.3?}");
            let m = gop_min(c);
            println!("[8.1] {ten} MIN {SO_LUOT_MIN} lượt = {m:.3?}");
            m
        }).collect();
        for (c, cap) in lan.chunks_exact(2).enumerate() {
            let l: Vec<f64> = (0..4).map(|j| sai_lech(cap[0][j], cap[1][j]) * 100.0).collect();
            println!("[8.1] {ten} cặp {}: lệch % (khung/giây, gắn da, ghi GPU, vẽ) = {:.1?}", c + 1, l);
            if l.iter().any(|x| *x > 10.0) {
                hong.push(format!("{ten} cặp {}: {l:.1?}", c + 1));
            }
        }
    }
    assert!(hong.is_empty(), "tiêu chí ≤ 10 % không đạt ở {} cặp: {hong:?}", hong.len());
}
