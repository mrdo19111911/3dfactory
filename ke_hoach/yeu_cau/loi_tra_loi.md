# LOI trả lời yêu cầu các miền (đợt dọn 1, 2026-12-10)

Nguyên tắc: `xuong-kieu` đã công bố → chỉ thay đổi CỘNG THÊM. Mọi thứ mới đều qua `use xuong_kieu::kieu::*;`.

## DONG (`dong_gui_loi.md`)
| # | yêu cầu | kết quả | ở đâu |
|---|---|---|---|
| 1 | serde cho `ChuyenDong`, `TuThe` | ĐÃ LÀM: `#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]` (feature `serde` của lõi đã bật `glam/serde`; `Trs` đã có) | `src/chuyen_dong.rs`; test `chuyen_dong::thu::co_serde` (chạy với `--features serde`) |
| ghi chú | `khop_tn::{truc_ban_le_tu_nhien, goc_gap}` còn `todo!` | ĐÃ CÓ THÂN từ LOI-2.5 (luật cũ). Đợt 1 thêm luật MỚI có hướng tới: `truc_ban_le_toi(k, i, Some(toi)) -> (trục, góc gập sẵn)`, `goc_quay_toi(k, i, truc, goc_tuyet_doi)`, `goc_gap_theo(k, the_gioi, i, truc_nghi)`, hằng `GOC_DU_PHONG_DO = 12.5`, `GAP_TIN_DO = 31`. `toi` là hướng glTF (khuỷu +Z, gối −Z) | `src/khop_tn.rs`, test `src/khop_tn_toi_thu.rs` (chép 3 test của `test_dong_khuyu.py`) |
| ghi chú | FK f64 nội bộ của DONG | không cần LOI làm gì | — |

Lưu ý cho DONG: `bo_xuong/_dong_khop.py` đang sửa vòng 2 (bản hiện có hàm mới `q_gap(…, toi, goc_tuyet_doi, lech)`) —
lõi CHƯA chép `q_gap`; nếu DONG cần ở lõi thì gửi yêu cầu mới.

## MAT (`mat_gui_loi.md`)
| # | yêu cầu | kết quả | ở đâu |
|---|---|---|---|
| 1 | `NhomTrongSo` (CSR theo nhóm, tên) | ĐÃ LÀM, đúng trường + hàm của `xuong_mat::tam` (`rong`, `them`, `so_nhom`, `nhom`) + thêm `nhom_thu(g)`, `kiem(n_dinh)` (đỉnh mỗi nhóm tăng NGHIÊM NGẶT, < số đỉnh, độ dài khớp, hữu hạn) | `src/nhom_dinh.rs`, test `src/nhom_dinh_thu.rs` (gồm đúng ca `tam::thu::nhom_va_khop`) |
| 2 | `KhopRigify` (khớp rigify tổ hợp đỉnh theo tên) | ĐÃ LÀM: `them`, `tim` như MAT + `kiem(n_dinh)` | `src/nhom_dinh.rs` |
| 3 | `HoatAnh` kênh trọng số hình theo tên | TỪ CHỐI (KIEN_TRUC §6 "Không nhận": HoatAnh dùng chỉ số; tên lấy từ `NhanVat::hinh[i].ten`). Phương án: `ChuyenDong.hinh` đã theo tên; đổi qua `sang_hoat_anh`/`tu_hoat_anh` | — |

Việc tiếp cho MAT (chủ `xuong-mat`, không phải LOI): `tam.rs` đổi thành `pub use xuong_kieu::kieu::{KhopRigify, NhomTrongSo};`.
`xuong-nguon/src/kieu_mat.rs` cũng có bản tạm cùng tên — NGUON nên đổi sang `pub use` lõi (để MAT và NGUON dùng CHUNG một kiểu,
hiện là hai kiểu khác nhau dù cùng trường).

## Từ ghi chú người kiểm (`bao_cao/loi_nguon.md` §7, biên bản LOI-1.x/2.5/3.4)
| việc | kết quả |
|---|---|
| test `#[ignore] do_vi_tri_800` (LOI-1.3) | `khung::thu::do_vi_tri_800` — release: 43,3 ns/lần (≤ 1 µs) |
| `ke_dinh` vét cạn trên người giả (LOI-2.5) | `ke::thu::vet_can_nguoi_gia` (300 đỉnh + 3 tam suy biến + 2 đỉnh lẻ, 100 %) |
| `KhopDinh.vi_tri` trên `nhan_vat_gia` (LOI-1.8) | `khop_dinh::thu::vi_tri_tren_nguoi_gia` (≤ 1e-6, cả lưới nghỉ và lưới LBS) |
| `tests/vang_fk.rs` > 200 dòng; in "BỎ QUA" (LOI-3.4) | tách `tests/chung/mod.rs` (`nap_loi` in "BỎ QUA", dựng NhanVat/ChuyenDong từ `vao.*`); mọi test vàng nay in "BỎ QUA" |
| doc `Da::cat_k(0)` | ghi rõ: k = 0 = KHÔNG cắt, chỉ sắp ổn định + chuẩn hoá, phần cắt 0 |
| `truc_ban_le_tu_nhien` thiếu `toi` | `truc_ban_le_toi` (xem DONG ở trên); hàm cũ giữ nguyên hành vi, gọi sang hàm mới với `None` |
| LOI-3.5 `cargo doc` 21 cảnh báo | 0 cảnh báo của crate; 3 doc-test (khung, FK, LBS) ở `kieu.rs`; `examples/vi_du.rs` |

## Cần phiên điều phối quyết
1. `NhomTrongSo`/`KhopRigify` hiện có BA bản (lõi, `xuong-mat::tam`, `xuong-nguon::kieu_mat`): giao MAT và NGUON đổi sang `pub use` lõi.
2. Có chép `q_gap` (vòng 2 `_dong_khop.py`) vào lõi khi nhóm Python chốt không? Lõi đã bám luật trục theo `sua_vai_truc.md`.
3. Ghi `vrm(&str)` / `vrm_xuong(TenVrm)` / `vrm_cua(i)` vào 01 §3 và sửa câu tiêu chí LOI-1.2 (2 tầng ngưỡng) — file kế hoạch, không thuộc LOI.
