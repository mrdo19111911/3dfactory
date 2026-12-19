//! Khứ hồi: gia (ghi npy/npz trong bộ nhớ) → đọc lại, cả stored và deflate.

use xuong_npz::gia::{npy_bytes, npz_bytes};
use xuong_npz::kieu::{DuLieu, LoiNpz, MangNd};
use xuong_npz::npy::doc_npy;
use xuong_npz::npz::Npz;

fn mau() -> Vec<(&'static str, MangNd)> {
    let m = |h: Vec<usize>, d| MangNd::moi(h, d).unwrap();
    vec![
        ("b", m(vec![3], DuLieu::Bool(vec![true, false, true]))),
        ("i8", m(vec![2], DuLieu::I8(vec![-128, 127]))),
        ("i32", m(vec![2, 2], DuLieu::I32(vec![1, -2, i32::MAX, i32::MIN]))),
        ("i64", m(vec![2], DuLieu::I64(vec![i64::MIN, 42]))),
        ("f32", m(vec![1, 3], DuLieu::F32(vec![1.5, -0.0, 1e-30]))),
        ("f64", m(vec![1000], DuLieu::F64((0..1000).map(|i| i as f64 * 0.001).collect()))),
        ("ten", m(vec![3], DuLieu::Chuoi(vec!["hips".into(), "Việt Nam".into(), "".into()]))),
        ("vo_huong", m(vec![], DuLieu::F64(vec![2.5]))),
        ("chuoi_don", m(vec![], DuLieu::Chuoi(vec!["xuong.vang".into()]))),
        ("rong", m(vec![0, 3], DuLieu::F32(vec![]))),
        ("thu_muc/khoa con", m(vec![1], DuLieu::I32(vec![9]))),
    ]
}

#[test]
fn npy_khu_hoi() {
    for (k, m) in mau() {
        let b = npy_bytes(&m);
        let dau = 10 + u16::from_le_bytes([b[8], b[9]]) as usize;
        assert_eq!(dau % 64, 0, "header {k} phải đệm tới bội 64");
        assert_eq!(doc_npy(&b).unwrap(), m, "khoá {k}");
    }
}

fn kiem_npz(nen: bool) {
    let mang = mau();
    let mut z = Npz::tu_bytes(npz_bytes(&mang, nen)).unwrap();
    let ten: Vec<String> = mang.iter().map(|(k, _)| k.to_string()).collect();
    assert_eq!(z.khoa(), ten);
    assert!(z.co("f64") && z.co("f64.npy") && !z.co("khong_co"));
    for (k, m) in &mang {
        assert_eq!(&z.doc(k).unwrap(), m, "khoá {k} (nen={nen})");
    }
    assert_eq!(z.doc("chuoi_don").unwrap().mot_chuoi().unwrap(), "xuong.vang");
    match z.doc("khong_co") {
        Err(e @ LoiNpz::KhongCoKhoa(..)) => assert!(e.to_string().contains("'khong_co'"), "{e}"),
        r => panic!("phải lỗi KhongCoKhoa, được {r:?}"),
    }
}

#[test]
fn npz_stored_khu_hoi() {
    kiem_npz(false);
}

#[test]
fn npz_deflate_khu_hoi() {
    kiem_npz(true);
    // Nén thật sự nhỏ hơn stored với dữ liệu lặp.
    assert!(npz_bytes(&mau(), true).len() < npz_bytes(&mau(), false).len());
}

#[test]
fn npz_loi_nen_ten_khoa() {
    // Mục npy hỏng bên trong npz → lỗi nêu tên khoá.
    use std::io::Write;
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    z.start_file("hong.npy", zip::write::SimpleFileOptions::default()).unwrap();
    z.write_all(b"khong phai npy").unwrap();
    let b = z.finish().unwrap().into_inner();
    let e = Npz::tu_bytes(b).unwrap().doc("hong").unwrap_err();
    assert!(e.to_string().starts_with("khoá 'hong':"), "{e}");
    assert!(matches!(Npz::tu_bytes(b"khong phai zip".to_vec()), Err(LoiNpz::Zip(_))));
    let e = Npz::mo(std::path::Path::new("khong/ton/tai.npz")).err().unwrap();
    assert!(e.to_string().contains("tai.npz"), "{e}");
}

#[test]
fn moi_tu_choi_sai_co() {
    assert!(matches!(MangNd::moi(vec![2, 2], DuLieu::I8(vec![1])), Err(LoiNpz::SaiCo(4, 1))));
    let m = MangNd::moi(vec![2], DuLieu::F64(vec![1.0, 2.0])).unwrap();
    assert!(matches!(m.mot_so(), Err(LoiNpz::KhongPhaiMot(2))));
}
