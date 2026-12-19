//! XUAT-5.4 — thu nhỏ ảnh: cạnh ≤ ngưỡng, giữ tỉ lệ, ảnh nhỏ không bị mã lại, PNG/JPEG đọc cỡ từ đầu tệp.

use std::time::Instant;
use xuong_anh::png;
use xuong_kieu::kieu::{Anh, AnhRgba8};
use xuong_xuat_web::anh_nho::{khong_thu_duoc, thu_anh, thu_tat_ca};
use xuong_xuat_web::gia::anh_gia;

fn kich(a: &Anh) -> (u32, u32) {
    match a {
        Anh::Tho(t) => (t.rong, t.cao),
        Anh::Ma { byte, .. } => {
            let t = png::doc_png(byte).unwrap();
            (t.rong, t.cao)
        }
    }
}

#[test]
fn tho_lon_thu_ve_2048() {
    let a = anh_gia(4096, 2048);
    let t0 = Instant::now();
    let (nho, da_thu) = thu_anh(&a, 2048).unwrap();
    println!("DO thu_anh_4096x2048_ms={:.1}", t0.elapsed().as_secs_f64() * 1000.0);
    assert!(da_thu);
    assert_eq!(kich(&nho), (2048, 1024));
    assert!(matches!(nho, Anh::Ma { ref mime, .. } if mime == "image/png"));
    println!("DO thu_anh_canh_lon_sau={}", kich(&nho).0.max(kich(&nho).1));
}

#[test]
fn nho_giu_nguyen_khong_ma_lai() {
    let a = anh_gia(300, 200);
    assert_eq!(thu_anh(&a, 2048).unwrap(), (a.clone(), false));
    // PNG nhỏ: trả đúng byte cũ.
    let p = png::thanh_png(&match &a {
        Anh::Tho(t) => t.clone(),
        _ => unreachable!(),
    })
    .unwrap();
    assert_eq!(thu_anh(&p, 2048).unwrap(), (p.clone(), false));
    // PNG lớn: giải mã, thu, mã lại.
    let lon = png::thanh_png(&match anh_gia(1000, 500) {
        Anh::Tho(t) => t,
        _ => unreachable!(),
    })
    .unwrap();
    let (n, d) = thu_anh(&lon, 250).unwrap();
    assert!(d);
    assert_eq!(kich(&n), (250, 125));
}

#[test]
fn jpeg_doc_co_tu_dau_tep() {
    // JPEG giả tối thiểu: SOI + APP0 + SOF0 (cao 100, rộng 3000) — đủ để đọc cỡ.
    let mut b = vec![0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x04, 0x00, 0x00];
    b.extend([0xFF, 0xC0, 0x00, 0x0B, 0x08, 0x00, 100, 0x0B, 0xB8, 0x01, 0x01, 0x11, 0x00]);
    let j = Anh::Ma { byte: b, mime: "image/jpeg".into() };
    assert_eq!(thu_anh(&j, 4096).unwrap(), (j.clone(), false));
    // JPEG lớn chưa giải mã được: giữ nguyên, KHÔNG lỗi; thu_tat_ca kèm cảnh báo.
    assert_eq!(thu_anh(&j, 2048).unwrap(), (j.clone(), false));
    assert!(khong_thu_duoc(&j, 2048) && !khong_thu_duoc(&j, 4096));
    let (v, so, cb) = thu_tat_ca(&[anh_gia(64, 32), j.clone()], 2048).unwrap();
    assert_eq!((v[1].clone(), so, cb.len()), (j, 0, 1));
    assert!(cb[0].contains("ảnh 1") && cb[0].contains("3000x100"), "{cb:?}");
}

#[test]
fn tat_ca_giu_thu_tu_va_dem() {
    let ds = vec![anh_gia(64, 32), anh_gia(8, 8), Anh::Tho(AnhRgba8 { rong: 100, cao: 10, dl: vec![9; 4000], srgb: false })];
    let (v, so, cb) = thu_tat_ca(&ds, 32).unwrap();
    assert!(cb.is_empty());
    assert_eq!(so, 2);
    assert_eq!((kich(&v[0]), kich(&v[1]), kich(&v[2])), ((32, 16), (8, 8), (32, 3)));
    println!("DO thu_tat_ca_so_thu={so}");
    assert!(thu_tat_ca(&ds, 0).is_err());
}
