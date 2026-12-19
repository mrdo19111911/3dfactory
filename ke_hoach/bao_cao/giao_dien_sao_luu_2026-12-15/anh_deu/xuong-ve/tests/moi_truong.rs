//! Ánh sáng môi trường (đợt 6, `den.rs`): hằng SH9 khớp ảnh 360° `ngoai/studio_small_08/studio_small_08_1k.hdr`
//! (đọc lại tệp RGBE, chiếu SH9 bằng f64 như `ke_hoach/cong_cu/moi_truong_sh9.py`; thiếu tệp → BỎ QUA phần đó).
//! Phần không cần tệp: độ rọi > 0, môi trường + `Den::default` trung bình (độ sáng) = 1, phía đèn có bóng sáng hơn,
//! chỉ `NEN_APP` bật môi trường,
//! tỉ lệ khuất/sáng ước tính (eo, má) ≥ 1 : 2,5 với `Den::default`.

use std::path::PathBuf;

use xuong_ve::den::{do_roi_moi_truong, dong_goi, GOC_XOAY_MOI_TRUONG, HE_SO_MOI_TRUONG, O_MOI, SH9, SO_THUC};
use xuong_ve::kieu::{Den, Nen, Vec3};
use xuong_ve::nen::NEN_APP;

const DO_SANG: [f64; 3] = [0.2126, 0.7152, 0.0722];

/// Đọc .hdr Radiance (RLE kiểu mới, "-Y h +X w") → (rộng, cao, radiance tuyến tính từng điểm).
fn doc_hdr(b: &[u8]) -> (usize, usize, Vec<[f64; 3]>) {
    let dau = b.windows(2).position(|w| w == b"\n\n").expect("thiếu dòng trống sau tiêu đề") + 2;
    let het = dau + b[dau..].iter().position(|&c| c == b'\n').unwrap();
    let co: Vec<&str> = std::str::from_utf8(&b[dau..het]).unwrap().split_whitespace().collect();
    assert_eq!((co[0], co[2]), ("-Y", "+X"), "chỉ đọc ảnh hàng từ trên xuống");
    let (h, w): (usize, usize) = (co[1].parse().unwrap(), co[3].parse().unwrap());
    let (mut i, mut px, mut dong) = (het + 1, vec![[0.0; 3]; w * h], vec![0u8; w * 4]);
    for y in 0..h {
        assert!(b[i] == 2 && b[i + 1] == 2, "chỉ đọc RLE kiểu mới");
        i += 4;
        for k in 0..4 {
            let mut x = 0;
            while x < w {
                let n = b[i] as usize;
                i += 1;
                let o = k * w + x;
                if n > 128 {
                    dong[o..o + n - 128].fill(b[i]);
                    (i, x) = (i + 1, x + n - 128);
                } else {
                    dong[o..o + n].copy_from_slice(&b[i..i + n]);
                    (i, x) = (i + n, x + n);
                }
            }
        }
        for x in 0..w {
            let e = dong[3 * w + x];
            let f = if e == 0 { 0.0 } else { 2f64.powi(e as i32 - 136) };
            px[y * w + x] = [0, 1, 2].map(|k| dong[k * w + x] as f64 * f);
        }
    }
    (w, h, px)
}

/// 9 hàm cơ sở trực chuẩn (y là trục cực), cùng thứ tự `SH9`.
fn co_so(x: f64, y: f64, z: f64) -> [f64; 9] {
    [0.282095, 0.488603 * x, 0.488603 * y, 0.488603 * z, 1.092548 * x * y, 1.092548 * y * z, 1.092548 * x * z, 0.315392 * (3.0 * y * y - 1.0), 0.546274 * (x * x - z * z)]
}

#[test]
fn sh9_khop_anh_hdr() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ngoai/studio_small_08/studio_small_08_1k.hdr");
    let Ok(b) = std::fs::read(&p) else {
        println!("BỎ QUA sh9_khop_anh_hdr: thiếu {p:?}");
        return;
    };
    let (w, h, px) = doc_hdr(&b);
    let mut l = [[0f64; 3]; 9];
    let goc = GOC_XOAY_MOI_TRUONG.to_radians();
    for j in 0..h {
        let th = (j as f64 + 0.5) / h as f64 * std::f64::consts::PI;
        let dw = (2.0 * std::f64::consts::PI / w as f64) * (std::f64::consts::PI / h as f64) * th.sin();
        for i in 0..w {
            let ph = ((i as f64 + 0.5) / w as f64 - 0.5) * 2.0 * std::f64::consts::PI + goc;
            let y = co_so(ph.cos() * th.sin(), th.cos(), ph.sin() * th.sin());
            for (k, yk) in y.iter().enumerate() {
                for c in 0..3 {
                    l[k][c] += yk * px[j * w + i][c] * dw;
                }
            }
        }
    }
    let k = 1.0 / (0.282095 * (0..3).map(|c| l[0][c] * DO_SANG[c]).sum::<f64>());
    for (i, (tinh, hang)) in l.iter().zip(SH9).enumerate() {
        for c in 0..3 {
            let v = tinh[c] * k;
            assert!((v - hang[c] as f64).abs() < 1e-4, "SH9[{i}][{c}]: hằng {} ≠ tính lại {v:.6}", hang[c]);
        }
    }
    println!("SH9 khớp {p:?} ({w}x{h}, xoay {GOC_XOAY_MOI_TRUONG}°, hệ số chuẩn {k:.6})");
}

fn sang(e: [f32; 3]) -> f64 {
    (0..3).map(|c| e[c] as f64 * DO_SANG[c]).sum()
}

#[test]
fn do_roi_duong_trung_binh_1_sang_phia_den() {
    // điểm Fibonacci đều trên cầu
    let n = 20000;
    let (mut tong, mut nho) = (0.0, f64::MAX);
    for i in 0..n {
        let y = 1.0 - 2.0 * (i as f32 + 0.5) / n as f32;
        let r = (1.0 - y * y).sqrt();
        let a = i as f32 * 2.399_963;
        let e = sang(do_roi_moi_truong(Vec3::new(r * a.cos(), y, r * a.sin())));
        (tong, nho) = (tong + e, nho.min(e));
    }
    let tb = tong / n as f64;
    let d = Den::default();
    println!("độ rọi môi trường: trung bình {tb:.4}, nhỏ nhất {nho:.4}; cộng đèn mặc định (trung bình cos⁺ = 1/4): {:.4}", tb + d.cuong_do as f64 / 4.0);
    assert!((tb - HE_SO_MOI_TRUONG as f64).abs() < 0.01 && nho > 0.3 * HE_SO_MOI_TRUONG as f64, "trung bình {tb}, nhỏ nhất {nho}");
    assert!((tb + d.cuong_do as f64 / 4.0 - 1.0).abs() < 0.01, "môi trường + đèn mặc định phải trung bình 1 (xám giữa)");
    // phía ngang của đèn có bóng sáng hơn phía đối diện
    let l = -d.huong;
    let ngang = Vec3::new(l.x, 0.0, l.z).normalize();
    assert!(sang(do_roi_moi_truong(ngang)) > sang(do_roi_moi_truong(-ngang)));
}

#[test]
fn chi_nen_app_bat_moi_truong() {
    let mut ra = [9.0; SO_THUC];
    dong_goi(&[Den::default()], &NEN_APP, 1.0, &mut ra);
    assert_eq!(ra[9], 1.0, "cờ môi trường");
    assert!(ra[O_MOI..].iter().any(|&v| v != 0.0) && (0..9).all(|i| ra[O_MOI + 4 * i + 3] == 0.0));
    for nen in [Nen::TroiCu, Nen::Phang([0.3; 3]), Nen::DaiMau([0.35, 0.4, 0.5], [0.08, 0.08, 0.1])] {
        dong_goi(&[Den::default()], &nen, 1.0, &mut ra);
        assert_eq!(ra[9], 0.0, "{nen:?}");
        assert!(ra[O_MOI..].iter().all(|&v| v == 0.0), "{nen:?}");
    }
}

/// Ước tính (không tính bóng đổ) tỉ lệ độ rọi phía khuất / phía sáng với `Den::default` + môi trường.
#[test]
fn ti_le_khuat_sang_uoc_tinh() {
    let d = Den::default();
    let l = -d.huong;
    let e = |n: Vec3| {
        let n = n.normalize();
        sang(do_roi_moi_truong(n)) + d.cuong_do as f64 * n.dot(l).max(0.0) as f64
    };
    for (ten, sang_n, khuat_n) in [("eo", Vec3::new(0.9, 0.0, 0.4), Vec3::new(-0.9, 0.0, 0.4)), ("má", Vec3::new(0.6, 0.0, 0.8), Vec3::new(-0.6, 0.0, 0.8))] {
        let t = e(khuat_n) / e(sang_n);
        println!("{ten}: khuất/sáng = {t:.3} (1 : {:.2})", 1.0 / t);
        assert!(t >= 0.4, "{ten}: 1 : {:.2} tối hơn 1 : 2,5", 1.0 / t);
    }
}
