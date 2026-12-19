//! Cửa vào DUY NHẤT của `xuong-dong-do`: `use xuong_dong_do::kieu::*;` (gồm cả `xuong_dong::kieu::*`).
//! Mọi hàm thuần: chỉ cần `BoKhung` + `ChuyenDong` (+ `DongTacRa`), FK f64 qua `xuong_dong::xoay_tg::the_gioi_d`.
//! Đơn vị báo cáo: mm, độ, m/s²; 30 fps.

pub use xuong_dong::kieu::*;

/// Kết quả đo một động tác.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KetQuaDo {
    /// Dời ngang lớn nhất của điểm tì trong khoảng chạm (mm). Chỉ khi meta `tai_cho=true` mới bù vận tốc đất
    /// (chân trụ trôi theo mặt đất); `tai_cho=false`/không khai → không bù (chân trụ phải đứng yên trong thế giới).
    pub truot_mm: f64,
    /// Điểm thấp nhất của đế so với sàn (mm, âm = chìm).
    pub chim_mm: f64,
    /// |bước cuối→đầu| / max |bước liền kề| (vị trí và vận tốc; lấy lớn hơn).
    pub lap_ti_so: f64,
    /// Gia tốc khớp lớn nhất (m/s²).
    pub gia_toc_max: f64,
    /// Gai = lỗi MỘT khung: max phần dư nội suy bậc ba qua cửa 7 khung (bỏ khung giữa) chia thang (≥ 1 mm), mọi
    /// chuỗi/khung; khớp trơn → gai ≈ D / 1 mm (xem `gia_toc.rs`).
    pub gai: f64,
    /// Lệch trái ↔ phản chiếu phải (mm, độ).
    pub doi_xung_mm: f64,
    pub doi_xung_do: f64,
    /// (số khung vượt giới hạn, độ vượt lớn nhất).
    pub vuot_gioi_han: (usize, f64),
    /// Giật thân quy về 30 fps (°/khung@30 = °/s² / 900): max trên Hips…Head của đỉnh |v[f+1] − v[f]| (xem `than_trong_tam`).
    pub giat_than_30: f64,
    /// Trọng tâm ra ngoài đế chân theo trục trước–sau z (mm, 0 = trong đế; thước phụ "chỉ trục z", DONG-4.1/4.3).
    pub tt_ngoai_de_mm: f64,
    /// Trọng tâm ra ngoài BAO LỒI 2D (x, z) của đế chân đang chạm đất (mm, 0 = trong/trên biên; đúng khi thân đã xoay).
    /// Đế mỗi chân = đoạn gót–đế–đầu ngón (khung thật chỉ có Foot→Toes: không có bề ngang, xem `than_trong_tam`).
    pub tt_ngoai_de_2d_mm: f64,
    /// Số khung bay: không điểm tì nào chạm đất (đã khai chạm VÀ cao ≤ 0,5 mm), không tính đoạn tì ghế của `ngoi`.
    pub so_khung_bay: usize,
    /// Trọng tâm ra ngoài bao lồi 2D của ĐẾ THẬT (4 điểm/chân, `DeChan`; mm). `None` = khung không có đế (không chấm 2D-đế-thật).
    pub tt_2d_de_mm: Option<f64>,
}

/// Ngưỡng pass (03_chuyen_dong.md mục 5). Đổi ngưỡng phải hỏi người dùng.
#[derive(Clone, Debug, PartialEq)]
pub struct Nguong {
    pub truot_mm: f64,
    /// Chìm cho phép (mm, âm): chim_mm ≥ giá trị này.
    pub chim_mm: f64,
    pub lap_ti_so: f64,
    pub gia_toc_max: f64,
    pub gai: f64,
    pub doi_xung_mm: f64,
    pub doi_xung_do: f64,
    /// Độ vượt giới hạn tối đa (0,5°).
    pub gioi_han_do: f64,
    /// Có kiểm đối xứng không (động tác không đối xứng như đứng nghỉ, quay người → false).
    pub kiem_doi_xung: bool,
    /// Giật thân tối đa (°/khung quy 30 fps; 1° = 900 °/s²). `INFINITY` = miễn (thu_bien_do).
    pub giat_than_30: f64,
    /// Trọng tâm ngoài đế tối đa theo trục z (mm; chỉ epsilon số học 1e-6 m). `INFINITY` = không chấm (di_bo, chay:
    /// thăng bằng động; thu_bien_do: CHƯA áp, chờ quyết; quay_nguoi: chấm bằng số 2D bên dưới).
    pub tt_ngoai_de_mm: f64,
    /// Trọng tâm ngoài bao lồi 2D của đế tối đa (mm; chỉ epsilon số học). `INFINITY` = không chấm. Chỉ quay_nguoi
    /// chấm (động tác có xoay thân); dung_nghi/tho/ngoi vẫn chấm theo `tt_ngoai_de_mm` (số 2D chỉ in thêm).
    pub tt_ngoai_de_2d_mm: f64,
    /// Số khung bay tối đa. 0 cho mọi động tác trừ `chay` (có pha bay thật → `INFINITY`, không chấm, vẫn in).
    pub so_khung_bay_toi_da: f64,
    /// Trọng tâm ngoài bao lồi 2D của ĐẾ THẬT tối đa (mm; epsilon). `INFINITY` = không chấm. CHỈ có hiệu lực khi khung có đế
    /// (`KetQuaDo::tt_2d_de_mm = Some`); khi đó thay cho `tt_ngoai_de_2d_mm` (đế đoạn) ở quay_nguoi.
    pub tt_2d_de_mm: f64,
}

/// Một dòng của bảng báo cáo.
#[derive(Clone, Debug, PartialEq)]
pub struct DongBaoCao {
    pub ten: String,
    pub ket_qua: KetQuaDo,
    pub dat: bool,
}

pub use crate::bao_cao::{bang_bao_cao, do_tat_ca, do_tat_ca_co_de, ly_do_co_yeu_cau, YeuCauDe};
pub use crate::ngoai_de::DeChan;
pub use crate::chim::do_chim;
pub use crate::doi_xung::do_doi_xung;
pub use crate::gia_toc::{do_gia_toc, vi_tri_khop};
pub use crate::gioi_han_do::{do_gioi_han, ds_vuot};
pub use crate::lap_kin::do_lap;
pub use crate::nguong::{nguong_cho, nguong_nhap, nguong_thu_tuc};
pub use crate::sai_so_ik::sai_so_diem;
pub use crate::trong_tam::{trong_tam, TI_LE_KHOI};
pub use crate::truot::do_truot;
pub use crate::ve_svg::ve_nguoi_que;
