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

## P-4 Chân tóc MẶC ĐỊNH cao hơn mép trên lông mày 50 mm (bản 1812h; thay câu "BÁC phương án…" ở P-3)
Lời người dùng 2026-12-18: "chỉnh mặc định, chân tóc phải cao hơn lông mày 5 cm"; "Giữ mái"; "cái mà mái tóc tiếp xúc với da đầu, gọi là chân tóc". Khảo sát: `khao_sat_chan_toc.md`. Số đo: `chan_toc_long_may.txt`, `chan_toc_dau_mau.txt`.
**Gốc**: tóc danh mục khớp theo SỌ của đầu mẫu; mặt đầu mẫu dài hơn mặt nhân vật 12 % (mắt thấp hơn 15,3 mm sau khi đặt) ⇒ cả họ ngồi thấp; ngoài ra mỗi kiểu có chân tóc riêng (tản 27 mm). 2 kiểu cũ cũng thấp (+5,3 / +8,6 mm).
**Luật (một luật cho mọi kiểu, không theo tên)**: mỗi kiểu có MỘT số `mức nền` (mm, tính SẴN ngoài app trên nhân vật mặc định). Mức áp thật = mức nền + thanh "Chân tóc" của người dùng (thanh 0 = mặc định), vẫn qua `nang_va_day` (điểm dưới chân tóc dời nguyên mức ⇒ mái dời theo nguyên dáng). App KHÔNG dò chân tóc lúc chạy (mái nằm sát da bị nhận nhầm).
**Cách tính sẵn mức nền** (test `#[ignore]` `crates/xuong-app/tests/sinh_chan_toc.rs`, chạy lại được):
1. Đo ở mức 0, dải phương vị ±15° trước trán, mm so với mép trên lông mày (phân vị 99 y của sợi): `mep` = mép thấp nhất của tóc; `sat` = mép thấp nhất của phần tóc cách da ≤ 6 mm.
2. "Chân tóc thấy được" ⇔ có `sat`, |mep − sat| ≤ 2 mm (dưới nó là trán trần, không có mái) và `sat` + lệch mặt của họ ≥ 35 mm (thấp hơn thế là mái nằm sát trán, không phải chân tóc; lệch mặt họ đầu mẫu MakeHuman = 15,3). Kiểu này: mức nền = số làm `sat` về đúng 50 (lặp đo–chỉnh tới ±0,5 mm).
3. Kiểu còn lại cùng họ đầu mẫu (có mái / mái sát trán): mức nền = TRUNG VỊ mức nền của các kiểu ở bước 2 (≈ +16 mm, trùng lệch mặt 15,3 tới ~1 mm ⇒ mái về đúng chỗ tác giả đặt so với mắt).
4. Kiểu không có họ và không có chân tóc thấy được (2 kiểu cũ): số đặt theo ảnh + số đo, ghi chú lý do ngay trong tệp.
**Dữ liệu**: tệp MỚI `toc_tep/chan_toc.toml` (bản app cũ không đọc ⇒ không hỏng 1812g; KHÔNG thêm khoá vào `danh_muc.toml` vì bộ đọc cũ từ chối khoá lạ):
```
dich_mm = 50.0
[muc]              # id kiểu → mm, hữu hạn, trong −60..=80
mh_long01 = 25.7
```
**Giao diện mã**:
- `KhoToc` (`crates/xuong-app/src/kieu_ghep.rs`): `fn nang_mac_dinh_mm(&self, _id: &str) -> f32 { 0.0 }` (mặc định). Kho thật trả số trong bảng (vắng ⇒ 0). Kho giả giữ 0 ⇒ mọi bài dùng kho giả và mọi app dựng trong test (bảng rỗng) trùng từng bit như cũ.
- Bảng nạp MỘT nơi cùng danh mục (`dung_app`; theo `XUONG_TOC_TEP`: `=0` tắt cả hai, đường dẫn khác ⇒ `chan_toc.toml` cạnh tệp đó). Mục sai (không hữu hạn / ngoài khoảng) ⇒ bỏ RIÊNG mục đó + 1 dòng lỗi; thiếu tệp ⇒ bảng rỗng + 1 dòng nhật ký.
- `TangToc::tinh` (`ghep/toc_vai.rs`): `tong = kho.nang_mac_dinh_mm(id) + du_an.toc_nang_mm`; `nang_toc(.., tong)`; `kq.du_lieu.toc_nang_mm = tong` (tóc đung đưa đọc số này). Nhật ký pha Toc ghi rõ `nền … + thanh … = … mm`.
- `DuAn::toc_nang_mm`, `toc_nang_nho`, `TOC_NANG_KHOANG` (−20..=40 của THANH), `Lenh::DatNangToc`, `nang_chan.rs`: KHÔNG đổi. Tệp dự án cũ: số đã lưu nay hiểu là "thêm so với mặc định" (không viết mã chuyển đổi).
- Bảng Tóc (`crates/xuong-bang/src/chon_toc.rs`): thanh "Chân tóc" đưa lên TRÊN lưới ô kiểu tóc; chú thích khi rê chuột: "0 = mặc định: chân tóc cao hơn lông mày 5 cm".
**Cổng**: ảnh chuẩn GD-8.1 / `kich_ban` dùng kho giả ⇒ không đổi. Bài mới: (a) kho giả ⇒ lưới trùng từng bit với trước; (b) kho có bảng ⇒ lưới = `nang_toc(nền + thanh)`; (c) mục sai bị bỏ riêng; (d) `#[ignore]` dữ liệu thật: kiểu "chân tóc thấy được" đo lại `sat` = 50 ± 2 mm; (e) đo tam giác lật / giãn cạnh ở mức nền và mức nền + 40 (chỉ in số, báo kiểu tệ nhất).

### P-4 bổ sung (agent chính tự chốt theo chuẩn thẩm mỹ, 2026-12-18): mặc định MÁI KHÔNG CHE MẮT
- Luật (5), áp cho kiểu KHÔNG thuộc nhóm "chân tóc thấy được": nếu ở mức nền trung vị họ mà `mep` < −8 mm (mép dưới của mái thấp hơn lông mày) thì mức nền = số làm `mep` về −5 ± 0,5 (lặp đo–chỉnh như luật 2), với điều kiện tổng ≤ 40 mm; cần hơn 40 mm ⇒ coi là tóc buông phủ mặt, giữ trung vị họ.
- Bảng `chan_toc.toml` phải SINH LẠI sau khi (a) đổi danh mục sang `glb_khop_v2/` (G-7) và (b) mã G-8 vào (vị trí tóc đổi) ⇒ bộ sinh `sinh_chan_toc.rs` phải chạy lại được nguyên vẹn; số sinh trước đó chỉ là tạm.
- Cổng (d) của P-4 viết lại (agent mức nền đo 2026-12-18: chọn lại "đỉnh sát da ≤ 6 mm" SAU khi nâng thì không hội tụ, 12/15 kiểu nhảy lung tung vì nâng ép lớp tóc xa vào sát da): `sat` sau nâng = mép của ĐÚNG các đỉnh sát da ở mức 0 (cùng chỉ số), phải nằm trong 50 ± 2. Bộ sinh dùng cách này (secant ≤ 6 vòng).

### P-4 sửa theo G-9 (2026-12-19; người dùng chốt thuật toán "chồng theo mắt + chiếu xuyên tâm", xem `GIAO_DIEN_TOC_TEP.md` G-9)
- Gốc "mặt đầu mẫu dài hơn ⇒ cả họ ngồi thấp 15,3 mm" nay do BƯỚC ĐẶT chữa (mắt đầu mẫu trùng độ cao mắt nhân vật) ⇒ "lệch mặt của họ" = 0. Mức nền chỉ còn là phần riêng của từng kiểu: đo thử 15 kiểu "chân tóc thấy được": chân tóc trên lông mày trung vị 33,6 → 46,1 mm, mức nền cần 17,4 → 3,9 mm [−11,8 .. +14,4]; có kiểu cần mức ÂM (chân tóc tác giả vẽ cao hơn 50 mm) ⇒ mức âm là hợp lệ (khoảng trong tệp vẫn −60..=80).
- Luật 2 đổi một chỗ: điều kiện "`sat` + lệch mặt của họ ≥ 35 mm" đọc là "`sat` ≥ 35 mm" (lệch mặt = 0 khi đường đặt là G-9). Luật 3, 4, 5 và cách đo (cùng chỉ số đỉnh, secant) giữ nguyên. Bộ sinh `sinh_chan_toc.rs` không được ghi cứng 15,3: lấy lệch mặt = độ lệch mắt CÒN LẠI sau khi đặt (G-9 ⇒ 0).
- `toc_tep/chan_toc.toml` hiện có (trung vị họ 17,4) là số của đường đặt CŨ ⇒ PHẢI sinh lại sau khi mã G-9 vào, trước khi test. Bản 1812g không đọc tệp này nên không hỏng.
- Giao diện mã của P-4 (`nang_mac_dinh_mm`, bảng nạp một nơi, `TangToc::tinh` cộng nền + thanh, nhật ký `nền … + thanh … = … mm`) KHÔNG đổi.

## P-5 Bảng Tóc chia hai mục: "Kiểu tóc" và "Điều chỉnh" (bản 1812h)
Người dùng 2026-12-18: "bạn không phân biệt được điều chỉnh tóc và kiểu tóc… Đáng lẽ phải chia ra làm 2 cái khác nhau."
- Hai mục con trong bảng Tóc, dùng lại ĐÚNG thành phần mục con đang có ở bảng Dáng người (không viết kiểu mới). **Kiểu tóc** (mở mặc định): nút "Không tóc", lưới ô, dòng ghi công. **Điều chỉnh**: thanh "Chân tóc" + "Đặt lại chân tóc" (chú thích rê chuột của P-4), "Màu tóc" (ô màu, "Tự chọn…", "Đậm nhạt").
- THAY cho ý "đưa thanh Chân tóc lên trên lưới ô" của P-4 (bỏ ý đó).
- Bổ sung 21:55: CẢ HAI mục mở mặc định; lưới ô nằm trong vùng cuộn cao khoảng 3–4 hàng (hằng có tên) để mục "Điều chỉnh" luôn nhìn thấy mà không phải cuộn qua 67 ô; có test bố cục chứng minh.
- Không đổi `Lenh`, không đổi `DuAn`; mục đang mở chỉ là trạng thái giao diện. Nhãn chữ giữ nguyên để kịch bản tìm theo chữ còn chạy; kịch bản cần thanh Chân tóc / màu thì bấm "Điều chỉnh" trước.
- Cổng: ảnh chuẩn nào có bảng Tóc mà đổi ⇒ DỪNG, báo agent chính (phải xin người dùng duyệt ảnh mới). Chạy lại bố cục: `xuong-bang` `bo_cuc.rs`, `khung.rs`, `kiem_gd_1_0.rs`, `chan_toc.rs`, `chon_toc_do.rs`.

## Mốc và ảnh
Hình các kiểu sinh đổi CÓ CHỦ Ý ⇒ bài nào so với số / mã băm / ảnh đã lưu của kiểu sinh sẽ trượt. Agent sửa KHÔNG được cập nhật mốc, không sửa ngưỡng, không sửa ảnh chuẩn; phải liệt kê từng bài (tệp::tên, cũ → mới) để agent chính hỏi người dùng. Ảnh nhỏ `crates/xuong-app/anh_toc/*.png` không làm lại ở lượt này.

## Test
Chuyển phép đo thành cổng: `crates/xuong-toc/tests/cong_toc_phong.rs` (khẳng định a–g và các tiêu chí P-2; cần dữ liệu thật thì `#[ignore]`). Chạy một lượt: `-p xuong-toc` đủ bộ + các bài `--ignored` của tóc (`cong_toc_phong`, `do_nang_chan`, `do_nang_chan_luoi`, `dieu_tra_toc_bep` để in bảng sau sửa).
