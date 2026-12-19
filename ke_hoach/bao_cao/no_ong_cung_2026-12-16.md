# Nở ống mảnh Cứng (lượt 7, việc C) — 2026-12-16

Kết luận: **GIỮ**. Giày công sở (Object_333) hết răng cưa (cạnh giãn > 2× 317 → 0), ôm chân hơn (p50/p95 47,3/90,0 → 33,1/67,8 mm), ngón chân không còn lộ ở mặt trước. Ủng đồ chiến và mũ váy xanh không phải "dạng ống" theo luật → giữ đường cũ, số không đổi.

## 1. Chẩn đoán (đo trước khi code)
- Hai chiếc giày công sở là ủng cao 0,52 m (tỉ số độ lệch chuẩn PCA trục 1/trục 2 = 3,1 và 3,3). Sau `can_giay` (chỉ dời đế về bàn chân), **ống giày lệch ra trước ống chân 4–9 cm** (lát ngang y = 0,12–0,52 m: tâm vòng z ≈ 0, tâm chân z ≈ −0,06), chiếc trái **xoay 47°** quanh trục đứng (mũi giày chĩa chéo), chiếc phải 12°. Trước vừa dáng có 281 và 257 đỉnh giày nằm trong thân (sâu tới 49 mm).
- Mặt cắt ống giày còn **dẹt và nhỏ hơn** ống chân: ở y = 0,30 bán kính vòng 2,9–5,7 cm (theo hướng), chân 5–6 cm.
- Vì vậy đường cũ đẩy từng đỉnh ra khỏi thân: lớp lót trong bị đẩy xuyên qua vỏ ngoài, sinh răng cưa dọc mặt sau ống. Xoay cứng hay dời cứng không đủ vì ống hẹp hơn chân (khớp với `chan_doan_xuyen_gian_2026-12-15.md` mục 5).

## 2. Luật (chung, không theo tên) — `src/no_ong.rs`
Với mỗi MẢNH RỜI (`cung_xuong::manh_roi`) của mảnh Cứng:
1. Trục = trục chính PCA. **Dạng ống** khi tỉ số dài ≥ `TI_DAI_MIN` = 2 **và** ≥ `KIN_MIN` = 50 % số lát là vòng kín có thân trong lòng (8 quạt 45° quanh tâm vòng đều có đỉnh; tâm mặt cắt thân lệch tâm vòng ≤ `DOI_MAX` = 12 cm). Các số đo được: giày công sở 3,1/3,3 (kín 18/27 và 16/27 lát); ủng đồ chiến 1,5; mũ, khăn vai và nơ của váy xanh 1,5–1,6 → không phải ống, giữ đường cũ.
2. Xoay cứng quanh trục, để hướng chính của mặt cắt phần đáy (15 % chiều dài) trùng hướng chính của mặt cắt thân ở cùng chỗ (đáy giày khớp bàn chân). Chỉ xoay khi cả hai mặt cắt đủ dẹt (tỉ số ≥ 1,5). Kết quả: xoay 12,8° và 46,9°.
3. Chia lát 2 cm. Vòng của mỗi lát gồm các đỉnh có pháp tuyến thân gần nhất nằm ngang trục (|n·trục| < cos 45°). Dời tâm lát e = tâm mặt cắt thân − tâm vòng (đều lấy giữa hộp 2D), để ống đồng tâm với chân. Tâm và e được làm trơn bằng trung bình trượt ±3 lát. Dời tâm lớn nhất là 7,0 và 9,8 cm.
4. Hệ số nở theo bán kính, ≥ 1, tìm bằng chia đôi cho từng đỉnh: giá trị nhỏ nhất trong [1, `NO_MAX` = 2] để đỉnh cách thân ≥ khoảng hở 5 mm. Lưới **lát × 24 quạt** lấy giá trị lớn nhất trong mỗi ô, rồi lấy bao trên trơn: theo quạt ±2 (±30°), theo lát ±3. Bao này ≥ giá trị gốc của ô và 8 ô kề. Hệ số tại mỗi đỉnh nội suy song tuyến từ lưới. Mọi đỉnh trên cùng một tia nhận cùng hệ số, nên lót trong vẫn nằm trong vỏ ngoài. Nở thực tế 1,00–1,80 và 1,10–1,94.
- Lý do chuyển từ "một hệ số mỗi lát" sang "lát × quạt": bản một hệ số (đã thử) phải nở tới trần 1,47–1,50 ở mọi lát mà vẫn còn 62 đỉnh xuyên sâu 46 mm, vì ống dẹt. Bản chọn dời tâm bằng tối ưu quạt 2D (đã thử) cho e nhảy loạn giữa các lát, vì điểm thân thưa (20–30 đỉnh mỗi lát), nên bỏ và thay bằng tâm hộp.
- Tôpô giữ nguyên: chỉ đổi `dinh` của mảnh rời là ống. Mảnh rời không phải ống lấy kết quả của đường cũ (`vua_manh`).

## 3. Trước → sau (đúng lời gọi app, `tests/chan_doan_ong_cung.rs`)
Hai log được chạy liền nhau, cùng trạng thái code của các agent khác: `_thu/vai/lech_ao/luot7_ong_truoc5.log` (tắt nhánh nở ống) và `luot7_ong_sau6.log`. Cạnh giãn tính theo định nghĩa của `chan_doan_hong_hinh` (so với GLB thô đã co, dài sau > 2·dài gốc + 2 mm).

| mảnh Cứng | cạnh giãn > 2× | p50/p95 mm | đỉnh xuyên / sâu nhất | hệ số nở |
|---|---|---|---|---|
| công sở Object_333 (cả đôi) | 317 → **0** | 47,3/90,0 → **33,1/67,8** | 0 → **2 / 45,5 mm** | 1,00–1,94 |
| — chiếc 0 (3271 đỉnh) | 175 → 0 | 42,0/68,4 → 33,2/63,6 | 0 → 1 | 1,00–1,80 |
| — chiếc 1 (2506 đỉnh) | 142 → 0 | 54,5/94,5 → 33,0/71,0 | 0 → 1 | 1,10–1,94 |
| đồ chiến Object_19 (ủng) | 0 → 0 | 16,0/42,2 → 16,0/42,2 | 0 → 0 | không phải ống |
| đồ chiến Object_4/6/17 | 0/2/0 → giữ | 12,3/49,4; 6,9/27,6; 28,0/43,0 → giữ | 0 → 0 | không phải ống |
| váy xanh Object_29 (mũ = mảnh rời 3) | 377 (mũ 174) → giữ | 19,8/293,3 (mũ 5,9/10,8) → giữ | 33 / 5,5 → giữ | không phải ống |

- **Hai đỉnh còn xuyên** (mỗi chiếc một đỉnh, ở mép trên sau của cổ giày sát khoeo gối) là các đỉnh mà nở tới trần 2 vẫn chưa ra khỏi thân. Chúng được in ra (`so_ket`) và không bị đẩy riêng, vì đẩy riêng sẽ tạo lại gai.
- Bàn chân lộ ra ngoài giày (đo phía thân, `anh/luot7_ong/lo_chan.py`: tia từ đỉnh bàn chân theo pháp tuyến không cắt giày trong 15 cm). Ở y < 6 cm: 1 043 → 631 trên 4 404 đỉnh. Ở y < 50 cm: 1 753 → 651.
- Giữ 100 % mảnh/đỉnh/tam giác ở cả 3 bộ: 2/2 mảnh, 7 760 đỉnh, 8 901 tam giác; 13/13, 9 173, 14 218; 5/5, 20 236, 24 231.
- Theo thước `dem_gian` của `mac_ba_bo_giu_manh` (so lệch tuyệt đối, không cộng 2 mm), Object_333 còn **28** cạnh giãn > 2× (mục tiêu < 50).
- Thời gian: nở ống mất 76 + 70 ms cho hai chiếc. Thời gian mặc công sở là 6,0 s (tắt) và 6,1 s (bật).
- Các số của mũ váy xanh dao động nhẹ giữa các lần chạy (xuyên 29 → 33, p95 10,8 ↔ 10,9). Nguyên nhân là agent khác đang sửa `han_trung`/`mac_nghi` trong lúc đo. Ở hai lần chạy liền nhau, tắt và bật cho số giống hệt.

## 4. Ảnh (vẽ ẩn kiểu app, `_thu/vai/lech_ao/anh/luot7_ong/ve_app.py`)
- `bo_cong_so__truoc_sau4_giay.png`:
  - Mặt trước: trước sửa, ống giày lệch và hở, bắp chân lộ ở mép trong, ngón chân trái thò ra mũi giày. Sau sửa, hai ống ôm kín cẳng chân và không thấy ngón chân. Dây buộc chéo vẫn chìa ra hai bên ống (hình nguồn, nay lộ hơn vì ống to ra).
  - Mặt sau: trước sửa, ống giày chỉ phủ nửa trước, bắp chân lộ hẳn, mép răng cưa. Sau sửa, mặt sau ống liền và kín lên tới dưới gối; còn dải da nhỏ ở gót một chiếc.
  - Mặt bên: trước sửa có răng cưa dọc khe sau ống, bắp chân lộ. Sau sửa, ống liền và trơn; có một vệt da mảnh dọc mép đế phía gót.
- `bo_cong_so__truoc_sau4_ban_chan.png` (cận bàn chân):
  - Mặt trước: trước sửa thấy rõ ngón chân thò ra mũi giày trái; sau sửa không còn ngón chân, chỉ còn vệt da mờ ở mép đế.
  - Mặt sau: trước sửa, gót và cổ chân lộ; sau sửa, gót kín, còn mảnh da nhỏ dưới gót một chiếc.
  - Mặt bên: mũi giày dài và thấp hơn, có vệt da mảnh dọc đế.
- `do_chien__truoc_sau4_ung.png`: ủng đồ chiến giống hệt trước/sau ở cả 3 mặt. Lỗi cũ vẫn còn: ngón chân thò ra mũi ủng ở mặt trước.
- `vay_xanh_mu__truoc_sau4_mu.png`: mũ (vòng trên trán) giống hệt trước/sau ở cả 3 mặt. Lỗi cũ vẫn còn: mảnh vỡ lởm chởm trên trán.

## 5. Hằng mới (nguồn đo ghi trong chú thích code)
- `no_ong.rs`: `TI_DAI_MIN` 2,0; `KIN_MIN` 0,5; `DAY_LAT` 0,02 m; `W_TRON` 3; `NO_MAX` 2,0; `SO_QUAT_NO` 24; `W_QUAT` 2; `DAY_FR` 0,15; `NGANG_MAX` 0,7071.
- `no_ong_lat.rs`: `SO_QUAT` 8; `DOI_MAX` 0,12 m; `TIM_1` 0,06 m; `TIM_2` 0,03 m; `DAI_DAY_MIN` 1,5.

## 6. File
- Mới:
  - `src/no_ong.rs` (luật + `vua_cung_ong` + `no_ong`);
  - `src/no_ong_lat.rs` (PCA, hướng 2D, góc xoay, tâm mặt cắt thân, vòng kín, trung bình trượt, bao trên 1D, 2 test);
  - `src/no_ong_quat.rs` (lưới lát × quạt: bao trên 2D, nội suy song tuyến, 1 test);
  - `tests/no_ong.rs` (test giả nhanh: ống hẹp lệch quanh trụ thì sau nở không xuyên, không cạnh giãn > 2×, hai vòng kề chênh < 5 %; ống ngắn rộng → None);
  - `tests/chan_doan_ong_cung.rs` (`#[ignore]`, chẩn đoán + xuất OBJ).
- Sửa:
  - `src/vua_dang.rs`: thêm 2 dòng nhánh `(_, LoaiManh::Cung) => crate::no_ong::vua_cung_ong(..)` ở `vua_dang_do`. Tệp có 230 dòng, đã dài sẵn 228 dòng (dưới trần 300).
  - `src/lib.rs`: +3 dòng `pub mod`.
- Sao lưu: `ke_hoach/bao_cao/refactor_sao_luu_2026-12-14/toc_vai_luot7_ong/crates/xuong-vai/src/{vua_dang.rs, lib.rs}`.
- Không đụng `mac_nghi.rs`, `can_giay.rs`, `can_cung.rs`.

## 7. Test
- `--lib`: 25/25 đạt, gồm 3 test mới.
- `tests/no_ong.rs`: 2/2 đạt.
- `tests/vua_dang.rs`: 8 đạt, 1 ignore. `tests/mac_nghi_co_da.rs`: 1 đạt.
- `mac_ba_bo_giu_manh`: **đạt** (log `luot7_ong_giu_manh.log`). Cả 3 bộ giữ 100 % đỉnh, đỉnh trùng bị tách 0. Có một lần chạy trước đó trượt ở vay_xanh_mu ("đỉnh trùng bị tách"), lúc agent B đang sửa `han_trung`/`mac_nghi`. Váy xanh không có ống nên không đi qua code mới.

## 8. Sửa lùi (09:10) — kiểm lại lượt 8 (2026-12-16)
Không sửa code lượt này (`no_ong.rs` giữ nguyên bản 09:10, 207 dòng). Sao lưu báo cáo cũ: `_thu/vai/no_ong_cung_truoc_luot8.md`.

**Lý do.** Sau nở theo tia, vài đỉnh (tâm quạt của nắp đóng miệng ống ở mép sau cổ giày, 14 tam giác, nằm giữa ống chân, sâu 40–46 mm) vẫn ở TRONG thân (kc < 0). Một đỉnh như vậy làm `CungTheo`/`ba_bo` đẩy cả chiếc giày 143,6 mm, và dời riêng ra da thì ≈ 0 (đẩy riêng tạo lại gai). Hàm `gop_vao_vien` (chạy ngay sau nở, chỉ ở mảnh rời đã được nở ống): đặt đỉnh trong thân trùng đỉnh kề (qua tam giác) gần nhất đang ở ngoài thân, lặp ≤ 3 lượt. Tôpô giữ nguyên, nắp co về viền.

**Số trước → sau** (đo lại 2026-12-16, tuần tự):
- Giày công sở đứng: xuyên 2 đỉnh (mỗi chiếc 1) → 0 đỉnh, sâu −0,0 mm (log `luot8_rel_ba_bo.log`: `CUNG T/A bo_cong_so ... xuyên 0 đỉnh`). Mỗi chiếc gộp 1 đỉnh (dòng `NỞ ỐNG ... 1 đỉnh vẫn trong thân → gộp`).
- `ba_bo`, bộ công sở: 0 đỉnh xuyên, xuyên max 0,000 mm ở cả 6 tư thế (trước sửa lùi 122 đỉnh/26,04 mm theo tác giả). Dòng `CUNG ngoi/squat bo_cong_so`: xuyên 0, nhưng "sâu sau khớp" 46,7/43,5 mm và đẩy 52,2/148,2 mm (xem giới hạn).
- Số đỉnh đã gộp từng bộ: công sở 2 (chiếc 0: 1, chiếc 1: 1, trên 5 777 đỉnh giày); đồ chiến 0 và váy xanh 0 (không có mảnh rời nào dạng ống nên không đi qua `gop_vao_vien`).

**Kiểm bằng mắt người phản biện (đọc code).**
- Chỉ chạy trong nhánh `no_ong` thành công, nên bộ khác không đổi: số liệu đồ chiến/váy xanh trong log mới trùng log trước sửa lùi.
- Đỉnh trùng vị trí: đỉnh gộp trùng đỉnh kề → tam giác suy biến (diện tích 0) ở nắp. Pháp tuyến dùng `xuong_kieu::lbs::phap_tuyen` (cộng tích có hướng theo diện tích, `normalize_or(Y)`) nên tam giác suy biến góp 0, không sinh NaN. `ba_bo`: không hữu hạn = 0 ở cả 3 bộ. `mac_ba_bo_giu_manh`: giữ 100 % đỉnh, đỉnh trùng bị tách 0 ở 3 bộ.
- Rủi ro còn lại (chưa gặp): hai đỉnh trùng vị trí ở đường may (khác chỉ số) cùng nằm trong thân có thể chọn hai đỉnh kề khác nhau, hở đường may. Ở giày công sở mỗi chiếc chỉ có 1 đỉnh nên chưa xảy ra.
- Chi phí: O(số đỉnh trong thân × số tam giác) mỗi lượt; ở đây 1 đỉnh/mảnh nên không đo được; nở ống vẫn ~75 ms/chiếc.

**Ảnh** `_thu/vai/lech_ao/anh/luot7_ong/bo_cong_so__truoc5_sua_lui_giay_sua_lui.png` và `..._ban_chan_sua_lui.png` (hàng trên "truoc5", hàng dưới "sua_lui"; mô tả điều nhìn thấy, không chấm đẹp):
- Mặt trước: trước, hai ống giày lệch, hở, da bắp chân lộ ở mép trong ống phải, ngón chân thò ở mũi giày trái. Sau, hai ống phủ kín cẳng chân tới dưới gối, không thấy ngón chân; dây buộc chéo chìa ra hai bên.
- Mặt sau: trước, ống chỉ phủ nửa chiều rộng, bắp chân lộ hẳn, mép răng cưa. Sau, ống liền, kín tới dưới gối, bề mặt có sọc dọc do tô bóng từng mặt; còn vệt da nhỏ ở đáy gót.
- Mặt bên: trước, răng cưa dọc khe sau ống, bắp chân lộ qua khe. Sau, ống liền, trơn; còn vệt da mảnh dọc mép đế phía gót và dưới mũi.
- Cận bàn chân: trước, ngón chân lộ ở mũi, gót/cổ chân lộ. Sau, mũi kín, gót kín, chỉ còn vệt da mờ dọc mép đế.

**Test (đo 2026-12-16, 09:2x–09:5x).**
- `cargo check --offline -p xuong-vai --all-targets`: sạch, một cảnh báo cũ `unused variable ti` ở `tests/chong_than.rs:71` (không phải do bước này).
- Debug cả crate (`_thu/vai/lech_ao/luot8_debug.log`): 148 đạt, 0 trượt, 63 bỏ.
- Release `--ignored`: `mac_ba_bo_giu_manh` đạt (`luot8_rel_mac_ba_bo_giu_manh.log`); `ao_nhanh_daydep` đạt (cả 2 test: debug 1 đạt + `dinh_nhanh_trung_bit_that` release đạt, 60 khung trùng bit ở váy xanh và công sở; `luot8_rel_ao_nhanh_daydep.log`); `ba_bo` TRƯỢT (`luot8_rel_ba_bo.log`) vì hai thước không thuộc giày: váy xanh Object_29 (mũ) tư thế A 97 đỉnh xuyên/18,6 mm (T: 33/5,5 mm, có từ trước), và thước giãn % 4 050 % (công sở), 5 612 % (đồ chiến), 33,8 % (váy xanh) trên 5 %. Số trượt của log tác giả `luot7_ong_ba_bo_sualui.log` giống hệt từng số, nên không do lượt 8 và không do `gop_vao_vien` (mũ không qua nhánh nở ống).
- Cổng vải `python kiem/cong_tong.py --mien vai`: tầng nhanh 18/18 đạt (`luot8_cong_vai.log`). Tầng đầy đủ `--tang day-du --mien vai`: 21 đạt/4 trượt (`luot8_cong_vai_dayđu.log`): VAI-2.6, 3.5, 3.6 (trượt sẵn, 3.5/3.6 do `ba_bo` như trên) và VAI-2.7 (`day_ao`). Chạy lại riêng VAI-2.7 (`luot8_day_ao_lai.log`): 6/6 đạt, 2,88 s → trượt thất thường lúc máy bận (có agent khác chạy cargo), không phải hỏng thật.

**Giới hạn còn lại (không do `gop_vao_vien`, có từ trước).**
- Đường app `AoNhanh`, giày công sở: squat 119 đỉnh/45,8 mm, ngồi 57 đỉnh/50,9 mm xuyên, vì giày bám cứng xương cẳng chân.
- Đường `ba_bo` (CungTheo): giày ở squat/ngồi vẫn bị đẩy 148,2/52,2 mm sau khớp 43,5/46,7 mm (xuyên 0 nhưng đẩy lớn).
- Ngón chân lộ ở ủng đồ chiến; mảnh vỡ trên trán ở mũ váy xanh; dây buộc giày chìa ngoài ống; vệt da mảnh dọc đế.
- `ba_bo` đang trượt thước giãn % ở cả 3 bộ và xuyên mũ ở tư thế A (ngoài phần của bước này).

**Kết luận: GIỮ CÓ LƯU Ý.** `gop_vao_vien` đạt mục đích (đỉnh xuyên giày công sở 2 → 0, 6/6 tư thế 0 xuyên, không NaN, không đổi bộ khác, test crate 148/0), nhỏ (≈ 25 dòng), không có lỗi do nó gây ra. Lưu ý: `ba_bo` và VAI-3.5/3.6 vẫn trượt do thước giãn % và mũ váy xanh (cần agent khác/lượt sau), VAI-2.6 trượt sẵn, và giới hạn app AoNhanh ở trên.
