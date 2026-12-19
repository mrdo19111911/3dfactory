//! Kiểu của bước căn tóc vào đầu thật (TOC-3.1): tham số + kết quả căn tinh (`can_dau`), số đo căn + đẩy
//! (`do_can`).

use crate::kieu::Mat4;

/// Tham số căn tinh (mét, radian).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThamSoCan {
    /// Khoảng hở mong muốn lớp chân tóc → da đầu.
    pub khe: f32,
    /// Mọi đỉnh nên cách da ≥ mức này (như `toi_thieu` của bước đẩy).
    pub bien: f32,
    /// Thang Cauchy của số hạng mốc.
    pub tau: f32,
    /// Trọng số mỗi đỉnh của số hạng thâm nhập (so với 1 mỗi mốc).
    pub lambda: f64,
    /// Trọng số tiên nghiệm xoay (đơn vị: "số mốc" bị dời một cung r·góc), xem `can_dau`.
    pub w_xoay: f64,
    pub so_vong: usize,
    /// Lưới ô chọn mốc (vành vĩ độ × kinh độ).
    pub vanh: usize,
    pub kinh: usize,
    /// Chặn phép tinh chỉnh: góc xoay tối đa, tỉ lệ trong [1/ti_le_max, ti_le_max].
    pub xoay_max: f32,
    pub ti_le_max: f32,
}

impl Default for ThamSoCan {
    fn default() -> Self {
        ThamSoCan { khe: 0.002, bien: 0.001, tau: 0.01, lambda: 4.0, w_xoay: 10.0, so_vong: 60, vanh: 10, kinh: 32, xoay_max: 0.35, ti_le_max: 1.3 }
    }
}

/// Kết quả căn tinh: `ma_tran` áp SAU căn thô.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KetQuaCan {
    pub ma_tran: Mat4,
    pub ti_le: f32,
    pub goc_xoay: f32,
    /// Độ dời của trọng tâm mốc (m).
    pub doi: f32,
    pub so_moc: usize,
    pub so_vong: usize,
    /// Số lần truy vấn trường kc.
    pub so_do: u64,
    pub e_dau: f64,
    pub e_cuoi: f64,
    pub khong_huu_han: usize,
}

/// Số đo một lưới tóc đã căn so với da thân, trước và sau bước đẩy (`do_can::day_va_do`). Tỉ lệ ∈ [0, 1].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DoCan {
    pub so_dinh: usize,
    /// Tỉ lệ đỉnh kc ≥ 0 (ngoài da) và kc nhỏ nhất (m) TRƯỚC đẩy.
    pub ngoai_truoc: f64,
    pub min_truoc: f32,
    /// Như trên, SAU đẩy.
    pub ngoai_sau: f64,
    pub min_sau: f32,
    /// Số đỉnh bị đẩy; tỉ lệ đỉnh bị dời > 10 mm; độ dời lớn nhất (m).
    pub so_day: usize,
    pub doi_tren_10mm: f64,
    pub doi_max: f32,
    /// Đỉnh có kc NaN (trước hoặc sau): không tính vào tỉ lệ ngoài da, đếm riêng.
    pub khong_huu_han: usize,
}
