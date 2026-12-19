# Tầng cổng (KIEM-4.2 — tách hai tầng)

Luật: một cổng vào tầng chậm (`tang = "cham"` trong `kiem/cong/<miền>.toml`) CHỈ khi thời gian đo được >= **10 s** (lý do THỜI GIAN, đo được; trượt hay không không liên quan). Cổng chưa có số đo ở lại tầng nhanh và bị báo khi `--khung`. Cổng đang trượt mà nhanh (< 10 s) ở lại tầng nhanh.

Nguồn số: `kiem/so_do_tang/tong_hop_2026-12-14g.json` (mỗi cổng một số + nguồn; tệp tên chữ lớn nhất khớp mẫu thắng). Mỗi cổng lấy số SẠCH (đo tuần tự từng cổng, <= 2 tiến trình cargo/rustc trước khi chạy): bản ghi đo gốc nằm ở `kiem/so_do_tang/do_lai_*.json` (mới nhất `do_lai_2026-12-14g.json`: KIEM-1.8, KIEM-1.4, KIEM-2.2, XEM-2.1, XEM-2.3 đo 3 lần ngay sau lượt `--tang day-du` 17:03 (2026-12-14), trung vị, KIEM-1.4/XEM-2.1/XEM-2.3 về tầng nhanh; trước đó `do_lai_2026-12-14f.json`: XẾP LẠI TẦNG THEO CÁCH A sau đổi release `opt-level "s" → 3` và dựng sẵn (2026-12-14): mỗi cổng 3 lần, trung vị; trước đó `do_lai_2026-12-14d.json`: MAT-6.3 + DA-2.10 + VAI-2.7 + VAI-3.2 đo máy rảnh 3 (2026-12-14), trần = `qua_gio_giay` của toml; trước đó `do_lai_2026-12-14c.json` (MAT-6.3 + DA-0.2 người kiểm), trước nữa `do_lai_2026-12-14b.json`, đo máy rảnh 2026-12-14, trần 1300 s, cổng có hạn toml dài hơn bị trình đo cắt ở 1800 s). Số bẩn (lúc bận, chỉ còn ở cổng tầng nhanh) KHÔNG đủ để chuyển tầng. `cong_tong.py --khung` kiểm cả hai chiều: cổng tầng chậm phải có dòng ở bảng dưới với giây >= 10 (số đo thật < 10 s là LỖI, phải về tầng nhanh; không có ngoại lệ bằng ghi chú) VÀ khớp ít nhất một bản ghi sạch trong `do_lai_*.json` (cùng miền + mục + ten, lệch <= 0,1 s hoặc cùng quá giờ; không khớp là LỖI TẦNG); cổng tầng nhanh có số đo >= 10 s là LỖI KHUNG; cổng chưa có số đo được BÁO. Cổng trượt vẫn xếp tầng theo thời gian đo (cột trạng thái ghi sự thật; tầng chậm KHÔNG giấu cổng trượt: cổng trượt nhanh nằm tầng nhanh).

Tầng nhanh: `python kiem/cong_tong.py` (trần 900 s tường ép ngay lúc chạy; chạy tuần tự từng miền, từng cổng; in tình trạng gần nhất của cổng tầng chậm). Tầng đầy đủ: `python kiem/cong_tong.py --tang day-du` (không trần giờ, mọi cổng phải đạt; chạy trước khi phát hành).

## Dựng sẵn (trước lượt chạy thật)

Cổng nhanh lần đầu sau khi mã đổi phải biên dịch, vượt ranh 10 s và bị báo LỖI TẦNG oan. Vì vậy TRƯỚC các cổng của lượt (`--tang nhanh` và `--tang day-du`; không áp cho `--khung`, `--tu-json`) `cong_tong.py` chạy bước DỰNG SẴN (`kiem/cong_tong_dung.py`): suy lệnh dựng từ `lenh` của từng cổng — `cargo test/bench ... -- ...` thành cùng lệnh + `--no-run` (bỏ phần sau `--`), `cargo run` thành `cargo build` cùng cờ, `cargo build/check/clippy` giữ nguyên, chuỗi `cmd /C "a && b"` tách theo `&&`, `python kiem/do/lay_do.py <crate> <test> ..` thành `cargo test --offline --release -p <crate> --test <test> --no-run`; các `cargo test` chỉ khác danh sách `--test` được gộp thành một lệnh; không `--workspace`, không `cargo clean`, giữ nguyên `-p`/`--offline`/`--release` của lệnh gốc. Mỗi lúc MỘT lệnh. Cổng mà lệnh hoặc script Python của nó có chữ `cargo` nhưng không suy được (hoặc cargo thiếu `-p`) KHÔNG được dựng sẵn và bị in ra (`không dựng sẵn được`), không đoán. Dựng lỗi (mã thoát khác 0) thì in `LỖI DỰNG SẴN`, lượt vẫn chạy tiếp, mã thoát cuối khác 0.

Thời gian dựng sẵn được ĐO, in `DO tong_dung_san_giay=<s>` (cùng `tong_dung_san_loi`, `tong_dung_san_khong_duoc`), ghi vào `tong.json` (`dung_san_giay`) và nằm TRONG đồng hồ tường của lượt: ĂN VÀO quỹ 900 s (tầng nhanh: dựng sẵn bị giết khi hết quỹ; các miền chỉ còn 900 s trừ giờ dựng sẵn; dựng sẵn + cổng vượt 900 s vẫn là TRƯỢT TRẦN). Ranh 10 s/cổng và trần 900 s KHÔNG đổi; ranh 10 s đo SAU dựng sẵn. Xem kế hoạch không chạy: `python kiem/cong_tong_dung.py [nhanh|day-du]`.

Lệnh dựng có `-p xuong-vrm` (bảng `CHO_PHEP` trong `cong_tong_dung.py`, lý do "chờ phép người dùng"; kể cả lệnh gộp nhiều `-p`) bị LOẠI khỏi danh sách chạy: in `BỊ LOẠI (không chạy)` + lệnh + lý do ở cả chế độ in kế hoạch lẫn lượt chạy thật, in `DO tong_dung_san_bi_loai=<số>` và ghi `dung_san_bi_loai` vào `tong.json`; không chạy bằng đường nào khác.

Trình đo số giây: `kiem/do_cong.py` (docstring đầu ghi cách gọi) ghi `do_lai_*.json` đúng dạng mà cổng tổng đòi (đủ gio_do, tran_giay = tổng hạn toml, tải trước/sau, sach) và lưu toàn bộ đầu ra lần trượt/lỗi/quá giờ. Luật đối chiếu bản ghi đo gốc (`cong_tong_do.loi_do_goc`): tệp `do_lai_YYYY-MM-DD[a-z]?.json` (tên khác mẫu = LỖI); bản ghi phải SẠCH (`sach` đúng `true` kiểu bool VÀ tiến trình trước/sau <= 2) và đủ trường (từ `do_lai_2026-12-14b`: gio_do + tran_giay; tệp cũ hơn là lịch sử đóng băng, không có hai trường đó và vì thiếu trần nên không làm bằng chứng quá giờ); chỉ xét TỆP MỚI NHẤT có bản ghi hợp lệ của cổng: trạng thái tong_hop phải bằng trạng thái XẤU NHẤT các lần đo trong tệp ấy, giây lệch <= 0,1 s; quá giờ chỉ có giá trị khi cùng trần `qua_gio_giay` hiện tại. Giới hạn còn lại: tự viết cả do_lai giả đủ trường vẫn lọt (không có chữ ký); chặn bằng lượt chạy thật: cổng tầng chậm chạy < 10 s (không phải quá giờ) ở lượt thật là LỖI TẦNG.

Ghi chú (2026-12-14, xếp lại tầng): giây đo SAU `opt-level 3` (`[profile.release]` của `xuong/Cargo.toml`) và SAU dựng sẵn; lệnh/ngưỡng/hạn cổng không đổi, chỉ dòng `tang` + chú thích số đo. Ranh 10 s và trần 900 s không đổi, không vùng đệm.

Tổng: 332 cổng nhanh (ước 878 s theo số đo, một phần là số bẩn cũ), 48 cổng chậm (2752 s).

| miền | tổng cổng | nhanh | chậm | giây nhanh (ước) | giây chậm | nhanh chưa có số |
|---|---|---|---|---|---|---|
| da | 44 | 38 | 6 | 81 | 331 | 0 |
| dong | 40 | 33 | 7 | 96 | 746 | 0 |
| gd | 27 | 22 | 5 | 94 | 130 | 0 |
| kiem | 19 | 19 | 0 | 64 | 0 | 0 |
| loi | 22 | 22 | 0 | 35 | 0 | 0 |
| mat | 44 | 37 | 7 | 86 | 332 | 0 |
| nguon | 22 | 22 | 0 | 54 | 0 | 0 |
| toc | 24 | 18 | 6 | 67 | 270 | 0 |
| vai | 25 | 18 | 7 | 56 | 618 | 0 |
| xem | 32 | 24 | 8 | 97 | 296 | 0 |
| xuat | 81 | 79 | 2 | 147 | 29 | 0 |

| ID | ten | miền | giây đo | trạng thái lần đo | ghi chú |
|---|---|---|---|---|---|
| DONG-7.2 |  | dong | 399.1 | đạt | SẠCH 2026-12-14b: do_lai_2026-12-14b.json, 1 lần, 0-0 tiến trình cargo/rustc, CPU nền 2-1% |
| VAI-3.3 |  | vai | 274.018 | đạt | SẠCH 2026-12-14b: do_lai_2026-12-14b.json, 1 lần, 0-0 tiến trình cargo/rustc, CPU nền 6-2% |
| DONG-4.4 |  | dong | 231.967 | đạt | SẠCH 2026-12-14b: do_lai_2026-12-14b.json, 1 lần, 0-0 tiến trình cargo/rustc, CPU nền 9-7% |
| MAT-10.1 |  | mat | 195.812 | đạt | SẠCH 2026-12-14f: do_lai_2026-12-14f.json, 3 lần (trung vị), 0-0 tiến trình cargo/rustc, CPU nền <= 25% theo bộ đếm hiệu năng trước mỗi lệnh (WMI trong do_cong ghi 1-85%, nhiễu) (sau opt-level 3 + dựng sẵn) |
| TOC-1.5 |  | toc | 98.8394 | đạt | SẠCH 2026-12-14b: do_lai_2026-12-14b.json, 1 lần, 0-0 tiến trình cargo/rustc, CPU nền 10-3% |
| DA-2.9 |  | da | 91.2764 | trượt | SẠCH 2026-12-14b: do_lai_2026-12-14b.json, 1 lần, 0-0 tiến trình cargo/rustc, CPU nền 4-8%; trượt THẬT 57/67 ô (biên bản miền Da ghi truot) |
| DA-4.2b |  | da | 88.8 | đạt | SẠCH 2026-12-14: 0-0 tiến trình cargo/rustc, CPU nền 9-12% |
| XEM-7.1 |  | xem | 79.6984 | đạt | SẠCH 2026-12-14b: do_lai_2026-12-14b.json, 1 lần, 0-0 tiến trình cargo/rustc, CPU nền 4-7% |
| VAI-2.3 |  | vai | 70.0425 | đạt | SẠCH 2026-12-14b: do_lai_2026-12-14b.json, 1 lần, 0-0 tiến trình cargo/rustc, CPU nền 2-1% |
| XEM-1.1 |  | xem | 69.9 | đạt | SẠCH 2026-12-14: 0-0 tiến trình cargo/rustc, CPU nền 2-4% |
| VAI-2.6 |  | vai | 66.1988 | trượt | SẠCH 2026-12-14b: do_lai_2026-12-14b.json, 1 lần, 0-0 tiến trình cargo/rustc, CPU nền 7-4% |
| TOC-3.1 |  | toc | 63 | đạt | SẠCH 2026-12-13: 0-0 tiến trình cargo/rustc, CPU nền 80-80% |
| VAI-3.5 |  | vai | 62.6046 | trượt | SẠCH 2026-12-14b: do_lai_2026-12-14b.json, 1 lần, 0-0 tiến trình cargo/rustc, CPU nền 2-2% |
| VAI-3.6 |  | vai | 62.3186 | trượt | SẠCH 2026-12-14b: do_lai_2026-12-14b.json, 1 lần, 0-0 tiến trình cargo/rustc, CPU nền 1-5% |
| TOC-3.7 |  | toc | 46.5612 | đạt | SẠCH 2026-12-14b: do_lai_2026-12-14b.json, 3 lần (trung vị), 0-0 tiến trình cargo/rustc, CPU nền 3-10% |
| DA-0.2 |  | da | 46.1395 | đạt | SẠCH 2026-12-14c: do_lai_2026-12-14c.json, 1 lần (người kiểm, 06:57), 2-2 tiến trình cargo/rustc, CPU nền None-2%; trước đó 47,9 s trượt (14b) — miền Da đã cập nhật mã băm nguồn |
| DA-0.3 |  | da | 46.1065 | đạt | SẠCH 2026-12-14b: do_lai_2026-12-14b.json, 3 lần (trung vị), 0-0 tiến trình cargo/rustc, CPU nền 4-9% |
| VAI-3.4 |  | vai | 44.2 | đạt | SẠCH 2026-12-13: 0-0 tiến trình cargo/rustc, CPU nền 90-83% |
| DA-0.3b |  | da | 43.4194 | đạt | SẠCH 2026-12-14b: do_lai_2026-12-14b.json, 3 lần (trung vị), 0-0 tiến trình cargo/rustc, CPU nền 1-10% |
| MAT-6.3 |  | mat | 42.3415 | đạt | SẠCH 2026-12-14f: do_lai_2026-12-14f.json, 3 lần (trung vị), 0-0 tiến trình cargo/rustc, CPU nền <= 25% theo bộ đếm hiệu năng trước mỗi lệnh (WMI trong do_cong ghi 0-23%, nhiễu) (sau opt-level 3 + dựng sẵn) |
| GD-7.6 |  | gd | 39 | đạt | SẠCH 2026-12-14: 0-0 tiến trình cargo/rustc, CPU nền 13-8% |
| VAI-1.8 |  | vai | 38.8146 | trượt | SẠCH 2026-12-14b: do_lai_2026-12-14b.json, 3 lần (trung vị), 0-0 tiến trình cargo/rustc, CPU nền 7-8% |
| MAT-5.7 |  | mat | 35.5174 | đạt | SẠCH 2026-12-14f: do_lai_2026-12-14f.json, 3 lần (trung vị), 0-0 tiến trình cargo/rustc, CPU nền <= 25% theo bộ đếm hiệu năng trước mỗi lệnh (WMI trong do_cong ghi 0-77%, nhiễu) (sau opt-level 3 + dựng sẵn) |
| XEM-4.2 |  | xem | 31.6959 | đạt | SẠCH 2026-12-14b: do_lai_2026-12-14b.json, 3 lần (trung vị), 0-0 tiến trình cargo/rustc, CPU nền 2-9% |
| TOC-1.4 |  | toc | 30.5 | đạt | SẠCH 2026-12-13: 0-0 tiến trình cargo/rustc, CPU nền 86-82% |
| DONG-4.5 |  | dong | 30.1 | đạt | SẠCH 2026-12-13: 0-0 tiến trình cargo/rustc, CPU nền 83-72% |
| XEM-7.2 |  | xem | 29.426 | đạt | SẠCH 2026-12-14b: do_lai_2026-12-14b.json, 3 lần (trung vị), 0-0 tiến trình cargo/rustc, CPU nền 5-12% |
| XEM-7.3 |  | xem | 29.4099 | trượt | chạy riêng trước đó: 42 s và 58 s, trượt (thiếu ffmpeg); đo 14b: 1 trượt / 2 đạt (không ổn định); SẠCH 2026-12-14b: do_lai_2026-12-14b.json, 3 lần (trung vị), 0-0 tiến trình cargo/rustc, CPU nền 1-12% |
| GD-3.5 |  | gd | 27.6328 | đạt | SẠCH 2026-12-14b: do_lai_2026-12-14b.json, 3 lần (trung vị), 0-0 tiến trình cargo/rustc, CPU nền 5-7% |
| XEM-0.4 |  | xem | 26.4 | đạt | SẠCH 2026-12-13: 0-0 tiến trình cargo/rustc, CPU nền 79-80% |
| DONG-4.3 |  | dong | 24.8 | đạt | SẠCH 2026-12-13: 0-0 tiến trình cargo/rustc, CPU nền 41-37% |
| GD-3.6 |  | gd | 24.2315 | đạt | SẠCH 2026-12-14b: do_lai_2026-12-14b.json, 3 lần (trung vị), 0-0 tiến trình cargo/rustc, CPU nền 2-8% |
| DONG-4.2 |  | dong | 24.2 | đạt | SẠCH 2026-12-13: 0-0 tiến trình cargo/rustc, CPU nền 88-72% |
| DONG-4.1 |  | dong | 23.8 | đạt | SẠCH 2026-12-13: 0-0 tiến trình cargo/rustc, CPU nền 85-69% |
| GD-2.3 |  | gd | 22.4 | đạt | SẠCH 2026-12-13: 0-0 tiến trình cargo/rustc, CPU nền 86-80% |
| TOC-3.6 |  | toc | 19.8669 | đạt | SẠCH 2026-12-14b: do_lai_2026-12-14b.json, 3 lần (trung vị), 0-0 tiến trình cargo/rustc, CPU nền 3-12% |
| MAT-5.6 |  | mat | 18.4354 | đạt | SẠCH 2026-12-14f: do_lai_2026-12-14f.json, 3 lần (trung vị), 0-0 tiến trình cargo/rustc, CPU nền <= 25% theo bộ đếm hiệu năng trước mỗi lệnh (WMI trong do_cong ghi 0-77%, nhiễu) (sau opt-level 3 + dựng sẵn) |
| XUAT-2.4 |  | xuat | 17.0639 | đạt | SẠCH 2026-12-14b: do_lai_2026-12-14b.json, 3 lần (trung vị), 0-0 tiến trình cargo/rustc, CPU nền 3-11% |
| XEM-5.1 |  | xem | 16.4 | đạt | SẠCH 2026-12-14: 0-0 tiến trình cargo/rustc, CPU nền 13-5% |
| GD-4.1 |  | gd | 16.3842 | đạt | SẠCH 2026-12-14b: do_lai_2026-12-14b.json, 3 lần (trung vị), 0-0 tiến trình cargo/rustc, CPU nền 1-8% |
| DA-1.8 |  | da | 15.3284 | đạt | SẠCH 2026-12-14b: do_lai_2026-12-14b.json, 3 lần (trung vị), 0-0 tiến trình cargo/rustc, CPU nền 2-10% |
| MAT-5.2 |  | mat | 15.2032 | đạt | SẠCH 2026-12-14f: do_lai_2026-12-14f.json, 3 lần (trung vị), 0-0 tiến trình cargo/rustc, CPU nền <= 25% theo bộ đếm hiệu năng trước mỗi lệnh (WMI trong do_cong ghi 3-94%, nhiễu) (sau opt-level 3 + dựng sẵn) |
| MAT-7.2 |  | mat | 14.0737 | đạt | SẠCH 2026-12-14f: do_lai_2026-12-14f.json, 3 lần (trung vị), 0-0 tiến trình cargo/rustc, CPU nền <= 25% theo bộ đếm hiệu năng trước mỗi lệnh (WMI trong do_cong ghi 2-40%, nhiễu) (sau opt-level 3 + dựng sẵn) |
| XEM-6.1 |  | xem | 12.7 | đạt | SẠCH 2026-12-13: 2-2 tiến trình cargo/rustc, CPU nền 99-90% |
| DONG-8.2 |  | dong | 12.1 | đạt | đo riêng 3 lần 2026-12-14 01:00, trung vị; 3 số: 12.08, 12.13, 11.86 s; 0-0 tiến trình cargo/rustc, CPU nền 13-9%/4-10%/6-1% |
| XUAT-3.8 | thu_vrm_so_loi | xuat | 11.8582 | đạt | SẠCH 2026-12-14f: do_lai_2026-12-14f.json, 3 lần (trung vị), 0-0 tiến trình cargo/rustc, CPU nền <= 25% theo bộ đếm hiệu năng trước mỗi lệnh (WMI trong do_cong ghi 1-99%, nhiễu) (sau opt-level 3 + dựng sẵn) |
| TOC-2.4 |  | toc | 11.1887 | đạt | SẠCH 2026-12-14b: do_lai_2026-12-14b.json, 3 lần (trung vị), 0-0 tiến trình cargo/rustc, CPU nền 2-5% |
| MAT-8.3 |  | mat | 10.6686 | đạt | SẠCH 2026-12-14f: do_lai_2026-12-14f.json, 3 lần (trung vị), 0-0 tiến trình cargo/rustc, CPU nền <= 25% theo bộ đếm hiệu năng trước mỗi lệnh (WMI trong do_cong ghi 0-8%, nhiễu) (sau opt-level 3 + dựng sẵn) |

Cổng tầng nhanh chỉ có số BẨN >= 10 s (chưa đo sạch, KHÔNG chuyển, cần đo lại lúc rảnh): 0 cổng.

