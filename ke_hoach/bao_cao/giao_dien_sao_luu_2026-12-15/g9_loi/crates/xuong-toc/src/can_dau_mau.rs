//! Đặt tóc theo ĐẦU MẪU của họ tóc (G-5 / G-5b). Cả họ (vd. MakeHuman dựng lại từ `.mhclo` trên `base.obj`) nằm
//! trên CÙNG một đầu mẫu ⇒ chỉ cần MỘT phép đồng dạng "đầu mẫu → đầu nhân vật", không đoán đầu từ lưới tóc.
//! - `ma_tran_dau_mau`: thô = mặt cầu da đầu của đầu mẫu (`cau_trong_toc`: đầu mẫu chính là mũ kín lý tưởng) →
//!   mặt cầu từ hộp đầu đích (`can_theo_hop_dau`); tinh = `can_tinh` với khe 0 và TẮT số hạng thâm nhập
//!   (λ = 0, biên −1 m): đầu mẫu là da, nửa số đỉnh của nó nằm trong da đích là bình thường, phạt chúng sẽ đẩy
//!   đầu mẫu phình ra. Mốc (mặt trên da đầu mẫu) kéo ICP một phía về da đích, ρ Cauchy bỏ qua chỗ mặt hai thân khác.
//! - `dat_theo_dau_mau`: áp ma trận rồi đẩy phần dư ra ≥ `toi_thieu` (`do_can::day_va_do`).
//! Không đổi `can_vao_than` / `cau_trong_toc` / `can_tinh`.

use crate::can_dau::{can_tinh, KetQuaCan, ThamSoCan};
use crate::do_can::{day_va_do, DoCan};
use crate::kieu::{LuoiToc, Mat4, TruongKc, Vec3};
use crate::nguon_toc::{ap_ma_tran, can_theo_hop_dau};

/// Tham số căn tinh đầu mẫu → da đích: như mặc định nhưng khe 0 và không phạt thâm nhập.
pub fn tham_so_dau_mau() -> ThamSoCan {
    ThamSoCan { khe: 0.0, bien: -1.0, lambda: 0.0, ..ThamSoCan::default() }
}

/// Phép đồng dạng đưa đầu mẫu khít vào da đầu của thân (`da`, hộp đầu `hop_dau_dich`). Trả (ma trận tổng
/// thô + tinh, kết quả căn tinh). Không phụ thuộc lưới tóc: tính một lần cho cả họ.
pub fn ma_tran_dau_mau(dau_mau: &LuoiToc, hop_dau_dich: (Vec3, Vec3), da: &dyn TruongKc) -> (Mat4, KetQuaCan) {
    let (tho, m0) = can_theo_hop_dau(dau_mau, hop_dau_dich);
    let kq = can_tinh(&tho, da, &tham_so_dau_mau());
    (kq.ma_tran * m0, kq)
}

/// Áp `m` (từ `ma_tran_dau_mau`) lên lưới tóc cùng hệ với đầu mẫu, rồi đẩy đỉnh còn trong da ra ≥ `toi_thieu`.
pub fn dat_theo_dau_mau(t: &LuoiToc, m: Mat4, da: &dyn TruongKc, toi_thieu: f32) -> (LuoiToc, DoCan) {
    let mut toc = ap_ma_tran(t, m);
    let so = day_va_do(&mut toc.dinh, da, toi_thieu);
    (toc, so)
}
