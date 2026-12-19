# MAT: đề xuất bỏ chạy trùng ở cổng miền Mặt (2026-12-14)

Chỉ là đề xuất, chưa sửa gì (ngoài việc thêm `--release` ở `mat.toml`). Số giây lấy từ lượt day-du 11:05
(`kiem/ra_tong/20261214_110520/mien_mat.json`) và các chú thích đo trong `mat.toml`. Mọi số "tiết kiệm" là
ƯỚC LƯỢNG: số 11:05 phần lớn là debug và chạy khi máy bận; bản release nhanh hơn nhiều (6.3: 892 s lúc 11:05,
614 s đo sạch 14d; 10.1: 818,9 s đo 14b).

## 1. Chỗ bị chạy lặp

MAT-10.1 (`do_mat --chay-test --bat ham,phoi_hop`) gọi `chay_nhom` (bảng `bang_y_test`, `cong_mat_test.rs`):
mỗi crate một lệnh `cargo test --test ...` cho 15 ý Chinh + 3 ý Ham + 1 ý PhoiHop, rồi chạy thêm các test `#[ignore]` (TỒN).
Mỗi test binary đó đã có ở một cổng riêng:

| Binary (crate) | Cổng riêng (giây 11:05) | Số lần chạy | Trùng ước lượng |
|---|---|---|---|
| phoi_that (khop) | 6.3 (892) | 2 (6.3, 10.1) | ~600 s (release, 14d) |
| ham_that, ham_moi_that, ham_gian_that (vung) | 5.7 (376) | 2 | 100-376 s (debug 376; release chưa đo) |
| mat_that (vung) | 5.2 (308), 5.3 (187) | 3 | ~2 lần 100-180 s |
| vung_that (vung) | 5.1 (31), 5.4 (29), 5.5 (29) | 4 | ~3 x 25 s |
| moi_that / viseme_that / dong_phat_that | 5.6 (182) / 8.3 (201) / 8.4 (190) | 2 | ~180 / 200 / 190 s (debug) |
| sua_that, mi_xuyen_that, b1, nhin_theo_that | 6.2 (95), 5.2, 7.3 (35), 8.1 (32) | 2 | ~95, ~120, ~35, ~32 s (debug) |
| tron_that, nuong_that, nen_canh_that, luoi_that, khop_l3_that, doi_xung_that | 7.1, 7.2, 9.2, 5.8, 6.1, 1.4 | 2 | tổng ~60-80 s |
| `xuong-mat --lib` | 0.1 (1,6), 0.2 (32,7), 1.1-1.5, 7.4... | nhiều | vài giây (lọc theo tên khác nhau) |
| vang_mat | 0.3 (2,4), 1.2 (2,4) | 2 | ~2,4 s |

Tổng: nếu coi 10.1 là bản chạy lại toàn bộ test của 43 cổng kia thì gần như CẢ 10.1 là trùng (khoảng 800 s
release, trong đó phoi_that ~600 s); phần 10.1 thật sự riêng chỉ là đo cấu trúc/tốc độ trong tiến trình (vài giây)
và khối TỒN (`--ignored`, không có ở cổng nào, thời gian chưa tách được). Sau khi các cổng khác sang release,
phần debug-lặp ở các cổng nhỏ giảm mạnh; phoi_that và nhóm ham vẫn là món lớn nhất.

## 2. Loại "gom nội bộ một lệnh" (được phép, chạy đúng bấy nhiêu test) - CHƯA sửa toml

- N1. MAT-0.2: gộp 8 lệnh `cargo test -p X --offline --release --lib` thành một:
  `cargo test --offline --release --lib -p xuong-mat -p xuong-mat-hinh -p xuong-mat-xuong -p xuong-mat-vung -p xuong-mat-khop -p xuong-mat-tach -p xuong-mat-song -p xuong-mat-nep`
  Vẫn chạy đúng 8 binary lib. Tiết kiệm ước ~5-15 s (bớt 7 lần khởi động/khóa cargo, biên dịch song song). Đánh đổi: một crate hỏng
  biên dịch thì cả lệnh đỏ ngay (hiện cũng đỏ vì `&&`); log gộp một khối.
- N2. Không gộp được kiểu `--test X --lib -- loc` thành một lệnh: bộ lọc sau `--` áp cho cả binary test X, sẽ đổi test nào được chạy.
  Các cổng còn lại đã gom `--test a --test b` trong một lệnh. Kết luận: loại này chỉ đáng ~10 s, không phải đòn bẩy chính.

## 3. Loại "đổi cách chấm MAT-10.1" (cần người dùng quyết)

- D1. MAT-10.1 bỏ `--chay-test` (chỉ đo cấu trúc + tốc độ trong tiến trình, kết quả test thật lấy từ 43 cổng kia).
  Tiết kiệm ~800 s (cả cổng). Đánh đổi: 10.1 không còn tự chạy test thật; mất tính độc lập; ý Ham/PhoiHop/Chinh trong
  bảng 10.1 cần đọc từ kết quả cổng khác hoặc bỏ khỏi bảng.
- D2. Thêm cờ `do_mat --bo <nhóm|test>` (sửa mã example) để 10.1 chỉ chạy các ý CHƯA có cổng riêng
  (khối TỒN + ý Chinh nhỏ); phoi_that và ham_* bỏ khỏi 10.1. Tiết kiệm ~600 s (phoi) + 100-376 s (ham). Đánh đổi: 10.1 báo "đã đạt ở MAT-6.3/5.7"
  thay vì chạy lại; phải sửa `do_mat.rs`/`cong_mat_test.rs` và test của chúng.
- D3. Giữ 10.1 như cũ nhưng bỏ phoi_that khỏi 6.3 (6.3 chỉ chạy `--lib -- phoi`, chuyển phần test thật cho 10.1).
  Tiết kiệm ~600 s. Đánh đổi: vi phạm "mỗi mục 1 cổng tự chấm"; 6.3 xanh/đỏ phụ thuộc 10.1. Không khuyến nghị.
- D4. Chạy 10.1 song song với cổng khác (cùng lượt, không giảm tổng CPU, giảm thời gian chờ): cần sửa bộ chạy cổng. Không đổi cách chấm,
  nhưng tranh chấp `target/` và RAM.

Khuyến nghị: làm N1 ngay (không rủi ro), chờ số đo release mới rồi chọn D1 hoặc D2 (D2 giữ được tổng kiểm độc lập).
