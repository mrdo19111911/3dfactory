//! Ánh sáng môi trường (đợt 6, `den.rs`): hằng SH9 khớp ảnh 360° `ngoai/studio_small_08/studio_small_08_1k.hdr`
//! (đọc lại tệp RGBE, chiếu SH9 bằng f64 như `ke_hoach/cong_cu/moi_truong_sh9.py`; thiếu tệp → BỎ QUA phần đó).
//! Phần không cần tệp: độ rọi độ mạnh 1 > 0 và trung bình (độ sáng) = 1, phía đèn có bóng của `Den::default` sáng hơn;
//! môi trường chỉ bật khi cảnh đặt TƯỜNG MINH `Canh.moi_truong` > 0 (không theo nền, kể cả `NEN_APP`), hệ số tỉ lệ
//! với độ mạnh, và cảnh chỉ có môi trường (không đèn) vẫn đi kiểu mới. Bộ đèn của app: `xuong-app/tests/anh_sang.rs`.

use std::path::PathBuf;

use xuong_ve::den::{do_roi_moi_truong, dong_goi, ghi_moi_truong, he_so_moi_truong, kieu_moi, GOC_XOAY_MOI_TRUONG, O_MOI, SH9, SO_THUC};
use xuong_ve::kieu::{Canh, Den, Nen, Vec3};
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
    println!("độ rọi môi trường độ mạnh 1: trung bình {tb:.4}, nhỏ nhất {nho:.4}");
    assert!((tb - 1.0).abs() < 0.01 && nho > 0.3, "trung bình {tb}, nhỏ nhất {nho}");
    // phía ngang của đèn có bóng (`Den::default`) sáng hơn phía đối diện
    let l = -Den::default().huong;
    let ngang = Vec3::new(l.x, 0.0, l.z).normalize();
    assert!(sang(do_roi_moi_truong(ngang)) > sang(do_roi_moi_truong(-ngang)));
}

#[test]
fn chi_canh_dat_moi_truong_moi_bat() {
    let mut ra = [9.0; SO_THUC];
    // không đặt (0, âm, NaN) → không bật, với MỌI nền kể cả nền của app: cảnh thử giữ ánh trời
    for nen in [NEN_APP, Nen::TroiCu, Nen::Phang([0.3; 3]), Nen::DaiMau([0.35, 0.4, 0.5], [0.08, 0.08, 0.1])] {
        for k in [0.0, -1.0, f32::NAN] {
            dong_goi(&[Den::default()], &nen, 1.0, &mut ra);
            ghi_moi_truong(k, &mut ra);
            assert_eq!(ra[9], 0.0, "{nen:?} k = {k}");
            assert!(ra[O_MOI..].iter().all(|&v| v == 0.0), "{nen:?} k = {k}");
        }
    }
    // đặt k > 0 → cờ + hệ số SH9 × k (w = 0), không phụ thuộc nền, không đụng phần đèn
    for k in [0.5f32, 1.0, 2.0] {
        dong_goi(&[Den::default()], &Nen::TroiCu, 1.0, &mut ra);
        let den: Vec<f32> = ra[..O_MOI].to_vec();
        ghi_moi_truong(k, &mut ra);
        assert_eq!(ra[9], 1.0, "cờ môi trường");
        assert_eq!((ra[..9].to_vec(), ra[10..O_MOI].to_vec()), (den[..9].to_vec(), den[10..].to_vec()));
        for (i, h) in he_so_moi_truong(k).iter().enumerate() {
            assert_eq!(ra[O_MOI + 4 * i..O_MOI + 4 * i + 4], [h[0], h[1], h[2], 0.0]);
            for c in 0..3 {
                assert!((h[c] - k * he_so_moi_truong(1.0)[i][c]).abs() <= 1e-6 * h[c].abs().max(1.0));
            }
        }
    }
}

#[test]
fn canh_chi_moi_truong_di_kieu_moi() {
    let d = [Den::default()];
    assert!(!kieu_moi(&Canh::default()), "cảnh mặc định (không đèn, không môi trường) = đường cũ XEM-1.1");
    assert!(!kieu_moi(&Canh { nen: NEN_APP, san: true, ..Canh::default() }), "nền app thôi chưa đủ");
    assert!(kieu_moi(&Canh { moi_truong: 1.0, ..Canh::default() }), "chỉ ánh môi trường");
    assert!(kieu_moi(&Canh { den: &d, ..Canh::default() }));
}
