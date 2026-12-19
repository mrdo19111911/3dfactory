# Danh sách BỎ ĐƯỢC (chỉ liệt kê, chưa xoá gì) — 7 crate xuất/kiểm

Ngày: 2026-12-14. Phạm vi: `crates\xuong-glb`, `xuong-xuat`, `xuong-vrm`, `xuong-kiem-vrm`, `xuong-xuat-web`, `xuong-kiem`, `xuong-cli` (chỉ `src`, `tests`; không có `examples`/`benches` trong 7 crate này). Không git. Chỉ đọc; không chạy cargo, không chạy cổng; không sửa file nào trong dự án.

Cách kiểm:
- Đếm định danh (Python, `re.findall(r'\w+')`) trên mọi `.rs` trong `crates\` và `kiem\cong\*.toml` (bỏ `.bak`).
- Với mỗi test file, kiểm tên có xuất hiện dạng `--test <tên>` (hoặc `--lib -- <lọc>`, hoặc `-p <crate>` không lọc) trong `kiem\cong\*.toml` hay không.
- Grep xác nhận từng mục (`grep -rn --include=*.rs -E '\bTEN\b' crates`).

Lưu ý giới hạn: đếm theo tên có thể bỏ sót code chết trùng tên với hàm khác (sai âm). Kết luận "không ai gọi" chỉ dựa trên tên, không phân tích kiểu.

## Kết quả tổng quát
- Hàm không phải test (định nghĩa `fn` trong `src`, 809 định nghĩa kể cả test): **không có hàm nào chỉ được định nghĩa mà không được dùng**. Các hàm chỉ xuất hiện 2 lần đều được gọi trong cùng file (đã kiểm tay ~60 mục).
- Không có file `*_cu.rs`, `*.cho`, `*.bak`, `*_old*`, `*_tam*`, `*copy*` trong 7 crate.
- `#[allow(dead_code)]` trong `src`: không có. Trong thư mục test (che code chết): chỉ `xoay_z` là code chết thật.
- Không có test trùng nguyên file: độ trùng dòng (Jaccard) giữa các cặp test file trong cùng crate đều dưới 0,25.

## Danh sách mục

### A. Code chết (rủi ro THẤP)

1. `crates\xuong-glb\tests\chung_doc\mod.rs:175-177` — hàm `pub fn xoay_z` — **3 dòng**.
   - Bằng chứng: `grep -rn -E '\bxoay_z\b' crates` chỉ ra 1 dòng (định nghĩa). Không có cổng nào gọi.
   - Được che bởi `#![allow(dead_code)]` ở `chung_doc/mod.rs:3`.
   - Rủi ro: thấp.

2. `#![allow(dead_code)]` thừa ở helper test (chỉ là dọn, 0 dòng) — rủi ro thấp:
   - `crates\xuong-glb\tests\chung_doc\anh.rs:2`: đã kiểm, 4 mục pub đều được dùng → allow không cần.
   - `crates\xuong-glb\tests\chung_doc\vl.rs:4`: `CS_A2`, `CS_C` dùng nội bộ (vl.rs:33-34) → allow không cần.
   - `crates\xuong-xuat\tests\xuat_b_chung\mod.rs:3`: `duong_glb`, `tam_tu_vang` dùng nội bộ → allow không cần.
   - `crates\xuong-vrm\tests\chung_t\mod.rs:4`: `goc_doan` dùng nội bộ (mod.rs:58) → allow không cần.
   - `crates\xuong-cli\tests\tac_gia_chung\mod.rs:2`: mọi mục pub đều được dùng → allow không cần.
   - (Đã loại khỏi danh sách vì không phải code chết: `CS_A2`, `CS_C`, `duong_glb`, `tam_tu_vang`, `goc_doan`.)

### B. Bản lặp (rủi ro THẤP đến TRUNG — cần gộp vào helper chung, không chỉ xoá)

Số dòng là dòng không trống của đoạn trùng; mỗi cặp bỏ một bản.

3. `crates\xuong-xuat\tests\cay_nut.rs:10-31` ↔ `crates\xuong-xuat\tests\hoat_anh.rs:13-34` — mảng `CA` 11 tên giống hệt — **21 dòng**. Rủi ro thấp.
4. `crates\xuong-kiem-vrm\tests\qt_meta.rs:117-139` ↔ `crates\xuong-kiem-vrm\tests\qt_bieu_cam.rs:124-145` — **18 dòng**. Rủi ro trung (cần xem đây có phải cùng logic kiểm không).
5. `crates\xuong-kiem-vrm\tests\qt_bieu_cam.rs:14-23` ↔ `qt_meta.rs:19-28` — **9 dòng**. Rủi ro thấp.
6. `crates\xuong-xuat\tests\hoat_anh.rs:14-25` ↔ `crates\xuong-xuat\tests\xuat_b_chung\mod.rs:13-24` — **12 dòng**. Rủi ro thấp.
7. `crates\xuong-xuat\tests\hoat_anh.rs:41-53` ↔ `xuat_b_chung\mod.rs:92-104` — **13 dòng**. Rủi ro thấp.
8. `crates\xuong-xuat-web\src\bo_web.rs:93-107` ↔ `crates\xuong-xuat\src\bo_glb.rs:70-84` (khác crate, khối dựng `ThongKeXuat`) — **15 dòng**. Rủi ro trung (đụng API giữa crate).
9. Ghi chú, không tính vào tổng: `crates\xuong-cli\tests\ho_tro_9_1\mod.rs:2-13, 18-28` trùng `tests\tac_gia_chung\mod.rs:3-14, 19-30` (21 dòng). Bên `tac_gia_chung` đã nằm trong mục 13.

### C. Test file không cổng nào gọi (rủi ro TRUNG — cần người duyệt)

Bằng chứng: tên file không có trong `--test <tên>` của bất kỳ `kiem\cong\*.toml` nào; không có tên nào trong `kiem\` và `ke_hoach\` (grep rỗng). Crate không chạy `cargo test -p <crate>` không lọc (trừ `xuong-kiem`, không ảnh hưởng ở đây).

| # | Đường dẫn | Số dòng |
|---|---|---|
| 10 | `crates\xuong-glb\tests\doc_quan_ao.rs` | 59 |
| 11 | `crates\xuong-xuat\tests\cat_da_do.rs` (có `#[ignore]`) | 109 |
| 12 | `crates\xuong-vrm\tests\cat_xuong.rs` | 120 |
| 13 | `crates\xuong-vrm\tests\chan_xuong_phu.rs` | 54 |
| 14 | `crates\xuong-vrm\tests\ghi_tep_vrm.rs` | 50 |
| 15 | `crates\xuong-xuat-web\tests\rut_nguoi_that.rs` | 146 |
| 16 | `crates\xuong-cli\tests\tac_gia_khung_rs.rs` | 137 |
| 17 | `crates\xuong-cli\tests\tac_gia_xuat.rs` | 149 |
| 18 | `crates\xuong-cli\tests\tac_gia_chung\mod.rs` (helper, chỉ 2 file ở 16-17 dùng) | 37 |

Tổng nhóm C: **861 dòng**.
Lưu ý: `chung_t\ghi_phu.rs` và `chung_t\mod.rs` vẫn được cổng khác dùng (`chan_xuong_phu`/`ghi_tep_vrm` chỉ là hai file ngoài cổng, nhưng `chung_t` vẫn còn người dùng), nên không đưa vào.

### D. Test trong `src` không cổng nào chạy (rủi ro TRUNG)

Không phải code chết — là test đơn vị không được cổng gọi. Bằng chứng: `gd.toml` chỉ chạy `--test kiem_gd_9_1`, `--test kiem_gd_9_2` của xuong-cli, không có `--lib` cho xuong-cli; `kiem.toml` chỉ lọc `--lib -- dap_an:: chup:: do_hn:: bien_ban:: doi_chieu:: lenh::` cho xuong-kiem (không có `bang`, `cong`, `cong_phu`, `sha256`). Các crate khác (glb, xuat, vrm, kiem-vrm, xuat-web) đều có cổng `--lib` đầy đủ hoặc lọc bao phủ.

Gợi ý: nếu muốn giữ, đưa vào cổng thay vì bỏ.

| # | File | Số test | Dòng (tổng khối test) |
|---|---|---|---|
| 19 | `crates\xuong-cli\src\cua_so.rs` (dòng 127,133,144,156,165) | 5 | 39 |
| 20 | `crates\xuong-cli\src\kho.rs` (78,97,110) | 3 | 38 |
| 21 | `crates\xuong-cli\src\khung_rs.rs` (167,178) | 2 | 18 |
| 22 | `crates\xuong-cli\src\lenh_kiem.rs` (47,65) | 2 | 22 |
| 23 | `crates\xuong-cli\src\lenh_luong.rs` (119) | 1 | 12 |
| 24 | `crates\xuong-cli\src\lenh_xuat.rs` (99,110) | 2 | 39 |
| 25 | `crates\xuong-cli\src\thu_chay.rs` (38,52,68,86,101,112) | 6 | 86 |
| 26 | `crates\xuong-cli\src\thu_doi_so.rs` (21,29,41,51,69,76,89,112,123) | 9 | 101 |
| 27 | `crates\xuong-cli\src\thu_luong.rs` (67,73,94,102,111,128) | 6 | 81 |
| 28 | `crates\xuong-cli\src\xem.rs` (83,106,118,130) | 4 | 54 |
| 29 | `crates\xuong-kiem\src\bang.rs:95` | 1 | 16 |
| 30 | `crates\xuong-kiem\src\cong.rs:176` | 1 | 9 |
| 31 | `crates\xuong-kiem\src\cong_phu.rs:48` | 1 | 10 |
| 32 | `crates\xuong-kiem\src\sha256_thu.rs` (5,17,36,44) | 4 | 56 |

Tổng nhóm D: **581 dòng** (47 test; xuong-cli 490, xuong-kiem 91).

### E. Ngoài phạm vi (ghi nhận, không tính vào tổng)
- `crates\xuong-kiem\b.bmp` và `crates\xuong-kiem\ra.bmp` nằm ở gốc crate, không thuộc `src`/`tests`. Không thấy test nào ghi trực tiếp vào gốc crate (`chup_thu.rs` ghi vào thư mục tạm). Đây có thể là rác đầu ra cũ; cần người dùng xác nhận trước khi xoá.
- `kiem\cong\` có nhiều file `*.toml.*.bak` (mat, vai, ...). Không thuộc 7 crate, không đếm.

## Tổng kết tỉ lệ (đếm bằng Python)

- Tổng dòng hiện tại của 7 crate (mọi `.rs` trong các crate này, 208 file): **23.531 dòng**.
- Bỏ được, mức thấp (A + B, không tính ghi chú mục 9): 3 + 88 = **91 dòng** (0,39%).
  - A: 3 dòng (`xoay_z`).
  - B: 21 + 9 + 18 + 12 + 13 + 15 = 88 dòng (mục 3, 4, 5, 6, 7, 8 — gồm cả mục 4 mức trung, cần kiểm trước).
- Bỏ được, mức trung (C + D): 861 + 581 = **1.442 dòng** (6,13%).
- **Tổng bỏ được (A+B+C+D): 1.533 dòng ≈ 6,5%** của 23.531 dòng.

Lưu ý khi duyệt: nhóm C và D là test không được cổng nào chạy. Bỏ chúng giảm độ phủ kiểm; theo nguyên tắc "không code thắng code đơn giản" có thể bỏ, nhưng nên hỏi người dùng trước. Nhóm B cần gộp vào helper (`xuat_b_chung`, `cay_nut`/`hoat_anh` dùng chung một mảng `CA`), không chỉ xoá.

## Việc chưa làm
- Chưa xoá, chưa sửa file nào. Chờ người dùng duyệt từng nhóm A-D.
- Chưa chạy cargo để xác nhận biên dịch sau khi bỏ — cần làm khi thực hiện.
