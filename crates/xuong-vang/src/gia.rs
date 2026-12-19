//! Golden giả TRONG BỘ NHỚ — để test crate này và để miền khác thử code so mà không cần file thật.
//!
//! ```
//! use xuong_vang::gia::{f64_nd, vang_bytes};
//! use xuong_vang::kieu::Vang;
//! let b = vang_bytes("gltf", "{}", &[("ra.dinh", f64_nd(&[2, 3], &[0.0; 6]))]);
//! let v = Vang::tu_bytes(b).unwrap();
//! assert_eq!(v.vec3("ra.dinh").unwrap().len(), 2);
//! ```

use xuong_npz::gia::npz_bytes;
use xuong_npz::kieu::{DuLieu, MangNd};

use crate::kieu::Vang;

/// Mảng f64 shape `hinh` (panic nếu số phần tử không khớp — chỉ dùng trong test).
pub fn f64_nd(hinh: &[usize], v: &[f64]) -> MangNd {
    MangNd::moi(hinh.to_vec(), DuLieu::F64(v.to_vec())).expect("số phần tử khớp shape")
}

/// Mảng i64 shape `hinh`.
pub fn i64_nd(hinh: &[usize], v: &[i64]) -> MangNd {
    MangNd::moi(hinh.to_vec(), DuLieu::I64(v.to_vec())).expect("số phần tử khớp shape")
}

/// Mảng chuỗi 1 chiều.
pub fn chuoi_nd(v: &[&str]) -> MangNd {
    MangNd::moi(vec![v.len()], DuLieu::Chuoi(v.iter().map(|s| s.to_string()).collect())).expect("khớp")
}

/// Chuỗi 0 chiều (như `np.array("…")`).
pub fn chuoi_0(s: &str) -> MangNd {
    MangNd::moi(vec![], DuLieu::Chuoi(vec![s.to_string()])).expect("khớp")
}

/// Ghép npz đủ 4 khoá đầu (`_dinh_dang`="xuong.vang", `_phien_ban`=1 int32, `_truc`, `_mo_ta`) + `mang`,
/// không nén — giống `chung.ghi_vang`.
pub fn vang_bytes(truc: &str, mo_ta_json: &str, mang: &[(&str, MangNd)]) -> Vec<u8> {
    let mut ds: Vec<(&str, MangNd)> = vec![
        ("_dinh_dang", chuoi_0("xuong.vang")),
        ("_phien_ban", MangNd::moi(vec![], DuLieu::I32(vec![1])).expect("khớp")),
        ("_truc", chuoi_0(truc)),
        ("_mo_ta", chuoi_0(mo_ta_json)),
    ];
    ds.extend(mang.iter().cloned());
    npz_bytes(&ds, false)
}

/// Golden mẫu: `vao.diem` (2×3), `ra.dinh` (3×3), `ra.khung.nghi` (2×4×4: đơn vị + tịnh tiến (1,2,3)),
/// `ra.xoay` (2×4, x y z w), `ra.chi_so` (i64), `ra.ten` (chuỗi).
pub fn vang_mau() -> Vang {
    const H: f64 = std::f64::consts::FRAC_1_SQRT_2;
    let mut nghi = vec![0.0; 32];
    for m in 0..2 {
        for i in 0..4 {
            nghi[m * 16 + i * 5] = 1.0;
        }
    }
    (nghi[16 + 3], nghi[16 + 7], nghi[16 + 11]) = (1.0, 2.0, 3.0); // hàng 0..2, cột 3
    let b = vang_bytes(
        "gltf",
        r#"{"lenh": "gia", "ngay": "2026-12-10"}"#,
        &[
            ("vao.diem", f64_nd(&[2, 3], &[0.0, 1.0, 2.0, 3.0, 4.0, 5.0])),
            ("ra.dinh", f64_nd(&[3, 3], &[0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0])),
            ("ra.khung.nghi", f64_nd(&[2, 4, 4], &nghi)),
            ("ra.xoay", f64_nd(&[2, 4], &[0.0, 0.0, 0.0, 1.0, 0.0, 0.0, H, H])),
            ("ra.chi_so", i64_nd(&[4], &[0, 1, 2, 3])),
            ("ra.ten", chuoi_nd(&["hông", "đùi.L"])),
        ],
    );
    Vang::tu_bytes(b).expect("golden mẫu hợp lệ")
}
