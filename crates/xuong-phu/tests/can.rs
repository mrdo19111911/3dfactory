//! DA-2.5/2.6 — đo bảng K trên da (`can.rs`): nghiệm bậc ba, và đo lại bảng trên CHÍNH khung + da có phụ của Python
//! (không phụ thuộc trong_so/xoắn) → trùng `bang_k` của golden ≤ 1e-6 (CHÍNH `phu_*_f32.npz` đầu vào ép f32; PHỤ
//! `phu_*.npz` đầu vào f64).
//! Chạy: `cargo test -p xuong-phu --test can -- --nocapture`.

mod chung_b;

use chung_b::{ghi_sua, hai_ban, nap, nhan_vat, so_bang, so_bang_ca};
use xuong_phu::ban_le_tinh::HINH_DAY;
use xuong_phu::can::{bang_tho, can_bang, luoi_truc, nghiem_gan_0, K_TRAN};

#[test]
fn nghiem_bac_ba() {
    // (x − 0,05)(x + 0,1)(x − 2) → nghiệm gần 0 nhất trong [−0,15; 0,15] là 0,05.
    let (a, b, c) = (0.05, -0.1, 2.0);
    let h = [-a * b * c, a * b + b * c + a * c, -(a + b + c), 1.0];
    assert!((nghiem_gan_0(h, 0.15).unwrap() - 0.05).abs() < 1e-14);
    // Bậc nhất 1 + 10x → −0,1; ngoài khoảng → None.
    assert!((nghiem_gan_0([1.0, 10.0, 0.0, 0.0], 0.15).unwrap() + 0.1).abs() < 1e-14);
    assert_eq!(nghiem_gan_0([1.0, 1.0, 0.0, 0.0], 0.15), None);
    assert_eq!(nghiem_gan_0([1.0, 0.0, 0.0, 0.0], 0.15), None);
    // Bậc hai x² − 0,01 → ±0,1, lấy nghiệm nào cũng |r| = 0,1.
    assert!((nghiem_gan_0([-0.01, 0.0, 1.0, 0.0], 0.15).unwrap().abs() - 0.1).abs() < 1e-14);
}

#[test]
fn luoi_7_x_8() {
    let t = luoi_truc();
    assert_eq!(t.len(), 56);
    assert!(t[..8].iter().all(|v| v.length() == 0.0));
    assert!((t[8 * 6 + 2].length() - std::f64::consts::PI).abs() < 1e-12);
    assert!(t.iter().all(|v| v.y == 0.0));
}

/// Đo lại bảng K trên khung + da CUỐI của Python. Chỉ so các ghi Python đo trên chính da cuối: mọi ghi của ống
/// (không có khớp cầu) và ghi khớp cầu (đo sau cùng); ghi bản lề của vai/háng/Antonia được đo TRƯỚC khi thêm khớp
/// cầu (da khác 1 ulp) → so ở test chuỗi (`ban_le.rs`).
#[test]
fn bang_k_do_lai_trung_vang() {
    let (mut tong, mut lat, mut s180, mut ca32) = (0.0f64, 0, 0, 0.0f64);
    for (ca, f32) in ["phu_ong", "phu_vai", "phu_hang", "phu_antonia"].iter().flat_map(|c| hai_ban(c)) {
        let v = nap(&ca);
        let nv = nhan_vat(&v, true);
        for g in ghi_sua(&v).iter().filter(|g| ca == "phu_ong" || g.loai == "khop_cau") {
            let mut d = g.clone();
            d.bang_k = None;
            let tho = bang_tho(&nv, &d, K_TRAN).unwrap();
            let (m, l, s) = so_bang(&tho, g.bang_k.as_ref().unwrap());
            let mc = so_bang_ca(&tho, g.bang_k.as_ref().unwrap());
            if f32 {
                ca32 = ca32.max(mc);
                assert!(s.is_empty(), "{ca}: ô φ=180° khác golden f32: {s:?}");
            }
            println!("DO can {ca} {}: lech bang_k = {m:e}, lật làm tròn {l} ô, φ=180° khác {s:?}; mọi ô {mc:e}",
                     g.duoi.as_ref().unwrap());
            (tong, lat, s180) = (tong.max(m), lat + l, s180 + s.len());
        }
    }
    println!("DO can TONG: lech bang_k max = {tong:e} (ngoài {lat} ô lật làm tròn 1e-5, {s180} ô φ=180° suy biến); \
              bản f32 mọi ô kể cả φ=180° = {ca32:e}");
    assert!(tong <= 1e-6, "bang_k lệch {tong:e} > 1e-6");
}

/// `can_bang` ghi `hinh` mặc định và đúng bảng đã làm tròn của `bang_tho`.
#[test]
fn can_bang_ghi_hinh_va_lam_tron() {
    let v = nap("phu_ong");
    let nv = nhan_vat(&v, true);
    let mut ghi: Vec<_> = ghi_sua(&v).into_iter().map(|mut g| { g.bang_k = None; g.hinh = None; g }).collect();
    can_bang(&nv, &mut ghi, None, K_TRAN).unwrap();
    let tho = bang_tho(&nv, &ghi[0], K_TRAN).unwrap();
    assert_eq!(ghi[0].hinh, Some(HINH_DAY));
    let b = ghi[0].bang_k.as_ref().unwrap();
    assert_eq!((b.so_phi, b.so_psi), (7, 8));
    assert!(b.k.iter().zip(&tho).all(|(x, y)| (x - y).abs() <= 5e-6 + 1e-12));
    assert!(b.k[..8].iter().all(|&x| x == 0.0));
}

/// Chỉ đo ghi có `duoi` trong danh sách; ghi khác giữ nguyên.
#[test]
fn chi_do_ds_duoi() {
    let v = nap("phu_hang");
    let nv = nhan_vat(&v, true);
    let mut ghi: Vec<_> = ghi_sua(&v).into_iter().map(|mut g| { g.bang_k = None; g }).collect();
    let dau = ghi[0].duoi.clone().unwrap();
    can_bang(&nv, &mut ghi, Some(std::slice::from_ref(&dau)), K_TRAN).unwrap();
    assert!(ghi[0].bang_k.is_some());
    assert!(ghi[1..].iter().all(|g| g.bang_k.is_none()));
}
