# Báo cáo miền TÓC + QUẦN ÁO (TOC, VAI) — ĐÓNG MIỀN sau đợt mở lại (2026-12-14)

## ĐỢT MỞ LẠI 2026-12-12 → 14 — ĐÓNG MIỀN (mới nhất; các mục dưới là lịch sử)

Nhịp: code một lượt → test chung một lượt (`_thu/vai/luot_test_4_2026-12-13.md`, `_thu/vai/luot4/`, `luot5/`) → kiểm độc lập một lượt → sửa gom. Cargo qua hàng đợi 2 khe `_thu/vai/cargo_2khe.sh`. Không xoá gì, không nới ngưỡng.

| Mục | Kết luận (kiểm độc lập) | Dòng `bo_theo_loi_nguoi_dung` | Số chính |
|---|---|---|---|
| TOC-2.7 | ĐẠT (vòng 5) | không có | 0,116–0,121 ms (ngưỡng 0,2) |
| TOC-3.8 | ĐẠT (vòng 4) | ĐÃ GỠ | white 0,216–0,231; ponytail 0,164–0,168 ms/khung (ngưỡng 0,3); dựng 0,95–1,12 s; băm trùng gốc |
| TOC-1.4 | ĐẠT biên mỏng (vòng 3, 2026-12-14) | — | nhóm "sâu trong" 20,5–21,2× (ngưỡng 20×, không đổi); "thất thường quanh ngưỡng": hôm 13 từng đo 18,9×. Đã GỠ 12 `#[inline]` đợt này thêm ở `xuong-va-cham` (không nhanh hơn); tóc sau gỡ vẫn đạt (0,113 / 0,213 / 0,162 ms) |
| VAI-3.4 | ĐẠT (vòng 5) | ĐÃ GỠ | 12 ca thân A: 0 đỉnh xuyên > 5 mm; `vay_than_that` nay đỏ khi thiếu thân A |
| VAI-2.6 | TRƯỢT (vòng 6) | GIỮ | da lộ 0,1553 / 0,0944 / 0,1435 % (ngưỡng < 0,05); thủng do mặt nạ 0/0/0; tốt hơn vòng 5 (0,1846/0,1630/0,1484) |
| VAI-3.5, 3.6 | TRƯỢT (vòng 4) | GIỮ | `ba_bo` 0/3 (người dùng: "Đồng ý 3 bộ"); đứng/T/giơ tay/cúi đạt ở vay_xanh_mu, do_chien; xổm/ngồi không đạt |

Cổng: `--mien toc` 23 đạt / 1 trượt (TOC-1.4, lúc máy bận; đo riêng 5/5 đạt). `--mien vai` 21 đạt / 4 trượt (VAI-2.6, 3.5, 3.6 và VAI-1.8; VAI-1.8 chạy riêng 3/3 xanh + 1 lần của người kiểm, không tái hiện — nghi do chạy chung, chưa chứng minh). File `.rs` > 300 dòng ở xuong-vai/xuong-pbd: 0.

**Vải rộng (GIỮ bản trộn, không mở vòng sửa nữa — quyết định điều phối).** Giãn % đứng/xổm/ngồi, trước → nay: váy vay_xanh_mu 9,6/360/227 → 4,0/297/**304**; do_chien Object_16 11,1/193/24,2 → 4,0/**434**/4,5; LowerBody 5,4/771/204 → 4,0/298/**231**; Skirt 3,5/461/322 → 1,6/276/107. Ba ô đậm là LÙI. Xuyên lùi so vòng 3: 1–2 đỉnh < 2 mm ở khung chuyển (váy xổm, Skirt xổm/ngồi). Test `gioi_han_gian_chan_tren` (1 % → < 2 %): người kiểm đo phép chiếu hội tụ về 1,00 % từ trên → nới có lý do, giữ; có thể siết 1,5 %.

**Mảnh ôm.** Giới hạn giãn `om_gioi_han` (trong `BamOm::khung`) nay TẮT MẶC ĐỊNH (`ThamSoGioiHan.bat = false`, mã giữ; `_thu/vai/doi_mac_dinh.md`) vì nó làm VAI-2.6 lùi (da lộ 0,49 / 0,14 / 0,63 % khi bật) và vò vải (găng squat gập > 90° 364→547, lật 374→512; UpperBody 47→180, 29→94). Mặc định mới: vượt thân do_chien p99 234 % / max 2555 %, bo_cong_so p99 450 % / max 3409 %, xuyên 0 (khi bật: 2,00/2,03 và 2,02/2,28 %). Hoà giải "trượt ≤ 1 cm" không đạt cả hai thước → tắt (`truot_max = 0`). Găng bo_cong_so = LỖI ĐẦU VÀO (0 % đỉnh gần tay). ms/khung bộ (tải thấp): vay 240–250, do_chien 44–45, bo_cong_so 261–264.

**Mảnh cứng.** 0 xuyên mọi tư thế, nhưng bị đẩy xa (thước chưa chấm): do_chien xổm Object_40 174 mm, Object_15 64 mm; giày bo_cong_so xổm 50 mm; mũ váy cúi 26 mm.

**Ảnh chờ người dùng duyệt:** `_thu/vai/cho_duyet/` (`*_tat.png` = mặc định hiện tại; `*_bat.png`, `gioi_han_bat_cu/` = lúc bật). Tham khảo: `dau_cuoi` trượt 3/3; `toan_kho` 1/23 (đo lúc bật).

**Chờ quyết (đề xuất, chưa ai duyệt):**
1. VAI-2.6: định nghĩa da lộ (đếm cả khe/hở hay chỉ lún — chỉ lún vẫn ~0,15 % ở áo thun nên chưa đủ); hướng vừa dáng (dàn đỉnh theo tiếp tuyến trước khi nâng / cho cạnh max tăng).
2. Mảnh ôm: giới hạn giãn bật thì vò vải + hở da, tắt thì giãn lớn → cần cách khác (tối ưu sau).
3. Luật loại găng đặt sai chỗ: mảnh hình bàn tay phải có ≥ 60 % đỉnh trong ~3 cm quanh xương hand/cẳng tay.
4. Thước "khoảng đẩy" cho mảnh cứng; tiêu chí giãn cho VAI-3.4 (váy lò xo giãn: squat 454 %, ngồi 714 % / 1215 %).
5. TOC-1.4: ngưỡng 20× nằm sát dải đo (18,9–21,2×).

**Tồn nhỏ:** `that_dau_cuoi` (xuong-toc) và ~24 test vải (`toan_kho`, `chan_doan_bam`…) còn thoát êm khi thiếu thân A; test mảnh ôm/cứng chỉ đo khung cuối; `NGUONG_RONG` hằng chết; chữ "trung vị" sót; hàm váy (`gan_da_vay_than`…) và `BamOm` chưa được `xuong-app` gọi; `src/vua_dang_mat.rs` không ai gọi. Đề xuất xoá: `_thu/vai/de_xuat_xoa_2026-12-12.md` (có phần bổ sung 12-14).

### VÒNG CUỐI 2026-12-14 (mở lại một vòng: thiết kế + hỏi Codex → 3 agent code → test chung + kiểm độc lập)

Kết luận kiểm độc lập: VAI-2.6 (v7), VAI-3.5 (v5), VAI-3.6 (v5) vẫn TRƯỢT, GIỮ dòng `bo_theo_loi_nguoi_dung`. Thiết kế: `_thu/vai/thiet_ke_vong_cuoi.md`; log `_thu/vai/vong_cuoi/` (A_*, B_*, C_*, K_*).

- **B vải rộng — có cải thiện, BẬT mặc định** ("khối cứng lặp" trong `day_dep.rs`, `VONG_KHOI`=8). Giãn % xổm/ngồi trước → sau (người kiểm đo, 2 lần trùng byte): váy 296,9/303,9 → 296,9/**126,6** (xuyên 2 đỉnh → 0); do_chien Object_16 433,5/4,5 → **4,5**/4,5 (đạt); LowerBody 297,6/230,6 → 276,3/230,6; Skirt 276,0/106,8 không đổi (còn 1 đỉnh xuyên < 2 mm). 24 ô: 4 tốt hơn, 20 không đổi, 0 tệ hơn. `ba_bo` vẫn 0/3 (váy 297 %; do_chien 48,7 % do mảnh ôm; bo_cong_so 3409 %). Gốc đã xác định: lưới dựng từ proxy chỉ giãn 5–20 %; vỡ ở bước THOÁT từng đỉnh + KHỐI CỨNG. Tắt (tệ hơn): `KHUNG_DINH`, `TRON`.
- **A vừa dáng (tiếp tuyến, `vua_dang_tt.rs`)**: không cải thiện (jean 0,1181 → 0,1184), chậm 1,5× → cờ `tiep_tuyen` TẮT.
- **C mảnh ôm (`giai_lap.rs`, `bam_poisson.rs`)**: Poisson giúp giơ tay (234 → 24 %; 90 → 20 %) và da lộ (0,140/0,092/0,118 %) nhưng squat/ngồi tệ hơn, găng chậm 4×, sinh 1 px thủng do mặt nạ → `poisson`, `day_tron` TẮT. Mặc định trùng gốc: mảnh ôm 234/2555 và 450/3409 %, da lộ 0,1553/0,0944/0,1435 %, thủng 0/0/0.
- Tốc độ (tải 0): váy 237–244, do_chien 44–45, bo_cong_so 247–259 ms/khung (không lùi).
- Test debug: pbd 66/0, vai 123/0, toc 48/0. Cổng `--mien vai`: 22 đạt / 3 trượt (đúng 3 mục trên). VAI-2.7 (5/6 lần đạt, nhạy tải, ghi `dat` + chi tiết), VAI-3.2 (4/4 đạt) đã ghi biên bản. Không file > 300 dòng.
- Xanh giả: 24 test vải + `xuong-toc/dau_cuoi` nay đỏ khi thiếu thân A. Còn sót (test `#[ignore]`): xuong-toc `can_dau`, `day_toc_that`, `xuat_lo_xo`, `va_cham_toc`; `phan_loai_that` bỏ qua êm bộ không nạp được.
- **Còn thiếu để đạt:** (1) cách thoát khỏi thân giữ được cả cạnh rất ngắn cho váy xổm/Skirt/LowerBody; proxy LowerBody còn 15,5 % chưa rõ gốc; (2) luật bám riêng cho vùng da tự chồng khi squat (quần lót, găng); (3) luật loại găng bo_cong_so đặt sai chỗ — không có thì 3/3 bộ không đạt được; (4) VAI-2.6: chưa có hướng nào hạ da lộ xuống < 0,05 %.

### VÒNG 2 (2026-12-14, sau vòng cuối) — kiểm độc lập xong

Thiết kế: `_thu/vai/vong_2/thiet_ke.md`. Log người kiểm: `_thu/vai/vong_2/K_*`, bảng `K_24_o.csv`.

**Vải rộng — CÓ cải thiện, đã BẬT mặc định** (`TRUOT`, `GHIM_HAI`; 24 ô: 6 tốt hơn, 18 không đổi, 0 tệ hơn; hai lần chạy trùng băm):

| Mảnh (giãn hiển thị %, xổm / ngồi) | Trước | Sau |
|---|---|---|
| váy `vay_xanh_mu` | 296,9 / 126,6 | 109,1 / 81,8 |
| LowerBody (bo_cong_so) | 276,3 / 230,6 | 191,2 / 38,1 |
| Skirt (bo_cong_so) | 276,0 / 106,8 | 155,6 / 81,9 |
| do_chien Object_16 | 4,5 / 4,5 | 4,5 / 4,5 |

- Proxy LowerBody 15,5 / 9,5 → 12,7 / 4,0 %. Gốc: cạnh nối hai ghim cứng trong vỏ chỉ có 2 ghim bị bỏ qua (đã sửa, `GHIM_HAI`); phần còn lại do bước giới hạn của `xuong-pbd` hết 64 lượt chưa hội tụ (chưa đụng).
- Skirt còn 1 đỉnh xuyên 1,68 / 1,83 mm (có từ trước). Chưa ô xổm/ngồi nào ≤ 5 % → `ba_bo` vẫn 0/3.
- ms/khung theo bộ: 244,1→242,8; 46,0→46,0; 263,7→267,3. Theo ô: LowerBody xổm +15 %, ngồi +17 %, do_chien Object_16 xổm +27 % (24,0→30,3 ms, giãn không đổi).
- Ảnh mới ở `_thu/vai/cho_duyet/` (ảnh cũ giữ ở `cho_duyet/truoc_vong_2/`): bằng mắt váy xổm vẫn vò/rách, chưa khác rõ. CHỜ NGƯỜI DÙNG DUYỆT.
- Đã gỡ biến môi trường ghi đè cờ khỏi thư viện.

**Mảnh ôm — mã giữ, cờ TẮT** (`chon.bat`, `co_phap`, `neo_chong`): trong `ba_bo` tốt hơn rõ (do_chien xổm/ngồi 48,7/28,1 → 15,4/12,7; bo_cong_so cúi 202,6 → 38,4) và không ô `ba_bo` nào tệ hơn, nhưng mọi cấu hình làm `vua_goc` tệ hơn (do_chien gập > 90°: 11 → 13; UpperBody lật 35 → 37–43) và ba bậc mặc định làm da lộ áo thun tăng. Cấu hình tốt nhất (chọn + co_phap, kẹp 2 mm): da lộ 0,1373 / 0,0880 / 0,1014 %, thủng 0, vẫn vướng `vua_goc`. Số mặc định trùng gốc. Găng: bo_cong_so max 3409 % (có găng) / 990 % (không găng).

**VAI-2.6 — thiết kế kết luận KHÔNG KHẢ THI trong vòng này**, không code: áo thun và quần tâm bị chặn bởi da nhìn qua lỗ mở thật của áo (bỏ hết lún vẫn 0,104 % / 0,054 %); jean lộ ở gối, không ở bụng. Da lộ giữ 0,1553 / 0,0944 / 0,1435 %. Cần người dùng quyết: đổi hình áo hoặc đổi thước.

**VAI-1.8 / 1.9 — chập chờn do LỆNH CỔNG, không phải mã**: chỉ trượt ở `toc_do_luoi_5k` (8 ms). Máy sạch, đúng lệnh cổng: 1.8 đạt 3/5, 1.9 đạt 4/5 (trượt 8,5–9,2 ms); chạy riêng test tốc độ 5/5 đạt (6,64–7,10 ms). Cùng một binary từ 13-12; lệnh cổng không đổi từ 12-12; số gốc 6,1–7,2 ms trong biên bản đo bằng cách chạy RIÊNG test tốc độ. Đề xuất (chờ điều phối quyết, chưa đổi): VAI-1.9 chạy riêng `-- --ignored toc_do_luoi_5k`; VAI-1.8 thêm `--skip toc_do_luoi_5k`. Biên bản hiện ghi "truot".

**Xanh giả — đã bịt nốt 5 test.** 4 test tóc xanh và đỏ thật khi thiếu dữ liệu. `phan_loai_that` nay ĐỎ THẬT: thiếu file `quan_ao/mai_shiranui__bo_do_mai.glb` (`_ket_qua.json` còn ghi) → cổng **VAI-2.2 từ đạt thành trượt**. Chờ quyết: trả file hay gỡ bộ khỏi danh sách.

Tra thêm: `quan_ao/_phan_loai.md` dòng 7 ghi người dùng đã bỏ bộ này ngày 18/11 (chuyển sang `_bo_di`); `_ket_qua.json` chưa cập nhật theo. Biên bản VAI-2.2 đã thêm vòng 4 ghi "truot" (sao lưu `VAI-2.2.toml.truoc_vong_2_2026-12-14`).

**Cổng:** vai 21 đạt / 4 trượt (VAI-2.2, 2.6, 3.5, 3.6; trước 22/3); tóc 24/24 (trước 23/1). Debug: pbd 66/0/4, vai 124/0/47, toc 48/0/5.

**Cập nhật sau vòng 2 (2026-12-14, người dùng đồng ý qua điều phối; đã kiểm độc lập):**
- VAI-1.8 / VAI-1.9 → **ĐẠT**. Đổi lệnh cổng (sao lưu `kiem/cong/vai.toml.truoc_tach_toc_do_2026-12-14.bak`): 1.9 chỉ chạy riêng `toc_do_luoi_5k`; 1.8 thêm `--skip toc_do_luoi_5k` (vẫn chạy test 40 s; hợp hai cổng vẫn đủ 15 test). Ngưỡng 8 ms không đổi. `do_cong.py` 5/5 mỗi cổng lúc 0 cargo; người kiểm đo riêng 6,805 / 7,349 / 6,947 ms. Biên chỉ 8–15 %, máy rất bận vẫn có thể đỏ.
- VAI-2.2 → **ĐẠT**; VAI-2.1 vẫn đạt. Hai chỗ sửa: `quan_ao/_ket_qua.json` mục `bo_do_mai` đổi `"ok": true` → `false` (một từ; sao lưu `_ket_qua.json.truoc_tat_bo_do_mai_2026-12-14.bak`; không gỡ hai dòng vì sẽ hỏng cả kho) và `tests/nap_kho.rs` số bộ kho thật 23 → 22 (`SO_BO_TAT_THAT = 1`). Kho nạp 22 bộ, 109 mảnh; tỉ lệ khớp đo lại nguyên trạng 73/76, giống vòng 3.
- Cổng miền vải: **22 đạt / 3 trượt** (VAI-2.6, 3.5, 3.6).

**Refactor 2026-12-14 (tối; "giờ refactor đi") — chỉ đổi cấu trúc, đã kiểm độc lập ĐẠT.**
- Tách (trước → sau, dòng): `xuong-vai/src/giai_lap.rs` 300 → 225 (+`giai_lap/test.rs` 74); `kieu.rs` 283 → 141 (+`kieu/mo_phong.rs` 146); `gian_canh.rs` 263 → 203 (+`gian_canh/thu_gon.rs` 65); `day_truot.rs` 300 → 143 (+`day_truot_buoc.rs` 165); `day_dep.rs` 284 → 179 (+`day_dep_dinh.rs` 116); `xuong-phu/src/ngon.rs` 281 → 221 (+`ngon/hai.rs` 69); `xuong-toc/src/day_nhanh.rs` 251 → 147 (+`day_nhanh/xu_ly.rs` 111).
- Hàm test > 100 dòng tách hàm phụ cùng file: `chan_doan_rong` 125 → 62, `chan_doan_bam_mat` 113 → 82, `chan_doan_vuot` 103 → 77. 13 `#[ignore]` trống đã điền lý do.
- Số: `ba_bo` trùng từng dòng với mốc trước (chỉ khác ms); `xuong-phu` release 141/0 trước và sau; debug `xuong-toc` 48/0/5, `xuong-vai` 124/0/47; cổng tóc 24/24, vải 22 đạt / 3 đỏ đã biết (VAI-2.6, 3.5, 3.6) — y như trước.
- Tổng dòng `.rs` 5 crate: 46.033 → 46.097 (+64, toàn `mod`/`use`/`impl`). Sao lưu: `ke_hoach/bao_cao/refactor_sao_luu_2026-12-14/toc_vai/`. Kiểm độc lập: `_thu/vai/refactor/kiem_doc_lap.md`. Danh sách "bỏ được" (chưa xoá gì): `ke_hoach/bao_cao/bo_duoc_toc_vai_2026-12-14.md` (~1.148 dòng chắc: 219 chết thật + ~930 nhánh cờ tắt).

## ĐỂ TỐI ƯU SAU (người dùng 2026-12-12: "quần áo cứ làm đã, sau đó chúng ta sẽ quay lại tối ưu cụ thể sau")
Ngưỡng KHÔNG nới. Đường chạy thật dùng được: 3 bộ chuẩn mặc lên, chạy đủ 6 tư thế, không panic, xuyên lưới hiển thị 0.
Số dưới đã khớp với LƯỢT TEST CHỐT 3 (`xuong/_thu/vai/luot_test_3_2026-12-12.md`, máy bận 8–14 tiến trình cargo/rustc):
5 crate debug 311 qua / 0 trượt / 53 ignore; `ba_bo` 0/3 (giãn cấp bộ: vay_xanh_mu 359,7 %; do_chien 192,9 %, 9/13 mảnh hợp lệ;
bo_cong_so 3409 %), xuyên 0 đỉnh / 0 mm cả 3 bộ; 2 lần chạy trùng mọi cột trừ cột thời gian; `vua_dang` 21/23; không file .rs > 300 dòng;
`dau_cuoi` vải đỏ (bo_cong_so 3409 %, suon_xam 13758 %, kimono 9 đỉnh / 6,09 mm); cổng `--mien vai` CHƯA có kết quả hợp lệ.
TOC lượt này: 2.7 một lần đạt (min 0,1778 / 0,1735), một lần trượt biên (0,2093); 3.8 trượt 2 lần (min 0,3355; 0,3774) — đều lúc máy bận.
Danh sách ĐỀ XUẤT XOÁ (chưa xoá, 0 chỗ gọi): `xuong-vai/src/cau_phong_dui.rs`, `vo_bam_than.rs`, `day_muot.rs`, `khau_vo.rs`,
`ghim_vong.rs`; `xuong-pbd/tests/tam_chan_doan.rs`; hàm `mo_phong::va_cham_the_gioi`, `lech_cung::la_lech_cung`. Biên bản vòng cuối: xem `kiem/bien_ban/`.

**ĐỢT KIỂM 8 (3 người kiểm Sonnet tự đo, 2026-12-12 chiều; biên bản vòng mới) — ĐÓNG MIỀN, tất cả giữ "truot":**
VAI-2.6 v5, VAI-3.4 v4, VAI-3.5 v3, VAI-3.6 v3, TOC-2.7 v3, TOC-3.8 v3 (hai mục TOC: trượt lúc máy bận 9–21 tiến trình,
chờ đo lại lúc máy rảnh; ponytail của TOC-3.8 chưa đo vì test dừng ở assert tóc white). Số người kiểm trùng số lượt test chốt.
Người kiểm xác nhận thước: xuyên đo trên lưới hiển thị sau `day_dep`; giãn rộng = max hai lưới; `dat()` đúng 5 mm / 5 % / 0 đỉnh,
không ngoại lệ theo tên; chạy lặp lại trùng bit; 3 bộ đủ 6 tư thế không panic/NaN.
Chỗ hở thước/cổng còn lại (CHƯA sửa — để lúc quay lại): (1) `NGUONG_RONG` 1 mm nới "0 đỉnh" cho mảnh rộng (hiện vô hại, xuyên 0);
(2) mảnh Cung không mô phỏng/không đo; (3) `ba_bo`, `dau_cuoi`, `kiem_dau_vao`, `mat_na_that` trả xanh nếu không nạp được thân A;
(4) xuyên và giãn hiển thị chỉ đo ở khung cuối; (5) `vay_than_that` assert "vượt thân neo" chứ không phải số thô;
(6) `xuong-toc/tests/dau_cuoi.rs` còn in chữ "trung vị" dù assert dùng min 5 lượt; (7) `mat_na_cd` không có assert (788 s).

**VAI-2.6 mặt nạ ẩn thân** — da lộ 0,1846 / 0,1630 / 0,1484 % → ngưỡng < 0,05 %; px thủng do mặt nạ 0 (đạt).
- Nguyên nhân: (1) `src/anh_da_lo.rs` đếm cả mặt sau bàn tay (ca: jean_ao_len, hướng [0,866; −0,5; 0], px (102,108),
  tam giác 62160) — lỗi nền của thước, không do mặt nạ; (2) mặt tam giác áo còn cắt qua da sau vừa dáng (16–97 mẫu, sâu 29–74 mm).
- Người kiểm vòng 5 (TRƯỢT): "không ẩn gì" cũng ra đúng 0,1846 / 0,1630 / 0,1484 % → da lộ KHÔNG do mặt nạ mà do da thấy
  được qua khe cổ/gấu/tay + lỗi nền bàn tay; thủng thô 4/9/3 px = nền 4/9/3 px → do mặt nạ 0. Muốn đạt phải sửa thước hoặc vừa dáng.
- Đã thử: che theo pháp tuyến (thủng vọt 1000–4900 px, bỏ); trần sâu 2 cm (`sau_toi_da`); ràng buộc mẫu mặt (`mau_mat`).
- Thử tiếp: sửa thước `anh_da_lo` (cần người dùng duyệt vì là đổi cách chấm); đưa ràng buộc mẫu mặt vào trong vòng thổi dần.

**VAI-3.4 váy lò xo trên thân A thật** — số thô squat 40 đỉnh / 19,0 mm; "vượt thân neo" 0; thân giả 0 → ngưỡng 0 đỉnh / ≤ 5 mm.
- CÂU CHỜ NGƯỜI DÙNG: chấm số thô hay "vượt thân neo" (thân LBS của A tự chồng bụng–đùi khi squat nên số thô không về 0 được
  nếu váy bám đúng da). Cổng `vay_than_that` đang assert "vượt thân neo" → xanh; biên bản chấm thô → trượt.

**VAI-3.5 / 3.6 mảnh RỘNG (XPBD proxy)** — giãn = max(proxy, hiển thị), ngưỡng 5 %:
- Đứng: vay 9,6; do_chien Object_16 11,1; LowerBody 5,4; Skirt 3,5. Squat/ngồi: vay 360/227; Object_16 193/24; LowerBody 771/204; Skirt 461/322.
- Nguyên nhân: nếp háng trước (x ±0,07–0,12, y 0,96–1,07) — đùi gập ép vải giữa ghim bụng và đùi; cạnh nối hai ghim bị da kéo.
- Đã thử, có ích (đang bật): vỏ rời bám cứng (`vo_theo`), 16 lượt kéo sau va chạm, `day_dep` có chặn đẩy xa, gộp cạnh < 1 mm
  (`proxy_gop`), đích ghim theo khớp cứng Kabsch (`ghim_khung`).
- Đã thử, bỏ/tắt: dựng lại lưới đều; bỏ va chạm đỉnh kẹp; khâu vỏ; ghim vỏ xa; bám mặt thân từng đỉnh; bỏ ghim trên khe thân
  (1863 → 12495 %); va chạm theo vùng; chỉ ghim một vòng (`ghim_vong`: đứng 5,4 → 10 %); ngưỡng ghim chi 0,05; keo_sau 48.
- Thử tiếp: GHIM MỀM / chiếu đích ghim thoả độ dài cạnh (chưa thử); `VONG_RONG = 2` (đứng xuống 1,8–8,4 % nhưng `ba_bo` 326 s —
  cần tối ưu tốc độ trước); bỏ ghim vùng háng–đùi trên + va chạm hai phía; đo xem da thân dưới mảnh giãn bao nhiêu (mới thấy ×1,06 diện tích).

**VAI-3.5 / 3.6 mảnh ÔM (vừa dáng)** — giãn vượt thân p99 squat: do_chien 19,5 %, bo_cong_so 450 % (max 3409 %) → ngưỡng 5 %.
- Nguyên nhân: áo gốc không khớp vóc A (lưng A sau lưng áo 4–6 cm; đáy quần tắm cao hơn đáy chậu A 70–80 mm; găng bo_cong_so
  nằm trước bụng trong tệp; găng do_chien tay chữ T); `mau_mat` đẩy cạnh max lên (16,9 → 26).
- Đã thử: chọn tam giác liên tục + PBD cạnh; làm trơn trường dời; thổi dần ≤ 5 mm/bước (`vua_dang_thoi`, chỉ dùng khi không tệ hơn —
  thực tế chỉ ao_thun được lợi); đặt lại tư thế cứng từng xương (`vua_dang_tu_the`, TẮT: găng về 5,7 mm nhưng áo thun/jean xấu đi).
- Thử tiếp: bộ đọc GLB lấy khung xương (`skin`) của áo để đặt lại tư thế bằng LBS thật; mẫu mặt trong vòng thổi dần.
- Tệp `quan_ao/quiet__do_chien.glb`: 4 mảnh lệch cứng từ nguồn (stocking, panties, material_6, bra_metal) — chờ người dùng.

**TOC-2.7 / 3.8 thời gian** — đã đổi sang min 5 lượt (người dùng quyết 2026-12-12; cũ: một lượt / trung vị 5 lượt), ngưỡng giữ
0,2 / 0,3 ms. Máy bận: 2.7 min 0,2018–0,2151; 3.8 min 0,39–0,47 → vẫn trượt. Chưa có số lúc máy rảnh; nếu rảnh vẫn trượt thì
tối ưu `buoc_loc` / `MotKhop::chay` / `the_gioi`.

## LƯỢT QUA ĐÊM 2026-12-12 (sửa gom → lượt test chung 06:50–07:30 → đang kiểm độc lập đợt 7)
Số dưới đây là số của tác giả + lượt test chung (`xuong/_thu/vai/luot_test_2026-12-12.md`); biên bản đợt 7 chưa xong.

**ĐỢT KIỂM 7 (người kiểm Sonnet tự đo, xong 08:35; 6 biên bản vòng mới) — 2 đạt / 4 trượt**
- Đạt: VAI-2.2 v3 (73/76 = 96,1 % bảng mù, cần 90; nhánh hình học 20/26); VAI-2.3 v2 (21/23 bộ xuyên nghỉ ≤ 2 mm, cần 81 %).
- Trượt: VAI-2.6 v4 (thủng do mặt nạ 0 px; da lộ 0,2005 / 0,1630 / 0,1484 %); VAI-3.4 v3 (thân A thật, số thô: squat 40
  đỉnh / 19,0 mm; thân giả 0; "vượt thân neo" 0 — câu chấm thô hay vượt vẫn chờ người dùng); VAI-3.5 v2, VAI-3.6 v2 (0/3).
- Sửa số ở bảng dưới: xuyên 56,9 mm của do_chien đến từ mảnh RỘNG `Object_16` (bước bám lưới hiển thị vào proxy), không
  phải mảnh ôm. So đầu đêm: xuyên 7,1 / 2,6 / 7,8 mm → 14,5 / 56,9 / 61,9 mm (LÙI, đang sửa ở lượt kế).
- do_chien 7 mảnh bị luật báo: (a) lệch cứng do tệp 4 (stocking, panties, material_6, bra_metal; dời cứng đưa về
  0,3–1,4 cm); (b) Gloves = lỗi vừa dáng của ta; (c) 2 mảnh equipment = lỗi phân loại VAI-2.2 → phải chấm trên 9/13.
- Cổng xanh sai: `dau_cuoi` (3.5) không assert; `vay_than_that` (3.4) assert "vượt thân neo", không phải số thô.
Lượt kế đang chạy (2 agent): bám hiển thị / vỏ rời + kẹp đùi; tách luật kiểm đầu vào, phân loại equipment, thêm assert.

**LƯỢT SỬA SAU ĐỢT 7 + LƯỢT TEST 2 (09:04–09:35; `xuong/_thu/vai/luot_test_2_2026-12-12.md`; CHƯA kiểm độc lập)**
- Debug 3 crate: 219 qua / 0 trượt. Không file `.rs` nào > 300 dòng. `ba_bo` lặp lại từng byte. 0/3 bộ đạt (chỉ còn vì giãn).
- Xuyên 3 bộ: 0 đỉnh / 0 mm ở mọi tư thế — nhờ bước mới `day_dep.rs` đẩy LƯỚI HIỂN THỊ ra khỏi thân sau cùng (trước bước
  này ở squat: 10,6 / 56,9 / 61,9 mm). CẢNH BÁO: test chấm giãn mảnh rộng trên PROXY, không phải lưới hiển thị; bước đẩy
  làm lưới hiển thị giãn thêm. Proxy / hiển thị (cạnh ≥ 1 mm), %: vay_xanh_mu A 10,5/7,6, giơ tay 10,7/20,9, squat
  579/145, ngồi 285/101, cúi 10,5/20,2; do_chien A 11,1/6,2, giơ tay 131/19,9, squat 203/203, ngồi 165/165, cúi 65/13,6;
  bo_cong_so đứng 3,5–9,4/1,2–3,1, squat 1863 và 320 / 1863 và 260, ngồi 1468 và 300 / 1468 và 235.
  → Câu cần quyết: giãn mảnh rộng chấm trên lưới nào (đề nghị: cả hai, lấy max).
- Mảnh ôm: do_chien vượt thân p99 21,8 %; bo_cong_so p99 561 %, max 4080 % (squat).
- Luật kiểm đầu vào nay: trung vị |kc| > 5 cm VÀ p10 |kc| > 5 cm (cả phần gần nhất cũng xa). p10 (cm): stocking 16,5,
  panties 19,6, bra_metal 10,6, material_6 6,1 | Gloves 1,8 (giữ lại). do_chien chấm trên 9/13, hỏng đúng 4 mảnh; test khoá
  xanh. Mới kiểm trên một tệp lệch; material_6 sát ngưỡng.
- VAI-2.2: thêm luật "phụ kiện treo" (trung vị 5–10 cm, sát thân < 20 %, p10 ≥ 1,5 cm → Cung/PhuKien); đổi đúng 2/109
  mảnh (hai mảnh equipment của do_chien). Cận 10 cm chọn từ dữ liệu.
- `tests/dau_cuoi.rs` đã có assert → nay ĐỎ đúng sự thật (giãn 4080 %, 406 %; một bộ xuyên 24,4 mm).
- Đã thử và bỏ (vải rộng): bám mặt thân từng đỉnh cho vỏ rời (giãn 362–593 %, xuyên 65–77 mm); không ghim ở khe thân
  (squat 1863 → 12495 %); va chạm quyết phía theo vùng (`va_cham_vung.rs`, cờ `phia_vung` mặc định tắt). Gốc giãn
  squat/ngồi: cạnh nối hai ghim cứng ở khe mông, da giãn theo (cạnh 1,5 mm → 29 mm). Hướng kế: ghim mềm / chỉ ghim vòng eo.
- Mã chưa nối thêm: `vo_bam_than.rs`, `lech_cung.rs` (chỉ in tham khảo).

**ĐỔI TIÊU CHUẨN / CÁCH CHẤM (cũ → mới; điều phối duyệt đêm 12/12, cần báo người dùng)**
1. Test thật: toàn kho 23 bộ → 3 bộ đại diện (mục "BỘ TEST CHUẨN 3 BỘ" bên dưới; nguồn: lời người dùng).
2. Mảnh ÔM: giãn thô ≤ 5 % mọi mảnh → mảnh ôm chấm "giãn vượt thân" ≤ 5 % (tỉ số dài cạnh áo ÷ tỉ số giãn da thân cùng
   chỗ, cùng hướng − 1; ghi p99 và max; cạnh ≥ 1 mm); mảnh RỘNG giữ giãn thô ≤ 5 %. Số thô vẫn ghi. Lý do: da thân A tự
   giãn A 43 %, giơ tay 184 %, squat 438 %, ngồi 364 %, cúi 223 % — áo ôm bám da không thể ≤ 5 % thô.
3. VAI-2.6: "0 px thủng" (thô) → "0 px thủng DO MẶT NẠ" = px thủng khi có mặt nạ mà không thủng ở cùng toạ độ khi không
   ẩn gì (so theo tập điểm ảnh, không trừ số). Số thô/nền ghi kèm. Da lộ < 0,05 % giữ nguyên.
4. Luật kiểm đầu vào (mới, `xuong-vai/src/kiem_dau_vao.rs`): mảnh ôm có trung vị khoảng cách tới thân > 5 cm → báo tên +
   khoảng cách, không mô phỏng, không tính vào xuyên/giãn. Chỉ mảnh "lệch cứng do tệp" mới được coi là đầu vào hỏng.
5. (SIẾT, 2026-12-12 sáng) Giãn mảnh RỘNG: chấm trên proxy mô phỏng → chấm max(proxy, lưới HIỂN THỊ sau bước đẩy cuối);
   ngưỡng 5 % giữ nguyên. Xuyên chấm trên lưới hiển thị. Lý do: bước `day_dep` đẩy lưới hiển thị có thể làm nó giãn thêm.
Ngưỡng xuyên/giãn/da lộ KHÔNG đổi.

**TỒN CHỜ NGƯỜI DÙNG / MIỀN KHÁC**
- Tệp `quan_ao/quiet__do_chien.glb` lệch từ nguồn: 13 node đều là gốc cảnh (không node cha), không skin; min/max POSITION
  đã lệch (panties x[−0,58; −0,27], material_6 x[−0,56; −0,26], bra_metal x[−0,42; −0,39], stocking x[0,32; 0,71]).
  Luật kiểm đầu vào báo 7/13 mảnh: stocking 31,7 cm, panties 22,8, material_6 13,6, bra_metal 11,0 (lệch cứng); Gloves 8,5,
  equipment Object_40 6,6, equipment_metal Object_15 6,4 (CHƯA phân nhóm: tệp / vừa dáng của ta / phụ kiện cứng — đợt 7
  phân). Sửa ở nguồn (`quan_ao/_cong_cu`) là việc ngoài miền. Bộ vẫn giữ trong 3 bộ chuẩn.
- Lỗi nền VAI-2.6 (không do mặt nạ): `xuong-vai/src/anh_da_lo.rs` đếm mặt sau lưới thân ở bàn tay là "thủng" (6/13/1 px
  trên 3 áo, có hay không mặt nạ đều thế). Ca tái hiện: áo `jean_ao_len`, tư thế A×1,0, hướng nhìn [0,866; −0,5; 0],
  ảnh 256², px (102, 108), tam giác thân 62160 (bàn tay, tâm nghỉ ≈ (−0,76; 1,56; 0,10)).
- TOC-2.7 và TOC-3.8: CHỜ ĐO LẠI LÚC MÁY RẢNH (chỉ trượt assert thời gian khi máy 98–100 % CPU). TOC-2.7 `buoc_toc_do`
  (< 0,2 ms): 9 lần min 0,206 / trung vị 0,216 / max 0,257; `buoc_loc` 0,2008–0,2176. TOC-3.8 `dau_cuoi` (< 0,3 ms):
  0,34–0,61, lúc tải nhẹ 0,29–0,35. Đã đọc đường nóng `MoPhongToc::buoc`: không có việc thừa, code đường nóng không đổi
  từ lúc cổng đạt. Lệnh cổng đã thêm `--offline`. Không đổi thước (đề xuất "min N lượt" chờ người dùng).
- `tests/so_bit.rs` cần biến `SO_BIT_TEP`; `tests/dau_cuoi.rs` (xuong-vai) không assert; `tests/mat_na_cd.rs` 344 dòng
  (> 300, cần tách); mã chưa nối: `cau_phong_dui`, `day_muot`, `khau_vo`, `di_bo_gia`.

**KẾT QUẢ LƯỢT TEST CHUNG (trước kiểm độc lập)** — debug 3 crate: 213 qua / 0 trượt. `ba_bo` lặp lại từng byte, 69 s
(lần đầu 92 s; trước tăng tốc một tư thế do_chien 110 s → 6,8 s).
| bộ | mảnh hợp lệ | xuyên (đỉnh / max mm) | ôm: vượt thân p99 / max % | rộng: giãn thô max % |
|---|---|---|---|---|
| vay_xanh_mu | 2/2 | 17 / 14,5 | – | 579 (squat); đứng 10,5 |
| do_chien | 6/13 | 65 / 56,9 (từ mảnh ôm) | 21,8 / 21,8 | 320 (squat); đứng 11,1 |
| bo_cong_so | 5/5 | 273 / 61,9 (từ bước bám vỏ rời mảnh rộng) | 561 / 4080 | 1863 (squat); váy đứng 3,5 |
→ 0/3 bộ đạt. LÙI so với giữa đêm: xuyên do_chien 0 → 56,9 mm (sau đổi vừa dáng), bo_cong_so 4,5 → 61,9 mm (sau "vỏ
rời bám cứng"). Phải sửa ở lượt kế.
- VAI-2.2: thêm luật "nửa thân dưới lỏng, xa thân ≥ 8 cm → Rong" (đổi đúng 1/109 mảnh: LowerBody của bo_cong_so).
- VAI-2.3: `vua_dang` 21/23 bộ ≤ 2 mm theo đỉnh; nhưng cạnh bị kéo giãn khi vừa dáng (tỉ số cạnh p99 1,5–3,0, max 4–26)
  và mặt tam giác còn lún 16–97 mẫu/mảnh, sâu 29–74 mm. Gốc: áo gốc nằm sâu trong thân tới 95 mm, lệch tư thế.
- VAI-2.6: thủng do mặt nạ 0 px (3 áo); da lộ 0,20 / 0,16 / 0,15 % (ngưỡng 0,05 %) — do mặt tam giác áo cắt da (VAI-2.3).
- VAI-3.4: thân giả 12 trường hợp 0 đỉnh vượt 5 mm (đẩy đỉnh váy sau da); thân A thật chưa đo lại.
- VAI-3.5/3.6: trượt (bảng trên). Gốc đã biết: (1) vải kẹt giữa hai đùi khi squat/ngồi; (2) vỏ rời bám cứng xuyên khi
  đùi gập; (3) cạnh < 1 mm; (4) áo ôm: thân LBS tự chồng 30–80 mm + cạnh dài do vừa dáng.
**Hướng lượt kế:** vừa dáng nhiều bước nhỏ (≤ 5 mm/bước, kèm ràng buộc cạnh) hoặc đưa áo về tư thế thân trước; vỏ rời
bám thân có đẩy ra ngoài; kẹp theo cả cạnh; gộp cạnh < 1 mm khi dựng proxy.

## BỘ TEST CHUẨN 3 BỘ (2026-12-12)
Chốt TRƯỚC khi chạy đo/sửa; tên đúng như `nap_kho` (`KhoThat::ten`) trả:
- Váy: `vay_xanh_mu` (GLB `sinestrea__vay_xanh_mu.glb`) — bộ váy, có mảnh Rong (XPBD qua proxy).
- Nhiều mảnh: `do_chien` (GLB `quiet__do_chien.glb`) — nhiều mảnh Om nhất (8 mảnh), chậm nhất ở đẩy áo.
- ÔM: `bo_cong_so` (GLB `gloria__bo_cong_so.glb`) — bộ ôm trượt nặng nhất lượt toàn kho gần nhất (giãn 7600 %,
  xuyên 7,81 mm, từng panic `chon_ghim`). Khảo sát `do_thoi_gian khao_sat` 2026-12-12: Om 3 / Rong 1 / Cung 1 →
  phần lớn mảnh vải là Om, nên chọn gloria (không dùng phương án dự phòng `harley_cong_so`).
Đổi tiêu chuẩn: toàn kho 23 bộ → 3 bộ đại diện, 2026-12-12, nguồn: người dùng nói 'giời ơi, sao có thể chậm đến như thế?' và 'tôi không cần test nhiều quần áo như thế'. Ngưỡng giữ nguyên. Không đổi bộ sau khi thấy kết quả.
Test: `cargo test --release --offline -p xuong-vai --test ba_bo -- --ignored --nocapture` (cùng đường ống, cùng
ngưỡng như `toan_kho`: 0 đỉnh xuyên, xuyên max ≤ 5 mm, giãn ≤ 5 %, 6 tư thế đủ khung). `toan_kho` giữ làm tuỳ chọn.
Lần chạy đầu (2026-12-12, 92 s): 0/3 đạt — vay_xanh_mu 18 đỉnh xuyên / 7,11 mm / giãn 893,7 %; do_chien 4 đỉnh /
2,57 mm / giãn 33881 %; bo_cong_so 27 đỉnh / 7,81 mm / giãn 7599,7 %.

## TRẠNG THÁI LÚC TẠM DỪNG LẦN 4 (không còn agent nào chạy; không xoá gì; CHƯA làm lượt sửa)
Lượt test đầy đủ: `ke_hoach/bao_cao/toc_vai_luot_test.md`. Test thường (debug): va-cham 48/0, lo-xo 44/0, toc 48/0, pbd 65/0,
vai 79 qua / 1 trượt (`vay_lo_xo::sau_tu_the_khong_xuyen_dui_qua_5mm`, thân giả). Cổng: `--mien toc` 23/23; `--mien vai` 20/25.
Không file nào > 300 dòng (lớn nhất `xuong-vai/tests/day_ao.rs` 295); `thu_gop` đã tách còn 68 dòng.

**ĐỢT KIỂM 6 (người kiểm Sonnet tự đo; 14 biên bản, đều phân tích được TOML) — 8 đạt / 6 trượt**
- Đạt: TOC-3.6 v2 (gồm cánh tay trên: 12/12 ca 0 đỉnh xuyên > 3 mm; đẩy tb 0,50–0,62 ms, p99 1,1–1,5); TOC-3.8 v2 (trung vị
  5 lượt lúc máy rảnh: white 0,229, ponytail 0,261 ms; lúc máy tải vượt trần); TOC-2.7 v2 tốc độ (0,164–0,169 ms);
  TOC-99.1; VAI-1.8 v2 (12 bước con, kéo xuôi-ngược: giãn max 1,74 %); VAI-1.9 v3 (6,1–6,5 ms lúc rảnh; 9,0 lúc bận);
  VAI-3.3 v2 (váy 6144 đỉnh qua proxy: lắng 1,96 %, đi 2,1–3,7 %; ống đều 4800: 1,6 % / 2,1–3,3 %);
  VAI-3.2 v3 (22 GLB có trên đĩa trong 23 mục kho, 131/131 mảnh, lệch nghỉ ≤ 0,007 mm; "24 GLB" vòng trước là sai).
- Trượt:
  - VAI-2.6 v3: 12 hướng chuẩn × 6 tư thế 0 px, nhưng quét độ cao nhìn còn thủng (70°: 3398–4187 px, da lộ tới 0,43 %);
    áo ngắn nay ẩn 0/4096 tam giác. Chỉ đo trên thân/áo giả.
  - VAI-2.2 v2: 61/76 = 80,3 % trên bảng mù (cần 90 %); nhánh hình học đúng 2/13.
  - VAI-3.4 v2 (thân A thật, số thô): squat 32–40 đỉnh tới 15,6–19,0 mm. Thân A tự xuyên bụng–đùi khi squat 55,8 mm
    (ngồi 86,6 mm); đo "vượt thân neo" thì 0.
  - VAI-2.3 v1: ca giả đạt; thật 7/22 bộ ≤ 2 mm; 13/15 bộ trượt cùng một chỗ — khe mông/đáy chậu, sâu 3,9–4,5 mm.
  - VAI-3.5 v1: test tìm bộ theo tên nhân vật sai chỗ (3 bộ có trong kho) + `chon_ghim` panic khi mảnh Rong không có vòng ghim.
  - VAI-3.6 v1: 0/23; 15 bộ panic `chon_ghim` (mảnh thân/phụ kiện bị gán Rong, ngưỡng 0,01 m chặt); 5–7 bộ giãn 717–5914 %.
- Lỗi không chặn: phủ cầu/viên nang giãn 7,0 % / 13,0 % (bản cũ 5,5 / 9,4); VAI-2.3 hai phép đo xuyên (`KcHop` / `KcLuoi`)
  lệch nhau ở 2 bộ; cổng VAI-2.2 và VAI-2.6 xanh dù kiểm độc lập trượt (cổng cần siết); test tốc độ nhạy tải máy;
  thiếu `quan_ao/mai_shiranui__bo_do_mai.glb`; `xuong-vai/Cargo.toml` thêm dev-dep nội bộ `xuong-nguon`, `xuong-do-da`.

**Câu cần quyết:** (1) VAI-2.6: 0 px ở MỌI góc nhìn (kể cả gần dọc trục, ≥ 60°) hay chỉ 12 hướng chuẩn? Với khe hở 5 mm, đòi mọi
góc thì gần như không ẩn được gì. (2) VAI-3.4: thân A tự xuyên bụng–đùi khi squat (lỗi đã biết của nhân vật A) — chấm số thô
(trượt, không sửa được từ phía váy) hay chấm "vượt thân neo" (đạt)? Và test thân giả cũ nay trượt 19 mm: giữ hay bỏ chuẩn giả?

**Việc khi được gọi lại (lượt sửa gom):** VAI-2.3 khe hẹp; `chon_ghim` không panic + phân loại Rong sai; VAI-2.2 nhánh hình
học; sửa `tim_bo` của `tests/dau_cuoi.rs`; nguyên nhân giãn 717–5914 % trên bộ thật; siết cổng VAI-2.2/2.6; rồi test + kiểm
lại riêng VAI-2.2, 2.3, 2.6, 3.4, 3.5, 3.6. Tồn đường VRM TOC-3.6 (chỉ lò xo: white trượt 2 tư thế).
**File xin phép xoá (CHƯA xoá):** `xuong-pbd/tests/tam_chan_doan.rs`; nháp ngoài dự án trong scratchpad.

## (cũ) ĐANG CHẠY LẠI LẦN 4 (2026-12-11, sau đợt kiểm 5)

## ĐÃ QUYẾT (người dùng qua điều phối, 2026-12-11 lần 2) — đang sửa, chờ đợt kiểm 6
1. Ba bộ "girl" (`sci-fi-girl` ×2, `topless_sexy_girl_with_heels`): "Là người lớn, cho dùng cả ba" → đưa lại kho ca thử.
   `huyen*`, `japanese_school_uniform*`, danh sách loại: vẫn CẤM.
2. VAI-2.6: sửa mặt nạ tới 0 điểm ảnh thủng thân. 3. TOC-3.6: "vai" gồm cả cánh tay trên. 4. VAI-3.4: chấm trên thân A thật.
5. Biên bản phải liệt kê tên từng GLB; đo lại VAI-3.2 (biên bản ghi 24, mã đo ra 21).
6. Tách `gian_canh.rs::thu_gop` ≤ 100 dòng. 7. Giãn lưới dày + VAI-2.2: sửa bằng code chung.
Đang chạy 3 tác giả: (a) mặt nạ + phân loại + kho; (b) xuong-pbd + proxy (giãn lưới dày); (c) tóc cánh tay trên + váy lò xo.

## TRẠNG THÁI LÚC TẠM DỪNG LẦN 3 (sau ĐỢT KIỂM 5; suất chuyển cho miền Mặt)
Không còn agent nào chạy. Không xoá gì. Số test tự chạy lại: xem dòng "TEST_LAN_3" bên dưới.
TEST_LAN_3 (`cargo test -p`, debug, tự chạy sau khi mọi agent dừng): xuong-va-cham 48 qua / 0 trượt / 2 ignored; xuong-lo-xo
44 / 0 / 4; xuong-toc 48 / 0 / 5; xuong-pbd 61 / 0 / 4; xuong-vai 67 / 0 / 10. Tổng 268 qua, 0 trượt. Không file nào
> 300 dòng (lớn nhất `xuong-vai/tests/day_ao.rs` 295, `src/kieu.rs` 283, `src/gian_canh.rs` 243).

**ĐỢT KIỂM 5 (người kiểm Sonnet tự đo; 13 biên bản) — 10 đạt / 3 trượt**
- Đạt: TOC-3.1 v2 (thân A thật: 100 % đỉnh ngoài da, min +0,58 mm; 0,052 % / 0 % đỉnh dời > 10 mm; phép căn đồng dạng);
  TOC-3.6 (đường app: 12/12 ca 0 đỉnh xuyên đầu/cổ/vai, đo độc lập; đẩy tb 0,520 ms, p99 0,971, max 1,41; đường VRM ghi tồn
  4/6 tư thế); TOC-3.7; TOC-3.8 (dựng 1,08–1,28 s; white trung vị 0,274 ms, ponytail 0,186 — dư địa white ~9 %);
  TOC-2.7 (golden `vang/toc/lo_xo.npz` = bản numpy tham chiếu viết lại, đã đọc chéo với đặc tả; đạt ở chế độ `buoc_dac_ta`
  4,0e-7 m; `buoc` mặc định của app chặt hơn đặc tả nên lệch tới 0,121 m khi có va chạm); VAI-1.9 v2 (chữ mới: 6,54 ms ở
  4 luồng); VAI-3.1 v2; VAI-3.2 v2 (số đo đạt: 128/130 mảnh thật lệch nghỉ ≤ 0,0005 mm — nhưng `chat_luong` trượt, xem
  dưới); VAI-2.7 v2 (0 đỉnh xuyên 30–135°, cả thân A thật 6 tư thế; 4 luồng tb 0,48–0,52 ms; 1 luồng tb 0,98–1,00);
  VAI-3.3 (váy nón 544 đỉnh, đi bộ GIẢ: 0 xuyên > 1 mm, giãn max 1,18 %).
- Trượt:
  - VAI-2.2: bảng nhãn MÙ của người kiểm (20 bộ, 105 mảnh, 54 có nhãn): loại + lớp 45/54 = 83,3 % (< 90 %); riêng loại
    92,6 %. Nhánh hình học không bao giờ trả lớp Trong/Giay; "vay_trong" bị gán Ngoai. Bất biến đổi tên 12/12, ghi đè tay
    105/105. Chưa đọc hình học GLB thật trong luật → "chưa đủ bằng chứng".
  - VAI-2.6 v2: da lộ vùng mặt ngoài áo 0 %, nhưng "0 điểm ảnh thủng thân" chưa đạt: 574–651 px ở 12 hướng chuẩn; là
    tam giác thân ẩn nhìn thấy qua khe cổ/gấu 5 mm (88°: 2025 px; 60°: 6; 37°: 40); tư thế cúi/nghiêng/ngửa còn thủng
    273–351 px ở góc trung gian. Tác giả chưa sửa được.
  - VAI-3.4: thân giả đạt nhờ phồng collider chân 5 cm (không phồng 37–45 mm); trên thân A thật squat còn 134–160 đỉnh
    xuyên đùi tới 61,3 mm (không đổi theo phồng/số chuỗi → nghi cấu hình chuỗi quanh háng); phồng làm váy lệch 145–167 mm.
- Lỗi chặn chất lượng: `xuong-vai/src/gian_canh.rs::thu_gop` 103 dòng (> 100) → phải tách.
- TỒN NẶNG (ngoài chữ từng mục, chặn VAI-3.5): váy dày 6144 đỉnh mô phỏng qua proxy giãn 23 % lúc lắng, 63–80 % lúc đi;
  lưới đều ~4,8k đỉnh không proxy 1,25 % lúc lắng nhưng 12,3 % lúc đi. Tức bộ giải 16×1 chưa giữ được giãn < 5 % trên lưới
  dày khi chuyển động; proxy mới (lệch nghỉ tốt) làm tệ hơn.
- Lỗi không chặn: TOC-3.6 còn 24 đỉnh tóc xuyên cánh tay phải tới 26,3 mm (ngoài "đầu/cổ/vai" theo nghĩa xương);
  test `toc_do_luoi_5k` (ignore) còn ghi ngưỡng 4 ms → sửa thành 8 ms/4 luồng; TOC-3.8 test "hai lượt lấy lượt nhanh" nên
  đổi sang trung vị ≥ 5 lượt; 2/130 mảnh thật + 4 lưới tổng hợp proxy báo "kẹt"; proxy chuyển động cứng lệch 8,56 mm ở
  `dyadia__ao_cang_cua`; `xuong-vrm::lo_xo_json` còn là stub (miền Xuất); `kieu.rs` xuong-vai 283 dòng; 3 file `o_than*`
  nên đổi tên; `xuong-toc/tests/day_toc_that` debug ~127 s.
- CẦN ĐIỀU PHỐI XEM: người kiểm báo đã đọc hình học "130 mảnh thật từ 24 GLB trong `quan_ao/`" để đo VAI-3.2 (nói đã
  loại huyen, japanese_school_uniform, girl, topless). Tôi KHÔNG giao việc đọc GLB quần áo thật và chưa tự đối chiếu
  danh sách 24 file đó với danh sách bộ được phép (23 − 3 = 20 bộ) — cần kiểm danh sách file trước khi tin số này.

**Câu cần quyết mới:** (1) VAI-2.6 "0 điểm ảnh thủng thân": chấp nhận khe nhìn sượt qua cổ/gấu (đặt góc nhìn tối thiểu)
hay phải sửa mặt nạ (bớt ẩn gần mép áo — lề lớn hơn) cho tới 0 ở mọi hướng? (2) TOC-3.6 "vai" có gồm cánh tay trên không
(24 đỉnh, 26,3 mm)? (3) VAI-3.4 chấm trên thân giả hay thân A thật (thật: trượt ở squat).

**Việc khi được gọi lại:** tách `thu_gop`; sửa giãn lưới dày (xuong-pbd + proxy có cấu trúc) trước VAI-3.5; VAI-3.4 squat
trên thân thật; VAI-2.2 luật lớp (Trong/Giay) + hình học thật; VAI-2.6; sửa 2 ngưỡng test; rồi VAI-2.3, 3.5, 3.6, TOC-99.1.
**File xin phép xoá (CHƯA xoá):** `xuong-pbd/tests/tam_chan_doan.rs`; nháp ngoài dự án trong scratchpad.

## ĐÃ QUYẾT 2026-12-11 (người dùng, qua điều phối: "theo đề nghị của bạn cả các câu, nếu k biết làm thì hỏi codex")
Chữ trong `05_toc_vai.md` ĐÃ SỬA: VAI-1.9 "< 8 ms/khung ở 4 luồng, 5k đỉnh" (giữ giãn VAI-1.8 + ca cầu); TOC-3.6 chấm đường
trong app (đẩy < 1 ms/khung + đo độc lập), đường VRM ghi tồn 4/6; TOC-3.1 tính bước đẩy + trần "≤ 2 % đỉnh dời > 10 mm",
căn vào đầu thật trước; VAI-2.6 vùng mặt ngoài áo + "0 điểm ảnh thủng thân"; VAI-2.1/2.3/3.6 "mọi bộ còn lại sau khi loại
theo quy tắc cứng" (ngưỡng 22/27 tôi ghi thành "≥ 81 % số bộ còn lại (gốc 22/27)" — điều phối xem lại nếu không đúng ý).
Q-VAI-E: 3 bộ "girl" CHƯA được duyệt → không đọc hình học/khớp/xuất/render, loại khỏi mẫu số. Q-VAI-B: chờ điều phối hỏi
Codex. TOC-2.7: đã giao tác giả tìm mã Python lò xo có sẵn để sinh `vang/toc/lo_xo.npz` (không có thì ghi rõ, không bịa).
Nhịp: sau ĐỢT KIỂM 5 thì tạm dừng sạch, suất chuyển cho miền Mặt.
(Các mục "CÂU CHỜ QUYẾT" bên dưới giữ lại để tra số.)

## CÂU CHỜ QUYẾT MỚI
**Q-TOC-C — TOC-2.7 "đối chiếu golden < 1e-4 m": dự án KHÔNG có mã Python lò xo nào để làm đáp án.** Đã tìm (Grep `*.py`
trong `bo_xuong`, `newcharmorph`, `nguoi3d`, `xuong`; từ khoá spring bone/springBone/VRMC_springBone/lo_xo/verlet/
dragForce/gravityPower/stiffness/jiggle/dynamic bone…): 0 kết quả mô phỏng (chỉ có bảng kiểu tóc xoăn `LO_XO` ở nguoi3d).
`vang_py/sinh_toc.py` chưa tồn tại; kế hoạch (dòng 184, 255 của `05_toc_vai.md`) vốn định viết MỚI một bản numpy theo công
thức three-vrm 1.0. Không tạo file nào. Các lối: (a, đề nghị) chấp nhận bản numpy viết mới bởi một tác giả KHÔNG đọc code
Rust, chỉ đọc đặc tả VRMC_springBone-1.0 ghi trong kế hoạch, KHOA ghi rõ "bản tham chiếu viết lại"; (b) dùng thư viện
three-vrm thật chạy bằng node — phải tải gói (hiện cấm tải); (c) đổi tiêu chí sang kiểm bất biến (độ dài đốt, không lọt
collider, đứng yên khi gốc đứng yên) — các bất biến này đã có biên bản đạt ở TOC-2.2/2.4/2.6.
Phần tốc độ của TOC-2.7 không vướng câu này.

## ĐỢT KIỂM 4 (2026-12-11, người kiểm Sonnet tự đo) — 4 đạt / 6 trượt
- **Đạt:** TOC-3.4 (18 cấu hình trên 2 tóc thật, lệch đốt max 0,015 %); TOC-3.5 (Σw lệch 4,5e-8, ≤ 3 xương, nghỉ lệch
  3,66e-7 m); VAI-2.1 v2 (N = 23 bộ = 27 − 4 loại cứng, khớp Python 23/23, 110 mảnh; 0 bộ bị loại lọt); VAI-1.8 (mặc định
  16×1: giãn max 2,643 %, trùng bit 1/2/3/8/13 luồng, 10⁴ khung không NaN).
- **Trượt, miền tự sửa (kỹ thuật):**
  - VAI-2.7: cúi gập 110–120° còn 52–131 đỉnh xuyên (vùng ẩn tới 28,6 mm); 5/6 tư thế khác đạt; 20k đỉnh trung vị
    0,85–0,92 ms, đuôi 1,43 ms (đích < 1).
  - VAI-3.1: `co_vong_kin` chỉ kiểm chu trình đồ thị — váy chỉ có một cung 0–60° vẫn được coi là "vòng kín".
  - VAI-3.2: lệch nghỉ < 1 mm trượt ở tấm hở có góc (4,3–5,8 mm), có lỗ (9,4), tam giác rời (12,8), nhiều hình (13,4);
    lưới suy biến/đỉnh mồ côi trả Ok im lặng.
- **Trượt, chờ quyết:** VAI-1.9 → Q-VAI-C (người kiểm đo 16×1: 14,1 / 9,6 / 7,2 / 6,8 ms ở 1/2/4/8 luồng; 4×8: 27,7 /
  16,7 / 12,6 / 12,0); TOC-3.1 → Q-TOC-B; VAI-2.6 → Q-VAI-D.
- Lỗi không chặn: giãn < 3 % chỉ đúng ca dải 20 cm — lưới khác 3,5–9,9 %, tấm rơi lên cầu không sàn 8–101 % (đụng
  VAI-3.3); `so_cum = 0` sinh chuỗi có đốt dài 0 (2 ở white, 84 ở ponytail); file `mai_shiranui__bo_do_mai.glb` thiếu.

## CÂU CHỜ QUYẾT (2026-12-11) — không chặn việc đang làm
**Q-TOC-B — TOC-3.1 "99,5 % đỉnh ngoài da đầu": bước "căn" có gồm bước đẩy ra khỏi da không?** Trên thân A THẬT, chỉ căn
(chưa đẩy): 91,89 % (white, sâu nhất −56,8 mm) và 92,47 % (ponytail, −45,4 mm). Sau `day_khoi_da`: 100 %, nhưng phải dời
8–9 % đỉnh, tối đa 57,8 / 46,4 mm (làm méo kiểu tóc). Miền sẽ tự cải thiện phép căn (khớp vào đầu thật thay vì hộp bao)
để giảm phần phải đẩy; câu cần quyết: có tính bước đẩy vào tiêu chí không, và có cần trần cho độ dời (đề nghị: có tính,
kèm trần "≤ 2 % đỉnh bị dời > 10 mm").
**Q-VAI-D — VAI-2.6 "da lộ < 0,05 % điểm ảnh" tính trên vùng nào?** (dữ liệu giả.) Chỉ vùng thấy MẶT NGOÀI áo: 0,0000 %.
Tính cả chỗ nhìn xiên qua cổ/gấu áo vào khe 5 mm: nghỉ 0,1204 %, max 0,2994 %. Ngoài ra thân ẩn chồi ra ngoài vùng áo
574–651 điểm ảnh ở ca gấu áo trùng khớp cúi 90°. Đề nghị: chấm theo vùng mặt ngoài áo + thêm điều kiện "0 điểm ảnh thủng
thân" (điều kiện sau hiện CHƯA đạt, miền sẽ sửa).
**Q-VAI-E — cần người duyệt tay 3 bộ còn lại có chữ "girl" trong nguồn** (sci-fi-girl ×2, topless_sexy_girl_with_heels):
không nằm trong danh sách loại, người kiểm không xác định được tuổi nhân vật từ tên. Cho tới khi duyệt, miền không chạy
hình học thật của 3 bộ này.
**Q-VAI-A — kho quần áo "27 bộ" có các bộ thuộc diện phải loại (quy tắc cứng: không model học sinh/vị thành niên, bỏ Huyen).**
`quan_ao/_phan_loai.json` có các bộ tên `huyen*`/`Huyen*` và `japanese_school_uniform*`. `nap_kho` (VAI-2.1, đã đạt với
chữ "27 bộ; số mảnh khớp 100 %") hiện vẫn LIỆT KÊ chúng (chỉ đọc JSON, chưa đụng hình học). Miền đã tự áp: hàm
`tu_khoa_manh::bo_loai_tru` loại các bộ này khỏi bảng phân loại; mọi bước đụng hình học thật (VAI-2.3, 3.5, 3.6) sẽ KHÔNG
xử lý chúng. Cần quyết chữ tiêu chí vì con số đổi:
- Cách 1 (đề nghị): `nap_kho` lọc luôn theo `bo_loai_tru` + danh sách loại; VAI-2.1 thành "N bộ còn lại, số mảnh khớp
  100 %" (N = 27 − số bộ bị loại, sẽ đếm chính xác khi sửa); VAI-2.3 / VAI-3.6 "≥ 22/27" đổi theo cùng tỉ lệ (≥ 81 % của N).
- Cách 2: `nap_kho` vẫn liệt kê 27 (đúng chữ cũ) nhưng gắn cờ `bi_loai`; các ngưỡng 22/27 giữ nguyên chữ thì KHÔNG thể
  đạt nếu số bộ bị loại > 5.
**Q-VAI-B — VAI-2.2 "khớp bảng tay ≥ 90 %": không có bảng tay nào do người duyệt.** Tác giả soạn bảng NHÁP chỉ từ tên mảnh
(`xuong-vai/du_lieu/bang_tay_phan_loai_nhap.json`: 110 mảnh, 66 có đáp án, 44 `chua_ro`). Luật theo tên khớp loại 100 %,
loại + lớp 95,5 % — nhưng luật và bảng cùng một tác giả nên KHÔNG tính là đạt. Cần người dùng duyệt/sửa bảng (hoặc chỉ
bảng tay có sẵn nếu có). Luật hình học chưa chạy trên GLB thật (chờ đọc GLB, XUAT-8.1).

**Q-VAI-C — VAI-1.9 "5k đỉnh < 4 ms/khung" không đạt được nếu giữ giãn < 3 % (VAI-1.8) và giữ ca va chạm cầu.**
Số tác giả đo (release, 5k đỉnh, 16 bước con × 1 vòng, giãn max 2,64 %; người kiểm đang đo lại): 1/2/4/8 luồng =
14,7 / 9,4 / 7,1 / 6,0 ms (trùng bit mọi số luồng); với `opt-level=3`: 13,7 / 8,4 / 6,1 / 5,7 ms. Trước tối ưu: 55–60 ms.
Nút thắt: ràng buộc kéo phải giải tuần tự "từ ghim ra" mới giữ được giãn (tô màu để song song thì giãn 7,1 %).
Các cách chấm/lối đi:
- (1, đề nghị) nới VAI-1.9 thành "5k đỉnh < 8 ms/khung ở 4 luồng" (vẫn đủ 60 fps: 16,7 ms/khung), giữ nguyên VAI-1.8.
- (2) giữ 4 ms nhưng cho lưới proxy mặc định ≤ 2,5k đỉnh (VAI-3.2 đang cho ≤ 5k): ước ~3 ms ở 8 luồng.
- (3) giữ 4 ms/5k, cho giải uốn 1 lần/khung: 3,67 ms một luồng, nhưng vải tuột khỏi quả cầu ở ca va chạm (đổi hành vi).
- (4) giữ 4 ms/5k, 12 bước con: ~10,8 ms một luồng (~4,5 ms 8 luồng), giãn 4,85 % → trượt cả hai.

**Q-TOC-A — TOC-3.6 "6 tư thế: 0 đỉnh xuyên > 3 mm" chấm theo đường nào?** (thân A thật + 2 tóc đã chốt, 40 chuỗi × 8 khớp,
45 collider; số tác giả, chưa kiểm). CHỈ LÒ XO (đường xuất VRM — trình xem VRM ngoài chỉ có lò xo + collider): A, T,
squat, ngồi = 0 đỉnh; giơ tay 160° = 86 đỉnh (max 33,7 mm) tóc white / 27 (8,7 mm) ponytail; cúi 40° quay 70° = 279
(57,8 mm) / 38 (16,2 mm). LÒ XO + ĐẨY ĐỈNH sau gắn da (chỉ chạy được trong app của mình): 0 ở cả 6 tư thế (đang viết bản
nhanh < 1 ms/khung và đo độc lập). Đề nghị: tiêu chí TOC-3.6 chấm theo đường trong app; đường VRM ghi tồn "4/6 tư thế
đạt, 2 tư thế cực đoan còn xuyên" (giới hạn của lò xo theo khớp với tóc nằm sát vai/gáy). Không tự nới — chờ quyết.
**TOC-2.7 phần đối chiếu golden CHƯA làm được:** không có `vang_py/sinh_toc.py` / `vang/toc/lo_xo.npz` (không tự bịa
golden). Phần tốc độ: 40×8 khớp, 84 hình có pha rộng 0,159 ms; tóc thật 45 collider 0,25–0,29 ms/khung cả FK (đích < 0,2
cho riêng lò xo — chưa tách riêng). Cần điều phối chỉ ai sinh golden (Python đáp án của lò xo).
- TOC-3.7 (xuất lò xo VRM 1.0, kiểm miền) và TOC-3.8 (dựng 1,05 s < 2 s; 0,17–0,29 ms/khung < 0,3) tác giả báo đạt, chờ kiểm.

**Q-VAI-A đã có trả lời của điều phối (quy tắc cứng, không chờ quyết):** `nap_kho` đã lọc ngay khi nạp — kho thật 27 bộ,
loại 4 (huyen__, huyen2 ×2, japanese_school_uniform), còn N = 23. Chữ "27"/"22/27" điều phối sẽ hỏi người dùng.

## TÁC GIẢ XONG, ĐANG KIỂM ĐỢT 4 (2026-12-11; số là lời tác giả)
- TOC-3.4 đốt lệch ≤ 0,001 %; TOC-3.5 Σw lệch 3,8e-8, ≤ 3 xương; TOC-3.1 hai file tóc thật 100 % đỉnh ngoài da sau khi đẩy
  (đo trên ĐẦU CẦU GIẢ r 9 cm). xuong-toc 33 test qua.
- VAI-2.7 0 đỉnh xuyên, 0,57 ms/khung 20k đỉnh; VAI-3.1 ghim lệch 0; VAI-3.2 20k → 4.750 đỉnh, lệch 0,0002 mm;
  VAI-2.6 da lộ 0,0000 % nếu chỉ tính vùng thấy mặt ngoài áo (tính cả nhìn xiên qua cổ/gấu vào khe 5 mm: 0,12 % ngay tư
  thế nghỉ); đều dữ liệu giả. xuong-vai 67 test qua. `kieu.rs` của xuong-vai 276 dòng (> đích 200).
- VAI-1.8: mặc định mới 16 bước con × 1 vòng, giãn max 2,64 % (đích < 3 %). VAI-1.9: 5k đỉnh 14,4 ms/khung (đích < 4);
  uốn chiếm ~80 %. Miền tự quyết (kỹ thuật): chạy song song bằng nhóm luồng `std::thread` + tô màu, giữ trùng bit — đang làm.
  Nếu vẫn không đạt: lối còn lại là `opt-level=3` cho xuong-pbd (sửa `Cargo.toml` gốc — của điều phối) hoặc giải uốn thưa
  (16×1, uốn 1 lần/khung: 3,67 ms nhưng vải tuột khỏi cầu trong ca va chạm → không chọn).
- Đang viết: TOC-3.6, 3.7, 2.7, 3.8.

## ĐỢT KIỂM 3 (2026-12-11, người kiểm Sonnet tự đo bằng crate nháp) — 5/5 ĐẠT
- TOC-1.5 (v2) dat: thân A 14 xương, 84 hình; bao thấp nhất 92,7 % (đích ≥ 90); lồi max 9,70 mm bằng `KcHop` (đích ≤ 10).
- TOC-2.2 (v3) dat: sai tương đối max 7,3e-14 (đích < 1e-5). TOC-2.4 (v2) dat: 0 hạt lọt ở mọi ca khả thi (768 000 hạt-bước).
- TOC-2.6 (v1) dat: 3 × 10⁴ bước không NaN, trùng bit ở 30/60/144 fps; 0,107 ms/bước với 320 khớp + 12 collider.
- VAI-2.4 (v2) dat theo chữ mới: 45°+45° 100 % đỉnh; một khớp 90° chênh mức lý tưởng 0,00 điểm (ngưỡng ≤ 3).
- Lỗi không chặn: 84 hình (148 cho cả 54 xương) so với 12 collider TOC-2.7 giả định; "bao" theo xương trọng số lớn nhất
  thay vì ≥ 0,5 thì spine.002 chỉ 78,5 %; `toe.R` lồi 10,26 mm (ngoài 14 xương chính); ca va chạm bất khả chỉ báo cờ
  (TOC-3.6 phải đặt collider không nuốt gốc chuỗi); VAI-2.4 chưa đo trên thân A thật.
- Đang làm (chưa kiểm): vải VAI-1.8/1.9 (giãn + tốc độ); tóc TOC-3.4/3.5/3.1; quần áo VAI-2.7/3.1/2.2/3.2.

## TRẠNG THÁI LÚC TẠM DỪNG LẦN 2 (2026-12-10, nhịp "chỉ 1 session", suất dành cho miền Mặt)
Không còn agent nào chạy. Tự chạy lại `cargo test -p <crate>` sau khi cả 3 tác giả dừng: xuong-va-cham 48 qua / 0 trượt /
2 ignored; xuong-lo-xo 39 / 0 / 1; xuong-toc 18 / 0 / 2; xuong-pbd 54 / 0 / 4; xuong-vai 26 / 0 / 3. Tổng 185 qua, 0 trượt.
File > 200 dòng: `xuong-lo-xo/src/tim_ngoai.rs` 209, `xuong-toc/src/gia.rs` 208 (không file nào > 300). Không xoá gì.

**Tác giả xong, CHỜ KIỂM ĐỘC LẬP (số là lời tác giả):**
- TOC-1.5 (vòng 2): hàm mới `suy_tu_luoi` (co bóng từ da → phủ tham lam bằng cầu/viên nang, nhiều hình mỗi xương). Thân A
  thật 14 xương: bao 92,7–100 % (đích ≥ 90), lồi ≤ 9,67 mm (đích ≤ 10). Lưu ý cho người kiểm: lồi phải đo bằng `KcHop`
  (hàn đỉnh + vá lỗ + hợp các khối) hoặc số cuộn; `KcLuoi` cả lưới sai dấu sau nhãn cầu (khối lồng trong hốc mắt).
  Tồn: cần 84 hình cho cả thân (đầu 18) — tiêu chí tốc độ TOC-2.7 giả định 12 collider, phải xem lại.
- TOC-2.2 (vòng 3): trạng thái hạt lò xo đã chuyển f64 (`TrangThaiLoXo.hien/truoc: Vec<DVec3>`, `NghiKhop.l0: f64`,
  thêm `giu_do_dai_d`, `verlet_d`, `xoay_cuc_bo_d`); sai tương đối 4,9e-14 với đốt 3–20 mm, |p| tới 1,97 m.
- TOC-2.4 (sửa sau kiểm): `va_cham_khop_d` cho collider chồng nhau; fuzz 10⁴ ca: 0 vi phạm trên 9070 ca khả thi.
- TOC-2.6: `buoc.rs` lò xo viết thật, trả `DemBuoc`; 30/60/144 fps trùng bit; 0,174–0,181 ms/khung (đích < 0,2, biên mỏng).
- VAI-1.8: `buoc.rs` vải viết thật (`Result<DemBoQua, LoiBuoc>`, `BoGiai::buoc`); đã sửa ca phát nổ (kẹp độ dời uốn
  `KEP_UON` + kẹp |v| ≤ 30 m/s); thêm neo tầm xa `neo_xa.rs`; `gian_max/gian_tb` sang f64.
  **Chưa đạt tiêu chí:** cấu hình mặc định 4 × 8 giãn max 14,2 % (đích < 3 %); 32 bước con × 1 vòng thì đạt 1,89 %.
  `luoi_5k` 55–60 ms/khung (đích 4 ms, thuộc VAI-1.9). → khi chạy lại phải quyết đổi mặc định (đụng chữ VAI-1.9).
- VAI-2.4: chữ tiêu chí ĐÃ SỬA trong `05_toc_vai.md` theo lời người dùng ("okie, accepted, please keep going").
  Còn thiếu: thêm ca 3 xương 45° + 45° vào `xuong-vai/tests/chuyen_trong_so.rs`, rồi chấm lại.

**File sửa ở lượt này:** va-cham: mới `suy_luoi.rs`, `bong_trong.rs`, `chon_hinh.rs`, `kc_hop.rs`, `va_lo.rs`; sửa `lib.rs`,
`kieu.rs`, `suy_khung.rs`, `the_gioi.rs`, `cay_bao.rs`, `Cargo.toml` (dev-dependency `xuong-nguon`); test mới `suy_luoi.rs`,
`suy_than_that.rs`, `do_suy/mod.rs`. lo-xo: mới `tim_ngoai.rs`, `leo_cau.rs`, `phu_cau.rs`, `hinh_hoc.rs`; sửa `lib.rs`,
`kieu.rs`, `do_dai.rs`, `verlet.rs`, `xoay.rs`, `va_cham_khop.rs`, `buoc.rs`; test mới `buoc.rs`, `buoc_toc_do.rs`,
`va_cham_chong.rs`. pbd: mới `neo_xa.rs`; sửa `buoc.rs`, `uon.rs`, `kieu.rs`, `tich_phan.rs`, `so_do.rs`, `lib.rs`; test mới
`buoc.rs`, `buoc_no.rs`, `neo_xa.rs`. Tài liệu: `05_toc_vai.md`, `yeu_cau/vai_gui_xuat.md`.

**File xin phép xoá (CHƯA xoá):** `xuong-pbd/tests/tam_chan_doan.rs` (nháp của tác giả, còn 1 test `#[ignore]`);
`…\scratchpad\tam_debug.rs` (ngoài dự án).

**Bước tiếp theo khi được gọi lại:** (1) một người kiểm Sonnet cho TOC-1.5, 2.2, 2.4, 2.6, VAI-1.8, VAI-2.4 (sau khi thêm ca
3 xương); (2) quyết mặc định bước con/vòng của vải; rút ngắn test debug chậm (va-cham ~135 s, pbd ~79 s); (3) TOC-3.1 với
2 file tóc đã chốt, rồi TOC-3.4 trở đi; (4) xem lại TOC-2.7 với 84 collider.

## ĐÃ QUYẾT (người dùng, 2026-12-10: "okie, accepted, please keep going") — câu hỏi cũ giữ lại để tra
**VAI-2.4 — chữ tiêu chí "cong 90° → ≥ 95 % đỉnh giữ khoảng hở 5 ± 1,5 mm" không nói thân cong bằng mấy khớp.**
Người kiểm đo: MỘT khớp cứng gập 90° chỉ đạt 84–93 %, và ngay cả trọng số giải tích lý tưởng cũng chỉ 87,7–92,6 %
(do bản chất trộn tuyến tính LBS, không phải lỗi chuyển trọng số). Thân nhiều xương thì đạt: 6 xương 100 %,
45° + 45° 100 %, 0° + 90° 96 %. Σw lệch ≤ 5,3e-8; 20k đỉnh 41 ms.
**Đề nghị:** sửa chữ tiêu chí thành "tổng cong 90° chia cho ≥ 2 khớp (ca chuẩn: 3 xương, 45° + 45°) → ≥ 95 %; và với
một khớp 90° thì không kém trọng số giải tích lý tưởng quá 3 điểm %". Nếu đồng ý, miền thêm ca 3 xương vào test rồi kiểm lại.

## Kết quả kiểm độc lập đợt kế (2026-12-10, người kiểm Sonnet, 15 biên bản có `chat_luong`)
- **Đạt (12):** TOC-1.3 (v2), TOC-1.4 (v2), TOC-2.4, TOC-3.2 (v2), TOC-3.3, VAI-1.1 (v2), VAI-1.4 (v2), VAI-1.6, VAI-1.7 (v2),
  VAI-2.1 (chỉ JSON), VAI-2.5, VAI-2.8.
- **Trượt (3):**
  - TOC-1.5: trên thân A thật (14 xương) collider chỉ bao 52–75 % đỉnh (đích ≥ 90 %), lồi ra da tới 93 mm (đích ≤ 10 mm).
    Gốc: bán kính lấy theo trung vị + chỏm cầu đầu hở. → đang sửa `suy_khung.rs`.
  - TOC-2.2: sai tương đối tới 1,7e-5 ở đốt 3 mm, |p| 0,8–1 m (giới hạn lưới f32). **Miền tự quyết (kỹ thuật, không đổi
    tiêu chuẩn):** trạng thái hạt lò xo chuyển sang f64, chỉ quaternion đầu ra là f32. → đang sửa cùng TOC-2.6.
  - VAI-2.4: "chưa kết luận" — xem câu hỏi ở trên.
- Lỗi không chặn người kiểm nêu (gom sửa một lần cùng các gói đang làm): `day_ra` bỏ cờ còn kẹt (nơi gọi dùng
  `day_ra_dem`); xương ngoài phạm vi `mt` dùng ma trận đơn vị im lặng; chú thích `cay_bao.rs` hỏng mã hoá;
  `va_cham_khop` với collider CHỒNG nhau còn lấn tới 6,1 mm (547/3e4 ca); PBD phát nổ khi `buoc_con=1, vong ≤ 2, mem=0`
  (mặc định 4 × 8 ổn định); `gian_max/gian_tb` là f32; độ sâu tóc lệch 3–13 % ở quạt tròn/ống kín cong/chân rất dốc
  (ngoài tiêu chí, cần cho TOC-3.4/3.5); dải ít đỉnh chân hơn `so_cum` ra ít cụm hơn.
- Chưa kiểm được: `KcLuoi::moi_kiem` trên thân A thật (lưới hở 64 cạnh biên → bị từ chối đúng thiết kế, cần vá lỗ);
  `nap`/`kiem_khop` với GLB thật (chờ `xuong-glb`); VAI-2.5 với thanh trượt thật.
- Tài liệu: `05_toc_vai.md` đã cập nhật khớp code; đã tạo `ke_hoach/yeu_cau/vai_gui_xuat.md`. Còn lệch chưa sửa: mục 7
  vẫn ghi "VRM 0.x secondaryAnimation"; `Manh`/`BoDo` chưa có trường pháp tuyến và khung; 2 file tóc đi qua
  `nguon_toc.rs` (nhận `NhanVat` của `xuong-glb`), không qua `DocGlb`.

(Các phần dưới là trạng thái lúc tạm dừng, trước đợt kiểm này.)

## Tóm tắt
- **Miền đang TẠM DỪNG theo lệnh phiên điều phối** (chưa tới lượt). Không còn subagent nào chạy. Không mở người kiểm.
- Đợt A + B: 20/20 mục đã có biên bản kiểm độc lập "dat" (đã ghi `xong` trong CHECKLIST).
- Đợt kế: **phần tác giả xong hết, CHƯA có kiểm độc lập** (xem bảng 2). Mọi số ở bảng 2 là lời tác giả báo.
- Điểm dừng sạch — tự chạy lại sau khi cả 4 agent dừng (`cargo test -p <crate>` trong `D:\single-person-v4\xuong`):
  xuong-va-cham 42 qua / 0 trượt / 2 ignored; xuong-lo-xo 30 / 0 / 0; xuong-toc 18 / 0 / 2; xuong-pbd 44 / 0 / 0;
  xuong-vai 26 / 0 / 3. Tổng 160 qua, 0 trượt. Không `todo!`/`unimplemented!` trong `src/`. Không file viết dở.
- File > 200 dòng: chỉ `xuong-toc/src/gia.rs` (208). Không file nào > 300. (`chan_toc.rs` nay 197 dòng, không còn 339.)
- Không xoá file nào. Không ghi gì vào `quan_ao/`, `models/`.

## Bảng 1 — đợt A + B (đã nhận, giữ nguyên)
TOC-0.1, 0.2, 0.3, 1.1, 1.2 (vòng 2), 1.3, 1.4, 2.1, 2.2, 2.3, 2.5, 3.2; VAI-0.1, 0.2, 1.1, 1.2, 1.3, 1.4, 1.5, 1.7 —
biên bản ở `xuong/kiem/bien_ban/<ID>.toml`, đều "dat".
**Lưu ý:** các mục TOC-1.3, 1.4, 2.2, 3.2, VAI-1.1, 1.4, 1.7 đã bị SỬA lại ở đợt kế (xem bảng 2) → biên bản cũ không còn
phủ code hiện tại, cần kiểm lại (ghi `vong`).

## Bảng 2 — đợt kế: tác giả xong, CHỜ KIỂM ĐỘC LẬP
| ID / gói | lệnh kiểm | kết quả tác giả báo | còn thiếu |
|---|---|---|---|
| Sửa va chạm (TOC-1.3, 1.4) | `cargo test -p xuong-va-cham` | `day_ra` lặp tối đa 8 lượt + `day_ra_dem` (trả cờ còn kẹt): 10⁴ điểm, 2–3 hình chồng → thoát 100 %. `han_dinh`, `kiem_kin`, `KcLuoi::moi_kiem -> Result` (lưới hở → lỗi `Ho`). Thay lưới băm bằng cây hộp bao: nhanh hơn vét cạn 310× gần mặt, 21,5× sâu trong, 98× xa; trùng bit với vét cạn | kiểm độc lập; điểm đúng trên trục thân chưa đo (đoán < 20×) |
| TOC-1.5 | `cargo test -p xuong-va-cham --test suy_khung` | 7 passed; r suy hông/ngực 0,1000 đúng trụ giả | tiêu chí bao ≥ 90 % / lồi ≤ 10 mm CHƯA đo trên thân thật (hình giả: đầu bao 60 %, lồi 20,65 mm) |
| Sửa lò xo (TOC-2.2) | `cargo test -p xuong-lo-xo --test do_dai` | không che NaN (`giu_do_dai_kiem -> Result`, bản cũ trả NaN); hệ cục bộ ≤ 1 m: sai 8,42e-6 (< 1e-5); toạ độ tuyệt đối 2 m: 1,69e-5; `gia.rs` dùng FK của lõi (trùng bit) | kiểm độc lập; cận lý thuyết 9,93e-6 sát ngưỡng |
| TOC-2.4 | `cargo test -p xuong-lo-xo --test va_cham_khop` | 3 passed; 600 bước, khoảng hở nhỏ nhất −9,97e-7 m (cầu, viên nang); độ dài sai ≤ 1,17e-6; lặp lại từng bit | kiểm độc lập; chưa đi qua `buoc` (TOC-2.6 còn khung) |
| Sửa TOC-3.2 | `cargo test -p xuong-toc --test chan_toc` | 7 passed + 1 đo; độ sâu = độ dài cung dọc sợi (bắn tia theo hướng sợi, không giải hệ); lệch max 1,11 % trên 9 loại dải × 3 hướng chéo (đích ≤ 2 %); 52k đỉnh 83,7 ms; chịu được đỉnh NaN, tam giác suy biến, cạnh 3 tam giác | kiểm độc lập; tóc dạng ống kín và dải thuôn nhọn chưa có dải giả |
| TOC-3.3 | `cargo test -p xuong-toc --test cum_soi` | 7 passed + 1 đo; 30 dải khớp 100 %; tấm liền 40×20 → 5 cụm; 49 960 đỉnh 0,8–77 ms; đã tách `cum_soi.rs` (141) + `cum_kmeans.rs` (88) + `cum_tach.rs` (69) | kiểm độc lập |
| Sửa vải (VAI-1.1, 1.4, 1.7) | `cargo test -p xuong-pbd` | góc nhị diện CÓ dấu (atan2, không chia sin); gradient khớp sai phân 3,7e-7; 600/600 ca hội tụ; hàm giải trả `bool` + `DemBoQua` đếm ràng buộc suy biến; `ma_sat` trong `ThamSoVai`; luật ghép VAI-1.8 ghi đầu `kieu.rs` | kiểm độc lập (kiểm lại cả 1.1/1.4/1.7 vì đổi quy ước góc) |
| VAI-1.6 | `cargo test -p xuong-pbd --test va_cham_vai` | 5 passed (~65 s bản debug); 600 khung: min(kc − dày) = −3,4e-8 m (cầu), −1,2e-8 m (viên nang); ma sát 0,3 giữ tấm đứng yên trên dốc 10° | kiểm độc lập; test chậm |
| VAI-2.1 (phần JSON) | `cargo test -p xuong-vai --test nap_kho` | 5 passed; đọc `quan_ao/_ket_qua.json`: 27 bộ, 128 mảnh, 1 584 256 tam giác | kiểm độc lập; phần GLB chờ XUẤT cài `DocGlb` (XUAT-8.x) |
| VAI-2.4 | `cargo test -p xuong-vai --test chuyen_trong_so` | 5 passed + 1 đo; áo trụ lệch nghiệm rời rạc 5,96e-8; 50k đỉnh 89 ms | **tiêu chí cong 90° giữ 95 %: 90,4 % trên thân giả 1 khớp (CHƯA ĐẠT)**, 100 % với chuỗi 6 xương dựng trong test |
| VAI-2.5 | `cargo test -p xuong-vai --test bam_truot` | 5 passed + 1 đo; phép cứng lệch 2,5e-7 m; 10 thanh trượt giả: 0 đỉnh xuyên > 1 mm; áp 20k đỉnh 0,44 ms | kiểm độc lập |
| VAI-2.8 | `cargo test -p xuong-vai --test do_xuyen` | 6 passed + 1 đo; hở 5 mm → 0 xuyên; lún biết trước 192/192 đỉnh, sâu đúng < 0,01 mm; 50k × 20k 169 ms | kiểm độc lập |

## File đã sửa / thêm ở đợt kế
- `xuong-va-cham/src`: sửa `kc_luoi.rs`, `luoi_bam.rs`, `the_gioi.rs`, `suy_khung.rs`, `lib.rs`, `kieu.rs`; mới `tam_giac.rs`,
  `vet_can.rs`, `cay_bao.rs`, `han_dinh.rs`, `kiem_luoi.rs`. Test mới: `day_ra.rs`, `han_dinh.rs`, `toc_do_kc.rs`; sửa `the_gioi.rs`, `suy_khung.rs`.
- `xuong-lo-xo/src`: sửa `do_dai.rs`, `gia.rs`, `va_cham_khop.rs`, `kieu.rs` (thêm `LoiLoXo`). Test: sửa `do_dai.rs`, `gia.rs`; mới `va_cham_khop.rs`.
- `xuong-toc/src`: sửa `chan_toc.rs`, `cum_soi.rs`, `gia.rs`, `lib.rs`; mới `do_sau_soi.rs`, `cum_kmeans.rs`, `cum_tach.rs`. Test: sửa `chan_toc.rs`, `cum_soi.rs`.
- `xuong-pbd/src`: sửa `kieu.rs`, `uon.rs`, `dung.rs`, `gia.rs`, `keo.rs`, `ghim.rs`, `so_do.rs`, `va_cham_vai.rs`, `buoc.rs` (chú thích).
  Test: mới `uon_ngau_nhien.rs`, `va_cham_vai.rs`; sửa `uon.rs`, `dung.rs`, `gia.rs`, `keo.rs`, `ghim.rs`, `so_do.rs`.
- `xuong-vai/src`: viết thật `nap_kho.rs`, `chuyen_trong_so.rs`, `bam_truot.rs`, `do_xuyen.rs`. Test mới cùng tên. `kieu.rs`, `lib.rs`, `gia.rs` không đổi.
- Tài liệu: `ke_hoach/bao_cao/toc_khao_sat_kho.md` (khảo sát nguồn tóc), file này.
- Nháp ngoài dự án (không xoá): `C:\Users\Ryzen\AppData\Local\Temp\claude\s\279084766631\scratchpad\tam_debug.rs`.

## Việc còn dở (làm khi tới lượt)
1. Kiểm độc lập cả bảng 2 (gom một đợt, người kiểm Sonnet), ghi biên bản có `vong` và `chat_luong`.
2. Gom sửa một lần: thêm thân giả nhiều đốt sống vào `xuong-vai/gia.rs` (cho tiêu chí VAI-2.4) hoặc đổi tiêu chí; `SoDoXuyen`
   thêm trường đếm đỉnh không hữu hạn; `xuong-toc/gia.rs` 208 dòng; dải giả ống kín/thuôn nhọn; `chia_cum` thêm tham số `chan`.
3. Cập nhật `05_toc_vai.md`: `so_do.rs`; ngưỡng VAI-1.2 (nghiệm rời rạc + giới hạn f32 ~1–2 m); TOC-1.4 (nay là cây hộp bao);
   mục 3 interface (`ThanMac` = `ThanToc`, `buoc` có `mt`, `nhom`, trường mới của `Manh`/`BoDo`/`CauHinhToc`, `DocGlb`,
   quy ước góc có dấu, mô phỏng hệ cục bộ gốc hông); bỏ nhắc `xuong-doc-glb`. CHƯA làm.
4. Tạo `ke_hoach/yeu_cau/vai_gui_xuat.md` (xin XUẤT cài phần đọc GLB cho trait `DocGlb`). CHƯA làm.
5. TOC-1.5 trên thân thật; TOC-2.6 (`buoc` lò xo, phải mô phỏng hệ cục bộ gốc hông); VAI-1.8.
6. TOC-3.1 với tóc thật — chỉ sau khi TOC-3.2 sửa qua kiểm độc lập.

## Lưu ý cho miền khác
- `moi_kiem` KHÔNG vá lỗ: thân thật có lỗ cổ/tay sẽ bị trả lỗi `Ho` → VAI-2.x phải vá lỗ trước.
- `day_ra` nay lặp nên khác kết quả một-lượt của three-vrm ở ca chồng hình.
- `kiem_khop` (VAI-2.1) giả định mỗi tên `node|vật liệu` trong JSON ứng với đúng một mảnh khi đọc GLB.

## File thiếu trên đĩa
- `quan_ao/mai_shiranui__bo_do_mai.glb` (bộ `bo_do_mai` trong `_ket_qua.json`): không tồn tại; trong `quan_ao/_bo_di/` chỉ
  còn hai bản cũ đuôi `_cu_20261118` và `_moi_bo_20261118`. Không tự khôi phục.

## Chờ người dùng
- **Q21 — ĐÃ TRẢ LỜI** (nguyên văn): "dùng các file tóc có sẵn trong kho quần áo của dự án---> this".
  Phát hiện khi khảo sát: `quan_ao/` có **0 file tóc** (29 GLB đều là quần áo). Dùng được ngay là 2 GLB chỉ có tóc trong
  `models/` (tác giả zHairezt, Sketchfab, CC-BY-4.0, phải ghi công): `white_hair_arraged_to_one_side_with_bones.glb`
  (7 649 đỉnh) và `voluminous_long_ponytail_with_bones.glb` (21 273 đỉnh). **Giả định tạm của miền:** coi 2 file này là
  nguồn được phép (chỉ đọc).
  **NGƯỜI DÙNG ĐÃ CHỐT (2026-12-10, gõ trực tiếp ở phiên miền, nguyên văn): "dùng 2 file tóc trong models, chưa mở rộng".**
  → Nguồn tóc = đúng 2 file trên, chỉ đọc. KHÔNG dùng tóc nằm trong GLB nhân vật (Mau_xanh, hayley, realistic-1,
  women_in_jeans, topless_heels, aeb09d, tifa, mint, gloria, nhóm Arena of Valor…) cho tới khi người dùng bảo mở rộng.
  Đã loại sẵn: Huyen/Huyen2, Mai (nguồn chưa rõ), NV_xanh_tim, và mọi model trong danh sách loại. Chi tiết: `toc_khao_sat_kho.md`.
- Số xương tối đa mỗi đỉnh (tạm dùng 8 trong `chuyen_trong_so.rs`).
- Q22–Q25: dùng mặc định trong `CAU_HOI.md`.
