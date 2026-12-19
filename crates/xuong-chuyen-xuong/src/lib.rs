//! Sinh lại xương (mục T-3, `ke_hoach/bao_cao/dot_1812d/GIAO_DIEN_THAY_NHAN_VAT.md`): chép khung xương, bảng gắn da
//! và nút gạt của một nhân vật có xương sang một lưới cùng hình nhưng khác số đỉnh. Mô-đun thuần: không đĩa, không log.

mod chuyen;
mod kieu;
pub mod luoi_o;
mod tam_giac;
mod tron;

pub use chuyen::{diem_bam, sinh_lai_xuong, BAN_KINH_TIM};
pub use kieu::{BaoCaoChuyen, LoiChuyen};
