# Bỏ code thừa "chắc" — miền Lõi–nguồn (2026-12-14)

Duyệt: người dùng "Đồng ý xoá A–E". Phạm vi: nhóm C và phần còn lại nhóm D của xuong-nguon, chỉ mục "chắc" (giao của bảng tổng và bo_duoc_loi).
Sao lưu bản gốc: `bo_sao_luu_2026-12-14/loi/crates/xuong-nguon/src/` (doi_truc.rs 4759 B, tu_the_ncm_vang.rs 5263 B; khớp kích thước).

## Đã bỏ
| file:dòng | mục | dòng bỏ |
|---|---|---|
| crates/xuong-nguon/src/doi_truc.rs:37 | `huong_nguoc_d` (nhóm C) | 3 |
| crates/xuong-nguon/src/doi_truc.rs:63 | `huong_nguoc` (nhóm C) | 3 |
| crates/xuong-nguon/src/tu_the_ncm_vang.rs:13 | `phang` lặp, dùng `crate::khung_luat::vang::phang` (+1 dòng import) | 3 net (4 bỏ, +1 import) |

Tổng ròng: 253 -> 244 dòng = bỏ 9 dòng (doi_truc 142->136; tu_the_ncm_vang 111->108).

## Giữ lại + lý do
- `dvec3` lặp ở tu_the_ncm_vang.rs:17: KHÔNG gộp. Bản đó nhận `&[f64]`, bản `pub(crate)` nhận `(&Vang, &str)` — khác chữ ký và logic, bo_duoc_loi ghi "thân giống hệt" là sai.
- `ma_tran_d`, `quat_d`, cụm đổi trục ngược, `nap_vang`, `i32s`..., `u32s`, `kiem_chot.py`: "cần hỏi", không đụng.
- `goc_du_an` ×4: đã bỏ đợt trước, không làm lại.

## Kiểm
- cargo check -p xuong-nguon --all-targets: sạch. clippy -D warnings: sạch.
- XUONG_VANG_BAT_BUOC=1 cargo test -p xuong-nguon: 94 passed, 0 failed, 4 ignored (không đổi).
- cổng --mien loi: 22/22 ĐẠT. --mien nguon: 22/22 ĐẠT.
