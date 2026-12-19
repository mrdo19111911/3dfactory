//! Interface công khai của xuong-toc: `use xuong_toc::kieu::*;`
//!
//! Luồng (`dung_toc::dung_toc`): nguon_toc (TOC-3.1, căn lưới) → chan_toc (3.2: chân + độ sâu) → cum_soi
//! (3.3: nhãn cụm) → dung_chuoi (3.4: xương) → da_toc (3.5) → va_cham_toc (3.6: collider + tham số) →
//! xuat_lo_xo (3.7: kiểm/khứ hồi kiểu lõi). Mọi module nhận/trả dữ liệu thuần để test riêng.
//!
//! Đánh số xương: xương mới nối SAU khung thân → chỉ số xương mới thứ j = `than.khung.so_xuong() + j`;
//! `KetQuaToc::da`, `chuoi`, `va_cham` đều dùng đánh số GỘP này.

pub use xuong_kieu::kieu::{BoKhung, BoVaCham, ChuoiLoXo, Da, KhopLoXo, Mat4, NhanVat, Quat, TenVrm, Vec3, Xuong};
pub use xuong_va_cham::kieu::TruongKc;
/// Kiểu mô phỏng lò xo — TOC-3.6/3.8 dùng để lắng tóc và đo xuyên.
pub use xuong_lo_xo::kieu::{DongHo, TrangThaiLoXo, DT_CHUAN};

/// Lưới tóc (hệ glTF, mét). `vat_lieu[t]` = vật liệu của tam giác t (cùng độ dài `tam`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LuoiToc {
    pub dinh: Vec<Vec3>,
    pub tam: Vec<[u32; 3]>,
    pub vat_lieu: Vec<u32>,
}

/// Một cụm sợi/dải: các đỉnh (tăng dần), các đỉnh chân (tăng dần), độ sâu lớn nhất (mét).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CumToc {
    pub dinh: Vec<u32>,
    pub chan: Vec<u32>,
    pub do_sau_max: f32,
}

/// Tham số lò xo theo độ sâu: `[gốc, ngọn]`, nội suy tuyến tính theo tỉ lệ độ sâu khớp (0 = chân, 1 = ngọn).
/// Miền VRMC_springBone 1.0: cung ≥ 0, can ∈ [0, 1], luc_trong ≥ 0, r_cham ≥ 0, huong_trong đơn vị.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThamSoLoXoToc {
    pub cung: [f32; 2],
    pub can: [f32; 2],
    pub luc_trong: [f32; 2],
    pub r_cham: [f32; 2],
    pub huong_trong: Vec3,
}

impl Default for ThamSoLoXoToc {
    fn default() -> Self {
        ThamSoLoXoToc {
            cung: [0.8, 0.4],
            can: [0.5, 0.3],
            luc_trong: [0.05, 0.2],
            r_cham: [0.01, 0.015],
            huong_trong: Vec3::NEG_Y,
        }
    }
}

/// Cấu hình dựng tóc.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CauHinhToc {
    /// Số cụm mong muốn; 0 = theo thành phần liên thông (mỗi dải một cụm).
    pub so_cum: u32,
    /// Số đốt xương mỗi chuỗi (≥ 1).
    pub so_dot: u32,
    /// Đỉnh có kc có dấu tới da đầu ≤ ngưỡng này (mét) là chân tóc.
    pub nguong_chan: f32,
    /// Seed cho k-means (lặp lại bit).
    pub seed: u64,
    pub lo_xo: ThamSoLoXoToc,
}

impl Default for CauHinhToc {
    fn default() -> Self {
        CauHinhToc { so_cum: 0, so_dot: 4, nguong_chan: 0.005, seed: 0x5EED_2026_1210, lo_xo: ThamSoLoXoToc::default() }
    }
}

/// Thân đích tối thiểu cho tóc (tư thế nghỉ). `ThanMac` của xuong-vai (tầng trên) có cùng trường —
/// xuong-vai nên dùng lại kiểu này (`pub use` hoặc `From`) vì toc không được phụ thuộc vai.
/// `moc` = mốc thân có tên (NGUON-7.2), ví dụ "dinh_dau", "tai_trai", "tai_phai", "gay".
#[derive(Clone, Copy, Debug)]
pub struct ThanToc<'a> {
    pub dinh: &'a [Vec3],
    pub tam: &'a [[u32; 3]],
    pub khung: &'a BoKhung,
    pub da: &'a Da,
    pub moc: &'a [(String, Vec3)],
}

/// Kết quả dựng tóc. `xuong_moi` có `cha` theo đánh số GỘP (xương đầu chuỗi: cha = Head của thân);
/// `da` = da của LƯỚI TÓC (số đỉnh = `LuoiToc::dinh.len()`), đánh số gộp; `va_cham` trỏ xương thân.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KetQuaToc {
    pub xuong_moi: Vec<Xuong>,
    pub da: Da,
    pub chuoi: Vec<ChuoiLoXo>,
    pub va_cham: BoVaCham,
}

/// Dữ liệu lò xo ở dạng lõi để XUAT ghi VRMC_springBone 1.0: khung GỘP (thân + tóc), chuỗi, collider.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct XuatLoXo {
    pub khung: BoKhung,
    pub chuoi: Vec<ChuoiLoXo>,
    pub va_cham: BoVaCham,
}

/// Một nguồn tóc ĐÃ CHỐT (TOC-3.1): tệp GLB chỉ đọc trong `models/` + ghi công bắt buộc (CC-BY-4.0).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NguonToc {
    /// Đường dẫn tương đối từ gốc dự án (`SP4_GOC`).
    pub tep: &'static str,
    pub ten: &'static str,
    pub tac_gia: &'static str,
    pub giay_phep: &'static str,
}

impl NguonToc {
    /// Dòng ghi công để đặt vào siêu dữ liệu xuất (ví dụ `NhanVat::ghi_chu["ghi_cong_toc"]`).
    pub fn ghi_cong(&self) -> String {
        format!("Tóc \"{}\" — tác giả {}, giấy phép {} (đã căn lại, dựng lại xương)", self.ten, self.tac_gia, self.giay_phep)
    }
}

/// CHỈ hai nguồn tóc này được dùng (KHÔNG lấy tóc từ GLB khác). Tác giả zHairezt, CC-BY-4.0.
pub const NGUON_TOC_DA_CHOT: [NguonToc; 2] = [
    NguonToc {
        tep: "models/white_hair_arraged_to_one_side_with_bones.glb",
        ten: "White hair arraged to one side (with bones)",
        tac_gia: "zHairezt",
        giay_phep: "CC-BY-4.0",
    },
    NguonToc {
        tep: "models/voluminous_long_ponytail_with_bones.glb",
        ten: "Voluminous long ponytail (with bones)",
        tac_gia: "zHairezt",
        giay_phep: "CC-BY-4.0",
    },
];

// ---- Thêm cho TOC-3.6/3.8 (mô phỏng tóc trên khung gộp) ----
pub use xuong_kieu::kieu::{Trs, TuThe};
pub use xuong_lo_xo::kieu::{DemBuoc, LocVaCham};
pub use xuong_va_cham::kieu::VaChamTheGioi;

/// Bộ mô phỏng tóc trên khung GỘP (thân + tóc, từ `xuat_lo_xo::xuat`). Thân do nơi gọi đặt tư thế
/// (`dat_than`), tóc lắc bằng `buoc` (FK → collider ra thế giới → `buoc_loc` có pha rộng). Hàm ở `mo_phong.rs`.
#[derive(Clone, Debug)]
pub struct MoPhongToc {
    pub khung: BoKhung,
    pub chuoi: Vec<ChuoiLoXo>,
    pub va_cham: BoVaCham,
    /// Số xương thân (xương tóc đứng sau).
    pub so_xuong_than: usize,
    /// Tư thế gộp hiện tại (thân do nơi gọi đặt; xoay xương tóc do lò xo ghi).
    pub tu_the: TuThe,
    /// Ma trận xương → thế giới của khung gộp sau bước gần nhất.
    pub mt: Vec<Mat4>,
    /// Đếm cộng dồn từ lần `dat_lai` gần nhất.
    pub dem: DemBuoc,
    /// Pha rộng + thống kê số hình thử mỗi khớp.
    pub loc: LocVaCham,
    pub(crate) nghi: Vec<Trs>,
    pub(crate) st: Vec<TrangThaiLoXo>,
    pub(crate) vc: VaChamTheGioi,
}

// ---- Đẩy đỉnh tóc NHANH mỗi khung (TOC-3.6, đường trong app) — hàm ở `vung_than.rs`, `day_nhanh.rs` ----

/// Vùng lưới thân mà tóc được đẩy ra khỏi (đã hàn đỉnh, chỉ thành phần liên thông lớn nhất = da).
/// `goc[k]` = chỉ số đỉnh của lưới thân GỐC ứng với đỉnh vùng k; `tam` đánh số đỉnh vùng; `ke[t][j]` = tam
/// giác kề t qua cạnh (t[j], t[j+1]) (`u32::MAX` = biên).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ThanVung {
    pub goc: Vec<u32>,
    pub tam: Vec<[u32; 3]>,
    pub ke: Vec<[u32; 3]>,
}

/// Bộ đẩy đỉnh tóc nhanh: nhớ tam giác vùng thân gần mỗi đỉnh tóc (khung trước) + cận dưới khoảng cách
/// `du` để bỏ qua đỉnh còn xa. Không dựng cây/trường mỗi khung, không cấp phát sau khi dựng.
#[derive(Clone, Debug)]
pub struct DayTocNhanh {
    /// Các phần đẩy (`day_phan`): phần 0 = đầu/cổ/ngực/vai, sau đó từng xương tay.
    pub phan: Vec<crate::day_phan::PhanDay>,
    pub(crate) khung: Vec<crate::day_phan::KhungPhan>,
    /// Theo [đỉnh tóc][phần]: tam giác nhớ, cận dưới kc, cờ "không đo ở khung trước".
    pub(crate) tam_dinh: Vec<u32>,
    pub(crate) du: Vec<f32>,
    pub(crate) cu: Vec<bool>,
    pub(crate) p_truoc: Vec<Vec3>,
    pub(crate) lech: Vec<Vec3>,
    /// Độ đổi lớn nhất của độ dời đẩy mỗi đỉnh mỗi khung (m) — chống giật ở chỗ tóc bị kẹp giữa hai mặt thân
    /// (đích đẩy đổi phía). f32::INFINITY (mặc định) = tắt; bật thì khung chuyển tiếp có thể còn xuyên tạm.
    pub gioi_han_buoc: f32,
    /// Số luồng tối đa (mặc định min(số lõi, 4)); 1 = tuần tự. Kết quả không đổi theo số luồng.
    pub so_luong: usize,
    pub(crate) xet_truoc: u32,
}

/// Đếm một khung đẩy: đỉnh phải đi bộ đo, đỉnh đã đẩy, đỉnh bỏ vì "sâu bất thường" (nghi bám nhầm mặt),
/// đỉnh/kết quả không hữu hạn (giữ nguyên, ĐẾM — không che).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DemDay {
    pub so_xet: u32,
    pub so_day: u32,
    pub so_bo_sau: u32,
    /// Lần đo đổi sang mặt gần hơn ở chỗ lõm (tam giác nghi ngờ, xem `day_nhanh`/`day_nghi`).
    pub so_nhay: u32,
    pub khong_huu_han: u32,
}
