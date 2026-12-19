//! Dữ liệu giả: chuỗi hạt + chuyển động gốc, và vỏ mỏng gọi FK của lõi.
//!
//! Chuỗi giả: xương 0 "goc" (dài 0, gốc nơi gắn chuyển động) + `so_hat` xương "hat_k", MỖI ĐỐT dài
//! `dai_dot` (mặc định 10 hạt × 5 cm = 0,5 m), nối thẳng theo `huong`. Khớp k ↔ xương k+1; "hạt" k = đuôi
//! xương k+1. Cha trước con.
//!
//! `nghi_cuc_bo_gia` / `the_gioi_gia` / `tu_the_nghi_gia` chỉ là VỎ MỎNG gọi FK lõi
//! `xuong_kieu::kieu::{nghi_cuc_bo, the_gioi}` (kết quả trùng từng bit); giữ tên cũ vì test khác đang gọi.

use crate::kieu::{BoKhung, ChuoiLoXo, KhopLoXo, Mat4, Trs, TuThe, VaChamTheGioi, Vec3};
use xuong_kieu::kieu::{nghi_cuc_bo, the_gioi};
use xuong_kieu::kieu::{Cau, HinhVaCham, LopXuong, VienNang, Xuong};

/// Số hạt và độ dài MỖI đốt của chuỗi mặc định.
pub const SO_HAT: usize = 10;
pub const DAI_DOT: f32 = 0.05;
/// Gốc chuỗi mặc định.
pub const GOC: Vec3 = Vec3::new(0.0, 1.5, 0.0);

/// Khung trực chuẩn tay phải có cột Y = `huong` (đơn vị), cột W = `goc`.
fn khung_truc(huong: Vec3, goc: Vec3) -> Mat4 {
    let y = huong.normalize();
    let (x, _) = y.any_orthonormal_pair();
    let z = x.cross(y);
    Mat4::from_cols(x.extend(0.0), y.extend(0.0), z.extend(0.0), goc.extend(1.0))
}

/// Tham số khớp mặc định (three-vrm): hitRadius 0.01, stiffness 1, gravityPower 0, gravityDir −Y, drag 0.4.
pub fn khop_mac_dinh(xuong: usize) -> KhopLoXo {
    KhopLoXo { xuong, r_cham: 0.01, cung: 1.0, luc_trong: 0.0, huong_trong: Vec3::NEG_Y, can: 0.4 }
}

/// Chuỗi `so_hat` đốt, mỗi đốt `dai_dot`, từ `goc` theo `huong`. Trả (khung `so_hat + 1` xương, chuỗi
/// `so_hat` khớp với `nhom_va_cham = [0]`, `tam = None`).
pub fn chuoi_gia(so_hat: usize, dai_dot: f32, goc: Vec3, huong: Vec3) -> (BoKhung, ChuoiLoXo) {
    let h = huong.normalize();
    let mut xuong = vec![Xuong { ten: "goc".into(), cha: None, nghi: khung_truc(h, goc), dai: 0.0, lop: LopXuong::Mem }];
    for k in 0..so_hat {
        xuong.push(Xuong {
            ten: format!("hat_{k}"),
            cha: Some(k),
            nghi: khung_truc(h, goc + h * (dai_dot * k as f32)),
            dai: dai_dot,
            lop: LopXuong::Mem,
        });
    }
    let khung = BoKhung::moi(xuong, Vec::new()).expect("chuỗi giả hợp lệ");
    let chuoi = ChuoiLoXo { khop: (1..=so_hat).map(khop_mac_dinh).collect(), nhom_va_cham: vec![0], tam: None };
    (khung, chuoi)
}

/// Chuỗi mặc định: 10 hạt × 5 cm, từ (0, 1.5, 0) nằm ngang theo +x.
pub fn chuoi_10_hat() -> (BoKhung, ChuoiLoXo) {
    chuoi_gia(SO_HAT, DAI_DOT, GOC, Vec3::X)
}

/// TRS nghỉ cục bộ so với cha (gốc: so với thế giới) — gọi `xuong_kieu::kieu::nghi_cuc_bo`.
pub fn nghi_cuc_bo_gia(k: &BoKhung) -> Vec<Trs> {
    nghi_cuc_bo(k)
}

/// Tư thế nghỉ (cục bộ = nghỉ của lõi, không nút gạt).
pub fn tu_the_nghi_gia(k: &BoKhung) -> TuThe {
    TuThe { cuc_bo: nghi_cuc_bo(k), hinh: Vec::new() }
}

/// FK: W[b] = W[cha] · ma_tran(cuc_bo[b]) — gọi `xuong_kieu::kieu::the_gioi`, trả Vec mới.
pub fn the_gioi_gia(k: &BoKhung, tt: &TuThe) -> Vec<Mat4> {
    let mut w = Vec::with_capacity(k.so_xuong());
    the_gioi(k, tt, &mut w);
    w
}

/// Dời xương gốc (chỉ số 0) đi `lech` so với nghỉ: `tt.cuc_bo[0].t = nghi[0].t + lech`.
pub fn dat_goc(tt: &mut TuThe, nghi: &[Trs], lech: Vec3) {
    tt.cuc_bo[0].t = nghi[0].t + lech;
}

/// Gốc lắc sin theo x: `bien · sin(2π · tan_so · t)` (mét, Hz, giây).
pub fn goc_sin(t: f32, bien: f32, tan_so: f32) -> Vec3 {
    Vec3::new(bien * (std::f32::consts::TAU * tan_so * t).sin(), 0.0, 0.0)
}

/// Gốc rung 3 trục (tần số lệch nhau, không đồng pha), mỗi trục biên `bien`.
pub fn goc_rung(t: f32, bien: f32, tan_so: f32) -> Vec3 {
    let w = std::f32::consts::TAU * tan_so * t;
    bien * Vec3::new(w.sin(), (1.37 * w + 0.5).sin(), (0.73 * w + 1.1).sin())
}

/// Va chạm thế giới rỗng (một nhóm rỗng, để `nhom_va_cham = [0]` hợp lệ).
pub fn va_cham_rong() -> VaChamTheGioi {
    VaChamTheGioi { hinh: Vec::new(), nhom: vec![Vec::new()] }
}

/// Một cầu thế giới (xương 0) trong nhóm 0.
pub fn cau_the_gioi(tam: Vec3, r: f32) -> VaChamTheGioi {
    VaChamTheGioi { hinh: vec![HinhVaCham::Cau(Cau { xuong: 0, tam, r })], nhom: vec![vec![0]] }
}

/// Một viên nang thế giới (xương 0, đoạn a–b bán kính r) trong nhóm 0.
pub fn vien_nang_the_gioi(a: Vec3, b: Vec3, r: f32) -> VaChamTheGioi {
    VaChamTheGioi { hinh: vec![HinhVaCham::VienNang(VienNang { xuong: 0, a, b, r })], nhom: vec![vec![0]] }
}
