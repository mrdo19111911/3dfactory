//! Dữ liệu giả của `xuong-dong-tron` (DONG-0.3): clip nghỉ, clip con lắc một xương (có nghiệm giải tích) và
//! dòng thời gian một ray.

use crate::kieu::{BoKhung, ChuyenDong, DoanClip, DongThoiGian, TenVrm};
use xuong_dong::gia::{chuyen_dong_nghi_gia, con_lac_gia};

/// Biên độ (rad) và tần số (Hz) của clip con lắc giả.
pub const CON_LAC_BIEN_DO: f64 = 0.5;
pub const CON_LAC_TAN_SO: f64 = 1.0;

/// Clip giả `so_khung` khung trên khung `k` (đứng nghỉ, 30 fps).
pub fn clip_gia(k: &BoKhung, so_khung: usize) -> ChuyenDong {
    chuyen_dong_nghi_gia(k, so_khung, 30.0)
}

/// Clip con lắc 30 fps: leftUpperArm (thiếu thì xương 0) xoay quanh trục X cục bộ góc
/// `CON_LAC_BIEN_DO`·sin(2π·`CON_LAC_TAN_SO`·t) — đáp án: `xuong_dong::gia::goc_con_lac`.
pub fn clip_con_lac_gia(k: &BoKhung, so_khung: usize) -> ChuyenDong {
    let i = k.vrm_xuong(TenVrm::LeftUpperArm).unwrap_or(0);
    con_lac_gia(k, i, CON_LAC_BIEN_DO, CON_LAC_TAN_SO, so_khung, 30.0)
}

/// Dòng thời gian giả: một clip nghỉ 30 khung, một ray, một đoạn phủ cả clip.
pub fn dong_thoi_gian_gia(k: &BoKhung) -> DongThoiGian {
    let mut d = DongThoiGian::moi();
    let n = d.them_clip(clip_gia(k, 30));
    let r = d.them_ray(false);
    let doan = DoanClip { nguon: n, vao: 0.0, ra: 1.0, bat_dau: 0.0, toc_do: 1.0, so_lap: 1, tron_vao: 0.0, tron_ra: 0.0 };
    d.them_doan(r, doan);
    d
}
