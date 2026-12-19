//! MAT-1.3: báo cáo khả năng trên dữ liệu thật (đáp án MAT-0.3 `xuong/vang/mat/vang_mat.npz`, phần `vao.*`), so
//! với Python từng núm. Đáp án chép từ lệnh (D:\single-person-v4, 2026-12-10, env OPENBLAS_NUM_THREADS=1
//! PYTHONIOENCODING=utf-8 PYTHONPATH=D:/single-person-v4 SP4_GOC=D:\single-person-v4):
//!   nv = nap_nhan_vat_npz("newcharmorph/du_lieu/antonia_e.npz"); mat = arkit.nap_mat_goc(nv)
//!   arkit.kha_nang_chi_tiet(nv, mat)  → 37 ngay / 8 can_xuong / 7 can_xuong_va_sua_hinh (bảng `PY` dưới)
//!   arkit.kha_nang_chi_tiet(nv, None) → 0 ngay / 44 can_xuong / 8 can_xuong_va_sua_hinh (bảng `PY_RONG`)
//! GIỚI HẠN: `vao.*` chỉ chứa hình/nhóm/khớp mà 37 núm dùng (không có đủ 33 hình, 93 nhóm), nên (1) số nhóm "vốn"
//! trong lý do có thể khác Python, (2) không thử được trường hợp dữ liệu gốc có nhưng thiếu MỘT PHẦN trên dữ liệu
//! thật (trường hợp này thử bằng cách bỏ từng phần ở dưới, và bằng test đơn vị trên đầu giả).

#[allow(dead_code)]
mod chung;

use xuong_kieu::kieu::DVec3;
use xuong_mat::kha_nang::{kha_nang, DongKhaNang, DuLieuKiem, MucKhaNang};
use xuong_mat::kieu::{KhopRigify, NhomTrongSo, NutArkit};

/// Mức Python từng núm, thứ tự ARKit: N = ngay, X = can_xuong, S = can_xuong_va_sua_hinh.
const PY: &str = "NNNNNNN NNNNNNN NNNN SSNXX NNNN XXXX SS XX SS NNNN NNNNN S NNNNN";
/// Mức Python khi không có dữ liệu gốc (`mat = None`).
const PY_RONG: &str = "XXXXXXX XXXXXXX XXXX SSSXX XXXX XXXX SS XX SS XXXX XXXXX S XXXXX";

fn muc_py(bang: &str) -> Vec<MucKhaNang> {
    bang.chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| match c {
            'N' => MucKhaNang::Ngay,
            'X' => MucKhaNang::CanXuong,
            _ => MucKhaNang::CanXuongVaSuaHinh,
        })
        .collect()
}

fn dem(k: &[DongKhaNang]) -> [usize; 3] {
    [MucKhaNang::Ngay, MucKhaNang::CanXuong, MucKhaNang::CanXuongVaSuaHinh].map(|m| k.iter().filter(|d| d.muc == m).count())
}

fn so_voi(k: &[DongKhaNang], bang: &str) {
    let py = muc_py(bang);
    assert_eq!(py.len(), 52);
    let lech: Vec<String> = k
        .iter()
        .zip(&py)
        .filter(|(d, p)| d.muc != **p)
        .map(|(d, p)| format!("{}: rust {} / python {}", d.nut.ten(), d.muc.ten(), p.ten()))
        .collect();
    assert!(lech.is_empty(), "lệch Python: {lech:#?}");
}

#[test]
fn du_lieu_that_trung_python_tung_num() {
    let Some(da) = chung::nap() else { return };
    let du = DuLieuKiem { l3: &da.l3, nhom: &da.nhom, khop: &da.khop, nen: &da.nen[0] };
    let k = kha_nang(&du);
    for d in &k {
        println!("{:<20} {:<22} {}", d.nut.ten(), d.muc.ten(), d.ly_do);
    }
    assert_eq!(dem(&k), [37, 8, 7]);
    so_voi(&k, PY);
    let ngay: Vec<&str> = k.iter().filter(|d| d.muc == MucKhaNang::Ngay).map(|d| d.nut.ten()).collect();
    assert_eq!(ngay, da.ten_lai, "37 núm ngay trùng `vao.ten_lai`");
    assert!(k.iter().all(|d| d.cach.is_some() == (d.muc == MucKhaNang::Ngay)));
    // Lý do của núm ngay trùng nguyên văn Python (không phụ thuộc số nhóm "vốn").
    let ly = |t: &str| k[NutArkit::tu_ten(t).unwrap().chi_so()].ly_do.clone();
    assert_eq!(ly("eyeBlinkLeft"), "hình L3 UprLidDnLeft: 304 đỉnh, dời tối đa 10.6 mm, đúng hướng (cos = 0.98)");
    assert_eq!(ly("mouthPucker"), "hình L3 NarrowLeft + NarrowRight: 1270 đỉnh, dời tối đa 16.2 mm, đúng hướng (cos = 0.75)");
    assert_eq!(ly("mouthSmileRight"), "hình L3 SmileRight: 1554 đỉnh, dời tối đa 14.9 mm, đúng hướng (cos = 0.97)");
    assert_eq!(ly("jawOpen"), "khối cứng 'ham' từ 21 nhóm trọng số rigify (5206 đỉnh), quay/dời quanh khớp có sẵn");
    assert_eq!(ly("eyeLookUpRight"), "khối cứng 'mat.R' từ 2 nhóm trọng số rigify (723 đỉnh), quay/dời quanh khớp có sẵn");
    assert_eq!(ly("tongueOut"), "khối cứng 'luoi' từ 3 nhóm trọng số rigify (311 đỉnh), quay/dời quanh khớp có sẵn");
}

#[test]
fn khong_du_lieu_goc_thi_0_ngay() {
    let (nhom, khop, nen): (NhomTrongSo, KhopRigify, Vec<DVec3>) = (NhomTrongSo::rong(), KhopRigify::default(), vec![]);
    let k = kha_nang(&DuLieuKiem { l3: &[], nhom: &nhom, khop: &khop, nen: &nen });
    assert_eq!(dem(&k), [0, 44, 8]);
    so_voi(&k, PY_RONG);
    assert!(k[0].ly_do.starts_with("gói newcharmorph không có xương mặt/hình biểu cảm, và không thấy dữ liệu CharMorph gốc"));
}

/// Bỏ từng phần dữ liệu thật: thiếu L3 → mất 24 núm hình; thiếu nhóm hoặc khớp → mất 13 núm khối cứng.
#[test]
fn thieu_mot_phan_du_lieu_that() {
    let Some(da) = chung::nap() else { return };
    let (rong_n, rong_k) = (NhomTrongSo::rong(), KhopRigify::default());
    let nen = &da.nen[0];
    let k = kha_nang(&DuLieuKiem { l3: &[], nhom: &da.nhom, khop: &da.khop, nen });
    assert_eq!(dem(&k)[0], 13);
    assert!(k[0].ly_do.starts_with("thiếu hình L3 ['UprLidDnLeft']"), "{}", k[0].ly_do);
    let k = kha_nang(&DuLieuKiem { l3: &da.l3, nhom: &rong_n, khop: &da.khop, nen });
    assert_eq!(dem(&k)[0], 24);
    assert!(k[1].ly_do.starts_with("thiếu nhóm trọng số/khớp rigify ['MCH-eye.L', 'DEF-pupil.L']"), "{}", k[1].ly_do);
    let k = kha_nang(&DuLieuKiem { l3: &da.l3, nhom: &da.nhom, khop: &rong_k, nen });
    assert_eq!(dem(&k)[0], 24);
    assert!(k[1].ly_do.starts_with("thiếu nhóm trọng số/khớp rigify ['joint_eye.L_head']"), "{}", k[1].ly_do);
}
