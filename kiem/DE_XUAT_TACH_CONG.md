# Đề xuất tách cổng nặng / nhẹ để cổng tổng dưới 15 phút (KIEM-4.2)

CHỈ ĐỀ XUẤT, chưa áp dụng. Không đổi trần 900 s của `kiem/cong_tong.py`, không đổi ngưỡng cổng nào.

## Số đo thật (lần chạy đầy đủ 2026-12-12, máy bận; `kiem42\mien_*.json`, 10 miền, 335 cổng)
- Tổng thời gian cộng các cổng: **4824 s** (80 phút), gấp 5,4 lần trần 900 s. Miền mat chưa có số đo.
- 12 cổng nặng nhất chiếm **2794 s (58 %)**. 227 cổng dưới 5 s chỉ tốn 270 s cộng lại; 302 cổng dưới 30 s tốn 1163 s.
- Phần lớn cổng nặng là `cargo test --release` hoặc test ngoài thật (cần dữ liệu nhân vật lớn), không phải khung cổng.

| Cổng | Giây | Kết quả | Chạy gì |
|---|---|---|---|
| KIEM-3.2 | 556 | trượt | `xuong-kiem do kiem/do/xuat.toml` (đo cả bộ xuất) |
| DONG-7.2 | 531 | đạt | 3 test `xuong-dong-do` + test khác |
| VAI-3.6 | 415 | trượt | `toan_kho -- --ignored` (toàn kho vải) |
| VAI-3.3 | 272 | đạt | `vai_rong -- --include-ignored` |
| DA-2.9 | 215 | đạt | `xuong-phu` + `xuong-do-da` release |
| TOC-2.4 | 205 | đạt | `xuong-lo-xo` va chạm khớp |
| VAI-3.5 | 145 | đạt | `dau_cuoi -- --ignored` |
| TOC-1.5 | 120 | đạt | `xuong-va-cham` suy khung/lưới/thân |
| DONG-4.4 | 94 | đạt | quay người |
| VAI-2.6 | 87 | trượt | mặt nạ ẩn |
| XEM-7.1 | 79 | đạt | chụp lớn |
| DA-0.2 | 75 | đạt | đối chiếu Python |

## Đề xuất
1. **Hai tầng cổng.** Thêm trường `tang = "nhe" | "nang"` vào mỗi `[[cong]]` (mặc định `nhe`). Cổng tổng 15 phút chỉ chạy tầng nhẹ
   (khoảng 290 cổng, dưới 30 s mỗi cổng, tổng khoảng 1100 s; song song 3 miền thì dưới 900 s). Cổng nặng chạy theo lịch riêng
   (ban đêm hoặc trước khi phát hành): `python kiem/cong_tong.py --tang nang`, trần theo miền như hiện nay.
2. **Cổng nặng phải để lại dấu vết.** Mỗi lần chạy nặng ghi `kiem/ra_tong/<giờ>/mien_<m>.json`. Cổng tổng nhẹ đọc bản nặng mới nhất
   (`--tu-json`) và coi là ĐẠT chỉ khi bản đó dưới 7 ngày và mã nguồn của crate liên quan không mới hơn bản đó; nếu không thì báo
   "nặng quá hạn" và mã thoát khác 0. Vậy không có đường tắt, chỉ chuyển chỗ tính.
3. **Chạy song song theo miền** (tối đa 2 đến 3 miền, vì cargo dùng chung `target`). Miền vai (1189 s) và da (830 s) là hai miền dài nhất,
   nên tách vai thành vai-nhe / vai-nang trước.
4. **Gộp lệnh cargo.** Nhiều cổng gọi `cargo test` riêng, mỗi lần dựng lại; gộp các test cùng crate vào một lệnh sẽ bớt phần dựng.
5. **Cổng đo xuất KIEM-3.2** (556 s, đang trượt) chạy cả bộ đo mỗi lần: nên có chế độ `--nhanh` (vài ca) cho tầng nhẹ, bản đầy đủ ở tầng nặng.

## Cần người quyết
- Có chấp nhận "tầng nặng chạy riêng, tầng nhẹ đọc kết quả còn mới" thay cho "mọi cổng chạy lại trong 15 phút" không? Đề nghị: có,
  vì chạy hết trong 15 phút không khả thi (đo thật 80 phút); đổi KIEM-4.2 thành hai cổng nhẹ và nặng, nhưng cần người dùng đồng ý đổi tiêu chí.
