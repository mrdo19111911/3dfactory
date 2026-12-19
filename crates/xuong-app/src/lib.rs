//! Ứng dụng xưởng (miền GD): nơi DUY NHẤT ghép các miền. Interface: `kieu.rs`; dữ liệu giả: `gia.rs`.
//! Dự án (tham số) → lệnh + hoàn tác → đồ thị tầng + thợ nền → ghép miền (`ghep/`) → cảnh cho `xuong-ve`.

pub mod kieu;
pub mod cai_dat;
pub mod kieu_ghep;
pub mod gia;
pub mod gia_ghep;
pub mod gia_xuong;

pub mod du_an;
pub mod lenh;
pub mod toc_theo_kieu;
pub mod lich_su;
pub mod ngoai_hinh;
pub mod do_lot_tep;
pub mod tang;
mod tang_goc;
pub mod tho;
pub mod tre;

pub mod ghep;

pub mod hop_thoai;
pub mod kich_ban;
mod kich_ban_buoc;
pub mod kich_ban_cua_so;
mod kich_ban_ve;

// Chừa chỗ mặt game 52 hình (`xuong_mat_khop::dung_mat_game`, luồng nền) cho gói Mặt; chưa gọi ở đâu.
use xuong_mat_khop as _;

pub mod anh_sang;
pub mod goi;
pub mod cong_cu;
pub mod canh;
pub mod lam_sac;
mod canh_luoi;
pub mod lech_phap_tuyen;
pub mod lech_phap_tuyen_canh;
pub mod chia_nho_canh;
pub mod chia_nho_dau;
pub mod tach;
pub mod tach_tep;
pub mod tach_xem_canh;
pub mod chon;
pub mod nap_lai;
pub mod ung_dung;
pub mod ung_dung_chay;
pub mod ung_dung_chon;
pub mod may_tu_vua;
pub mod ung_dung_ghep;
pub mod ung_dung_gui;
pub mod ung_dung_lenh;
pub mod ung_dung_luu;
pub mod ung_dung_mat_song;
pub mod ung_dung_toc_song;
pub mod ung_dung_ao_song;
pub mod ung_dung_mo;
pub mod ung_dung_phat;
pub mod ung_dung_tep;
pub mod thay_nhan_vat;
pub mod ung_dung_theo;
pub mod ung_dung_thoat;
pub mod ung_dung_thu_vien;
pub mod ung_dung_trang_thai;
pub mod ung_dung_xem;
pub mod ung_dung_vo;
pub mod ung_dung_xuat;
pub mod ung_dung_xuat_nen;
pub mod xuat_cli;
pub mod xuat_cli_kieu;

pub mod loi;
pub mod nhat_ky_app;
pub mod nhat_ky_nguon;
pub mod nang_cap;
pub mod tep;
/// Tên hiển thị của app (tiêu đề cửa sổ); `tai_nguyen/xuong.rc` ghi cùng chữ (FileDescription, ProductName).
pub const TEN_APP: &str = "3Dfactory";
/// Biểu tượng cửa sổ 64×64 RGBA thô (sinh bởi `tai_nguyen/sinh_bieu_tuong.py`).
pub const BIEU_TUONG_RGBA: &[u8; 64 * 64 * 4] = include_bytes!("../tai_nguyen/xuong_64.rgba");
pub mod console_cha;
pub mod thu_vien;
pub mod thu_vien_anh;
mod thu_vien_ten;
pub mod tu_luu;
