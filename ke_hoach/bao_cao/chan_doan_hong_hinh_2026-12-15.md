# Chẩn đoán áo hỏng hình trong app (2026-12-15, miền Vải)

## 1. Tái hiện lời gọi app
Test `crates/xuong-vai/tests/chan_doan_hong_hinh.rs` (`#[ignore]`). Thân dựng như app: `xuong_nguon::kieu::MayHinh` + `dung_nhan_vat` + `luoi_nghi`. `cao` lấy từ `_ket_qua.json` (váy 1,766, đồ chiến 1,822, công sở 1,784). Trường khoảng cách `KcHop::moi(dinh_nghi, tam, 1e-6)`, rồi gọi `mac_nghi_co_da`. Log: `_thu/vai/lech_ao/hh_truoc.log` (trước sửa), `hh_sau1.log` (sau sửa).

- Thân giống app và thân của test miền (`tu_newcharmorph`) **trùng nhau**: lệch tối đa 0,000 mm, cùng 36 030 đỉnh và 71 980 tam giác. Không có khác biệt nào về `cao` hay trường kc (test miền cũng dùng `KcHop::moi(.., 1e-6)`). Phần app bọc mặt (`mat_nguon::boc`) không tái hiện được trong xuong-vai; phần này chỉ đổi vùng mặt.
- **Vì sao số liệu miền trông tốt mà app hỏng:** p50 5,4 / p95 25,1 mm của đồ chiến **chỉ tính trên 9 mảnh còn lại sau lọc** (3 310/9 173 đỉnh). Tính cả 4 mảnh bị loại ở vị trí trước lọc thì p50/p95 = 117/355 mm. Ảnh ở `lech_ao/anh/*.png` cũng chỉ vẽ mảnh còn lại, và cả báo cáo cũ lẫn ảnh cũ đều không đặt "mảnh giữ/tổng" cạnh p50.
- **"87,3 % đỉnh cách thân > 5 mm" là đúng nhưng không phải lỗi.** Vừa dáng đặt khe hở mục tiêu `KHOANG_HO = 5 mm`, nên mảnh ôm có p50 = 5,2 mm. Đỉnh nào nằm đúng mục tiêu cũng bị đếm vào nhóm "> 5 mm". Ngưỡng 5 mm vì thế không phân biệt được tốt với xấu.

## 2. Gốc lỗi
### Đồ chiến mất áo ngực, quần lót, quần tất (lỗi CŨ, bản gốc `toc_vai_can_cung` cũng loại đúng 4 mảnh này)
`loc_manh_hong(.., 1.0)` loại mảnh Om khi trung vị |kc| > 5 cm **và** p10 > 5 cm (`NhomLech::LechCung`). Số đo (sau căn cả bộ):

| mảnh | trung vị | p10 | ngưỡng |
|---|---|---|---|
| Object_21 bra_metal | 11,0 cm | 10,6 cm | 5 / 5 cm |
| Object_22 material_6 (áo ngực) | 13,6 | 6,1 | 5 / 5 |
| Object_42 panties | 22,8 | 19,6 | 5 / 5 |
| Object_55 stocking | 25,5 | 10,2 | 5 / 5 |

Các mảnh này không hỏng hình dạng: chúng **bị đặt cạnh thân ngay trong tệp nguồn**. `quan_ao/_phan_loai.md` dòng 20 có ghi chú này. Ảnh `luot3/do_chien__nguon_truoc.png` cho thấy áo ngực và quần lót nằm bên trái nhân vật, đôi quần tất nằm bên phải, cả ba vẫn giữ đúng dáng đang mặc. Hộp bao thô: áo ngực x −0,56…−0,26 m, quần lót x −0,58…−0,27, quần tất x +0,32…+0,71. Co theo chiều cao, dời cả bộ và V2 không gây ra lỗi này.

V3 cũ không cứu được vì hai lý do. Thứ nhất, `uoc_doi_cung` chặn độ dời ≤ 1,5 × trung vị, nên áo ngực (cần dời khoảng 41 cm) chỉ được dời tối đa khoảng 20 cm và kẹt ở p50 49 mm. Thứ hai, mức giãn 4 364 % là đo ở tư thế squat (mô phỏng 6 tư thế), không phải ở dáng nghỉ. Ở dáng nghỉ, V3 đã cho p50 của quần lót là 5,3 mm.

### Công sở: mép rách và giày răng cưa (không có bước nào cắt tam giác: vào 24 231 = ra 24 231)
- **Áo (UpperBody):** do `vua_dang` có `tu_the: true` (bật trong `mac_nghi` sau bản gốc, nên phần này là lỗi MỚI). Bước này xoay 6 xương, dời đỉnh tới 267 mm, cạnh dài nhất gấp 6,3 lần, 69 cạnh giãn > 2×. Tệp nguồn ở tư thế chữ A. Đỉnh cổ áo yếm bị gán vào xương vai/tay rồi xoay theo tay, nên mép trên bị xé lệch về vai và vòng cổ mất (ảnh `luot3/bo_cong_so__nguon_sau1_zoomao.png`). Tắt `tu_the` thì cạnh tối đa 9,5×, 79 cạnh giãn, và p95 |kc| = 188 mm vì băng tay lơ lửng xa tay. Nghĩa là tắt cũng không tốt hơn.
- **LowerBody:** có `tu_the` thì 184 cạnh giãn > 2×, cạnh tối đa 9,8×. Không có thì 50 cạnh, 3,6×. `tu_the` làm xấu hơn.
- **Giày (Cung) và Váy (Rong):** 324 và 133 cạnh giãn > 2×, cạnh tối đa 17,5× ở giày. Hai mảnh này không chạy `tu_the`. Nguyên nhân là bước co/nở và đẩy chốt dời TỪNG ĐỈNH của mảnh Cung/Rong (lỗi CŨ: mốc trước mọi thay đổi đã có giãn 3 409 %). Ngoài ra ống giày nguồn có khe dây buộc ở mặt sau, nên bắp chân lộ ra ngay từ nguồn.

## 3. Đã sửa
- File mới `src/dat_manh_lech.rs` (155 dòng; tham số cuối: lưới 5 cm chấm 8 đỉnh → chấm lại 256 ô tốt nhất bằng 32 đỉnh → 4 hạt tinh chỉnh 26 hướng 64 đỉnh tới 1 cm → hạt tốt nhất 128 đỉnh tới 1 mm; 7,1 s cho 3 cụm đồ chiến khi máy đang tải; bản thử lưới 8 cm/16 đỉnh/6 hướng nhanh hơn nhưng SAI: đặt quần lót lên ngực (+71 cm y), quần tất không nhận — đã bỏ). Luật: các mảnh Om thuộc nhóm LechCung có hộp bao chồng nhau (nới 1 cm) được gom thành một cụm. Mỗi cụm được dời cứng bằng một phép tịnh tiến. Cách tìm: quét lưới bước 5 cm sao cho tâm cụm nằm trong hộp thân, chấm điểm bằng trung vị |kc| trên 32 đỉnh mẫu, lấy 4 hạt tốt nhất, rồi tinh chỉnh theo mẫu 26 hướng (bước 4 cm → 1 mm) trên 128 đỉnh. Chỉ nhận khi trung vị sau dời < `SAU_DOI_MAX` (2 cm, hằng số có sẵn) và độ dời ≥ 5 cm. Nếu không nhận, mảnh giữ nguyên chỗ và bước lọc vẫn loại như cũ. Không đổi tam giác, không xét theo tên.
- `src/mac_nghi.rs`: gọi bước trên sau `can_giay` và trước `loc_manh_hong`, in độ dời từng cụm. Nếu vẫn còn mảnh bị loại thì in "BỘ CHƯA MẶC ĐỦ" kèm số đỉnh mất. Chữ ký hàm giữ nguyên.
- `src/lib.rs`: thêm `pub mod dat_manh_lech;`. Bản sao lưu ở `ke_hoach/bao_cao/refactor_sao_luu_2026-12-14/toc_vai_hong_hinh/`.
- Kết quả trên đồ chiến: cụm {bra_metal, áo ngực} dời (41,4; 6,1; −7,0) cm, trung vị 12,1 → 0,4 cm. Quần lót dời (39,6; 1,3; −7,0), 22,8 → 0,4. Quần tất dời (−42,0; 3,9; 0,8), 25,5 → 1,5.

## 4. Trước → sau (đúng lời gọi app)
| bộ | mảnh | đỉnh | tam giác (ở mảnh giữ) | p50/p95 mảnh giữ (mm) | p50/p95 cả bộ (mm) | % > 5 mm |
|---|---|---|---|---|---|---|
| váy | 2/2 → 2/2 | 7760/7760 → = | 8901/8901 → = | 34,8/331,5 → = | = | 94,5 → 94,5 |
| đồ chiến | 9/13 → 13/13 | 3310/9173 → 9173/9173 | 4124/4124 → 14218/14218 | 5,4/25,1 → 5,1/10,4 | 117/355 → 5,1/10,4 | 86,5 → 85,4 |
| công sở | 5/5 → 5/5 | 20236 → = | 24231 → = | 6,1/71,1 → = | = | 87,3 → 87,3 |

## 5. Ảnh (`_thu/vai/lech_ao/anh/luot3/`, vẽ ẩn bằng `ve_luot3.py`: vẽ từng tam giác, kèm đường đen cho cạnh biên)
- `do_chien__nguon_truoc.png`: hàng trên là nguồn (3 mảnh nằm cạnh thân), hàng dưới là app trước sửa (thân gần như trần).
- `do_chien__truoc_sau.png` (bản cuối, trùng `sau1`): sau sửa, áo ngực hồng nằm trên ngực (khoá đen ở giữa), quần tất xanh bọc hai chân tới ủng, quần lót nằm dưới thắt lưng. Còn vài chấm da lộ qua quần tất (khe 5 mm, ảnh chiếu thô).
- `bo_cong_so__truoc_sau1.png`, `_zoomao.png`, `_zoomgiay.png`: không đổi so với trước sửa. Áo yếm bị xé lệch ở cổ và vai, băng tay thành mảnh nhàu trên bắp tay. Váy đỏ và xanh rối, nhiều mặt sau. Ống giày có tam giác giãn lởm chởm quanh khe dây sau.
- `vay_xanh_mu__truoc_sau1.png`: không đổi.

## 6. Phương án cho công sở (CHƯA code: rủi ro với cổng)
(a) Trong `dat_tu_the`, chọn xương theo ĐẢO liên thông của lưới áo (băng tay đi theo tay, thân áo và cổ đi theo thân) thay vì theo từng đỉnh. Thêm điều kiện chỉ nhận phép xoay khi tỉ số cạnh p99/max không xấu hơn so với không xoay. Ước lượng khoảng 60–80 dòng trong `vua_dang_tu_the.rs`. Điều kiện cạnh có thể làm găng tay đồ chiến bị từ chối (có tu_the: p99 2,43 so với 1,62 khi không, nhưng p50 |kc| 5,3 so với 19,8 mm).
(b) Mảnh Cung chỉ dời cứng (tịnh tiến đẩy ra), không đẩy từng đỉnh. Mảnh Rong thì làm trơn độ dời trước khi đẩy chốt. Ước lượng > 150 dòng, đụng `vua_dang` và cổng VAI-2.x/3.x.

## 7. Test
- `tests/dat_manh_lech.rs` (dữ liệu giả, không ignore): 3/3 đạt, 0,01 s.
- `tests/mac_ba_bo_giu_manh.rs` (`#[ignore = "cần model thật: ..."]`): đạt. Mức hồi quy: giữ 100 % đỉnh, 0 mảnh loại, tam giác/đỉnh mỗi mảnh ra = vào.
- `tests/chan_doan_hong_hinh.rs` (`#[ignore]`, in số + xuất OBJ).

## 8. Cảnh báo
- Quần tất sau dời trung vị 1,5 cm, sát ngưỡng nhận 2 cm: thân/tệp khác có thể bị từ chối → lại bị loại (có in "BỘ CHƯA MẶC ĐỦ").
- `ba_bo`/cổng VAI-3.x giờ chấm 13/13 mảnh đồ chiến (trước 9/13): V3 cũ đo quần lót/tất giãn 4 364 % ở squat → số cổng đồ chiến có thể xấu đi về con số (dù trước đó đã trượt 2 604 %). Chưa chạy cổng (lượt riêng).
- `tests/kiem_dau_vao.rs` vẫn khẳng định `loc_manh_hong` loại đúng 4 mảnh (hàm không đổi, không ảnh hưởng).
- Thêm ~7 s (máy tải) cho lần mặc đầu đồ chiến; bộ không có mảnh lệch cứng không tốn thêm.

## 9. Lượt B: công sở — `tu_the` xé cổ áo yếm (log `_thu/vai/lech_ao/hh_sau2.log`, `hh_test4.log`)
Đo 5 cấu hình (đúng lời gọi app, sau `dat_manh_lech`), cạnh giãn > 2× so với lưới trước vừa dáng / p95 |kc| cả bộ:

| cấu hình | đồ chiến | công sở | ghi chú |
|---|---|---|---|
| BAT (cũ, theo đỉnh) | 255 / 10,4 mm | 945 / 71,1 | yếm 166, quần dưới 253 |
| TAT | 114 / 33,9 | 760 / 85,9 | găng p95 102,6 mm (lơ lửng), yếm p95 188 |
| LUAT1 (theo đỉnh hoặc không, ít giãn) | 34 / 32,2 | 760 / 85,9 | mất găng; yếm/quần = TAT |
| LUAT2 (+ theo đảo) | 34 / 32,2 | 648 / 73,6 | vẫn mất găng |
| **CHỌN: theo đảo hoặc theo đỉnh** | **187 / 10,9** | **652 / 73,6** | yếm 27 (p95 9,1), quần 95 (p95 79,7), găng giữ 5,3/8,5 |
Váy không có mảnh ôm: 698 / 331,5 ở mọi cấu hình. Giày/váy công sở (Cung/Rong) không đổi (lỗi cũ, không làm).

Cách chọn: (1) đúng nghĩa đen làm mất găng tay đồ chiến (p50 5,3 → 19,8, p95 8,5 → 102,6 mm) và không cứu yếm (Khong 126 cạnh, p95 188) → làm (2): thêm cách gán xương THEO ĐẢO liên thông (xương gần gốc nhất có ≥ `SO_DINH_MIN` đỉnh trong đảo), và chọn giữa theo đảo / theo đỉnh cách ít cạnh giãn hơn (hoà → p95 |kc|). Không đưa "không xoay" vào so (nó thắng ở găng mà găng lơ lửng). Mỗi mảnh không giãn hơn cách cũ. Đánh đổi: áo ngực đồ chiến 72 cạnh giãn (không xoay thì 0, p95 8,4 so 8,1 mm); quần dưới công sở p95 79,7 mm (cũ 23,6); vừa dáng mảnh ôm chạy 2 lần (đồ chiến +1,5 s, công sở +2 s).

File: `src/vua_dang_tu_the.rs` (+tham số `theo_dao`, hàm `gan_theo_dao` ~35 dòng; 220 dòng), mới `src/vua_dang_chon_tt.rs` (~80 dòng), `src/vua_dang.rs` (gọi `vua_co_tu_the`, −3 dòng), `src/lib.rs` (+1). Sao lưu `toc_vai_hong_hinh/luot_b/`.
Ảnh `anh/luot3/`: `bo_cong_so__sau1_sau2_zoomao.png` — cổ áo yếm không còn bị kéo xé về vai; dây yếm chạy chéo lên cổ, mép trên gọn hơn; còn một dải mặt sau tối ở mép phải và mặt lưng, băng tay vẫn nhàu (bắp tay phải chỉ thấy viền, trái là cục tối). `do_chien__sau1_sau2_zoomgang.png`, `do_chien__truoc_sau2.png`: găng nằm trên tay như trước, ủng không đổi. Test: `mac_ba_bo_giu_manh` đạt (100 % đỉnh, in cạnh giãn từng mảnh), `dat_manh_lech` 3/3, `tests/vua_dang.rs` 9/9.

## 10. Lượt 4: giày + váy công sở (phương án b) — KHÔNG cải thiện được, GIỮ bản cũ
Log `_thu/vai/lech_ao/luot4/` (`ba_bo_truoc.log`, `diag_sau.log` = biến thể A, `diag_sau_b.log` = biến thể B, `ba_bo_sau.log` = A+Rong trơn), ảnh `anh/luot4/`.
- **A — Cung cứng theo đảo** (kề lan, `cung_day::day_khoi` tới khe 5 mm) + **Rong làm trơn trường dời** (`tron_vec` 3 cm, đỉnh trơn rơi vào thân giữ chỗ cũ). Cạnh giãn > 2×: giày công sở 324 → 0, mũ váy xanh 392 → 0, váy công sở 133 → 111, váy xanh 215 → 186. NHƯNG chỗ đặt hỏng: giày công sở p50/p95 47/90 → 63/149 mm, mũ 19,7 → 54,6, ủng đồ chiến 15,9/42 → 79/132 (dời cứng 18,6 cm), Object_4/6 đồ chiến 12,9/5,8 → 47/49. Ảnh: ủng đồ chiến bị đẩy ngang khỏi bàn chân (chân trần), ủng công sở trượt khỏi chân, dây buộc (đảo riêng) tách khỏi ủng; mũ váy xanh văng khỏi đầu, mảnh vai thành hai cánh cong. Lý do: ống ủng/mũ hẹp hơn chân/đầu Antonia → không phép cứng nào hết xuyên mà không đẩy cả khối đi xa. `ba_bo` trước → sau (A): váy 214 đỉnh/34,75 mm/30,52 % → 148/20,29/18,08; đồ chiến 0/0/3995 → không đổi; công sở 30/9,34/2516,6 → 13/3,12/2516,6 (đẹp hơn về số vì khối bị đẩy xa thân).
- **B — Cung + Rong: đường cũ rồi làm trơn trường dời** (đỉnh trơn rơi vào thân giữ chỗ cũ): giày 324 → 316, mũ 392 → 318, p50 gần như cũ. Gai chính là đỉnh lót trong bị đẩy xuyên ra ngoài — chính những đỉnh "giữ chỗ cũ" — nên làm trơn không gỡ được.
- Kết luận: cả hai không đạt "cạnh giảm rõ mà chỗ đặt không xấu đi" → khôi phục `src/vua_dang.rs` từ `toc_vai_hong_hinh/luot4/`, gỡ dòng `lib.rs`. File thử `src/vua_dang_cung.rs` để lại (không xoá theo luật), đánh dấu KHÔNG DÙNG, không nằm trong `lib.rs`. Hướng đúng cần thuật toán lớn hơn: biến dạng trơn có ràng buộc độ cứng (ARAP/khớp hình theo cụm nhỏ) để nở ống ủng/mũ đều quanh chân/đầu — ước lượng > 200 dòng, rủi ro cổng.

## 11. Lượt 5: hàn đỉnh trùng chỗ (log `_thu/vai/lech_ao/luot5/`, ảnh `anh/luot5/` vẽ kiểu app `ve_app.py`)
Luật: nhóm đỉnh trùng chỗ của từng mảnh tính MỘT lần ở lưới vào, dung sai `vua_dang_chon::GOP_TRUNG` = 0,1 mm (cùng định nghĩa "trùng" vừa dáng đã dùng để lan; đỉnh đường may GLB trùng bit nên 0,01 hay 0,1 mm cho cùng nhóm). Vừa dáng (cả đặt tư thế, co/nở, đẩy) chạy trên bản HÀN (`han_trung::han_manh`: mỗi nhóm một đỉnh, tam giác suy biến bỏ khỏi bản hàn) rồi trả vị trí về mọi đỉnh gốc; da trong `mac_nghi_co_da` của cả nhóm theo đỉnh đầu. Số đỉnh/tam giác ra không đổi. Bản thử trước (trung bình hoá MỘT lần ở cuối) đóng mép nhưng giãn cạnh tăng mạnh (găng công sở 0 → 1 234, yếm 0 → 682) nên bỏ.
Đỉnh trùng bị tách > 0,1 mm trước → sau: váy 350/962 → 0/0; đồ chiến 1 545 (16: 728, 21: 188, 30: 146…) → 0; công sở 329: 1 765, 330: 88, 333: 283, 335: 361, 336: 3 944 → 0. Cạnh giãn > 2× (+2 mm) công sở: 329 45 → 142, 330 133 → 134, 333 324 → 317, 335 0 → 72, 336 0 → 0; đồ chiến 16 24 → 52, 22 0 → 38, 30 43 → 190; khác ≈ giữ. p50/p95 từng mảnh ≈ giữ (công sở cả bộ 6,1/73,6 → 6,2/73,6; đồ chiến 5,1/10,9 → 5,2/10,7; váy 34,8/331,5 → 35,0/331,5). Giữ 100 % mảnh/đỉnh/tam giác. Thời gian mặc 1,9/12,8/5,9 s.
`ba_bo` trước → sau: váy 214/34,75 mm/30,52 % → 97/18,60/33,82; đồ chiến 0/0/3 995 → 0/0/5 612 (XẤU HƠN); công sở 30/9,34/2 517 → 34/9,31/4 051 (XẤU HƠN).
Ảnh (so app `dot4/cs_*.png`): công sở mặt trước: cổ yếm và mép váy trước gọn hơn, bớt khía; mặt sau: dải chéo trên lưng áo mất, lưng áo liền; vạt váy sau vẫn lòng thòng (hình nguồn); mặt bên: gần như cũ. Giày: KHÔNG đổi — răng cưa dọc khe sau ống (gai lót trong bị đẩy) còn nguyên cả sau/bên. Đồ chiến: dây đai ngực/lưng liền, không còn mẩu dây rời trước ngực; găng, ủng như cũ. Váy xanh: như cũ (tay áo vẫn lơ lửng trước thân — lỗi cũ).

## 12. Lượt 7B: háng công sở xấu đi do hàn (log `_thu/vai/lech_ao/luot7/`, ảnh `anh/luot7/`)
- Thử luật hai phía (nhóm có thành viên mà trung bình x hàng xóm 1-vòng nằm hai bên mặt giữa thân → không hàn; ngưỡng 1 mm rồi 0,1 mm): chỉ bỏ 4–5 / 210 nhóm gần háng của quần dưới (329), 26–30 / 1216 cả mảnh; squat Ôm công sở vẫn 650 đỉnh / 39,0 mm / giãn 4 324 % → KHÔNG đạt, đã gỡ (khôi phục `han_trung.rs` từ `luot7/`). Đa số nhóm gần háng là đường may UV CÙNG phía, không phải mép trái/phải.
- Thử "mảnh Ôm không hàn" (Rong/Cung vẫn hàn): squat Ôm công sở 413 đỉnh / 38,6 mm / 737,3 % (= mốc trước hàn), đồ chiến 314 / 11,7 mm / 1 973 % (bản hàn: 323 / 12,0 / 1 979). Gốc là HÀN Ôm nói chung (đổi cấu trúc lưới cho vừa dáng/đặt tư thế), không riêng đường may hai phía → GIỮ luật này (`mac_nghi.rs`: Ôm nhận nhóm rỗng; da không đồng bộ cho Ôm).
- Đánh đổi: Ôm lại có đỉnh trùng bị tách lúc nghỉ (công sở 329: 1 765, 335: 361, 336: 3 944; đồ chiến 16: 728, 30: 146…); cạnh giãn > 2× lúc nghỉ của Ôm về số lượt 4 (329: 45, 335: 0, 336: 0; đồ chiến 16: 24, 22: 0, 30: 43). Rong/Cung: 0 tách.
- Ảnh (`bo_cong_so__luot6_luot7_ao.png`, `do_chien__luot6_luot7_nguc.png`): công sở mặt trước — dải vắt chéo vai trái của lượt 6 hết, cổ yếm cân; mặt sau — dải chéo trên lưng yếm QUAY LẠI, có cục nhàu ở eo sau; mặt bên — vài vệt hở ở sườn yếm. Đồ chiến: mất phần tốt lượt 5 — mẩu dây rời trước cổ trái, đai lưng đứt đoạn, tấm vai không liền; găng/ủng như cũ.
- `ba_bo` sau: váy 97 / 18,60 mm / 33,82 % (giơ tay 160: 33 đỉnh, squat 33 đỉnh / 5,47 mm / 33,82 %); đồ chiến 0 / 0 / 3 995 % (squat 3 995, lượt 6: 5 612); công sở 66 / 37,91 mm / 2 517 % (squat 66 / 27,8 / 2 517; lượt 6: 34 / 9,31 / 4 051). Xuyên công sở tăng là GIÀY (Cung `Object_333`, gio_tay 58 đỉnh / 37,9 mm, squat 66 / 27,8, đẩy tới 136 mm) — mảnh này lúc nghỉ đã đổi chỗ (p50 47 → 33,6 mm, 0 cạnh giãn) theo thay đổi của miền nở ống (agent C), không do luật Ôm.
- `mac_ba_bo_giu_manh`: assert "0 tách" đổi phạm vi thành chỉ mảnh Rong/Cung (assert do lượt 5 thêm; không nới ngưỡng cũ); mảnh Ôm chỉ in.
- **Quyết định điều phối (sau 7B): giữ hàn cho cả mảnh Ôm (lượt 6).** Bản "Ôm không hàn" chép vào `toc_vai_hong_hinh/luot7/da_bo/`; `src/mac_nghi.rs` + assert `mac_ba_bo_giu_manh` (0 tách ở MỌI mảnh) trả về đúng lượt 6.
- **Thử 7C (một lần):** không hàn nhóm mà xương trội (theo hàng xóm 1-vòng, tam giác thân gần nhất) của các thành viên khác nhau và không cha–con. Bỏ 26/1216 nhóm quần dưới công sở, 1 yếm, 10 dây đai + 4 tất đồ chiến, 21 + 37 váy xanh. Squat Ôm công sở 656 đỉnh / 39,2 mm / 4 188 % (đích ≤ ~450) → KHÔNG đạt; `han_xuong.rs` + bản thử chuyển vào `luot7/da_bo/thu_7c/`, gỡ dòng `lib.rs`.
- Dải vắt chéo vai trái mặt trước công sở: chỉ hết khi bỏ hàn toàn bộ mảnh Ôm; chưa tách được về vài nhóm của yếm bằng ít dòng → để nguyên (còn ở bản lượt 6).
