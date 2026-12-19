use super::*;

/// Ánh xạ bám mỗi đỉnh áo vào thân: tam giác gần nhất, toạ độ trọng tâm, độ cao theo pháp tuyến nội suy (mét).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AnhXaBam {
    pub tam_than: Vec<u32>,
    pub bary: Vec<Vec3>,
    pub cao: Vec<f32>,
}

/// Số đo xuyên áo–thân.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SoDoXuyen {
    /// Số đỉnh áo có kc tới thân < 0 (chỉ tính vùng thân KHÔNG ẩn).
    pub so_dinh_xuyen: u32,
    /// Độ xuyên lớn nhất (mm, ≥ 0).
    pub xuyen_max_mm: f32,
    /// Số tam giác thân hiển thị (không ẩn) nhưng nằm dưới áo ôm (da lộ qua áo).
    pub so_tam_da_lo: u32,
    /// Số đỉnh áo không hữu hạn (NaN/vô cực) hoặc có kc tới thân không hữu hạn — ĐẾM, không bỏ qua im lặng
    /// (`do_xuyen::do_xuyen_dem`; các hàm `thu_*` vẫn trả lỗi khi gặp).
    pub so_dinh_khong_huu_han: u32,
}

/// Trạng thái đẩy áo nhanh mỗi khung (VAI-2.7, `day_ao::DayAoNhanh`): kề cạnh tam giác thân + tam giác thân
/// đang "giữ" mỗi đỉnh áo (nhớ từ khung trước, đi bộ trên lưới thân khi thân đổi dáng). Dựng một lần.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DayAoNhanh {
    /// `ke[t][k]` = tam giác thân kề tam giác t qua cạnh k = (t[k], t[k+1]); `u32::MAX` = cạnh biên.
    pub ke: Vec<[u32; 3]>,
    /// Tam giác thân của mỗi đỉnh áo.
    pub tam_dinh: Vec<u32>,
    /// Bộ nhớ dùng lại mỗi khung (tam giác tính sẵn, lưới ô, trọng tâm lúc dựng) — `nep_gap::NhoDay`.
    pub nho: crate::nep_gap::NhoDay,
}

/// Số đếm một lần đẩy áo (VAI-2.7).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SoDoDay {
    /// Số đỉnh đã bị đẩy ra.
    pub so_day: u32,
    /// Số đỉnh đi bộ không về được lăng trụ của một tam giác (dùng điểm gần nhất trên tam giác cuối).
    pub so_lui: u32,
    /// Số đỉnh áo không hữu hạn (giữ nguyên, không che).
    pub so_khong_huu_han: u32,
    /// Số đỉnh phải tìm tam giác gần nhất chính xác (vùng thân tự chồng / chạm; `DayAoNhanh`).
    pub so_chinh_xac: u32,
}

/// Kết quả phân loại một mảnh kèm lý do (VAI-2.2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NguonPhanLoai {
    /// Từ khoá trong tên mảnh.
    #[default]
    Ten,
    /// Luật hình học (kc tới thân, cỡ hộp bao).
    HinhHoc,
    /// Không có tên khớp, không có thân để đo → mặc định Om/Ngoai.
    MacDinh,
    /// Ghi đè tay.
    GhiDe,
}

/// Phân loại một mảnh (VAI-2.2): loại, lớp và nguồn quyết định loại.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PhanLoai {
    pub loai: LoaiManh,
    pub lop: LopDo,
    pub nguon: NguonPhanLoai,
}

/// Bộ ghim của mảnh rộng: đỉnh ghim + ánh xạ bám của chúng vào thân (để điểm đích đi theo da).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GhimThan {
    pub dinh: Vec<u32>,
    pub bam: AnhXaBam,
}

/// Lưới proxy (≤ 5k đỉnh) để mô phỏng; `bam_dep` = lưới đẹp bám vào proxy.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Proxy {
    pub dinh: Vec<Vec3>,
    pub tam: Vec<[u32; 3]>,
    pub bam_dep: AnhXaBam,
    /// Phần dư mỗi đỉnh đẹp trong khung tam giác proxy (e1, e2, pháp tuyến) — 0 khi Newton hội tụ; khác 0 thì
    /// `ap_proxy` cộng vào để ở tư thế nghỉ dựng lại ĐÚNG đỉnh gốc (rỗng = không có).
    pub lech_dep: Vec<Vec3>,
}

/// Trạng thái mô phỏng một mảnh rộng.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MoPhongRong {
    pub proxy: Proxy,
    pub vai: Vai,
    pub keo: Vec<RangBuocKeo>,
    pub uon: Vec<RangBuocUon>,
    pub ghim: GhimThan,
    /// Độ mềm ghim (0 = cứng).
    pub mem_ghim: f32,
    pub ts: ThamSoVai,
}

/// Tham số mặt nạ ẩn thân (VAI-2.6, `mat_na_an`). Mét.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThamSoAn {
    /// Tia dò từ điểm thân đi VÀO trong (ngược pháp tuyến) tối đa — bắt áo đã lún vào thân.
    pub kc_trong: f32,
    /// Tia dò đi RA ngoài (theo pháp tuyến) tối đa — áo ôm cách thân xa hơn thì không coi là che.
    pub kc_ngoai: f32,
    /// Lề an toàn: điểm trúng trên áo phải cách biên áo (gấu, cổ, tay) ≥ lề này thì mới tính là che.
    pub le_mep: f32,
}

impl Default for ThamSoAn {
    fn default() -> Self {
        ThamSoAn { kc_trong: 0.01, kc_ngoai: 0.03, le_mep: 0.02 }
    }
}

/// Số đo ảnh mặt nạ màu da/áo dựng trên CPU (VAI-2.6, `anh_da_lo`), cộng mọi hướng nhìn.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SoDoDaLo {
    /// Điểm ảnh thuộc vùng áo (áo vẽ một mình có phủ).
    pub vung_ao: u64,
    /// Điểm ảnh trong vùng áo mà màu cuối là DA mặt trước (da xuyên qua áo).
    pub da_lo: u64,
    /// Điểm ảnh thủng: thân đủ có phủ nhưng ảnh có mặt nạ thấy nền hoặc mặt trong của thân.
    pub thung: u64,
    /// Phần của `thung` nằm NGOÀI vùng áo (thân ẩn chồi ra khỏi áo, vd nếp gập LBS ở khớp cong).
    pub thung_ngoai_ao: u64,
}

impl SoDoDaLo {
    /// Tỉ lệ da lộ trong vùng áo (%); vùng áo rỗng → 0.
    pub fn phan_tram_da_lo(&self) -> f64 {
        if self.vung_ao == 0 { 0.0 } else { 100.0 * self.da_lo as f64 / self.vung_ao as f64 }
    }
}

/// Một tư thế thử cho mặt nạ ẩn nhiều tư thế (VAI-2.6, `mat_na_an::thu_mat_na_an_nhieu`): đỉnh thân và đỉnh
/// từng mảnh ôm (cùng thứ tự, cùng topology lúc nghỉ) ở tư thế đó.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TuTheAn {
    pub than: Vec<Vec3>,
    pub manh: Vec<Vec<Vec3>>,
}
