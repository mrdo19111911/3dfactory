//! Các bảng egui của xưởng (miền GD): chỉ ĐỌC dữ liệu xem (`kieu::Xem*`), chỉ PHÁT `kieu::Lenh`.
//! Không wgpu/winit, không phụ thuộc `xuong-ve` hay `xuong-app`. Interface: `kieu.rs`; dữ liệu giả: `gia.rs`;
//! chạy bảng không cửa sổ: `chay_thu.rs`.

pub mod kieu;
pub mod kieu_xem;
pub mod ngoai_hinh;
pub mod do_lot;
pub mod tham_so;
pub mod cong_cu;

pub mod chay_thu;
pub mod gia;
pub mod phong;

// Phần dùng chung giữa các bảng (GD-3.1..3.3).
pub mod anh_nho;
pub mod cay_xuong_hang;
pub mod loc;
pub mod nav;
pub mod nhom_thanh;
pub mod thanh_keo;
pub mod thoi_gian;
pub mod vi_tri;
pub mod xoay_tay;

// Tên tiếng Việt + nhóm thanh + biểu cảm dựng sẵn (dữ liệu `du_lieu/*.tsv`).
pub mod ten_viet;

pub mod bao_loi;
pub mod bieu_cam;
pub mod bo_cuc;
pub mod quan_ao;
pub mod thanh_tren;
pub mod cai_dat;
pub mod cay_xuong;
pub mod chia_nho;
pub mod chon_do;
pub mod chon_toc;
pub mod chuyen_dong;
pub mod dong_thoi_gian;
pub mod goc_nhin;
pub mod goc_nhin_noi;
pub mod mau_rgb;
pub mod ngoai_hinh_bang;
pub mod nut_gat;
pub mod tao_mat;
pub mod tao_than;
pub mod tao_than_tinh;
pub mod thong_tin;
pub mod thu_vien;
pub mod vung_da;
