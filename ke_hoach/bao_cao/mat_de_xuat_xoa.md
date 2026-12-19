# Đề xuất xoá miền MẶT (2026-12-12)

**CHƯA xoá gì; cần người dùng duyệt từng dòng.** Danh sách này chỉ do khảo sát (Grep), không file nào bị sửa/xoá/di chuyển, không chạy cargo.

Phạm vi quét: `crates\xuong-mat*\` (src, tests, examples; bỏ `target`), `vang\mat\`, `vang_py\sinh_mat*.py`, `ke_hoach\bao_cao\mat*.md`, `ke_hoach\yeu_cau\mat_gui_*.md`. Tham chiếu ngoài phạm vi (`kiem\`, `ke_hoach\`) cũng được Grep.

Tóm tắt: nhóm A (xoá file) 6 mục, 39 334 byte (707 dòng). Nhóm B (gỡ mã chết) 0 mục (đợt 20 bỏ: `da_gan_rang_tren` nay có người gọi). Nhóm C (giữ lại) 18 mục.

## A. Xoá file (6 file, đều ở `D:\single-person-v4\xuong\crates\xuong-mat-vung\src\`)

Cách xác minh chung: duyệt MỌI `src\*.rs` của cả 8 crate `xuong-mat*`, tìm `mod <tên>` hoặc `#[path = "..<tên>.rs"]` trong src, tests, examples. Chỉ 6 file dưới đây không được nạp, đều thuộc `xuong-mat-vung`. `lib.rs` của crate này (dòng 9) và `moi.rs` (dòng 5, 122) ghi rõ "ngừng dùng 2026-12-11". Không file nào trong 6 file này được file đang nạp `use`. Chúng chỉ `use` từ các module còn sống, nên xoá không làm hỏng build.

| # | File | Byte | Dòng | Lý do | Bằng chứng | Chắc chắn | Hệ quả nếu xoá |
|---|---|---|---|---|---|---|---|
| 1 | `ham_luoi_lui.rs` | 4 841 | 90 | Mồ côi, không nạp. `mat.md` dòng 146 cũng ghi "`ham_luoi_lui.rs` mồ côi". | `lib.rs` không có `mod ham_luoi_lui`. Grep `ham_luoi_lui` trong `crates` (src, tests, Cargo.toml): chỉ tự nó. Ngoài crates: `ke_hoach\bao_cao\mat.md` (ghi chú) và `kiem\bien_ban\MAT-5.6.toml`, `MAT-5.7.toml` (nhắc bằng chữ). | chắc | Không ảnh hưởng build/test. Mất mã tham khảo lưỡi lùi (nhờ `go_cai_bam` ở file khác). |
| 2 | `moi_tach.rs` | 3 936 | 77 | Mã chết, không nối vào đâu. `MAT-5.6.toml` dòng 440 đã ghi "hỏi người dùng rồi mới xoá". | `lib.rs` không có `mod moi_tach`. Grep `moi_tach` trong `crates`: chỉ tự nó. Còn nhắc trong `MAT-5.6.toml:440` (ghi chú chờ xoá). | chắc | Không ảnh hưởng. Biên bản MAT-5.6 vẫn nhắc tên file, không sao. |
| 3 | `moi_cai.rs` | 11 026 | 202 | Tầng vành cài cũ, ngừng dùng 2026-12-11 (`lib.rs:9`, `moi.rs:5,122`). Lớp `go_cai*` đã thay. | Không có `mod moi_cai`. Chỉ được `moi_cai_sua.rs` (cũng chết) `use`. `ham_moi_that.rs:4` nhắc trong chú thích "đã bỏ cùng moi_cai". Nó dùng `moi_ep_cat` (còn sống) và `moi_ep_cot` (chết) nên xoá cùng nhóm. | chắc | Không ảnh hưởng build. Mất mã vành cài cũ, chỉ còn trong báo cáo. |
| 4 | `moi_cai_sua.rs` | 8 113 | 125 | Hình sửa vành cài, phụ thuộc `moi_cai`, ngừng dùng cùng đợt. | Không có `mod moi_cai_sua`. Chỉ nhắc trong chú thích (`moi.rs:5,122`, `lib.rs:9`). | chắc | Như trên. Phải xoá cùng #3 (nó `use crate::moi_cai`). |
| 5 | `moi_ep.rs` | 7 753 | 135 | Khép dọc theo cột cũ, ngừng dùng (`lib.rs:9`). `go_cai_khep.rs:5` ghi "moi_ep (2026-12-11): lưới nghỉ hết cặp cắt sẵn". | Không có `mod moi_ep`. Grep `moi_ep\b` ngoài chú thích: không có. `moi_ep_cat` thì CÒN SỐNG (xem nhóm C). | chắc | Không ảnh hưởng. |
| 6 | `moi_ep_cot.rs` | 3 665 | 78 | Bảng cột dọc của `moi_ep`, chỉ `moi_ep`, `moi_cai` (đều chết) `use`. | Không có `mod moi_ep_cot`. `go_cai_khep.rs:20` chỉ nhắc trong chú thích ("như moi_ep_cot"). | chắc | Không ảnh hưởng. Xoá cùng #3, #5. |

Tổng nhóm A: 39 334 byte = 38,4 KiB.

Gợi ý: sau khi xoá, sửa chú thích trong `lib.rs:9` và `moi.rs:5,122` nếu muốn (không bắt buộc; tuỳ người dùng).
Lưu ý khi xoá: `moi_ep.rs`, `moi_cai.rs`, `moi_cai_sua.rs`, `moi_ep_cot.rs` được ghi tên trong biên bản `kiem\bien_ban\MAT-5.6.toml` (dòng 368 và các dòng khác, chỉ là chữ), nên tên còn trong tài liệu nhưng file không còn.

## B. Gỡ mã chết trong file (không xoá file)

Không còn mục nào (cập nhật 2026-12-13, đợt 20). Mục cũ "gỡ `R_DA_RANG` + `da_gan_rang_tren` trong `ham_nhap.rs`" ĐÃ BỎ khỏi đề xuất: hai thứ này KHÔNG còn là mã chết, vì `ham_da_cham.rs::sua_da` (file mới, nối vào `ham.rs::dung_ham`) gọi `da_gan_rang_tren` để lấy phần giảm trọng số da cho hình sửa jawLeft/Right. Giữ lại (xem nhóm C, mục 18).

## C. Giữ lại (đã xét, còn dùng)

| # | Mục | Byte | Lý do giữ |
|---|---|---|---|
| 1 | `vang\mat\nguoi_k8_cuoi.glb` | 3 208 816 | Đang dùng cho KIEM-3.1: `kiem\bien_ban\KIEM-3.1.toml`, `kiem\chup_mat_cuoi*.py`, `kiem\anh_moi\KICH_BAN_MAT_CUOI.md`, `mat.md`, `xuat_kiem.md` tham chiếu. |
| 2 | `vang\mat\vang_mat.npz` | 16 909 260 | Nạp bởi nhiều test: `xuong-mat\tests\{chung,doi_xung_that,kha_nang_that,vang_mat}`, `xuong-mat-khop\tests\nuong_that.rs`, `xuong-mat-vung\tests\nap_moi`, `xuong-mat-xuong\tests\{chung,duong_that,nap_mat}`. |
| 3 | `vang\mat\vat_lieu_mat.npz` | 1 087 787 | `xuong-mat-tach\tests\tach_vat_lieu.rs`, `MAT-3.1.toml`, `mat_gui_nguon.md`. |
| 4 | `vang\mat\KHOA_VAT_LIEU.md` | 4 925 | Tài liệu khoá cho `vat_lieu_mat.npz` (theo yêu cầu). |
| 5 | `vang_py\sinh_mat.py` | 9 424 | Sinh `vang_mat.npz` (MAT-0.3, `kiem\cong\mat.toml`, `04_mat.md`). |
| 6 | `vang_py\sinh_mat_vat_lieu.py` | 8 470 | Sinh `vat_lieu_mat.npz`, được `KHOA_VAT_LIEU.md` dẫn. |
| 7 | `crates\xuong-mat-vung\src\moi_ep_cat.rs` | 8 002 | Còn sống: `lib.rs:64` nạp; `go_cai_bam.rs`, `mi_cat.rs` và test `do_cat` dùng `cat_canh`. Tên giống nhóm A nhưng KHÔNG xoá. |
| 8 | `crates\xuong-mat\examples\do_mat.rs` | 5 722 | Cổng MAT-10.1, được `mat.md` nhắc. |
| 9 | `crates\xuong-mat-khop\examples\mat_cuoi_glb\` (glb.rs, khop.rs, main.rs) | 21 211 | Sinh `nguoi_k8_cuoi.glb`, cần cho KIEM-3.1. |
| 10 | `ke_hoach\bao_cao\mat.md` | 149 605 | Báo cáo chính của miền, còn cập nhật 2026-12-12 16:54. |
| 11 | `ke_hoach\bao_cao\mat_cau_hoi.md` | 21 986 | `ke_hoach\CAU_HOI.md:64` dẫn làm "nguồn đầy đủ" cho câu hỏi MAT-A... chờ người dùng quyết. |
| 12 | `ke_hoach\bao_cao\mat_san_7_2.md` | 18 616 | Bảng sàn biên độ MAT-7.2, được `04_mat.md`, `MAT-7.2.toml`, `codex_tu_van.md` tham chiếu. Tiêu đề ghi "chờ kiểm độc lập" nhưng MAT-7.2 đã có biên bản; chưa lỗi thời hoàn toàn. |
| 13 | `ke_hoach\bao_cao\mat_dot19_moi_mi.md` | 5 253 | Báo cáo đợt 19 mới nhất (2026-12-12), `mat.md` dẫn. |
| 14 | `ke_hoach\yeu_cau\mat_gui_loi.md` (1 763), `mat_gui_nguon.md` (2 920), `mat_gui_xem.md` (1 745) | 6 428 | Yêu cầu giao tiếp liên miền (MAT gửi LOI/NGUON/XEM), được `mat.md:622` dẫn. Chưa thấy dấu hiệu đã xong và lỗi thời, không đề xuất xoá. |
| 15 | Toàn bộ các file `.rs` còn lại của 8 crate `xuong-mat*` | | Đều được `mod` nạp (kiểm bằng script Grep: ngoài 6 file nhóm A, 0 file src không nạp). |
| 16 | Tên `_cu_*`, `*_cu.*`, `*.bak`, `*.orig` | | Quét trong `crates\xuong-mat*` (bỏ target): không có file nào. |
| 17 | Trùng lặp | | Không thấy file trùng nhau. Các cặp `*_thu.rs` là module stub/test nội bộ, không phải bản trùng. |
| 18 | `crates\xuong-mat-vung\src\ham_nhap.rs`: `R_DA_RANG` + `da_gan_rang_tren` | | Đợt 20: `ham_da_cham.rs::sua_da` gọi `da_gan_rang_tren` (jawLeft/Right), nên đang dùng; không gỡ. (Tệp mồ côi `ham_luoi_lui.rs` vẫn ở nhóm A mục 1.) |

Ghi chú về `vang\mat\`: thư mục này chỉ có 4 file (`KHOA_VAT_LIEU.md`, `nguoi_k8_cuoi.glb`, `vang_mat.npz`, `vat_lieu_mat.npz`), tất cả đều còn dùng. Không có bộ ảnh mặt cười A hay ảnh/GLB cũ để đề xuất xoá (ảnh nằm ở `kiem\anh_moi\`, ngoài phạm vi).
Báo cáo `mat_*.md`: không báo cáo nào lỗi thời hoàn toàn nên không đề xuất xoá.

## Tổng hợp

- Nhóm A: 6 mục, 39 334 byte (khoảng 38,4 KiB).
- Nhóm B: 0 mục (đợt 20: không còn đề xuất gỡ `da_gan_rang_tren`).
- Nhóm C: 18 mục giữ lại.
- Tổng dung lượng đề xuất xoá nguyên file: 39 334 byte (khoảng 38,4 KiB).
