//! Tám vùng mặt, mỗi vùng một file cài `xuong_mat::kieu::VungMat`: mày, mí, nhãn cầu, mũi, má, môi, hàm,
//! lưỡi. `chung` = phần dựng dùng chung + danh sách vùng; `gia` = chạy thử trên đầu giả.
//! Vùng môi (MAT-5.6) chia thêm: `moi_kieu` (interface), `moi_dung` (hình môi), `moi_truong` (14 núm),
//! `moi_khep` (Close/Press) + `moi_mep` (mép khép) + `moi_lan` (lan điều hoà) + `moi_guong`
//! (đối xứng), `moi_do` + `moi_anh` (phép đo độc lập),
//! `gia_moi` (môi giả).
//! Gỡ cặp môi cài sẵn của lưới nghỉ (một lần lúc nạp, quyết định 2026-12-11): `go_cai` (lõi + interface),
//! `go_cai_cap` (dò), `go_cai_lan` (lan điều hoà), `go_cai_moi` (nhãn hai môi + chạy trên nhân vật). Tầng vành
//! cài cũ `moi_cai.rs` + `moi_cai_sua.rs` và khép dọc theo cột `moi_ep.rs` + `moi_ep_cot.rs` ngừng dùng (đã chuyển vào
//! `ke_hoach\bao_cao\bo_sao_luu_2026-12-14\mat\`); trường khép Close/Press = `go_cai_khep`.

pub mod chung;
pub mod dung_mat;
pub mod gia;
pub mod gia_moi;
pub mod go_cai;
pub mod go_cai_bam;
pub mod go_cai_cap;
pub mod go_cai_khep;
pub mod go_cai_lan;
pub mod go_cai_moi;
pub mod go_cai_sua;
pub mod ham;
pub mod ham_da_cham;
pub mod ham_gia;
pub mod ham_khoe;
pub mod ham_khop;
pub mod ham_kieu;
pub mod ham_luoi_cham;
pub mod ham_nhap;
pub mod ham_rang;
pub mod ham_trong_so;
pub mod kieu;
pub mod luoi;
pub mod luoi_dich;
pub mod luoi_gia;
pub mod luoi_ham;
pub mod luoi_kieu;
pub mod luoi_lai;
pub mod luoi_nen;
pub mod ma;
pub mod may;
pub mod mi;
pub mod mi_cap;
pub mod mi_cau;
pub mod mi_day;
pub mod mi_gia;
pub mod mi_khe;
pub mod mi_khuat;
pub mod mi_sua;
pub mod mi_tiep;
pub mod mi_tiep_ho;
pub mod mi_truoc;
pub mod mi_truong;
pub mod moi;
pub mod moi_anh;
pub mod moi_cuon;
pub mod moi_cuon_cat;
pub mod moi_cuon_ngan;
pub mod moi_do;
pub mod moi_dong;
pub mod moi_dong_moc;
pub mod moi_guong;
pub mod moi_dung;
pub mod moi_ep_cat;
pub mod moi_khep;
pub mod moi_kieu;
pub mod moi_lan;
pub mod moi_mep;
pub mod moi_nut;
pub mod moi_tiep;
pub mod moi_truong;
pub mod mui;
pub mod nhan_cau;
pub mod nhan_cau_hinh;
pub mod vung_chung;
pub mod vung_gia;
pub mod vung_truong;
