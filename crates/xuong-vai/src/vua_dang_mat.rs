//! NÂNG MẶT áo ôm ra ngoài da (VAI-2.6 / 2.3) — THỬ, CHƯA NỐI vào `vua_dang` (đo 2026-12-13, `tests/vua_mau.rs`: chỉ
//! quan_tam đỡ chút 97 → 94 mẫu, 74 → 69 mm; thời gian vừa dáng ×2–3,5; cho mặt thắng cuối thì cạnh max tăng).
//! Ý định: sau đẩy chốt + thoát khe, ĐỈNH áo đã ở ngoài da nhưng MẶT tam giác còn cắt qua da (tam giác to bắc qua chỗ da lồi — xương đòn, cổ, mông —
//! hoặc đỉnh mép bị kẹp). `mau_mat` (Jacobi trung bình, 4 mẫu, trần 20 mm) không gỡ nổi chỗ sâu 20–74 mm.
//!
//! Luật chung:
//! 1. Mẫu theo kích thước: mỗi tam giác lấy 4 mẫu chuẩn (trọng tâm + 3 trung điểm cạnh — cùng thước `vua_dang_so`)
//!    cộng lưới tỉ cự bậc s = ⌈cạnh dài nhất / `o`⌉ (kẹp [2, `tran_bac`]) bỏ 3 đỉnh → tam giác to có mẫu dày.
//! 2. Gauss–Seidel, thứ tự tam giác cố định: mẫu sâu nhất có kc < `ho` → nâng cả tam giác dọc pháp tuyến da tại mẫu
//!    đó một đoạn δ = min(ho − kc, `buoc`), chia cho 3 đỉnh theo toạ độ tỉ cự (nghiệm chuẩn nhỏ nhất Δv_i = w_i·δ/Σw²).
//!    Không có trần tổng độ dời: chỗ áo nằm sâu bao nhiêu thì nâng bấy nhiêu, mỗi lượt ≤ `buoc` (thổi dần).
//! 3. Xen giới hạn cạnh (`keo_canh`, Jacobi) SAU mỗi lượt chiếu: trần mỗi cạnh = max(dài lúc vào, ρ × dài gốc),
//!    ρ = max(`ti_canh`, p99 tỉ số cạnh lúc vào) → lân cận bị kéo theo tam giác được nâng (làm trơn tự nhiên) mà
//!    p99 / max tỉ số cạnh không tăng (đo 2026-12-13: cho mặt thắng cuối thì cạnh max tăng, mẫu sâu hơn).
//! 4. Đẩy lại đỉnh đã dời ra ≥ khoảng hở (`day_ao_dem`). Lặp tới hết vi phạm hoặc hết `luot`. Chỗ áo quá chật (tam
//!    giác đã giãn hơn p99 bắc qua chỗ lồi) vẫn lún: muốn gỡ phải giãn cạnh hơn max hiện tại hoặc dàn lại đỉnh
//!    theo tiếp tuyến (chưa làm).
//! Bộ nhớ Lipschitz (|kc(p) − kc(q)| ≤ |p − q|): mỗi tam giác nhớ vị trí 3 đỉnh + kc mẫu nhỏ nhất lúc đo; mẫu dời
//! ≤ dời đỉnh lớn nhất → tam giác có kc_min − dời ≥ ho không đo lại. Không đổi topology; thứ tự cố định, không
//! HashMap → lặp lại bit.


/// Tham số (mét).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThamSoMat {
    /// Cỡ ô lấy mẫu.
    pub o: f32,
    /// Trần bậc lưới tỉ cự mỗi tam giác.
    pub tran_bac: u32,
    /// Khoảng hở đích tại mẫu mặt.
    pub ho: f32,
    /// Độ nâng tối đa mỗi lần chiếu.
    pub buoc: f32,
    pub luot: u32,
    /// Tỉ số dài cạnh / gốc luôn cho phép (cạnh dài hơn lúc vào thì trần = dài lúc vào).
    pub ti_canh: f32,
    pub vong_canh: u32,
    pub he_so: f32,
}

impl Default for ThamSoMat {
    fn default() -> Self {
        ThamSoMat { o: 0.005, tran_bac: 8, ho: 0.001, buoc: 0.005, luot: 24, ti_canh: 1.2, vong_canh: 4, he_so: 0.9 }
    }
}
