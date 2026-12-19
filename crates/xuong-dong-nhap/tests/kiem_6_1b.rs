//! KIỂM ĐỘC LẬP DONG-6.1 (phần b, tách từ `kiem_6_1.rs` để mỗi file ≤ 300 dòng; nội dung ca giữ nguyên):
//! độ sâu lồng khớp, nhiều ROOT, Frames khổng lồ.

use std::time::Instant;
use xuong_dong_nhap::kieu::*;

fn dong_loi(chu: &str) -> (usize, String) {
    match doc_bvh(chu) {
        Err(LoiDong::BvhHong { dong, ly_do }) => (dong, ly_do),
        khac => panic!("mong BvhHong, được {khac:?}"),
    }
}

#[test]
fn sau_100_va_frames_khong_lo() {
    let mut s = String::from("HIERARCHY\nROOT r\n{\nOFFSET 0 0 0\nCHANNELS 3 Xrotation Yrotation Zrotation\n");
    for i in 0..100 {
        s += &format!("JOINT j{i}\n{{\nOFFSET 0 1 0\nCHANNELS 3 Zrotation Xrotation Yrotation\n");
    }
    s += &"}\n".repeat(101);
    let b = doc_bvh(&(s.clone() + "MOTION\nFrames: 0\nFrame Time: 1\n")).unwrap();
    assert_eq!((b.nut.len(), b.nut[100].cha), (101, Some(99)));
    // Frames khổng lồ, không có dữ liệu: phải Err nhanh.
    let t0 = Instant::now();
    assert!(doc_bvh(&(s + "MOTION\nFrames: 18446744073709551615\nFrame Time: 1\n")).is_err());
    println!("Frames khổng lồ: {:.2} ms", t0.elapsed().as_secs_f64() * 1e3);
}

/// Lồng 200 000 khớp (file ~5 MB). Vòng 1: tràn ngăn xếp (STATUS_STACK_OVERFLOW) ở release, debug tràn từ 1000.
/// Vòng 2 (có SAU_TOI_DA): phải trả Err. Giữ ignored để lệnh `-- --ignored long_sau` vẫn chạy được.
#[test]
#[ignore]
fn long_sau_200k() {
    let mut s = String::from("HIERARCHY\nROOT r\n{\nOFFSET 0 0 0\n");
    s += &"JOINT j\n{\nOFFSET 0 1 0\n".repeat(200_000);
    let kq = doc_bvh(&s);
    println!("lồng 200k: {}", if kq.is_ok() { "Ok" } else { "Err (không tràn)" });
    assert!(kq.is_err());
}

/// Chuỗi n nút (ROOT + n−1 JOINT), mỗi nút 3 kênh; End Site ở nút sâu nhất nếu `cuoi`; 1 khung.
/// Dòng: 1 HIERARCHY, 2 ROOT, 3 {, 4 OFFSET, 5 CHANNELS; JOINT thứ i (từ 1) ở dòng 6 + 4(i−1).
fn chuoi(n: usize, cuoi: bool, ten_goc: &str) -> String {
    let mut s = format!("ROOT {ten_goc}\n{{\nOFFSET 0 0 0\nCHANNELS 3 Zrotation Xrotation Yrotation\n");
    for i in 1..n {
        s += &format!("JOINT j{i}\n{{\nOFFSET 0 1 0\nCHANNELS 3 Yrotation Xrotation Zrotation\n");
    }
    if cuoi {
        s += "End Site\n{\nOFFSET 0 0.5 0\n}\n";
    }
    s + &"}\n".repeat(n)
}

fn day_du(than: &str, so_kenh: usize) -> String {
    let hang: Vec<String> = (0..so_kenh).map(|c| c.to_string()).collect();
    format!("HIERARCHY\n{than}MOTION\nFrames: 1\nFrame Time: 0.1\n{}\n", hang.join(" "))
}

#[test]
fn bien_256_257_tang() {
    let b = doc_bvh(&day_du(&chuoi(256, true, "r"), 3 * 256)).expect("256 tầng phải Ok");
    assert_eq!((b.nut.len(), b.nut[255].cha, b.nut[255].cuoi), (256, Some(254), Some(V3::new(0.0, 0.5, 0.0))));
    assert_eq!(b.du_lieu[3 * 256 - 1], (3 * 256 - 1) as f64);
    assert_eq!(b.nut[255].kenh, vec![KenhBvh::Yrot, KenhBvh::Xrot, KenhBvh::Zrot]);
    let (d, l) = dong_loi(&day_du(&chuoi(257, true, "r"), 3 * 257));
    println!("257 tầng: dòng {d} — {l}");
    assert_eq!(d, 6 + 4 * 255, "JOINT thứ 256 (nút 257)");
    assert!(dong_loi(&day_du(&chuoi(258, false, "r"), 3 * 258)).0 == 6 + 4 * 255);
}

#[test]
fn nhieu_root_long_sau() {
    // 3 ROOT liền nhau, mỗi cái 256 tầng: mỗi ROOT đếm độ sâu lại từ 1.
    let than = chuoi(256, true, "a") + &chuoi(256, false, "b") + &chuoi(256, true, "c");
    let b = doc_bvh(&day_du(&than, 3 * 768)).expect("3 ROOT × 256 tầng");
    assert_eq!(b.nut.len(), 768);
    assert_eq!((b.nut[256].ten.as_str(), b.nut[256].cha, b.nut[512].cha), ("b", None, None));
    assert_eq!((b.nut[511].cuoi, b.nut[767].cuoi.is_some()), (None, true));
    // ROOT thứ hai sâu 257 → lỗi đúng dòng (sau 1 + 256·4 + 4 + 256 dòng của ROOT a).
    let a = chuoi(256, true, "a");
    let dong_a = a.lines().count();
    let (d, _) = dong_loi(&day_du(&(a + &chuoi(257, false, "b")), 3 * 513));
    assert_eq!(d, 1 + dong_a + 6 + 4 * 255 - 1);
    // ROOT lồng trong JOINT: không hợp lệ → Err, không panic.
    let (d, l) = dong_loi("HIERARCHY\nROOT a\n{\nOFFSET 0 0 0\nROOT b\n{\n}\n}\nMOTION\nFrames: 0\nFrame Time: 1\n");
    println!("ROOT lồng: dòng {d} — {l}");
    assert_eq!(d, 5);
}

#[test]
fn long_sau_1000_va_200k_khong_tran() {
    let t0 = Instant::now();
    let (d, l) = dong_loi(&day_du(&chuoi(1000, true, "r"), 3000));
    assert_eq!(d, 6 + 4 * 255, "{l}");
    let mut s = String::from("HIERARCHY\nROOT r\n{\nOFFSET 0 0 0\n");
    s += &"JOINT j\n{\nOFFSET 0 1 0\n".repeat(200_000);
    let (d, _) = dong_loi(&s);
    assert_eq!(d, 5 + 3 * 255);
    println!("lồng 1000 & 200k: Err, {:.1} ms", t0.elapsed().as_secs_f64() * 1e3);
}
