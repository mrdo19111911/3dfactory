# Hợp đồng: tóc có độ phồng ở đỉnh đầu; Chân tóc không kéo thái dương; mỗi kiểu nhớ mức riêng

Lời người dùng 18/12 ~19:00 (nguyên văn, kèm ảnh): "tóc đang cực kì lỗi. đa phần đều thế này. đỉnh đầu bị bẹp tóc? Tại sao lại vậy".
Điều tra gốc: `toc_bep_goc.txt` (bài đo `crates/xuong-toc/tests/dieu_tra_toc_bep.rs`). Agent chính đã đối chiếu các dòng mã nêu trong đó.

## Nguyên nhân gốc (đã chứng minh)
1. **Đỉnh đầu bẹp, có ngay ở mức 0, ở 4/5 kiểu sinh** (ngang_cam, mai_ngang, dai_thang, dai_song): bề dày lớp của mỗi lọn tăng theo ĐỘ DÀI TỪ CHÂN LỌN, 1,5 mm ở chân, phải đi 70 mm mới đủ (`sinh_soi.rs:164`); lọn và mũ chân tóc bắt đầu cách da 1,5 mm (`sinh_soi.rs:148`, `sinh_the.rs:14`); rẽ ngôi đẩy lọn sang ngang ngay từ chân (`sinh_soi.rs:100-102`) ⇒ trên đỉnh đầu chỉ có chân lọn. Bề dày ĐỊNH ở đỉnh 8–13 mm, đo được p50 = 2,3 mm; bóng nhìn từ trước: giữa +0 mm, x = ±32 là +10 mm, x = ±64 là +24…26 mm. Tăng "Độ phồng" làm tệ hơn (thành chữ V).
2. **Chân tóc lùi cao**: thanh Chân tóc đang +40; MỘT giá trị dùng chung cho mọi kiểu, trong khi mép trán tự nhiên của các kiểu lệch nhau 40–55 mm (white −99,8; ponytail −84,3; kiểu sinh −46…−57 mm dưới đỉnh). Đổi kiểu thì giá trị đi theo.
3. **Thái dương / trên tai trần khi kéo lên**: trọng số theo phương vị giữ 1 tới 60°, về 0 ở 120° (`nang_chan.rs:43`, do hợp đồng C-4 của agent chính chọn, không phải quyết định của người dùng) ⇒ cả mép thái dương và trên tai bị kéo lên.
Loại: bước khớp khung đầu, bước đẩy khỏi da (chỉ dời 6–50 đỉnh), lỗi vẽ.

## P-1 Độ phồng theo VỊ TRÍ TRÊN DA ĐẦU (lượt này; `crates/xuong-toc/src/sinh_soi.rs`, `sinh_the.rs`, cần thì `sinh_dau.rs`)
Luật chung cho mọi kiểu sinh, không vá theo tên kiểu:
- Độ cao mặt ngoài của tóc so với da là hàm của vị trí trên da đầu và tham số `phong` (lớn nhất ở đỉnh, giảm dần về mép chân tóc, về 1,5 mm đúng tại mép), KHÔNG phải hàm của độ dài từ chân lọn. Chân lọn dựng lên trong ≤ 15 mm.
- Mũ chân tóc nâng theo cùng hàm đó để không hở khe giữa mũ và thẻ; tại mép chân tóc mũ vẫn sát da như cũ.
- `phong = 0` cho ra hình như hiện tại (lệch ≤ 0,1 mm). Kiểu búi (bui_cao, đang 21,3 mm) không được xấu đi.
- Không đổi số đỉnh, số tam giác, thứ tự đỉnh, UV (để ảnh sợi, gói tóc, xương tóc dùng lại được).
Tiêu chí (đo ở m = 0, thân mặc định, tham số mặc định; mọi kiểu sinh không búi):
 a. Đỉnh đầu (nón 25°), mặt ngoài tóc − da: p50 ≥ 0,6 × bề dày định ở đỉnh và ≥ 5 mm; tăng đơn điệu theo `phong` 0,010 → 0,030 → 0,050.
 b. Bóng nhìn từ trước: (đỉnh tóc − đỉnh sọ) tại x = 0 ≥ 0,7 × giá trị tại x = ±32 mm (hết lõm ở đường ngôi); tại x = ±64 không vượt 2,5 × giá trị tại x = 0 (hết chữ V) với cả ba mức `phong`.
 c. 0 đỉnh trong da; khe nhỏ nhất ≥ 0,96 mm.
 d. Mép trán (|x| = 16–20 mm) và mép trong ở hàng 0,72 / 0,80 lệch ≤ 2 mm so với bảng hiện tại trong `toc_bep_goc.txt` (chân tóc không dời).
 e. 0 tam giác lật trên thẻ; không thấy da đầu qua khe giữa mũ và thẻ ở đường ngôi (đo: mũ nằm dưới lớp thẻ thấp nhất ≤ 3 mm trong nón 25°).
 f. Mép trên nhìn từ trước không gãy góc: đo góc gãy lớn nhất của đường bao trên trong |x| ≤ 64 mm trước và sau; sau không lớn hơn trước, báo số.
 g. Thời gian sinh một kiểu không tăng quá 10 %.

## P-2 Chân tóc chỉ dời mép trán (lượt này; `crates/xuong-toc/src/nang_chan.rs`)
Trọng số phương vị: 1 tới 30°, về 0 ở 70° (bậc mượt như cũ). Được chỉnh trong khoảng (25–35°, 60–75°) nếu số đo đòi, phải ghi lý do.
Tiêu chí: m = 0 vẫn trùng từng bit; điểm có phương vị ≥ mốc về 0 không dời (độ dời đúng 0); ở |x| ≤ 20 mm mép trán dời như hiện tại ± 1 mm cho m = ±20, +40; m = +40 với kiểu sinh: mép trong ở hàng 0,72 ≤ 60 mm (m = 0 đang 56; hiện 68); cổng `do_nang_chan_luoi` và `do_nang_chan` qua (ngoại lệ ponytail −20 một tam giác không được tăng).

## P-3 Mỗi kiểu tóc nhớ mức Chân tóc riêng (LƯỢT SAU, trong `xuong-app`, chờ agent nối app xong)
Đổi kiểu tóc ⇒ thanh hiện mức của chính kiểu đó (chưa đặt thì 0). Tệp dự án cũ: `toc_nang_mm` thuộc về kiểu ghi trong tệp. Hoàn tác được. Có dòng nhật ký. BÁC phương án "tự đưa mép tóc về đường chân tóc giải phẫu cho mọi kiểu": kiểu có mái (mai_ngang −95 mm, white) cố ý phủ trán.

## Mốc và ảnh
Hình các kiểu sinh đổi CÓ CHỦ Ý ⇒ bài nào so với số / mã băm / ảnh đã lưu của kiểu sinh sẽ trượt. Agent sửa KHÔNG được cập nhật mốc, không sửa ngưỡng, không sửa ảnh chuẩn; phải liệt kê từng bài (tệp::tên, cũ → mới) để agent chính hỏi người dùng. Ảnh nhỏ `crates/xuong-app/anh_toc/*.png` không làm lại ở lượt này.

## Test
Chuyển phép đo thành cổng: `crates/xuong-toc/tests/cong_toc_phong.rs` (khẳng định a–g và các tiêu chí P-2; cần dữ liệu thật thì `#[ignore]`). Chạy một lượt: `-p xuong-toc` đủ bộ + các bài `--ignored` của tóc (`cong_toc_phong`, `do_nang_chan`, `do_nang_chan_luoi`, `dieu_tra_toc_bep` để in bảng sau sửa).
