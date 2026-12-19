//! Interface công khai của vải XPBD (VAI-0.1). Hệ glTF (mét, y lên), f32; số đo (giãn, năng lượng) f64.
//!
//! # Quy ước chung (mọi module phải theo)
//! - `Vai.w[i]` = 1/khối lượng (kg⁻¹); `w = 0` = đỉnh cố định (không di chuyển, không nhận vận tốc).
//! - `mem` (compliance, m/N) của mọi ràng buộc: 0 = cứng tuyệt đối; XPBD dùng α̃ = mem / dt² với dt = bước CON.
//! - Mỗi ràng buộc có một `lambda` (f32) riêng, đặt về 0 ở đầu mỗi bước con, giữ qua các vòng lặp của bước đó.
//! - Thứ tự ràng buộc do `dung::dung` sinh là XÁC ĐỊNH (không phụ thuộc HashMap) → chạy lại giống từng bit.
//! - Trường khoảng cách va chạm: `TruongKc::kc(p) -> (kc có dấu, pháp tuyến đơn vị hướng ra)`, âm = bên trong.
//!
//! # Góc nhị diện CÓ DẤU (đổi ở gói sửa sau VAI-1.4; xem `uon::goc_nhi_dien`)
//! - `RangBuocUon.p = [a, b, c, d]`: cạnh chung a–b; tam giác 1 = (a, b, c) đi a→b theo chiều quấn của nó,
//!   tam giác 2 = (b, a, d). Pháp tuyến định hướng NHẤT QUÁN theo chiều quấn: N1 = (b−a)×(c−a),
//!   N2 = (d−a)×(b−a) (= pháp tuyến của (b, a, d)); ê = (b−a)/|b−a|.
//! - φ = atan2((N2×N1)·ê, N1·N2) ∈ (−π, π]. **Tấm PHẲNG = 0**; φ > 0 khi d nằm về phía N1 (gập "lên" phía mặt
//!   trước của tam giác 1), φ < 0 khi gập xuống; gập vuông = ±π/2; gập kín (d chồng lên c) = ±π.
//! - Ràng buộc C = bọc(φ − goc0) về (−π, π] — liên tục và trơn qua trạng thái phẳng (không có điểm gãy |θ|).
//!
//! # Luật ghép cho VAI-1.8 (`buoc`) — do kiểm độc lập nêu (biên bản VAI-0.1, 1.1, 1.2, 1.4)
//! 1. Mỗi bước con: `du_doan` → đặt MỌI λ = 0 → `vong` lần [neo tầm xa → kéo xuôi + ngược → uốn (chỉ bước con chia hết
//!    cho `chu_ky_uon`) → ghim mềm → va chạm → ghim CỨNG]
//!    → `cap_nhat_van_toc`. Ghim cứng giải CUỐI mỗi vòng để lệch đích = 0 tuyệt đối sau mỗi vòng.
//! 2. Ma sát (và mọi xử lý va chạm) chỉ sửa VỊ TRÍ x, không sửa v trước `cap_nhat_van_toc` (hàm đó ghi đè v).
//!    `x_cu` truyền cho va chạm là vị trí trước `du_doan` của CÙNG bước con.
//! 3. Mô phỏng trong hệ CỤC BỘ của nhân vật (gốc tại hông), không ở toạ độ thế giới xa gốc: f32 làm rơi tự do
//!    lệch 3,7e-6 m ở y = 5 m (1,3e-6 m ở y = 1 m) chỉ vì làm tròn; giữ |x| ≲ 2 m.
//! 4. Các hàm giải trả `bool` (false = bỏ qua vì SUY BIẾN hình học/số); `buoc` cộng dồn vào `DemBoQua`
//!    (`buoc` trả về; lớp trên gán vào `SoDoVai::bo_qua`) để phát hiện lưới xấu. Ràng buộc mọi đỉnh w = 0
//!    không tính là suy biến.
//! 5. Hệ số ma sát lấy từ `ThamSoVai::ma_sat` (mặc định `MA_SAT`); hàm va chạm nhận `ma_sat` tường minh.
//! 6. Ổn định (gói sửa VAI-1.8): bước uốn mỗi lần lặp bị KẸP độ dời (`uon::KEP_UON`) và |v| sau mỗi bước
//!    con bị kẹp ≤ `ThamSoVai::van_toc_max`; số lần kẹp đếm ở `DemBoQua::kep_uon`/`kep_van_toc`.
//! 7. x hoặc v không hữu hạn sau một bước con → `buoc` trả trạng thái về đầu bước con đó và báo `LoiBuoc`.

pub use xuong_kieu::kieu::Vec3;
pub use xuong_va_cham::kieu::TruongKc;

/// Hệ số ma sát mặc định khi đỉnh vải chạm vật (giá trị mặc định của `ThamSoVai::ma_sat`).
pub const MA_SAT: f32 = 0.3;

/// Tốc độ tối đa mặc định của đỉnh vải (m/s) — vượt xa chuyển động người thật (tay vung ~10 m/s).
pub const VAN_TOC_MAX: f32 = 30.0;

/// Trạng thái vải: vị trí, vận tốc, nghịch khối lượng (cùng độ dài).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Vai {
    pub x: Vec<Vec3>,
    pub v: Vec<Vec3>,
    /// 1/khối lượng (kg⁻¹), 0 = cố định.
    pub w: Vec<f32>,
}

impl Vai {
    /// Số đỉnh.
    pub fn so_dinh(&self) -> usize {
        self.x.len()
    }
}

/// Ràng buộc khoảng cách giữa đỉnh `a` và `b`: C = |xa − xb| − l0.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RangBuocKeo {
    pub a: u32,
    pub b: u32,
    /// Độ dài nghỉ (mét).
    pub l0: f32,
    /// Compliance (m/N), 0 = cứng.
    pub mem: f32,
}

/// Ràng buộc góc nhị diện CÓ DẤU của cặp tam giác kề: C = bọc(φ(p) − goc0) (quy ước đầu file).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RangBuocUon {
    /// [a, b, c, d]: cạnh chung a–b, đỉnh đối c (tam giác 1) và d (tam giác 2) — xem quy ước đầu file.
    pub p: [u32; 4],
    /// Góc nhị diện nghỉ có dấu (rad, ∈ (−π, π]; phẳng = 0).
    pub goc0: f32,
    /// Compliance (1/(N·m)), 0 = cứng.
    pub mem: f32,
}

/// Ghim đỉnh `dinh` vào điểm đích `dich` (thế giới, mét). `mem = 0`: ghim cứng (đặt thẳng x = dich);
/// `mem > 0`: ghim mềm XPBD với C = |x − dich|.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ghim {
    pub dinh: u32,
    pub dich: Vec3,
    pub mem: f32,
}

/// Tham số một bước khung.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThamSoVai {
    /// Số bước con mỗi khung (dt_con = dt / buoc_con), ≥ 1.
    pub buoc_con: u32,
    /// Số vòng Gauss–Seidel qua mọi ràng buộc mỗi bước con, ≥ 1.
    pub vong: u32,
    /// Gia tốc trọng trường (m/s²), mặc định (0, −9.81, 0).
    pub trong_luc: Vec3,
    /// Hệ số tắt dần (1/s): mỗi bước con v ← v · max(0, 1 − tat_dan · dt_con).
    pub tat_dan: f32,
    /// Độ dày vải (mét): đỉnh giữ kc có dấu tới vật ≥ day.
    pub day: f32,
    /// Hệ số ma sát (≥ 0) khi đỉnh chạm vật, mặc định `MA_SAT` (xem `va_cham_vai`).
    pub ma_sat: f32,
    /// Tốc độ tối đa (m/s) sau mỗi bước con; vượt thì kẹp |v| về giá trị này (lưới chặn cuối, đếm vào
    /// `DemBoQua::kep_van_toc`). Mặc định `VAN_TOC_MAX`; ∞ = không kẹp.
    pub van_toc_max: f32,
    /// Giải uốn ở bước con có chỉ số chia hết cho `chu_ky_uon` (≥ 1; 1 = mọi bước con), compliance theo bước
    /// hiệu dụng chu_ky_uon · dt_con. Kéo/neo/ghim/va chạm vẫn giải MỌI bước con.
    pub chu_ky_uon: u32,
    /// Số lượt kéo xuôi + ngược THÊM sau va chạm mỗi vòng, rồi va chạm lại (0 = tắt, mặc định). Xem
    /// `buoc_phu::keo_sau_va_cham`.
    pub keo_sau: u32,
    /// Va chạm quyết phía thoát theo VÙNG (`va_cham_vung`) thay vì từng đỉnh về mặt gần nhất (mặc định tắt).
    pub phia_vung: bool,
    /// GIỚI HẠN GIÃN (strain limiting, tỉ lệ; 0 = tắt, mặc định): cuối mỗi vòng, trước va chạm cuối, cạnh kéo dài hơn
    /// l0·(1 + gioi_han_gian) bị co về đúng mức đó, lặp tới hết vi phạm (tối đa `buoc_phu::LUOT_GIOI_HAN` lượt).
    pub gioi_han_gian: f32,
    /// Va chạm chọn phía thoát theo vị trí ĐẦU BƯỚC CON (`va_cham_vai::va_cham_phia_cu`; mặc định tắt).
    pub phia_cu: bool,
}

/// MẶC ĐỊNH (gói sửa VAI-3.5): 12 bước con × 1 vòng, kéo quét ĐỐI XỨNG (xuôi + ngược, xem `buoc`), neo tầm xa
/// nhiều ghim (`neo_nhieu`), uốn mọi bước con. 16 × 1 một chiều cũ: lưới proxy không đều tự rung lớn dần
/// (giãn 23 % lúc lắng, 63 % lúc đi). Giải uốn thưa (`chu_ky_uon` ≥ 2) làm giãn vọt 30–50 % → không dùng.
impl Default for ThamSoVai {
    fn default() -> Self {
        ThamSoVai {
            buoc_con: 12,
            vong: 1,
            trong_luc: Vec3::new(0.0, -9.81, 0.0),
            tat_dan: 0.1,
            day: 0.005,
            ma_sat: MA_SAT,
            van_toc_max: VAN_TOC_MAX,
            chu_ky_uon: 1,
            keo_sau: 0,
            phia_vung: false,
            gioi_han_gian: 0.0,
            phia_cu: false,
        }
    }
}

/// Số đo trạng thái vải (`so_do::do_vai`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SoDoVai {
    /// Giãn lớn nhất trên các ràng buộc kéo, dạng TỈ LỆ (0.03 = 3 %): max(0, (l − l0)/l0); nén tính 0.
    pub gian_max: f64,
    /// Giãn trung bình (cùng định nghĩa) trên mọi ràng buộc kéo; 0 nếu không có ràng buộc.
    pub gian_tb: f64,
    /// Động năng Σ ½·m·|v|² (J), bỏ đỉnh w = 0.
    pub dong_nang: f64,
    /// Thế năng: trọng trường Σ −m·(g·x) (gốc tại toạ độ 0) + đàn hồi Σ C²/(2·mem) của ràng buộc kéo mem > 0 (J).
    pub the_nang: f64,
    /// true nếu có x, v hoặc w không hữu hạn.
    pub nan: bool,
    /// Số lần giải bị bỏ qua vì suy biến — `do_vai` để 0; `buoc` (VAI-1.8) cộng dồn rồi gán.
    pub bo_qua: DemBoQua,
}

/// Bộ đếm ràng buộc bị bỏ qua vì suy biến (hàm giải trả false), cộng dồn qua các vòng/bước con.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DemBoQua {
    pub keo: u64,
    pub uon: u64,
    pub ghim: u64,
    /// Đỉnh có kc không hữu hạn (va chạm bỏ qua).
    pub va_cham: u64,
    /// Số lần bước uốn bị KẸP độ dời (`uon::giai_uon_kep`) — không phải bỏ qua, không tính vào `tong`.
    pub kep_uon: u64,
    /// Số đỉnh bị kẹp tốc độ (`tich_phan::kep_van_toc`) — không tính vào `tong`.
    pub kep_van_toc: u64,
}

impl DemBoQua {
    /// Tổng số lần BỎ QUA vì suy biến (keo + uon + ghim + va_cham; không gồm số lần kẹp).
    pub fn tong(&self) -> u64 {
        self.keo + self.uon + self.ghim + self.va_cham
    }
}
