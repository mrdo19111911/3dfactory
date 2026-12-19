//! Test nạp/đọc golden: định dạng, thiếu file, bắt buộc, shape, mat4 hàng↔cột, file thật (nếu có).

use std::path::Path;

use glam::{Quat, Vec3};
use xuong_npz::kieu::{DuLieu, MangNd};
use xuong_vang::gia::{chuoi_0, f64_nd, vang_bytes, vang_mau};
use xuong_vang::kieu::{LoiVang, Vang};
use xuong_vang::nap::{nap_voi, thu_muc_goc};

#[test]
fn doc_dau_va_khoa() {
    let v = vang_mau();
    assert_eq!(v.truc(), "gltf");
    assert!(v.mo_ta().contains("\"lenh\""));
    assert!(v.co("ra.khung.nghi") && !v.co("ra.khong_co"));
    assert_eq!(v.hinh("ra.khung.nghi").unwrap(), vec![2, 4, 4]);
    assert_eq!(v.i64("ra.chi_so").unwrap(), vec![0, 1, 2, 3]);
    assert_eq!(v.chuoi("ra.ten").unwrap(), vec!["hông".to_string(), "đùi.L".to_string()]);
    assert_eq!(v.vec3("vao.diem").unwrap(), vec![Vec3::new(0.0, 1.0, 2.0), Vec3::new(3.0, 4.0, 5.0)]);
    let q = v.quat("ra.xoay").unwrap();
    assert_eq!(q[0], Quat::IDENTITY);
    assert!((q[1].w - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-7 && q[1].z > 0.7);
}

#[test]
fn mat4_hang_sang_cot_dung() {
    let m = vang_mau().mat4("ra.khung.nghi").unwrap();
    assert_eq!(m[0], glam::Mat4::IDENTITY);
    // numpy M[0,3]=1, M[1,3]=2, M[2,3]=3 → glam w_axis = (1, 2, 3, 1).
    assert_eq!(m[1].w_axis, glam::Vec4::new(1.0, 2.0, 3.0, 1.0));
    assert_eq!(m[1].transform_point3(Vec3::ZERO), Vec3::new(1.0, 2.0, 3.0));
    // Ma trận không đối xứng: M[r,c] = 4r + c → m.col(c)[r].
    let a: Vec<f64> = (0..16).map(|x| x as f64).collect();
    let v = Vang::tu_bytes(vang_bytes("py", "{}", &[("ra.m", f64_nd(&[4, 4], &a))])).unwrap();
    let m = v.mat4("ra.m").unwrap()[0];
    for r in 0..4 {
        for c in 0..4 {
            assert_eq!(m.col(c)[r], (4 * r + c) as f32, "ô [{r}, {c}]");
        }
    }
    assert_eq!(xuong_vang::doc::mat4_thanh_hang(&m).to_vec(), a);
}

#[test]
fn sai_shape_bao_loi_ro() {
    let v = vang_mau();
    let e = v.vec3("ra.xoay").unwrap_err().to_string();
    assert!(e.contains("ra.xoay") && e.contains("[2, 4]") && e.contains("(…, 3)"), "{e}");
    let e = v.mat4("ra.dinh").unwrap_err().to_string();
    assert!(e.contains("ra.dinh") && e.contains("[3, 3]"), "{e}");
    assert!(matches!(v.f64("ra.khong_co"), Err(LoiVang::KhongCoKhoa(..))));
    let e = v.i64("ra.dinh").unwrap_err().to_string();
    assert!(e.contains("ra.dinh"), "{e}");
}

#[test]
fn sai_dinh_dang_la_loi() {
    let mut b = vang_bytes("gltf", "{}", &[]);
    assert!(Vang::tu_bytes(b.clone()).is_ok());
    // Thay _dinh_dang: dựng npz tay.
    let tu = |dd: &str, pb: i32, truc: &str| {
        let ds = vec![
            ("_dinh_dang", chuoi_0(dd)),
            ("_phien_ban", MangNd::moi(vec![], DuLieu::I32(vec![pb])).unwrap()),
            ("_truc", chuoi_0(truc)),
            ("_mo_ta", chuoi_0("{}")),
        ];
        Vang::tu_bytes(xuong_npz::gia::npz_bytes(&ds, false))
    };
    let e = tu("xuong.khac", 1, "gltf").unwrap_err().to_string();
    assert!(e.contains("_dinh_dang") && e.contains("xuong.khac"), "{e}");
    assert!(tu("xuong.vang", 2, "gltf").unwrap_err().to_string().contains("_phien_ban"));
    assert!(tu("xuong.vang", 1, "blender").unwrap_err().to_string().contains("_truc"));
    assert!(tu("xuong.vang", 1, "py").is_ok());
    // Thiếu khoá đầu / byte rác.
    let thieu = xuong_npz::gia::npz_bytes(&[("ra.x", f64_nd(&[1], &[1.0]))], false);
    assert!(Vang::tu_bytes(thieu).unwrap_err().to_string().contains("_dinh_dang"));
    b.truncate(10);
    assert!(matches!(Vang::tu_bytes(b), Err(LoiVang::Npz(..))));
}

#[test]
fn thieu_file_none_hoac_loi_khi_bat_buoc() {
    let goc = Path::new(env!("CARGO_MANIFEST_DIR")).join("khong_co_thu_muc_nay");
    assert!(nap_voi(&goc, "loi", "khong_co", false).unwrap().is_none());
    let e = nap_voi(&goc, "loi", "khong_co", true).unwrap_err();
    assert!(matches!(e, LoiVang::ThieuFile(_)));
    assert!(e.to_string().contains("khong_co.npz"), "{e}");
}

#[test]
fn nap_tu_thu_muc_tam() {
    let goc = std::env::temp_dir().join(format!("xuong_vang_thu_{}", std::process::id()));
    std::fs::create_dir_all(goc.join("thu")).unwrap();
    let b = vang_bytes("py", "{\"a\": 1}", &[("ra.x", f64_nd(&[2], &[1.5, 2.5]))]);
    std::fs::write(goc.join("thu").join("ca_1.npz"), b).unwrap();
    let v = nap_voi(&goc, "thu", "ca_1", true).unwrap().expect("có file");
    assert_eq!((v.truc(), v.f64("ra.x").unwrap()), ("py", vec![1.5, 2.5]));
    std::fs::remove_dir_all(&goc).unwrap(); // chỉ xoá thư mục tạm do chính test này tạo
}

/// Tự bỏ qua khi chưa có golden thật `xuong/vang/loi/gia_fk.npz`.
#[test]
fn mo_golden_that_neu_co() {
    let p = thu_muc_goc().join("loi").join("gia_fk.npz");
    if !p.is_file() {
        eprintln!("BỎ QUA: chưa có {}", p.display());
        return;
    }
    let v = Vang::mo(&p).unwrap_or_else(|e| panic!("{e}"));
    println!("{} (truc = {}):", p.display(), v.truc());
    for k in v.khoa() {
        println!("  {k}: {:?}", v.hinh(&k).unwrap());
    }
}
