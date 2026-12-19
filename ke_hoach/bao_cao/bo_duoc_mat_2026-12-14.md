# Bỏ được miền Mặt: danh sách chờ duyệt (2026-12-14)

**Chưa xoá, chưa sửa, chưa dời file nào. Không chạy cargo.** Đây chỉ là danh sách chờ người dùng duyệt.
Phạm vi: 8 crate `xuong-mat*` dưới `D:\single-person-v4\xuong\crates\` (src, tests, examples; bỏ `target`).

## Tổng quan

- Tổng file `.rs` của 8 crate: **318 file, 38 057 dòng** (đếm bằng `(Get-Content f).Count`).
- Bỏ được, **chắc chắn: 630 dòng** (5 file, mục A1-A5).
- Bỏ được, **cần hỏi: 443 dòng** (1 file mồ côi có ghi chú "hỏi trước", 6 hàm/hằng `pub` không ai gọi, 1 file test tạm đã tắt).
- Tổng bỏ được: 1 073 dòng, khoảng 2,8% tổng dòng.

## Cách kiểm

1. Mồ côi: so mọi `src\*.rs` (trừ `lib.rs`) với `mod <tên>` hoặc `#[path]` trong cùng crate.
2. `pub` không gọi: lấy 1 221 khai báo `pub fn/const/static/struct/enum/type/trait`, đếm tên `\b<tên>\b` trong toàn bộ `crates\`. Tên chỉ có 1 lần (chính định nghĩa) là không ai gọi. Đếm theo tên nên bảo thủ: tên trùng ở chỗ khác sẽ không bị bắt.
3. `allow(dead_code)`: quét 39 file có allow trong 8 crate, kiểm từng tên hàm được định nghĩa trong các file đó.
4. File tạm: tìm tên `_cu`, `_tam`, `.truoc_`, `.bak`, `.orig`, `.cho`, `tmp`, `_bo`.
5. Test trùng: so thân hàm `#[test]` đã chuẩn hoá (từ 5 dòng trở lên).

## A. File mồ côi (không được `mod` ở đâu)

| # | File (dưới `xuong-mat-vung\src\`) | Dòng | Bằng chứng | Nhóm | Rủi ro nếu bỏ |
|---|---|---|---|---|---|
| A1 | `ham_luoi_lui.rs` | 90 | Không có `mod`. Chỉ nhắc trong `mat.md` và biên bản MAT-5.6/5.7 | chắc | Không ảnh hưởng build |
| A2 | `moi_cai.rs` | 202 | Không có `mod`. `lib.rs:9`, `moi.rs:5,122` ghi "ngừng dùng 2026-12-11" | chắc | Không ảnh hưởng build |
| A3 | `moi_cai_sua.rs` | 125 | Không có `mod`. Chỉ `use` `moi_cai` (cũng mồ côi) | chắc | Phải bỏ cùng A2 |
| A4 | `moi_ep.rs` | 135 | Không có `mod`. `lib.rs:9` ghi ngừng dùng | chắc | Không ảnh hưởng build |
| A5 | `moi_ep_cot.rs` | 78 | Không có `mod`. Chỉ nhắc trong chú thích `go_cai_khep.rs:20` | chắc | Bỏ cùng A4 |
| A6 | `moi_tach.rs` | 77 | Không có `mod`. `kiem\bien_ban\MAT-5.6.toml` (quanh dòng 440) ghi "hỏi người dùng rồi mới xoá" | **cần hỏi** | Không ảnh hưởng build |

- Ngoài 6 file này, không có file `src` nào khác mồ côi.
- Không nhầm với `moi_ep_cat.rs`: tên gần giống nhưng **đang dùng** (`lib.rs:64`). Không đưa vào danh sách.
- Các tên trong A1-A6 vẫn còn trong biên bản MAT-5.6/5.7 dưới dạng chữ. Đây không phải lỗi.

## B. Hàm/hằng/struct `pub` không có nơi gọi

Không bị compiler báo, vì `pub` trong thư viện không gây cảnh báo `dead_code` và không có `allow` nào trong `src\` để che.

| # | Mục | Dòng | Bằng chứng | Nhóm | Rủi ro nếu bỏ |
|---|---|---|---|---|---|
| B1 | `xuong-mat\src\bien_do.rs` 50-51, hằng `TU_XUYEN_TOI_DA` | 2 | Tên chỉ có 1 lần trong `crates\` | cần hỏi | Hằng nhỏ, gần như không rủi ro |
| B2 | `xuong-mat\src\doi_xung.rs` 72-78, hàm `lech_cap` | 7 | Tên chỉ có 1 lần | cần hỏi | Có thể là API dự kiến |
| B3 | `xuong-mat-vung\src\chung.rs` 49-94, hàm `dung_mac_dinh` | 46 | Tên chỉ có 1 lần | cần hỏi | Hàm lớn nhất nhóm B. Có thể là API dự kiến |
| B4 | `xuong-mat-tach\src\tach.rs` 13-26, hằng `GHI_CHU_LOI` | 14 | Tên chỉ có 1 lần | cần hỏi | Chuỗi chú thích, không rủi ro |
| B5 | `xuong-mat-xuong\src\kieu.rs` 8-9, hằng `SO_ANH_HUONG_TOI_DA` | 2 | Tên chỉ có 1 lần | cần hỏi | Hằng nhỏ |
| B6 | `xuong-mat-xuong\src\kieu.rs` 92-97, struct `BoXuongMat` | 6 | Tên chỉ có 1 lần | cần hỏi | Có thể là kiểu dự kiến |

- Tổng nhóm B: 77 dòng, tất cả đều cần người dùng xác nhận vì là API công khai.
- Chưa quét: `kiem\`, `ke_hoach\` và các chỗ ngoài `crates\`. Một hàm có thể được dùng từ đó.
- Ba tên `phan_theo`, `sua_cai`, `truong_khep` cũng chỉ có 1 lần. Chúng nằm trong file mồ côi nên đã tính ở mục A.

## C. `#[allow(dead_code)]` có che code chết thật không

- 39 file trong 8 crate có `allow(dead_code)`. Không có `allow` nào trong `src\` của 8 crate; chúng chỉ nằm trong `tests\` và `examples\`.
- Có 27 tên hàm chỉ xuất hiện 1 lần (chính định nghĩa) trong các file có allow. Đã kiểm: **cả 27 đều là `#[test]`** (harness gọi, không ai gọi trực tiếp). Không phải code chết.
- Các allow còn lại là `#![allow(dead_code)]` trong module dùng chung của test (`tests\*\mod.rs`, `do_cat`, `do_mat`...). Lý do ghi rõ trong chú thích: "mỗi test chỉ dùng một phần".
- Kết luận: `allow(dead_code)` **không che code chết thật** trong 8 crate. Không đưa mục nào vào danh sách bỏ.

## D. File tạm và file cũ

- `xuong-mat-vung\tests\_kiem20_tam.rs`: **289 dòng**, cần hỏi. Đầu file có `#![cfg(any())]` nên toàn bộ nội dung bị tắt. Dòng đầu ghi "chờ người dùng cho phép xoá". Không file nào khác tham chiếu tới nó (đã grep `crates\`). Cargo vẫn coi nó là một test target rỗng, nên tốn một chút thời gian biên dịch.
- Không có file `*_cu*`, `*.bak`, `*.orig`, `*.truoc_*`, `*.cho` trong 8 crate.
- Các file tên `*_thu*` (ví dụ `xuong-mat-xuong\src\b1_thu.rs`, `xuong-mat-hinh\src\khep_lan_thu.rs`) có tên "thử" nhưng đều được `mod` nạp. **Giữ**, không đưa vào danh sách.

## E. Test trùng nhau

- Chỉ tìm thấy 2 cặp thân hàm `#[test]` giống hệt nhau (từ 5 dòng trở lên):
  - `xuong-mat-vung\tests\ham_that.rs:122` và `_kiem20_tam.rs:125`
  - `xuong-mat-vung\tests\ham_that.rs:230` và `_kiem20_tam.rs:233`
- Cả hai cặp đều nằm trong file tạm D. Không phát hiện cặp trùng nào khác. Phép so này chỉ bắt bản chép y hệt, không bắt bản sửa nhẹ.
- Cổng và mục trùng trong `kiem\cong\mat.toml`: xem `ke_hoach\bao_cao\mat_de_xuat_bo_trung.md`. Không lặp lại ở đây.

## Tổng hợp

| Nhóm | Mục | Dòng |
|---|---|---|
| Chắc chắn | A1-A5 | 630 |
| Cần hỏi | A6 (77) + B1-B6 (77) + D (289) | 443 |
| **Tổng bỏ được** | | **1 073** |
| Tổng `.rs` của 8 crate (src, tests, examples) | 318 file | **38 057** |

Đối chiếu: nhóm A (6 file, 707 dòng) khớp với `mat_de_xuat_xoa.md`. Phần mới ở đây là mục B (pub không gọi) và mục D (`_kiem20_tam.rs`).

## 3 mục lớn nhất

1. `xuong-mat-vung\tests\_kiem20_tam.rs`: 289 dòng, cần hỏi (đã tắt bằng `cfg(any())`).
2. `xuong-mat-vung\src\moi_cai.rs`: 202 dòng, chắc chắn (mồ côi).
3. `xuong-mat-vung\src\moi_ep.rs`: 135 dòng, chắc chắn (mồ côi).

## Việc tiếp theo

- Người dùng duyệt từng mục. Chỉ khi có lệnh rõ ràng mới xoá, và xoá theo cách có thể khôi phục.
- Bước còn lại nếu muốn chắc hơn: quét `kiem\` và các thư mục ngoài `crates\` để xác nhận không ai dùng các tên ở mục B.
- Danh sách này chỉ là đề xuất. Chưa xoá gì.
