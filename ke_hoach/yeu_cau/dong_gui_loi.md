# Yêu cầu DONG → LOI (từ mục DONG-0.2, 2026-12-10)

| # | yêu cầu | lý do | DONG làm tạm |
|---|---|---|---|
| 1 | Thêm `#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]` cho `ChuyenDong` và `TuThe` (`xuong-kieu/src/chuyen_dong.rs`; `Trs`, `TenVrm` đã có) | `xuong-dong-tron::DongThoiGian` chứa `Vec<ChuyenDong>` cần lưu JSON (GD lưu dự án) | `DongThoiGian::luu_json/doc_json` tự ghi tay qua `serde_json::Value` (DONG-5.5); khi lõi có serde có thể đổi sang derive mà không đổi chữ ký |

Ghi chú (không phải yêu cầu mới, chỉ để LOI biết DONG đang chờ):
- DONG-1.2 cần `khop_tn::{truc_ban_le_tu_nhien, goc_gap}` (LOI-2.5); thân hiện là `todo!()`, thân giả DONG không gọi.
- FK `dong_hoc::the_gioi*` (LOI-2.1) là f32; DONG dùng FK f64 nội bộ `xuong_dong::xoay_tg::the_gioi_d` (DONG-1.1) để giữ
  sai số golden < 1e-9 — không cần LOI đổi gì.

## Yêu cầu #2 (DONG-1.2, 2026-12-11): bản THUẦN 3 điểm + `toi` cho khớp bản lề ở lõi

| # | yêu cầu | lý do | DONG làm tạm |
|---|---|---|---|
| 2 | `khop_tn` thêm bản thuần f64 trên BA ĐIỂM (đầu trên, đầu giữa, đầu dưới) + hướng gập `toi`, theo luật vòng 2 của `_dong_khop.py` (md5 `b0c0f3ec6c7283996b29c52ffb33b37a`). Chữ ký đề xuất: `pub struct PhanRa { f: DVec3, v: DVec3, lam0: f64, phi0: f64, g0: f64 }`; `pub fn phan_ra_diem(tren: DVec3, giua: DVec3, duoi: DVec3, toi: DVec3) -> Result<PhanRa, LoiKieu>`; `pub fn q_gap_phan_ra(p: &PhanRa, goc_tuyet_doi: f64, lech: f64) -> DQuat`; `pub fn goc_gap_diem(tren, giua, duoi) -> f64` | `khop_tn::truc_ban_le_toi(k, i, Some(toi))` có sẵn `toi` nhưng (a) lấy đoạn dưới theo cột Y của xương giữa, còn Python/golden lấy theo ĐẦU xương dưới; (b) chỉ có trục MỘT phép quay (luật đợt 1, trộn `GOC_DU_PHONG`), và một trục không thể vừa tới mọi góc tuyệt đối vừa đổi trục mượt khi chi gập sẵn gần thẳng sang ngang (đo: sai 1,4–20° ở ca chéo/ngang 2–20°). Quyết định người dùng 2026-12-11 (`bao_cao/codex_tu_van.md` B2): đường chính là tổ hợp ba phép quay `phan_ra`/`q_gap` | `xuong_dong::khop::{PhanRa, phan_ra_diem, q_gap_phan_ra, q_gap_diem, goc_gap_diem, q_xoan_ve_diem}` (công khai trong `xuong-dong`); khi lõi có bản này, DONG gọi lõi mà không đổi chữ ký. API `khop_tn` cũ giữ nguyên cho caller hiện có (DA), DONG không dùng làm dự phòng |
