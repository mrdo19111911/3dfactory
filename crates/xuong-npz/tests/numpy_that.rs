//! Đọc file npz do numpy thật ghi (fixture sinh bởi `tests/du_lieu/sinh_npz.py`, numpy 2.5.5)
//! và file nhân vật Antonia (test `#[ignore]`, thiếu file thì BỎ QUA).

use std::path::{Path, PathBuf};
use std::time::Instant;

use xuong_npz::kieu::DuLieu;
use xuong_npz::npz::Npz;

fn fixture(ten: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/du_lieu").join(ten)
}

fn kiem_numpy(ten: &str) {
    let mut z = Npz::mo(&fixture(ten)).unwrap();
    let khoa = ["f32", "f64", "i32", "i64", "b", "i8", "u", "u8", "vo_huong", "chuoi_don", "rong"];
    assert_eq!(z.khoa(), khoa.map(String::from).to_vec(), "{ten}");

    let m = z.doc("f32").unwrap();
    assert_eq!(m.hinh, vec![2, 3]);
    assert_eq!(m.du_lieu, DuLieu::F32(vec![1.5, -2.25, 3.0, 0.0, 1e-7, -1e30]));
    let m = z.doc("f64").unwrap();
    assert_eq!(m.du_lieu, DuLieu::F64(vec![0.1, -2.5, 1e300, std::f64::consts::PI]));
    let m = z.doc("i32").unwrap();
    assert_eq!(m.du_lieu, DuLieu::I32(vec![-1, 0, i32::MAX, i32::MIN]));
    let m = z.doc("i64").unwrap();
    assert_eq!((m.hinh.clone(), m.du_lieu), (vec![2, 2], DuLieu::I64(vec![1, -2, 3, 9_007_199_254_740_993])));
    assert_eq!(z.doc("b").unwrap().du_lieu, DuLieu::Bool(vec![true, false, true]));
    assert_eq!(z.doc("i8").unwrap().du_lieu, DuLieu::I8(vec![-128, 0, 127]));
    let u = z.doc("u").unwrap();
    assert_eq!(u.chuoi().unwrap(), ["abc", "Tiếng Việt", ""].map(String::from));
    assert_eq!(z.doc("u8").unwrap().du_lieu, DuLieu::I32(vec![0, 255]));
    let m = z.doc("vo_huong").unwrap();
    assert!(m.hinh.is_empty());
    assert_eq!(m.mot_so().unwrap(), 2.5);
    assert_eq!(z.doc("chuoi_don").unwrap().mot_chuoi().unwrap(), "xin chào");
    let m = z.doc("rong").unwrap();
    assert_eq!((m.so_phan_tu(), m.hinh), (0, vec![0, 3]));
}

#[test]
fn numpy_savez_stored_zip64() {
    kiem_numpy("numpy_stored.npz");
}

#[test]
fn numpy_savez_compressed() {
    kiem_numpy("numpy_nen.npz");
}

/// Nạp `newcharmorph/du_lieu/antonia_d.npz` (CHỈ ĐỌC): in số khoá và thời gian mở + đọc hết khoá.
#[test]
#[ignore]
fn do_nap_antonia() {
    let goc = std::env::var("SP4_GOC").unwrap_or_else(|_| r"D:\single-person-v4".into());
    let p = Path::new(&goc).join("newcharmorph").join("du_lieu").join("antonia_d.npz");
    if !p.exists() {
        println!("BỎ QUA: không có {}", p.display());
        return;
    }
    let t = Instant::now();
    let mut z = Npz::mo(&p).unwrap();
    let khoa = z.khoa();
    let mut tong_phan_tu = 0usize;
    for k in &khoa {
        tong_phan_tu += z.doc(k).unwrap().so_phan_tu();
    }
    let ms = t.elapsed().as_secs_f64() * 1e3;
    println!("antonia_d.npz: {} khoá, {tong_phan_tu} phần tử, nạp + đọc hết khoá {ms:.1} ms", khoa.len());
    // Kế hoạch ghi 43 khoá, nhưng `np.load(...).files` thật cho 41 khoá, tổng 5 668 194 phần tử
    // (đối chiếu bằng numpy 2.5.5 ngày 2026-12-10).
    assert_eq!(khoa.len(), 41);
    assert_eq!(tong_phan_tu, 5_668_194);
}
