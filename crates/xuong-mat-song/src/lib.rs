//! Chuyển động mặt tự động: nhìn theo, chớp, liếc nhỏ, âm vị → viseme → TrongNut, đồng phát âm.
//! Dữ liệu giả: `gia` (hai mắt của đầu giả, câu âm vị mẫu, câu thử đồng phát âm).

pub mod am_vi;
pub mod chop;
pub mod dong_phat;
pub mod dong_phat_do;
mod dong_phat_giai;
pub mod gia;
pub mod kieu;
pub mod liec;
pub mod nhin_theo;
pub mod nhin_theo_do;
pub mod viseme;
