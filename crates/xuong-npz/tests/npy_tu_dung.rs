//! Đọc npy dựng tay từng byte: 7 dtype, mảng 0 chiều, dtype gộp, và các lỗi.

use xuong_npz::gia::npy_tu_header;
use xuong_npz::kieu::{DuLieu, LoiNpz};
use xuong_npz::npy::doc_npy;

fn h(descr: &str, shape: &str) -> String {
    format!("{{'descr': '{descr}', 'fortran_order': False, 'shape': {shape}, }}")
}

fn noi<const N: usize, T: Copy>(v: &[T], f: fn(T) -> [u8; N]) -> Vec<u8> {
    v.iter().flat_map(|&x| f(x)).collect()
}

#[test]
fn bay_dtype() {
    let m = doc_npy(&npy_tu_header(&h("|b1", "(3,)"), &[1, 0, 1])).unwrap();
    assert_eq!(m.du_lieu, DuLieu::Bool(vec![true, false, true]));
    let m = doc_npy(&npy_tu_header(&h("|i1", "(2,)"), &[0x80, 0x7f])).unwrap();
    assert_eq!(m.du_lieu, DuLieu::I8(vec![-128, 127]));
    let v = [-1i32, i32::MAX, i32::MIN, 0, 5, 6];
    let m = doc_npy(&npy_tu_header(&h("<i4", "(2, 3)"), &noi(&v, i32::to_le_bytes))).unwrap();
    assert_eq!((m.hinh.clone(), m.du_lieu), (vec![2, 3], DuLieu::I32(v.to_vec())));
    let v = [i64::MIN, 9_007_199_254_740_993];
    let m = doc_npy(&npy_tu_header(&h("<i8", "(2,)"), &noi(&v, i64::to_le_bytes))).unwrap();
    assert_eq!(m.du_lieu, DuLieu::I64(v.to_vec()));
    let v = [1.5f32, -1e30, 1e-7];
    let m = doc_npy(&npy_tu_header(&h("<f4", "(3,)"), &noi(&v, f32::to_le_bytes))).unwrap();
    assert_eq!(m.du_lieu, DuLieu::F32(v.to_vec()));
    let v = [0.1f64, std::f64::consts::PI, -1e300, 0.0];
    let m = doc_npy(&npy_tu_header(&h("<f8", "(2, 2)"), &noi(&v, f64::to_le_bytes))).unwrap();
    assert_eq!(m.du_lieu, DuLieu::F64(v.to_vec()));
}

#[test]
fn chuoi_utf32_cat_nul() {
    // 'ab', 'Việt' trong <U4: mỗi phần tử 16 byte, đệm NUL cuối.
    let mut b = Vec::new();
    for s in ["ab", "Việt"] {
        let mut ky: Vec<u32> = s.chars().map(|c| c as u32).collect();
        ky.resize(4, 0);
        b.extend(noi(&ky, u32::to_le_bytes));
    }
    let m = doc_npy(&npy_tu_header(&h("<U4", "(2,)"), &b)).unwrap();
    assert_eq!(m.chuoi().unwrap(), ["ab".to_string(), "Việt".to_string()]);
}

#[test]
fn mang_khong_chieu() {
    let m = doc_npy(&npy_tu_header(&h("<f8", "()"), &2.5f64.to_le_bytes())).unwrap();
    assert!(m.hinh.is_empty());
    assert_eq!(m.so_phan_tu(), 1);
    assert_eq!(m.mot_so().unwrap(), 2.5);
    let b = noi(&['x' as u32, 'y' as u32, 0], u32::to_le_bytes);
    let m = doc_npy(&npy_tu_header(&h("<U3", "()"), &b)).unwrap();
    assert_eq!(m.mot_chuoi().unwrap(), "xy");
    // Mảng rỗng (0, 3).
    let m = doc_npy(&npy_tu_header(&h("<f4", "(0, 3)"), &[])).unwrap();
    assert_eq!((m.so_phan_tu(), m.hinh), (0, vec![0, 3]));
}

#[test]
fn dtype_gop_va_ep_kieu() {
    let m = doc_npy(&npy_tu_header(&h("|u1", "(2,)"), &[0, 255])).unwrap();
    assert_eq!(m.du_lieu, DuLieu::I32(vec![0, 255]));
    let m = doc_npy(&npy_tu_header(&h("<u4", "(1,)"), &u32::MAX.to_le_bytes())).unwrap();
    assert_eq!(m.du_lieu, DuLieu::I64(vec![u32::MAX as i64]));
    let m = doc_npy(&npy_tu_header(&h("<i2", "(1,)"), &(-3i16).to_le_bytes())).unwrap();
    assert_eq!(m.i64().unwrap(), vec![-3]);
    assert_eq!(m.f64().unwrap(), vec![-3.0]);
    assert_eq!(m.f32().unwrap(), vec![-3.0f32]);
    let e = doc_npy(&npy_tu_header(&h("<u8", "(1,)"), &u64::MAX.to_le_bytes())).unwrap_err();
    assert!(e.to_string().contains("vượt i64"), "{e}");
    // Ép sai kiểu → lỗi nêu kiểu.
    let m = doc_npy(&npy_tu_header(&h("<f4", "(1,)"), &1f32.to_le_bytes())).unwrap();
    assert!(matches!(m.i64(), Err(LoiNpz::SaiKieu("i64", "f32"))));
    assert!(matches!(m.chuoi(), Err(LoiNpz::SaiKieu("chuoi", "f32"))));
}

#[test]
fn loi_big_endian() {
    let e = doc_npy(&npy_tu_header(&h(">f8", "(1,)"), &[0; 8])).unwrap_err();
    assert!(matches!(e, LoiNpz::Dtype(ref d, _) if d == ">f8"), "{e:?}");
    assert!(e.to_string().contains(">f8") && e.to_string().contains("big-endian"), "{e}");
}

#[test]
fn loi_fortran() {
    let hd = "{'descr': '<f8', 'fortran_order': True, 'shape': (2, 2), }";
    let e = doc_npy(&npy_tu_header(hd, &[0; 32])).unwrap_err();
    assert!(matches!(e, LoiNpz::Fortran));
    assert!(e.to_string().contains("Fortran"), "{e}");
}

#[test]
fn loi_header_hong() {
    let sai = |b: &[u8]| doc_npy(b).unwrap_err().to_string();
    assert!(sai(b"PK\x03\x04 khong phai npy").contains("NUMPY"));
    let mut b = npy_tu_header(&h("<f8", "(1,)"), &[0; 8]);
    b[6] = 9;
    assert!(sai(&b).contains("phiên bản"));
    let mut b = npy_tu_header(&h("<f8", "(1,)"), &[0; 8]);
    b[8] = 0xff;
    b[9] = 0xff;
    assert!(sai(&b).contains("vượt quá"));
    let thieu = "{'descr': '<f8', 'fortran_order': False, }";
    assert!(sai(&npy_tu_header(thieu, &[])).contains("'shape'"));
    let hong = "{'descr': '<f8', 'fortran_order': False, 'shape': (1, x), }";
    assert!(sai(&npy_tu_header(hong, &[0; 8])).contains("shape"));
    let cau_truc = "{'descr': [('a', '<f4')], 'fortran_order': False, 'shape': (1,), }";
    assert!(sai(&npy_tu_header(cau_truc, &[0; 4])).contains("có cấu trúc"));
    assert!(sai(&npy_tu_header(&h("<c16", "(1,)"), &[0; 16])).contains("<c16"));
    // Thiếu byte dữ liệu.
    assert!(matches!(doc_npy(&npy_tu_header(&h("<f8", "(2,)"), &[0; 8])), Err(LoiNpz::SaiCo(16, 8))));
}

#[test]
fn header_v2() {
    let hd = h("<i4", "(1,)");
    let mut b = b"\x93NUMPY\x02\x00".to_vec();
    b.extend_from_slice(&((hd.len() + 1) as u32).to_le_bytes());
    b.extend_from_slice(hd.as_bytes());
    b.push(b'\n');
    b.extend_from_slice(&7i32.to_le_bytes());
    assert_eq!(doc_npy(&b).unwrap().du_lieu, DuLieu::I32(vec![7]));
}
