//! Đo chuyển động — tiêu chuẩn pass cho mọi mục DONG: trượt, chìm sàn, lặp kín, gia tốc/gai, đối xứng,
//! giới hạn khớp, sai số IK, trọng tâm; ngưỡng, báo cáo bảng, ảnh SVG người que.
//! Interface công khai: `xuong_dong_do::kieu::*`.

pub mod bao_cao;
pub mod chim;
pub mod doi_xung;
pub mod ghe;
pub mod gia;
pub mod gia_toc;
pub mod gioi_han_do;
pub mod kieu;
pub mod lap_kin;
pub mod nguong;
pub mod sai_so_ik;
pub mod trong_tam;
pub mod truot;
pub mod ngoai_de;
pub mod than_trong_tam;
pub mod ve_svg;
