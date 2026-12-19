//! Interface công khai của xuong-lo-xo: `use xuong_lo_xo::kieu::*;`
//!
//! Công thức đích: VRMC_springBone 1.0 như three-vrm (`VRMSpringBoneJoint.update`), BỎ center space
//! (`ChuoiLoXo::tam` bị bỏ qua ở bản đầu). Mỗi khớp giữ vị trí ĐUÔI hiện/trước ở HỆ THẾ GIỚI, bằng **f64**
//! (`DVec3`) — f32 không đủ cho đốt 3 mm ở |p| ~ 1–2 m (TOC-2.2). Chỉ đầu ra (quaternion cục bộ, `mt`) và
//! lời gọi va chạm của `xuong-va-cham` (nhận `Vec3`) là f32. Hàm bản f64 mang hậu tố `_d`:
//! 1. `huong = verlet::huong_nghi(m_cha, cb, truc)`; `duoi = verlet::verlet_d(hien, truoc, huong, khop, dt)`
//! 2. `duoi = do_dai::giu_do_dai_d(dau, duoi, l0)`
//! 3. `(duoi, bat_kha) = va_cham_khop::va_cham_khop_d(dau, duoi, l0, r_cham, vc, nhom)` (tự kéo lại độ dài)
//! 4. `truoc = hien; hien = duoi`; `q = xoay::xoay_cuc_bo_d(m_cha, cb, truc, duoi)` → ghi `tu_the.cuc_bo[b].r`
//!
//! Đuôi của khớp k: đầu xương của khớp k+1 nếu có, không thì `BoKhung::duoi(xương)` (đầu + trục Y·dai).
//! Khớp có `l0 < 1e-6` (xương lá dài 0, như joint cuối của VRM) không mô phỏng.
//!
//! Sở hữu: verlet.rs (TOC-2.1), do_dai.rs (TOC-2.2), xoay.rs (TOC-2.3), va_cham_khop.rs (TOC-2.4),
//! dong_ho.rs (TOC-2.5), buoc.rs (TOC-2.6: `khoi_tao`, `buoc`).

pub use xuong_kieu::kieu::{BoKhung, ChuoiLoXo, DVec3, KhopLoXo, Mat4, Quat, Trs, TuThe, Vec3};
pub use xuong_va_cham::kieu::VaChamTheGioi;

/// Bước chuẩn 1/60 s.
pub const DT_CHUAN: f32 = 1.0 / 60.0;

/// Dữ liệu nghỉ của một khớp, tính MỘT LẦN ở `buoc::khoi_tao`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NghiKhop {
    /// Chỉ số xương trong `BoKhung` (= `KhopLoXo::xuong`).
    pub xuong: usize,
    /// Xương cha (None = gốc: ma trận cha coi là đơn vị).
    pub cha: Option<usize>,
    /// TRS nghỉ cục bộ so với cha (initialLocalMatrix / initialLocalRotation của three-vrm).
    pub cb: Trs,
    /// Hướng đuôi trong HỆ XƯƠNG lúc nghỉ, đơn vị (boneAxis của three-vrm).
    pub truc: Vec3,
    /// Độ dài đầu→đuôi, hệ thế giới (worldSpaceBoneLength, đo ở tư thế lúc `khoi_tao`), mét, f64.
    pub l0: f64,
}

/// Trạng thái một chuỗi: mỗi khớp một phần tử (cùng thứ tự `ChuoiLoXo::khop`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TrangThaiLoXo {
    /// Vị trí đuôi hiện tại (currentTail), thế giới, f64.
    pub hien: Vec<DVec3>,
    /// Vị trí đuôi bước trước (prevTail), thế giới, f64.
    pub truoc: Vec<DVec3>,
    /// Dữ liệu nghỉ mỗi khớp.
    pub nghi: Vec<NghiKhop>,
}

/// Đồng hồ bước cố định: tích dt thực, trả số bước `dt` phải chạy; phần dư giữ sang khung sau.
/// Dựng bằng `DongHo::moi(dt)` hoặc `DongHo::default()` (dt = 1/60). Hàm ở `dong_ho.rs`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DongHo {
    /// Bước cố định (giây, > 0).
    pub dt: f32,
    /// Thời gian dư chưa chạy (giây), f64 để cộng nhiều khung không trôi.
    pub(crate) du: f64,
}

/// Lỗi kiểm tra đầu vào của lò xo (dùng ở `do_dai::giu_do_dai_kiem`; TOC-2.6 đếm/báo lỗi bằng kiểu này).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoiLoXo {
    /// Đầu hoặc đuôi có thành phần NaN/±Inf (mô phỏng đã phân kỳ).
    ViTriKhongHuuHan,
    /// Độ dài nghỉ `l0` ≤ 0 hoặc không hữu hạn.
    DoDaiSai,
}

/// Đếm của MỘT lần `buoc::buoc` (cộng dồn bằng `DemBuoc::cong`). Mô phỏng không bao giờ lưu NaN/Inf vào
/// trạng thái: khớp ra kết quả không hữu hạn được đặt lại và đếm ở `khong_huu_han`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DemBuoc {
    /// Số khớp đã mô phỏng.
    pub khop: u32,
    /// Khớp bỏ qua: `l0` < `buoc::L0_TOI_THIEU`, hoặc chỉ số xương/cha ngoài `mt`/`tu_the`.
    pub bo_qua: u32,
    /// Khớp va chạm BẤT KHẢ (không điểm nào trên mặt cầu `l0` quanh đầu nằm ngoài mọi collider tìm được):
    /// đã đặt ở điểm ít lấn nhất.
    pub bat_kha: u32,
    /// Khớp có đầu hoặc kết quả không hữu hạn (NaN/Inf): đặt lại về hướng nghỉ, vận tốc 0 (hoặc giữ nguyên
    /// nếu chính đầu xương không hữu hạn).
    pub khong_huu_han: u32,
    /// `dt` ≤ 0 hoặc không hữu hạn: không bước.
    pub dt_sai: bool,
}
/// Bộ nhớ tạm + thống kê của `buoc_loc::buoc_loc` (pha rộng: mỗi chuỗi chỉ thử các collider trong TẦM VỚI
/// của nó). Dựng bằng `LocVaCham::default()`, giữ qua các khung (không cấp phát sau khung đầu).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LocVaCham {
    /// Bản sao hình thế giới của khung hiện tại; nhóm j = các hình khớp j của chuỗi đang bước được thử.
    pub(crate) vc: VaChamTheGioi,
    /// (chỉ số hình, khoảng cách từ đầu gốc chuỗi tới mặt hình) của chuỗi đang bước.
    pub(crate) kc: Vec<(u32, f64)>,
    /// Cộng dồn Σ(số khớp × số hình PHẢI THỬ sau lọc) qua mọi lần gọi.
    pub so_hinh_thu: u64,
    /// Cộng dồn Σ(số khớp × số hình trong các nhóm gốc của chuỗi) — mức không lọc, để so.
    pub so_hinh_goc: u64,
    /// Bật va chạm theo ĐOẠN xương (`va_cham_doan::day_doan`) sau va chạm đuôi. Mặc định false → trùng
    /// `buoc` từng bit (trừ phần lọc, xem `buoc_loc`).
    pub doan: bool,
    /// Cộng dồn Σ số khớp đã qua lọc (mẫu số để ra số hình trung bình mỗi khớp).
    pub so_khop: u64,
}
