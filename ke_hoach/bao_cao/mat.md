# Báo cáo miền MẶT (MAT)

2026-12-13 (đợt 20): MAT-5.7 và MAT-10.1 ĐẠT lại. Hôm 2026-12-12 người dùng từng bảo bỏ ("boẻ qua đi"), sau đó bảo "làm thôi"; tác giả sửa jawForward (đầu lưỡi lách theo −y) và thêm hình sửa da jawLeft/Right (`ham_da_cham.rs`), kiểm độc lập tự chạy lại: `ham_xuyen_that` xanh (jawForward 0 cặp, jawLeft/Right 1 cặp sâu 0,028 mm), `do_mat` thoát 0, 28 đạt / 0 trượt / 0 chưa chạy. Bản ghi "bỏ" giữ làm lịch sử (`[vong_5_bo]`). Tồn mới: giãn jawLeft/Right 1,93× sát trần 2×; mục "Đợt 20" bên dưới.

## ĐỂ TỐI ƯU SAU — hàm–lưỡi (người dùng đã nói "lượt cuối": KHÔNG xin nới ngưỡng nữa; ghi lại để tối ưu sau; kiểm đợt 19) — CẬP NHẬT đợt 20 (2026-12-13): hai hàng đầu đã sửa xong

| Chỗ còn đỏ / tồn | Số hiện tại → ngưỡng | Nguyên nhân | Đã thử | Hướng tiếp |
|---|---|---|---|---|
| ~~`ham_xuyen_that` jawForward w = 1: răng trên–lưỡi~~ **ĐÃ SỬA đợt 20** | 21 cặp / 0,352 mm → **0 cặp** (đo ở w = 0,25…1 và lưới mịn 0,1…1 bước 0,05); lưỡi trong vùng chạm 1,900 mm (trần 2) | (cũ) đầu lưỡi cần lùi ~2,3 mm theo −z, vượt trần | đợt 20: hướng phụ −y thay −z (đầu lưỡi lách DƯỚI mép răng cửa trên như răng cửa dưới qua độ cắn phủ); trần 1,9 mm giữ nguyên | chưa ai xem bằng mắt trong app; lưỡi sát trần |
| ~~`ham_xuyen_that` jawLeft w = 1: da–răng trên~~ **ĐÃ SỬA đợt 20** | 4 cặp / 0,368 mm → jawLeft 0 cặp ở w = 1 (tối đa 1 cặp sâu 0,028 mm ở w khác), jawRight 1 cặp sâu 0,028 mm | (cũ) da lót má cạnh răng nanh/răng hàm bị kéo ngang vào mặt ngoài răng trên | đợt 20: file mới `ham_da_cham.rs` (6 hình sửa da jawLeft/Right) dùng lại luật `da_gan_rang_tren` CHỈ cho phần trượt: δ = −(w − w')·(f_w(p) − p), mốc [ha_tach_den, 0,5, 1]; jawOpen không đổi (giãn 2,11×, khe Close nguyên). `da_gan_rang_tren` KHÔNG còn là mã chết | giãn cạnh da jawLeft/Right nay 1,93× (cũ 1,36×; trần 2×): xem hàng mới bên dưới |
| Cặp nối × răng trên (đang MIỄN đếm) | jawLeft 110 cặp (90 > 0,1; 0,750 mm), jawRight 115 (86; 0,681; w 0,9: 0,786) — chỉ in, không chấm | tam giác nối hai hàm là tồn của lưới nguồn (71 tam giác) | không sửa (người dùng duyệt miễn) | sửa lưới nguồn (tách tam giác nối) ở miền Nguồn thì bỏ được miễn |
| **MỚI (kiểm 1 đợt 19)** răng dưới–răng trên ở w < 0,05 | jawOpen 0,442 mm (w 0,0325; có sẵn, 0,306 ở w 0,04); jawForward 0,473 / jawLeft 0,514 / jawRight 0,389 mm (w 0,025) → 0 | lưới nghỉ răng chồng nhau sẵn (1367 cặp); hạ tách B chỉ đạt đủ 4,8 mm ở w = 0,04 (em(w/0,04)) nên w nhỏ vẫn cắt; jawOpen quay quanh bản lề cắt răng ở w nhỏ | chưa; `ham_xuyen_that` chỉ chấm w ∈ {0,25; 0,5; 0,75; 1} nên KHÔNG thấy | thêm w nhỏ (0,01–0,05) vào `ham_xuyen_that`; hạ tách theo hàm tuyến tính sớm hơn / đường cong dốc hơn ở w nhỏ; jawOpen: tách răng trên/dưới ở dải w nhỏ — **Đợt 20 đo lại bằng test nháp w mịn: Y HỆT** (jawOpen 0,442 ở w 0,0325; F/L/R 0,473/0,514/0,389 ở w 0,025; từ w ≥ 0,05 hết cặp > 0,1 ở cả 4 núm; w 0,1…1 bước 0,05: 0 cặp ở jawForward/Left/Right) — NGOÀI lời (lời chỉ chấm w 0,25…1) |
| **MỚI** hằng mm tuyệt đối không co theo đầu | đầu ×1,25: jawForward dưới–trên 0,501 mm (1416 lượt, 24/43 mức w), lưỡi ngoài vùng lệch 0,822 mm (→ 0,001); đầu ×0,8: jawRight ngoài vùng 0,185 mm | `ha_tach` 4,8 mm, `TRAN_TRUOC` 1,9 / `TRAN_NGANG` 0,95, `R_LAN` 3, `NOI_HOP` 8, `BIEN` 0,15, `R_DA_RANG` 5 mm (nay do `ham_da_cham` dùng) là mm tuyệt đối | chưa | suy ra từ độ cắn phủ đo trên lưới (`h.mep`) và rộng miệng/hàm; trần mã = hằng × tỉ lệ đầu |
| **MỚI (đợt 20)** giãn cạnh da jawLeft/Right sát trần | 1,93× (w = 1; w 0,25/0,5/0,75: 1,44/1,59/1,75×) → ≤ 2× (đợt 19: 1,36×) | hình sửa da `ham_da_cham` kéo giãn thêm ở vùng má–răng | chưa | giảm biên (kẹp hình sửa, hoặc R_DA_RANG nhỏ hơn / theo kích thước đầu) để còn biên an toàn; đo lại giãn khi đổi tham số hàm |
| Tổ hợp nhiều núm hàm (ngoài lời) | 300 ca ngẫu nhiên: 86 ca có cặp > 0,1 mm (tới 0,737: Forward 0,894 + Left 0,942); lưỡi ngoài vùng tới 0,365 mm (Forward + Right) | hình sửa tiếp xúc dựng riêng từng núm, cộng tuyến tính | chưa | dựng hình sửa theo cặp (Forward × L/R) hoặc gộp w cưỡng bức; thêm vào lưới chấm |
| Thời gian dựng vùng hàm | 0,52–0,78 s (release) → mục tiêu ≤ 0,2 s (cũ 0,13–0,17 s; lượt chung máy bận 3,8–4,1 s) | `sua_cham` ~0,4–0,5 s: tối đa 20 vòng dò cắt mỗi mốc; mốc: Forward 5, Left 3 (Right = gương) | cắt dò theo hộp bao | dò thưa (mốc 0,5/1 rồi nội suy), chỉ dò đỉnh lưỡi gần răng (≤ 5 mm), cache theo w |
| Lưỡi mềm khi há (A) | cạnh lưỡi co tới 0,494× / giãn 1,217× (jawOpen một mình); 0 lật, 0 xuyên có lưỡi (cũ: 36 ca lưỡi–nối tới 2,0 mm) | gốc lưỡi ở lại, đầu lưỡi đi theo hàm | — | ghi số; nếu cần: làm mềm theo đường cong thoải hơn để giảm co |
| Răng/lưỡi–da môi khi Close × jaw (chưa vào lời) | 108 ca / 2,587 mm trên 1180 ca (y hệt đợt 18) | hàm + môi đóng chồng | — | thuộc miền môi/hàm phối hợp, chờ người dùng đưa vào lời |

## ĐỔI ĐỊNH NGHĨA mouthClose sang quy ước ARKit (2026-12-12, điều phối quyết)

- Rig PHIM đổi biến đầu vào trong `BoTron` (`xuong-mat/src/tron_doi.rs`, `tron_bo.rs`): **C_hd = s(clamp(C/ĵ, 0, 1))**, s(x) = 2x − x², **ĵ = √(j0² + (1 − j0²)·jawOpen²)**, j0 = 0,05. Bật mặc định; `BoTron::dat_doi_bien(&[])` tắt (về nghĩa cũ). Game (`MatGame`, 52 hình tuyến tính) KHÔNG đổi bit. Theo điều phối: Close ≤ jaw, khép hẳn khi Close = jaw; jaw = 0 thì Close không làm gì (phim).
- Đã chấm lại theo nghĩa mới ở đợt 18: 5.6, 5.7, 6.3, 7.1, 7.2, 8.3, 8.4 (xem mục "Đợt 18"). Các test môi của `xuong-mat-vung` vẫn đo qua `tron` thô (nghĩa cũ) — người kiểm đã đo thêm qua BoTron.

## ĐỔI TIÊU CHUẨN HÀM–LƯỠI (2026-12-12, người dùng quyết qua điều phối)

| # | Chỗ đổi | Cũ → mới | Lời người dùng nguyên văn |
|---|---|---|---|
| 1 | Mặc định hàm–lưỡi | Chưa có → áp A (lưỡi mềm dần về gốc khi há, xương phụ `ham.luoi.goc`) + B (hạ hàm tách khớp 4,8 mm khi trượt) | "Có, áp A + B" |
| 2 | MAT-5.7 lưỡi cứng theo hàm | "lưỡi cứng theo hàm ở mọi núm (≤ 0,001 mm)" → chỉ chấm khi trượt; khi há không chấm | "Có, áp A + B" |
| 3 | MAT-7.2 trần \|dời y\|/dời núm trượt | 0,2 cả ba → jawForward 0,81; jawLeft/Right 0,47 (số đo thật 0,800 / 0,460 / 0,458) | "Có, áp A + B" rồi "Có, 0,81 / 0,47" |
| 4 | Cấu trúc vùng hàm | 2 xương → 3 xương (`ham.goc`, `ham`, `ham.luoi.goc`); 2 unit test cấu trúc đổi theo (bảng lái 4 → 10 dòng; jawForward "6 mm thuần z" → "6 mm theo z, hạ 4,8 mm") | "Có, áp A + B" |
| 5 | jawForward: lưỡi khi trượt | lưỡi cứng → cho biến dạng ở vùng chạm răng: ≤ 1 mm, rồi nới ≤ 2 mm (lần nới cuối) | "Có, cho biến dạng ≤ 1 mm" rồi "Có, 2 mm, lượt cuối" |
| 6 | jawLeft/Right: lưỡi × tam giác nối | lưỡi cứng → cho lưỡi biến dạng ≤ 1 mm ở vùng chạm; vẫn đếm xuyên | "Cho lưỡi biến dạng ≤ 1 mm" |
| 7 | Đếm xuyên MAT-5.7 (`ham_xuyen_that`) | đếm mọi cặp → MIỄN cặp (tam giác NỐI hai hàm có mọi đỉnh thuộc răng × răng trên), định nghĩa theo nhãn mảnh, in số riêng `DO ham_noi_mien_*`; cặp khác vẫn đếm | "Có, miễn đếm + in số riêng" |

- Quyết định điều phối 2026-12-12: Funnel × Close × jaw và răng/lưỡi–da môi CHƯA vào lời 5.6/5.7 (tồn in số); trần giãn núm đơn để tồn; 3 ảnh mặt cười KIEM-3.1 sinh sau khi đợt 19 qua kiểm (miền Xuất).

## ĐÃ QUYẾT 2026-12-11 (người dùng, qua điều phối, lựa chọn nguyên văn "Cho code tự gỡ (Recommended)"): gỡ cặp môi cài sẵn

- Ràng buộc: code tự gỡ cặp môi cài của lưới nghỉ MỘT lần lúc nạp (delta đỉnh, giữ topology, không đụng file model); môi nghỉ dịch ~0,5 mm, đích ≤ 0,5–0,7 mm chỉ ở vùng môi. "Xuyên" vùng môi từ nay chấm TUYỆT ĐỐI trên lưới đã gỡ: 0 cặp cắt sâu > 0,1 mm, cấu hình CÓ RĂNG. Lúm má đo theo pháp tuyến đỉnh thô (miền tự quyết).
- Hồi cứu: lưới nghỉ gốc có 143 cặp môi trên–dưới cài sẵn (sâu 0,524 mm) làm jawLeft/Right/Forward, Press × jaw, Roll w nhỏ, Close × jaw xuyên.
- Kết quả kiểm độc lập đợt 15: gỡ 143 → 0 (bộ đếm riêng), dời max 0,489 mm, 0 lật, đối xứng, 0 cặp mới với răng; MAT-5.5, 5.6, 5.7 ĐẠT; 7.2 (49/52), 6.3 (19/20), 8.3 (viseme "oh") TRƯỢT.
- Câu chờ quyết MỚI (đợt 13, nhỏ) — ĐÃ QUYẾT bởi miền (2026-12-11, tự quyết, theo người kiểm đợt 13): (a) MAT-5.5 lúm: 'pháp tuyến cục bộ' = pháp tuyến đỉnh thô (như cheekPuff; 2,89 mm, trượt) hay trung bình làm mượt 15 mm của tác giả (3,05 mm, đạt biên 1,7 %); (b) MAT-7.3: 4 đỉnh góc hàm sau bản lề hàm (2478, 6786, 28078, 32453) có thuộc 'đường viền hàm' của tập môi–cằm không (lệch 0,538 mm nếu có); (c) giãn cạnh da khi há hàm/cúi đầu có thuộc phạm vi MAT-4.4 không (người kiểm dùng thước 2× của 5.7/6.3).
  - Quyết (1) lúm = PHÁP TUYẾN ĐỈNH THÔ (cùng thước cheekPuff); đang sửa: tâm lúm dời đúng −pháp tuyến, chỉ phía trong về giữa miệng pha sang hướng tránh ép môi (`KieuDoi::LomPhap`). Số sau sửa: lõm 3,396 mm theo pháp tuyến thô (dư 13,2 %) cả hai má, tổ hợp phồng + lúm + kéo: sâu nhất 0,013 mm (không cặp > 0,1 mm), đối xứng giữ.
  - Quyết (2) 4 đỉnh sau bản lề hàm (2478, 6786, 28078, 32453) KHÔNG thuộc tập môi–cằm của MAT-7.3; chỉ ghi số 0,538 mm.
  - Quyết (3) giãn cạnh khi há hàm là hồi quy trọng số 4,74× do hạ mép mặt nạ cổ: PHẢI SỬA (đang sửa, opus); coi "không tệ hơn bản trước khi hạ mép" là điều kiện của MAT-4.4.

## TRẠNG THÁI (2026-12-12; cập nhật sau đợt kiểm độc lập 17)

- **ĐỢT 17: 44 biên bản: 43 đạt, 1 trượt (MAT-10.1).** MAT-0.0 có biên bản (đạt), 5.2, 6.1, 6.2, 6.3, 7.1, 7.2 đạt (xem mục Đợt 17 bên dưới). Các dòng "Biên bản hiện có: 43 (39 đạt, 4 trượt...)" ngay dưới là số đợt 16, giữ để tra.

- **Mọi tác giả đã xong** (không còn agent chạy nền). Việc gỡ cặp môi cài sẵn ĐÃ QUYẾT và đã cài; ngưỡng giãn há hàm 5× ĐÃ QUYẾT và đã cài (`bien_do::canh_gian_toi_da`); đợt 15 và 16 đã kiểm.
- **Đợt 13 xong (bản chép 18:28 `scratchpad\kiem_dot13\ws`; log `k_b1_new.log`, `k_92_*.log`, `k_ma.log`, `k_cong.log`):** MAT-7.3 ĐẠT, MAT-9.2 ĐẠT, MAT-99.1 ĐẠT; MAT-4.4 TRƯỢT (hồi quy giãn góc hàm), MAT-5.5 TRƯỢT (lúm 2,89 mm theo pháp tuyến thô), MAT-10.1 TRƯỢT (bảng thiếu số); MAT-7.2 và MAT-6.3 TRƯỢT (số tác giả/lượt test chung, chưa kiểm độc lập vòng này).
- **Đợt 14 xong (kiểm lại 4.4, 7.3; bản chép `scratchpad\kiem_dot14\ws`, so với bản gốc `kiem_dot14\wsg`):** MAT-4.4 ĐẠT (vòng 3; há 25° 0 cạnh > 1,5×, tệ nhất 1,315× = gốc), MAT-7.3 ĐẠT (vòng 3; 189 đỉnh 0,00036 mm).
- **Đợt 15 xong (bản chép 23:05 `scratchpad\kiem_dot15\ws`): MAT-5.5 ĐẠT (vòng 4), MAT-5.6 ĐẠT (vòng 9), MAT-5.7 ĐẠT (vòng 3, ngưỡng giãn mới), MAT-7.2 TRƯỢT (49/52), MAT-6.3 TRƯỢT (19/20), MAT-8.3 TRƯỢT (viseme "oh"; trước đạt).**
- **Đợt 16 xong (bản chép 2026-12-12 00:27 `scratchpad\kiem_dot16\ws`; log `scratchpad\kiem_dot16\*.log`): MAT-7.2 ĐẠT (vòng 5, 52/52), MAT-8.3 ĐẠT (vòng 3, 0 lật), MAT-6.3 TRƯỢT (vòng 4: lưới MOC² 20/20 đạt nhưng 5 combo giãn 2,04–2,90× và combo 6, 14 còn cặp 0,158–0,167 mm ở điểm NGOÀI lưới); xác nhận lại MAT-5.5, 5.6, 5.7 vẫn ĐẠT (không hồi quy; không vòng mới).**
- **Biên bản hiện có: 43 (39 đạt, 4 trượt: 5.2, 6.1, 6.3, 10.1).** Chưa có biên bản: 0.0.
- **Việc tồn:** (1) 6.3: chốt lưới chấm (chỉ MOC² → ĐẠT ngay; hay cả điểm ngoài mốc → sinh thêm điểm trung gian / ràng `khong_te_hon`); (2) 10.1: bảng in số mm + ghi vào `04_mat.md`, làm sau cùng; (3) 9.2/99.1: nối `do_dam` sang miền xuất, thêm `env XUONG_VANG_BAT_BUOC=1` cho cổng; (4) mouthClose game chỉ đúng ở jawOpen = 1 (yêu cầu runtime); (5) lượt dọn cũ (xem mục 4) và các việc ở mục TỒN CHƯA GIAO ngay dưới.
- Test đang đỏ (có chủ ý / đã biết): `xuong-mat-khop`: `khop_l3_that` (6.1); `xuong-mat-vung`: `mi_xuyen_that` (5.2, ghi tồn; 29 ca da–da, 8 núm xuyên nhãn cầu), `ham_xuyen_that` (răng–răng/lưỡi). Đã xanh ở đợt 16: `nuong_that` 52/52, `phoi_that` 0/20, `ham_gian_that` 2/2 (ngưỡng 5×/2×), `viseme_that`. 0 cảnh báo biên dịch ở crate mat.
- Sao lưu: `mat.md` và biên bản/handoff đợt 15 ở `kiem_dot15\bak\`; trước đợt 16 ở `kiem_dot16\bak\` (`mat.md.bak`, `MAT-5.5/5.6/5.7/6.3/7.2/8.3.toml.bak`, `handoff.bak`); đợt 13 `kiem_dot13\bak\`; đợt 12 `kiem_dot12\`. Không xoá file nào.

Ghi ngày 2026-12-12 (đợt 16). Nguồn: các biên bản `xuong/kiem/bien_ban/MAT-*.toml` (43 file) và danh sách 44 mục trong `xuong/ke_hoach/04_mat.md`.

## TỒN CHƯA GIAO (2026-12-12, sau đợt 16; chưa ai nhận, không chặn mục đã ĐẠT)

- `ham_xuyen_that` (xuong-mat-vung): lưỡi–răng, răng dưới–răng trên xuyên khi jawOpen (98/123/167/142 cặp ở w 0,25/0,5/0,75/1, sâu tới 1,987 mm; jawForward 825–1258 cặp) — ngoài lời 5.7 (da–da), vẫn đỏ ở test tác giả.
- `mi_xuyen_that` (MAT-5.2, ghi tồn): 29 ca da–da > 0,1 mm (sâu 0,285 mm) và 8 núm xuyên nhãn cầu (`mi_khong_xuyen_nhan_cau`); eyeBlinkRight xuyên nhiều hơn eyeBlinkLeft (đợt 16: 1 cặp 0,141 mm ở w = 1; chính cặp này làm combo 6 và 14 còn cặp ngoài lưới ở MAT-6.3).
- Khớp L3 (MAT-6.1) trên lưới gốc chưa cộng lớp nền gỡ cài (`khop_l3_that` 22/24; trượt mouthSmileLeft/Right) — phải khớp lại trên lưới đã gỡ.
- `dung_mat::dung_vung` chưa chạy trọn trong test chung vì lưới nạp thiếu nhóm tam giác mắt.
- Roll gập cục bộ ở w cao (lat_moi_that): RollLower 14 tam giác (từ w 0,85), RollUpper 4 (w = 1); lời 5.6 không cấm nên chỉ "nên sửa".
- Lệch gương mouthShrugLower/Upper 0,021/0,028 mm (Funnel/Pucker 9,7e-5 mm).
- Cổng 10.1 (`do_mat`) chưa in số mm cho biên độ/đối xứng/xuyên/L3/ms mặt thật (MAT-10.1 trượt).
- MAT-0.0 chưa có biên bản; MAT-6.1 Smile L/R (22/24); MAT-5.2 (đỉnh tồn lún thêm 0,338 mm, chờ quyết).
- mouthClose game chỉ đúng ở jawOpen = 1 (jaw < 1 lệch tới 8,5 mm; jaw 0 + Close khe 31,7 mm): runtime phải ép jawOpen = 1 cùng Close.
- Funnel × RollLower/Upper ở jawOpen ≥ 0,3 và Roll ≥ 0,75: có cặp (đa phần do Roll × jawOpen; tổ hợp ngoài danh sách chấm 5.6, chỉ in).

## 0. Câu cần điều phối/người dùng quyết

### ĐÃ QUYẾT 2026-12-11 (người dùng, qua điều phối; nguyên văn: "há hàm, thì ngưỡng là 5 lần cơ. vì thực tiễn mà"): ngưỡng giãn cạnh khi há hàm

- Ca CÓ há hàm (jawOpen một mình và tổ hợp có jawOpen; MAT-5.7, 6.3): giãn cạnh ≤ 5×. Ca KHÔNG há hàm (jawLeft/Right/Forward một mình, môi một mình, cúi đầu 4.4): giữ 2×. Vẫn ghi số thật vào biên bản (vd jawOpen 2,11×).
- ĐÃ QUYẾT và ĐÃ CÀI (điều phối xác nhận 2026-12-12): ngưỡng giãn theo combo — tổ hợp có jawOpen > 0 (kể jawOpen + mouthClose/Funnel/Smile/Pucker/thè lưỡi) là 5×; combo không há hàm (kể combo 6 "nhắm + nhìn xuống phải") giữ 2×. Code `bien_do::canh_gian_toi_da`, `ThamSoPhoiHop::cho_combo`; test `ham_gian_that`, `phoi_that` dùng hai hằng 5×/2×; lời 5.7 và 6.3 ở `04_mat.md` đã sửa.

### ĐÃ QUYẾT 2026-12-11 (người dùng qua điều phối: 'theo đề nghị của bạn cả các câu, nếu k biết làm thì hỏi codex'; lời Codex ở `codex_tu_van.md` mục A1–A6; lời tiêu chuẩn đã sửa trong `04_mat.md`)

1. Xuyên ở mọi mục: chỉ đếm cặp THÊM so lưới nghỉ, sâu > 0,1 mm (583 cặp có sẵn ghi tồn lưới nguồn).
2. MAT-5.2: 2 đỉnh/bên lún 0,338 mm ghi tồn lưới nguồn, không thêm vòng sửa; khe blink khi nhìn lên chỉ ghi số, không thêm tiêu chí.
3. MAT-O / MAT-4.1: cha nhóm xương cằm/hàm đổi sang `jaw`, MAT-4.1 mở lại (chấm lại); 'môi dưới' = viền môi (MAT-7.3).
4. MAT-5.6: khe Close chấm ở Close = 1 với jawOpen ≥ 0,05; cặp xuyên do jawOpen MỘT MÌNH (0,005–0,03) tính cho MAT-5.7. MAT-5.7: tiếp xúc hàm–môi sửa bằng code chung, mượt theo độ mở, không sửa lưới nghỉ. Luật bỏ cột khe môi GIỮ (kể cả khe PP của MAT-8.3).
5. MAT-6.3: cách chấm (ii); combo 0 và 18 giữ trượt tới khi sửa tầng hàm–môi (không ghi tồn); giãn ≤ 2× chấm CẢ ở w trung gian.
6. MAT-7.2: bỏ điều kiện '37 núm cũ biên độ ≥ Python'; thay bằng sàn biên độ theo vùng + đúng hướng + kiểm hình học (số Python chỉ để chẩn đoán); con số sàn: [CHỜ MIỀN ĐỀ XUẤT]; mouthClose/tongueOut nướng thành delta trên nền jawOpen = 1.
7. MAT-9.2: bỏ ngưỡng tương quan 0,8; giữ 0,3 ms, chấm p95 trên thứ app thật sự xuất.
8. Cách chấm dùng tạm của MAT-7.1, 8.3, 8.4, 6.2 (chỉ w = 1) được xác nhận (đã viết vào lời tiêu chuẩn); 8.4 không thêm tiêu chí mặt lật ở khung chuyển tiếp; định nghĩa MAT-5.7/5.8 theo Codex A6 e1–e4; ngân sách sinh hình sửa: chỉ cảnh báo khi > 20 s.

### ĐÃ QUYẾT 2026-12-11 (lần 2, người dùng trực tiếp; phiên miền Mặt; nguyên văn: 'theo đề nghị của bạn cả các câu') cho 8 câu chờ quyết của Đợt 12

1. Vùng môi chấm ở cấu hình CÓ RĂNG (`nap_ham`, góc hàm thật).
2. MAT-5.6 "0 xuyên thêm > 0,1 mm" áp ở MỌI w cho núm đơn và Close × jaw, Press × jaw, Press × Close; tổ hợp ngẫu nhiên 2–4 núm ngoài danh sách: chỉ in số, không chấm.
3. MAT-5.7 "tiếp xúc hàm–môi" GỒM jawLeft/Right/Forward; "mượt" = C1; độ ép dẹt khoé Close = 1 không ngưỡng số: ghi số (dày dải khoé), chờ người dùng xem bằng mắt, không chặn.
4. MAT-7.3: tập "môi–cằm" GỒM mặt dưới cằm (tới menton, không điều kiện z ≥ z menton) nên phải hạ mép mặt nạ cổ MAT-4.4 xuống dưới menton.
5. MAT-7.2: "kiểm hình học" = bản game không tệ hơn bản phim cùng núm; Roll chấm bằng `BoDo` của MAT-5.6 (một thước cho 5.6 và 7.2); một định nghĩa độ rộng khe mắt W chung cho mày và sàn.
6. MAT-9.2: thứ xuất = 8 hệ số vùng `NenVung::do_dam` (p95 ≤ 0,3 ms); bản đồ từng đỉnh chỉ in; việc nối vào app là yêu cầu sang miền dùng nó, không chặn.
7. MAT-5.5: "môi mím" = môi đứng yên; dimple đo theo pháp tuyến cục bộ: số 1,93 mm hiện trượt ý lúm; biên bản 5.5 chấm lại ở lượt kiểm sau.
8. Hình sửa: gộp hình cùng tập (núm, mốc) trước; 60 của MAT-7.1 là cỡ rig chuẩn, không phải trần cứng; vượt 60 chỉ báo.
(Lời tiêu chuẩn tương ứng đã sửa trong `04_mat.md`: MAT-4.1, 5.5, 5.6, 5.7, 7.2, 7.3, 9.2.)

### Đợt 12 (kiểm độc lập 2026-12-11; bản chép 16:59; báo cáo scratchpad `kiem_dot12\rep_a.md`, `rep_b.md`, `rep_c.md`): 4.1 và 5.5 ĐẠT; 5.6, 5.7, 7.2, 7.3, 9.2 TRƯỢT

- **MAT-5.6 (vòng 8) và MAT-5.7 (vòng 2) TRƯỢT.** Tác giả đo vùng môi trên lưới không răng (`nap_moi`; góc hàm dự phòng 15°). Ở cấu hình thật có răng (23,258°): lưới Close × jaw 28/328 ô hỏng (0,329 mm, ở khoé); Press × jaw 0,001–0,03 xấu nhất 0,895 mm / 48 cặp; Roll/Up/Down w < 0,15 tới 0,521 mm; tổ hợp ngẫu nhiên ngoài ALL14 tới 1,018 mm; jawLeft/Right/Forward một mình xuyên 2,8 / 2,4 / 1,3 mm. Đạt: jawOpen một mình 0,086–0,093 mm; khe Close 0,191; Press 0,230/0,292 (nhờ luật bỏ cột; mọi cột 0,537/0,498); Roll dưới 66,9 %, trên 60,4 %; khe răng cửa 26,26–26,64; Beyron 0,95; jawForward 6,000; 7,000°; tổ hợp 24,29°. "Mượt" chỉ C0 (đạo hàm gãy ở jaw 0,0078/0,0233/0,0288). Close=1 ép dẹt khoé (dày 13,3 → 5,9 mm; lệch 3,98 mm so bản trước). `ham_xuyen_that` KHÔNG thuộc lời 5.7/5.8.
- **MAT-4.1 ĐẠT** (83 xương; lệch Python 5,24e-8 m; 41 xương cha `jaw`, cây con jaw 51; `cheek.B.*.001` giữ `head` bắt buộc: ép sang jaw thì MAT-4.4 tệ nhất 28,99 %). **MAT-5.5 ĐẠT** (pháp tuyến từ chiều quấn: cheekPuff +7,000 mm, +11 013 mm³; không tái lập "+3,02 mm / +4976 mm³" của tác giả).
- **MAT-7.3 TRƯỢT, chưa kết luận: định nghĩa tập môi–cằm.** Tập tác giả (137 đỉnh, có điều kiện z ≥ z menton không có trong lời) lệch 0,0004 mm; 6 đỉnh mặt dưới cằm (trọng số cổ 0,037–0,084) lệch 3,97 mm (xoay 45°); điều kiện z ≥ z menton chính là thứ đổi trượt thành đạt. Cổ thấp hơn viền 15,91 mm: đạt. Khoé theo hàm: môi trên sát khoé khác 1,51 / 3,00 mm (jaw 0,5 / 1); theo đầu thì B1 lệch 0,96–1,85 mm: theo hàm cần cho B1.
- **MAT-7.2 TRƯỢT (vòng 2):** 51/52 núm đạt sàn (RollUpper không tái lập: 52–53 %); "kiểm hình học" lời đòi chưa cài (đo thật w=1: 16 núm giãn > 2×, 8 núm xuyên, 10 núm lật; vốn ở rig phim); đổi thước Press/khe mắt/cheekPuff hợp lý; Roll nhạy định nghĩa (45–69 %), số 60,42/66,86 trong báo cáo 5.6 đã cũ (nay 67,90/65,38); mày dùng hai W (33,99 vs 37,16 mm; đổi W thì tỉ số 0,462 < 0,5).
- **MAT-9.2 TRƯỢT, chưa kết luận:** mọi ý đo được đạt (nén 20 % → 1,0; 8 vùng p95 0,052 ms; 0 cấp phát) nhưng không crate nào ngoài `xuong-mat-nep` gọi `nep()`/`do_dam`: "thứ xuất" là giả định; mọi đỉnh 0,49–0,61 ms vượt 0,3.
- **Câu chờ quyết mới (đợt 12) — ĐÃ QUYẾT 2026-12-11 lần 2 (người dùng trực tiếp; xem khối ngay trên), 8/8 câu theo đề nghị của miền:** (1) cấu hình chấm vùng môi: có răng (đề nghị) hay không răng; (2) "0 xuyên" 5.6: mọi w hay chỉ lưới mốc {0,25; 0,5; 0,75; 1}; tổ hợp ngẫu nhiên ngoài ALL14 có tính không; (3) "tiếp xúc hàm–môi" 5.7 gồm cả jawLeft/Right/Forward không; "mượt" là C0 hay C1; ép dẹt khoé Close có chấp nhận không; (4) MAT-7.3: tập "môi–cằm" = viền → viền − 15 mm (đạt) hay thêm z ≥ z menton vào lời, hay gồm cả cằm mặt dưới (phải sửa trọng số 6–8 đỉnh); B1 có phải đúng trên bộ lái hàm 5.7 thật (`ham_that`: cằm lệch hàm cứng p95 9,54 / max 10,72 mm); (5) MAT-7.2: "kiểm hình học" tuyệt đối hay "không tệ hơn phim"; Roll lấy `BoDo` 5.6 làm thước chính thức hay cố định định nghĩa môi đỏ; (6) MAT-9.2: thứ xuất ra là 8 hệ số vùng (đạt) hay từng đỉnh (trượt); (7) MAT-5.5: "môi mím" là môi đứng yên hay ép khép; Dimple đo −z (đạt) hay pháp tuyến (1,93 mm, trượt).

### Đợt 13 (kiểm độc lập 2026-12-11; bản chép 18:28 `scratchpad\kiem_dot13\ws`): 7.3, 9.2, 99.1 ĐẠT; 4.4, 5.5, 10.1 TRƯỢT

- **MAT-7.3 ĐẠT (vòng 2).** Tập tác giả 189 đỉnh (điều kiện z ≥ bản lề hàm): lệch 0,00036 mm qua 10 tư thế tên (có tổ hợp cúi+xoay+nghiêng) và 300 tư thế ngẫu nhiên × 7 góc há; cổ cao nhất viền − 36,5 mm. Điều kiện z hợp lời: không loại đỉnh nào trước bản lề; 26 đỉnh bị loại = 22 gáy + 4 góc hàm sau bản lề (lệch 0,538 mm nếu tính vào: câu chờ quyết).
- **MAT-4.4 TRƯỢT (vòng 2).** Mọi số của lời đạt (tổng 4,66e-8; ≤ 8; mất 0,323 % / 12,01 %; bù 64 đỉnh). Nhưng nhánh chuyển trọng số thân gỡ đi sang xương hàm/môi nhân `1 + chuyển/hàm` làm đỉnh góc hàm (|x| 44–51 mm) từ hàm 0,06–0,08 lên ~0,9: há 25° giãn cạnh tới 4,74× (30 cạnh > 2×; cũ 0, 1,315×); dưới cằm đúng nghĩa 1,014 (không vấn đề). Độ trơn |Δ w cổ| như cũ. Xoay đầu: vùng gáy/họng giãn hơn cũ (cúi 35°: 118 cạnh > 2× so với 56).
- **MAT-9.2 ĐẠT (vòng 3).** p95 8 hệ số vùng `do_dam` 0,0178 / 0,0216 / 0,0183 ms (nóng/nguội/sau BoTron) ≤ 0,3; nén 20 % → 1,0, giãn → 0; 0 cấp phát; `gop` sai độ dài trả Err. Chưa có file yêu cầu nối `do_dam` sang miền xuất (không chặn).
- **MAT-5.5 TRƯỢT (vòng 3).** cheekPuff +7,000 mm theo pháp tuyến (Phong sửa đúng), môi đứng yên 0,0000 mm, 0 xuyên mới > 0,1 mm (sâu nhất 0,0467 mm ở puff+dimple+stretch). Lúm: pháp tuyến đỉnh thô 2,89 / 2,94 mm (< 3); làm mượt 15 mm của tác giả 3,05 / 3,14; làm mượt tam giác 5 mm–30 mm 2,16–3,18 (1/7 ≥ 3). Hướng dời lệch −pháp tuyến 54–56° (lật ngang, bỏ y), độ lõm ≈ 59 % |d| 5,2 mm: đạt nhờ nâng biên độ 4,5 → 5,2, kết quả phụ thuộc phép đo.
- **MAT-10.1 TRƯỢT.** Ngưỡng đúng lời, 'chưa chạy' không bao giờ đạt (mã thoát 2); nhưng bảng chỉ có số cho cấu trúc và ms rig tổng hợp; biên độ mm, đối xứng, xuyên, lệch L3, ms mặt thật chỉ đạt/trượt theo mã thoát cargo test; chưa ghi vào `04_mat.md`; các mục 4.4, 5.2, 5.5, 5.6, 5.7, 6.1, 6.3, 7.2 trượt.
- **MAT-99.1 ĐẠT.** 44 cổng = 44 mục (0 thiếu/thừa); công cụ nạp được; chạy thật 3 cổng (7.4, 1.1, 99.1) ĐẠT; 0 `--test` thiếu file, 0 bộ lọc không khớp test lib nào. Thiếu `XUONG_VANG_BAT_BUOC=1` trong cổng: mất golden thì xanh giả.
- **MAT-7.2 và MAT-6.3 vẫn TRƯỢT** (số tác giả/lượt test chung, chưa kiểm độc lập vòng này): 7.2 51/52, mouthClose hai chiều 3,64 > 0,52 mm, kiểm hình học game ≤ phim 52/52, W chung 33,86 mm, mày–mí 0,508; 6.3 18/20, combo 0 giãn 3,01× và combo 18 xuyên 0,717 mm, sinh 56,3 s (cảnh báo > 20 s), 53 hình.

### Đợt 14 (kiểm lại 4.4, 7.3; 2026-12-11; bản chép `scratchpad\kiem_dot14\ws`, bản gốc so sánh `kiem_dot14\wsg`): cả hai ĐẠT

- **MAT-4.4 ĐẠT (vòng 3).** Hồi quy góc hàm hết: há 25° 0 cạnh > 1,5× (tệ nhất 1,315×), 11,63° 0 cạnh (1,149×), bằng bản gốc (vòng 2: 30 cạnh > 2×, 4,74×). Cúi 35° 56 cạnh > 2× (= gốc; vòng 2: 118), ngửa 30° 0 (vòng 2: 84), phối ngửa30+nghiêng20+xoay45 72 (gốc 69). Số của lời khớp tác giả (4,56e-8; ≤ 8; 0,323 % / 12,01 %; bù 64). Kiểm thêm: bước nhảy trọng số |Δ w cổ| max 0,661 và L1/mm max 0,414 đúng bằng gốc; φ và mặt nạ đối xứng L/R 1,8e-5; `y_tren`/`y_duoi` mới đúng nghĩa (0 đỉnh sai) và không có chỗ nào khác trong `crates\` dùng sai nghĩa; há 0–25° × 8 tư thế × 3 vùng: gáy/họng +0,7 % so gốc; vùng rộng tự đặt có 6/144 ca (đều tư thế phối) vượt gốc +5 % (tới +7,2 %), ghi là điểm nên sửa, không chặn.
- **MAT-7.3 ĐẠT (vòng 3).** Đo lại sau sửa: 189 đỉnh lệch 0,00036 mm (gốc 6,54 mm), cổ cao nhất thấp hơn viền môi dưới 15,9 mm.
- Nên sửa nhỏ: `trong_so_mat.rs` 213 dòng mã (> 200), thiếu dấu cách ở `y_duoi,so_dinh_qua_k`; thêm ca phối vào `gian_ham_that.rs`. Biên bản: `MAT-4.4.toml`, `MAT-7.3.toml` (vòng 3 ở đầu).

### Đợt 20 (kiểm độc lập 2026-12-13; lượt test chung `scratchpad\test_dot20`; tôi tự chạy lại ở `scratchpad\kiem_dot20_*.log`): 5.7 ĐẠT (vòng 6), 10.1 ĐẠT (vòng 6)

- **Cách giải (tác giả, `crates\xuong-mat-vung\src\`):** (1) `ham_luoi_cham.rs`: hướng phụ của jawForward đổi −z → −y (đầu lưỡi lách dưới mép răng cửa trên như răng cửa dưới qua độ cắn phủ; −z cần lùi ~2,3 mm > trần); trần 1,9 / 0,95 mm giữ nguyên. (2) `ham_da_cham.rs` (mới, 48 dòng, 6 hình sửa da): dùng lại luật `ham_nhap::da_gan_rang_tren` nhưng chỉ cho phần trượt ngang, jawOpen không đổi. (3) `ham.rs` nối `sua_da` vào hình sửa; `ham_nhap.rs` chỉ chú thích; `lib.rs` +1 `pub mod`.
- **Trước → sau (ham_xuyen_that, cặp sâu > 0,1 mm):** jawForward 21 / 0,352 mm → 0; jawLeft 4 / 0,368 → 0 ở w = 1 (tối đa 1 cặp sâu 0,028 mm); jawRight 0 → 1 cặp sâu 0,028; jawOpen 0 → tối đa 4 cặp sâu 0,052 (đều ≤ 0,1, không phải xuyên). Nhóm miễn không đổi (jawLeft 110 cặp/0,7503 mm, jawRight 115/0,6809).
- **Kiểm độc lập:** `ham_that` 2 test xanh (12,5 s). Test không bị sửa (không file `xuong-mat*\tests` mới hơn 2026-12-12 12:10, `san_mat.rs` 11:21); diff 5 file src với `tg_ham20\goc`: không chỉ số đỉnh cứng, không hằng riêng nhân vật, không nhánh "đang test", trần lưỡi không tăng. `do_mat` thoát 0, 1153 s, 28 đạt / 0 trượt / 0 chưa chạy (đợt 19: 27/1/0); 3 đỏ TỒN mí không đổi; khop 42 xanh; mọi crate 0 đỏ, 0 cảnh báo (vung 97 xanh/7 ignored, mat 67, xuong 59, hinh 44/2, tach 28, song 40, nep 19).
- **Số đổi so đợt 19:** giãn jawLeft/Right 1,36× → 1,93× (trần 2×); biên độ jawForward 7,684 → 7,854 mm; dựng vùng hàm 780/659 ms → 236/474 ms (đo riêng); sinh phối hợp 29,3 → 21,6 s; phoi_that 959 → 1057 s. Không đổi: khe 26,4553 mm, góc 23,2576°, lưỡi 1,900/0,950 mm, giãn jawOpen 2,11×, tỉ lệ 7.2 (jawForward 0,800 ≤ 0,81; jawLeft 0,460, jawRight 0,458 ≤ 0,47), khe mouthClose còn 0,035 mm (≤ 0,521), 22 hình phối hợp.
- **Quét w mịn ngoài test (`tests\_kiem20_tam.rs`, file tạm của người kiểm, chờ người dùng quyết xoá):** w 0,10…1,00 bước 0,05 (19 mức): 0 cặp > 0,1 mm ở jawForward/Left/Right (jawOpen ≤ 4 cặp, ≤ 0,061 mm); `ham_that` cũng xanh ở cả 19 mức; giãn jawLeft/Right đơn điệu tới 1,93×. w nhỏ ≤ 0,0475: còn cặp răng dưới–răng trên (tới 0,442 / 0,473 / 0,514 / 0,389 mm; y hệt đợt 19) — NGOÀI lời (test chỉ chấm w 0,25…1) nên là TỒN, không tính.
- **Tồn mới / còn lại:** giãn jawLeft/Right 1,93× sát trần 2×; hằng mm tuyệt đối (R_DA_RANG 5 mm, ha_tach 4,8, trần 1,9/0,95…) chưa đo lại ở đầu ×0,8/×1,25; tổ hợp nhiều núm hàm chưa đo; C1 của jawLeft/Right (ghép tuyến tính 3 mốc) chưa đo; ảnh trong app chưa có (đầu lưỡi lách −y, da má); `ham_luoi_lui.rs` mồ côi; chú thích `ham_da_cham.rs` nhắc `MOC_DA` không tồn tại. `ke_hoach\04_mat.md` mục 9 vẫn ghi số đợt 18 — điều phối cập nhật.
- Biên bản: `MAT-5.7.toml` (v6, đạt), `MAT-10.1.toml` (v6, đạt); `kiem\cong\mat.toml` chỉ sửa ghi chú mo_ta. Sao lưu trước đợt 20: `scratchpad\kiem_dot20\bak\`.

### Đợt 19 (kiểm độc lập 2026-12-12; bản chép ~13:00 `scratchpad\kiem_dot19a\ws`; log `scratchpad\kiem_dot19a\*.log`, lượt test chung `scratchpad\test_dot19`): phần HÀM–LƯỠI + NƯỚNG + CỔNG (người kiểm 1) — 5.5 ĐẠT, 5.7 TRƯỢT, 7.2 ĐẠT, 10.1 TRƯỢT

- **Phần môi/mí/phối hợp (5.2, 5.6, 6.3, 7.1, 8.x) do người kiểm 2 viết: xem `mat_dot19_moi_mi.md`.** Biên bản của tôi: `MAT-5.5.toml` (v5), `MAT-5.7.toml` (v5), `MAT-7.2.toml` (v8), `MAT-10.1.toml` (v4); bản cũ ở `scratchpad\kiem_dot19a\bak\`.
- **Tổng đợt 19 (phần người kiểm 1): 44 biên bản, 42 đạt, 2 trượt (5.7, 10.1).** Phần môi/mí/phối hợp của người kiểm 2: xem `mat_dot19_moi_mi.md`. `do_mat --chay-test --bat ham,phoi_hop` lượt B lần 2: thoát 1, 1180 s, 27 đạt / 1 trượt (MAT-5.7) / 0 chưa chạy; 3 đỏ TỒN ngoài lời như đợt 18; khop 42/42 (phoi_that 958,8 s, sinh phối hợp 29,3 s lúc máy bận). GLB mặt cười đã sinh: `xuong\vang\mat\nguoi_k8_cuoi.glb`.

| Mục | Kết luận | Số chính | Ghi chú |
|---|---|---|---|
| 5.5 má | ĐẠT (v5) | lúm theo pháp tuyến thô 3,978 mm, làm mượt bán kính 3–30 mm: 3,71–4,04 mm (≥ 3); puff +7,000; môi dời 0; 0 xuyên mới | số 1,93 mm trong lời là của đợt 12; không còn trượt |
| 5.7 hàm | **TRƯỢT (v5)** | khe 26,455; góc 23,258°; giãn 2,11× / 1,20× / 1,36×; lưỡi trong vùng chạm 1,900 (≤ 2) / 0,950 (≤ 1), ngoài vùng ≤ 0,00012 mm; `ham_xuyen_that` ĐỎ: jawForward 21 cặp / 0,352 mm (răng trên–lưỡi), jawLeft 4 cặp / 0,368 mm (da–răng trên), jawOpen 0, jawRight 0 | lời mới đưa "cặp khác vẫn đếm" ⇒ đợt 18 "ngoài lời" không còn đúng |
| 7.2 nướng | ĐẠT (v8) | 52/52; 3 trần 0,81 / 0,47 / 0,47 đúng và là thay đổi DUY NHẤT trong `san_mat.rs`; đo 0,800 / 0,460 / 0,458; mouthClose game/phim xuyên 0/0, lật 2/2, giãn 3,733/3,733; nướng 13,5 ms | dư trần ~0,010 (1 %) |
| 10.1 tổng kiểm | **TRƯỢT (v4)** | do_mat thoát 1, 1180 s: 28 mục 27 ĐẠT / 1 TRƯỢT (5.7 `ham_xuyen_that`) / 0 chưa chạy; TỒN ngoài lời 3 đỏ (như đợt 18); khop 42/42 xanh (1049 s; phoi_that 958,8 s); sinh phối hợp 29,3 s (máy bận); nướng 16,4 ms | theo quyết định điều phối: chỉ đạt khi dòng `ham_xuyen_that` xanh |

- **Lời tác giả được xác minh (bằng mã riêng `kiem_dot19a\b` + tests chép):** số `ham_xuyen_that` KHỚP TỪNG SỐ (54/21/0,352 jawForward; 9/4/0,368 jawLeft; 6/0 jawRight; 0 jawOpen ở 4 mức w); miễn: 71 tam giác nối (tự phân loại theo nhãn mảnh), 110/90/0,750 và 115/86/0,681; chỉ loại "trên–nối", không lọt lưỡi–nối/da–răng. Lưỡi 177 ca (20 mức + 60 ngẫu nhiên mỗi núm + 60 tổ hợp): trong vùng chạm 1,900 / 0,950, ngoài vùng ≤ 0,00012 (núm đơn). Tỉ lệ |dời y|/dời 0,800/0,460/0,458. **KHÁC lời:** (a) dựng vùng hàm 475 ms theo tác giả, nhưng đo 522–780 ms (release; lượt chung máy bận 3,8–4,1 s; cũ 127–169 ms) ⇒ hồi quy ×4–6; (b) "jawOpen 0 cặp" chỉ đúng ở w ∈ {0,25; 0,5; 0,75; 1}: lưới bước 0,0025 thấy răng dưới–răng trên 0,2–0,44 mm ở w ≤ 0,0475 (có sẵn từ trước A+B).
- **7 chỗ đổi tiêu chuẩn đối chiếu (diff với sao lưu trước A+B `tg_ham19\goc`, `tg_san19\goc`): ĐÚNG 7 chỗ, KHÔNG nới ngoài danh sách.** `luoi_that`, `ham_gian_that`, `ham_moi_that` giống bit; `ham_that.rs` đổi đúng chỗ 2, 5, 6, 7 (thêm `VUNG_CHAM_MM` 5,0, trần 2,0/1,0 mm, miễn trên–nối, in `DO ham_noi_mien_*`); `ham_thu.rs`/`ham_nhap.rs` chỗ 1, 4; `san_mat.rs` chỗ 3 (2 dòng). Xuong-mat (`bien_do.rs`...) và 6 crate mat khác giống bit đợt 18.
- **Phát hiện mới (đã ghi ở mục "ĐỂ TỐI ƯU SAU"):** răng dưới–răng trên cắt nhau ở w < 0,05 (jawOpen 0,442 mm có sẵn; Forward/Left/Right 0,47/0,51/0,39 mm ở w 0,025) mà lưới chấm 4 mức không thấy; hằng mm tuyệt đối không co theo đầu (đầu ×1,25: jawForward dưới–trên 0,501 mm, lưỡi ngoài vùng lệch 0,822 mm; ×0,8: 0,185 mm); tổ hợp nhiều núm hàm 86/300 ca > 0,1 mm (ngoài lời); lưỡi mềm khi há co cạnh tới 0,494× (0 lật, 0 xuyên có lưỡi; cũ cứng 36 ca tới 2,0 mm); mã chết `da_gan_rang_tren`/`R_DA_RANG` và `ham_luoi_lui.rs` mồ côi.
- Răng/lưỡi–da môi khi Close × jaw: 108 ca / 2,587 mm (y hệt đợt 18; chỉ ghi số, chưa vào lời).
- Chất lượng code hàm–lưỡi: file ≤ 209 dòng (test ≤ 286), hàm dài nhất 40, 0 unsafe/todo!/unwrap/expect ngoài test, 0 cảnh báo (nhóm A).
- **CÂU CẦN QUYẾT:** lời 5.7 "cặp khác (lưỡi–nối, da–răng…) vẫn đếm" có phải đòi 0 cặp không? Kiểm chấm CÓ ⇒ 5.7 và 10.1 TRƯỢT; nếu chỉ cần in số thì 5.7 chuyển ĐẠT và 10.1 theo dòng `ham_xuyen_that` (đã nêu quyết định điều phối: đỏ thì trượt).

### Đợt 18 (kiểm độc lập 2026-12-12; bản chép 10:23 `scratchpad\kiem_dot18\ws`; log `scratchpad\kiem_dot18\*.log`, lượt test chung `scratchpad\test_dot18`): 5.2, 5.6, 5.7, 6.3, 7.1, 7.2, 8.3 ĐẠT; 10.1 TRƯỢT; mục khác không hồi quy

- **Bảng tổng: 44 biên bản, 43 đạt, 1 trượt (MAT-10.1)** (đếm `ket_luan` cấp trên từng `MAT-*.toml`). Mục chấm lại (vòng mới): 5.2 (v3), 5.6 (v10), 5.7 (v4), 6.3 (v6), 7.1 (v3), 7.2 (v7), 8.3 (v4), 10.1 (v3); thêm dòng xác nhận: 0.0, 5.5, 6.1, 6.2, 7.3, 8.1, 8.4, 9.2, 99.1. Sao lưu trước đợt 18: `scratchpad\kiem_dot18\bak\`.

| Mục | Kết luận | Số chính | Ghi chú |
|---|---|---|---|
| 5.2 mí | ĐẠT (v3) | khe blink 0,040/0,140 mm (≤ 0,3); đỉnh sạch 0,210; lún thêm 0 (lưới) / ≤ 0,020 mm (ngẫu nhiên); da–da 0/252, 0/642 ca > 0,1; giãn nhắm × 8 hướng 1,965×, eyeBlink đơn 1,90×; lật ≤ 4 | 3 test ngoài lời đỏ có chủ ý; dựng mí 2,6–3,3 s (đợt 17: 1,1–1,4 s) |
| 5.6 môi | ĐẠT (v10) | khe Close 0,360 (chéo ≤ 0,474) ≤ 0,5; Press 0,289/0,260; 0 xuyên môi–môi trên lưới dày qua BoTron; C1 tại điểm kẹp | TỒN mới: Funnel × Close ngẫu nhiên 33/320 ca (cũ 9); răng/lưỡi–da 108 ca (cũ 62) |
| 5.7 hàm | ĐẠT (v4) | khe 26,455 mm; giãn jawOpen 2,114× (≤ 5×), L/R/F ≤ 1,353× (≤ 2×); cờ nháp A+B TẮT trùng bit đợt 17 | `ham_xuyen_that` vẫn đỏ, ngoài lời |
| 6.3 phối hợp | ĐẠT (v6) | 0 cặp > 0,1 mm ở mọi điểm; giãn lưới 3,733× (combo 0) / ≤ 1,970×; w < 0,125: 2,375–2,449× (núm đơn) ; 22 hình, sinh 13,5–14,2 s | sinh tác giả 14,5–25,2 s (cảnh báo 20 s) |
| 7.1 trộn | ĐẠT (v3) | 52/52 (nhỏ nhất 1,601 mm); mặt thật 0,227–0,265 ms; rig chuẩn 0,42–0,63 ms (≤ 1,5) | |
| 7.2 nướng | ĐẠT (v7) | 52/52; Close game jaw 1: 0,035 mm; nướng 13,7–15,5 ms | đường chéo game 0,637/0,894/0,637 mm TỒN |
| 8.3 viseme | ĐẠT (v4) | 0 lật; PP 0,289 mm | viseme không dùng Close |
| 10.1 tổng kiểm | TRƯỢT (v3) | do_mat 27 đạt / 1 trượt / 0 chưa chạy, 1175 s | còn đỏ `ham_xuyen_that` (5.7) |
| 8.4, 7.3, 6.1, 6.2, 5.5, 9.2, 0.0, 99.1 | ĐẠT, không hồi quy | 8.4: min 0,902, 24,50/s; 7.3: 0,0004 mm; 6.1: Smile 2,038; 9.2: p95 0,0518 ms; 0.0: 7 passed | |

- **Lời tác giả được xác minh (bằng mã riêng):** mí: da–da 0/252, đỉnh sạch 0,210, lún thêm 0, khe nhìn thẳng 0,04/0,14 (tác giả 0,04/0,16), khe khi liếc xuống/vào/ra ≤ 0,14 (tác giả ≤ 0,16), giãn 1,965×, eyeBlink 1,90×, lật 4, 230 hình, dựng 2,6–3,3 s. **KHÁC lời:** khe nhắm + nhìn LÊN 0,50–0,52 mm (> 0,3; ngoài lời, chỉ ghi). mouthClose phim đường chéo: 0,013–0,036 mm (đúng lời; 0,192 ở jaw 0,05); game đường chéo 0,637/0,894/0,637 (đúng lời). 6.3: 20/20, 22 hình; sinh 13,5–14,2 s ở máy tôi.
- **Hồi quy nhỏ:** dựng mí 1,1–1,4 s → 2,6–3,3 s (≈ 2,5×); hình sửa phối hợp thêm 1/3/7 tam giác lật ở combo 6/19/10 (ngoài lời); răng/lưỡi–da khi Close × jaw 62 → 108 ca.
- **Cờ nháp hàm–lưỡi A + B (`src\ham_nhap.rs`, feature `nhap_bat`, tham số `luoi_goc/ha_tach` trong `ham_kieu.rs`):** người dùng **ĐÃ DUYỆT ("Có, áp A + B") nhưng CHƯA áp — áp ở đợt 19**; đợt 18 chấm bản cờ TẮT. Xác minh: cờ tắt → mọi số hàm TRÙNG BIT đợt 17 (khe 26,4553; góc 23,2576°; giãn 2,1142×/1,3527×/1,1813×; `ham_xuyen` 178/1,9874, 1856/0,9336, 943/1,3184, 928/1,1588); `nhap_bat` không nằm trong `default`. Bảng số nháp (`scratchpad\tg_ham\nhap_do4.log`; TẮT → BẬT, cặp xuyên mới / sâu mm): jawOpen 167 / 1,99 → 0; jawForward 1268 / 0,93 → 106 / 0,60; jawLeft 716 / 1,32 → 110 / 0,94; jawRight 712 / 1,16 → 95 / 0,65. Đánh đổi (khi áp phải đổi tiêu chuẩn): lưỡi CỨNG (lệch cứng gốc/thân/đầu 21,3/19,0/8,2 mm ở jawOpen 1); trần |dời y|/dời ở jawForward 1,0: 0,80, jawLeft/Right 0,46 (tiêu chuẩn cũ 0,2 → ≥ 0,8/0,46); jawOpen + Close 1: 24 cặp / 0,306 mm; thêm 2 unit test cấu trúc. Cảnh báo dead code ở test mới: 7 (ham_chan_doan 2, ham_nhap_do 5: `moc`, `lech`, `tam_quay`, `ban_le_beyron`, `kc_yz` ở `tests/nap_ham`, `tests/do_ham`): `#[allow(dead_code)]` mới đặt cho `mod do_vung`, chưa cho `do_ham`/`nap_ham`.
- **3 test mí ngoài lời (`#[ignore = "TỒN ngoài lời 5.2"]`, ngưỡng không đổi, đỏ khi `--ignored`):** `mat_that::khe_nham_theo_nhin` ĐỎ 0,58 mm > 0,3 (mọi ca hỏng có nhìn lên); `mi_xuyen_that::mi_khong_xuyen_w_nho` ĐỎ lún thêm 0,0267/0,0346 mm > 1e-3; `mi_xuyen_that::mi_ngau_nhien_co_nghia` ĐỎ lún thêm 0,0425 mm > 1e-3 (da–da 0 ca, sạch 0,273). Phần theo lời 5.2 (lún thêm < 0,1; khe nhìn thẳng ≤ 0,3; 252 ca; đỉnh sạch ≥ 0,2) vẫn chạy thường và xanh.
- **TỒN (cập nhật sau đợt 18):**
  - **mouthClose game lệch đường chéo 0,64/0,89/0,64 mm** (jaw 0,25/0,5/0,75; ngưỡng 0,521); định dạng 52 hình tuyến tính không biểu diễn được; khớp lại 4 mức (`MUC_CLOSE_CHEO`, không dùng mặc định) → jaw 0,5 còn 0,567 mm và xuyên 31 cặp ở (1;1). Game jaw 0 + Close 1 mở miệng 31,7 mm (runtime phải ép jawOpen = 1). **CÂU HỎI NGƯỜI DÙNG: thêm hình sửa tổ hợp (jawOpen × mouthClose) cho `MatGame` không?**
  - **Funnel × Close (× jaw/Press)** xuyên môi–môi tăng sau đổi biến: 33/64 ca có Funnel (sâu 1,412 mm; cũ 9 ca, 0,946). Ngoài danh sách chấm 5.6.
  - **Răng/lưỡi xuyên da môi** theo hàm (jawL/R/F 0,69–1,79 mm) + theo Close × jaw (108 ca, sâu 2,587 mm); `ham_xuyen_that` (răng–răng/lưỡi–răng; do_mat thoát 1) → đợt 19 áp hàm–lưỡi A + B.
  - **Giãn núm đơn > 2×** (thừa hưởng vào combo 10/19 ở w < 0,125): MouthUpperUp/LowerDown 2,441×, MouthRollUpper 2,375×, RollLower 2,072×. eyeBlink 2,98× → 1,90× (HẾT). Chờ điều phối xác nhận cách đọc.
  - **Dựng mí 2,6–3,3 s** (230 hình; đợt 17: 1,1–1,4 s); khe blink + nhìn lên 0,50–0,52 mm (x1,25: 0,96); tổ hợp mí vô nghĩa da–da 35/2358 ca sâu 0,444; Roll gập cục bộ; Roll × jawOpen; lệch gương Shrug 0,02–0,03 mm; `phoi_o.rs`, `mi_len/mi_gian/mi_cat/mi_kin` nạp bằng `#[path]` (khai trong lib.rs cho đồng nhất).
- **ĐỀ XUẤT tách cổng nặng:** `phoi_that` 890,8 s; cổng 10.1 (`do_mat --chay-test`) 1175 s (đợt 17: 1031 s); lượt test 8 crate ~44 phút. Đề nghị: (1) chạy riêng cổng 10.1 và `phoi_that` (đặt `#[ignore]` + cờ `--bat` / một cổng riêng "nặng" trong `mat.toml`); (2) sửa lệnh cổng MAT-10.1 thêm `--bat ham,phoi_hop`; (3) chung target + song song các cổng nhẹ. (Chưa tự tách.)
- **3 ảnh mặt cười cho KIEM-3.1 (miền Xuất): chưa có, cần sinh.** Tìm trong `xuong\kiem\anh_moi\` và `xuong\kiem\anh_chuan\xem\`: chỉ có `xem_5_4_mat.png` / `xem_5\mat.png` (nhãn cầu), `khoe_dong\lat_khoe.png` (lát cắt môi) và `xem_*` người/giả; không có ảnh mặt Smile (mouthSmileLeft/Right) nào.
- Kiểm chất lượng code file mới/sửa: file ≤ 300 dòng (lớn nhất `mi_tiep_ho` 259, `mi_truoc` 247, `tron_bo` 247, `cong_mat_test` 260), hàm lớn nhất `mi_cat::cat_cap_nhanh` 77 (≤ 100), 0 unsafe/todo!/unwrap/expect ở mã sản xuất, `lib.rs` chỉ mod + pub use, không chỉ số đỉnh/hằng riêng nhân vật. Việc lệch phong cách: `#[path]` cho 4 file mí; 7 cảnh báo dead code ở test nháp.
- Ghi chú vận hành: giữa đợt 18 app khởi động lại; `d_phoi.log` bị cắt dở, đã chạy lại thành `d_phoi2.log`. `do_mat` do lượt test chạy xong (1175 s).

### Đợt 17 (kiểm độc lập 2026-12-12; bản chép 06:16 `scratchpad\kiem_dot17\ws`; log `scratchpad\kiem_dot17\*.log`): 0.0, 5.2, 6.1, 6.2, 6.3, 7.1, 7.2 ĐẠT; 10.1 TRƯỢT; 5.5, 5.6, 5.7, 7.3, 8.x, 9.2, 99.1 không hồi quy

- **Bảng tổng: 44 biên bản, 43 đạt, 1 trượt (MAT-10.1).** Đợt 16 là 43 biên bản (39 đạt, 4 trượt: 5.2, 6.1, 6.3, 10.1); nay 5.2, 6.1, 6.3 đạt, thêm MAT-0.0 đạt; 6.2, 7.1, 7.2 chấm lại, vẫn đạt.
- **MAT-0.0 ĐẠT:** pytest 7 passed (không skip), đúng lệnh cổng.
- **MAT-5.2 ĐẠT (vòng 2):** mã riêng `kiem_dot17\b`: khe blink 0,140 / 0,240 mm (<= 0,3), đỉnh sạch nhỏ nhất 0,210 mm (>= 0,2), 0 đỉnh tồn lún thêm ở lưới 255 tư thế; da–da 0/252 ca > 0,1 mm (đợt 16: 29 ca); x0,8/x1,25 đạt. Mẫu ngẫu nhiên (1500+6000+6000/bên; tổ hợp CÓ NGHĨA và VÔ NGHĨA tách riêng, w trung gian): có nghĩa: sạch >= 0,262, lún thêm tối đa 0,038 mm (<< 0,1 của lời; 2 đỉnh/bên đã ghi tồn), da–da 2/2604 ca, sâu 0,266 <= 0,285 đã ghi tồn; vô nghĩa: sạch 0,181, da–da 0,292 (ngoài tập có nghĩa, chỉ ghi). Đối xứng 0,0002 mm, không chỉ số đỉnh riêng nhân vật. Test `nham_tren_dau_gia` sửa KHÔNG phải nới (cặp cũ không phải ảnh gương, lệch 6,4e-5; cặp gương thật 0, toàn đầu giả 8,3e-9; ngưỡng 1e-5). Dựng mí 1,1–1,4 s (181 ms trước), 238 hình sửa: lời không có trần thời gian dựng; trộn vẫn 0,16–0,23 ms. Ngoài lời: khe blink khi nhắm + nhìn xuống/vào tăng 0,00–0,06 -> 0,46–0,86 mm.
- **MAT-6.1 ĐẠT (vòng 4) / 6.2 ĐẠT (vòng 2):** 24/24; Smile max da 3,149 -> 2,038; RMS lớn nhất 0,709; răng cứng 0,000; 1,75 s. Hàm `diem` chỉ chọn nghiệm; phép đo của test độc lập với bộ giải; ngưỡng test không đổi; maxMọi (đỉnh không chỉnh được) giống hệt đợt 16 (9,134 Smile). Đánh đổi thật: Smile RMS 0,540 -> 0,683, rò 1,32 -> 1,88 mm (lời không có ngưỡng rò). 6.2: max 0,0103 mm, khe 0,000. NenGo: đường L3 mọi núm = 0 lệch lưới đã gỡ 3,7e-9 m.
- **MAT-6.3 ĐẠT (vòng 5):** bộ đếm riêng, lưới (MOC ∪ {1/16,1/8,3/16,5/16,5/8,15/16})² + 48 ngẫu nhiên/combo + điểm w < 0,125: 0 cặp > 0,1 mm ở mọi điểm, 0 điểm tệ hơn; combo 0 và 18 0 cặp; núm đơn đổi 0,000000000 mm; tất định; khe Close 0,360. Giãn <= ngưỡng ở mọi điểm a, b >= 0,125 (1,991x / 3,733x). Ở w < 0,125 combo 4, 6, 10, 14, 19 có 2,08–2,69x (> 2x) NHƯNG bằng giãn núm đơn trội (tỉ số 1,000; 1,007 ở combo 19) -> không do hình sửa phối hợp; không lời nào đặt trần cho núm đơn -> ghi tồn, xin điều phối xác nhận. Sinh 16,7–18,4 s (do_mat 24,7 s lúc máy bận: cảnh báo > 20 s, không loại). 43 hình. `phoi_o.rs` nạp bằng `#[path]` trong `phoi_do.rs`: nên khai báo trong lib.rs.
- **MAT-7.1 ĐẠT (vòng 2):** 52/52; mặt thật 0,157 ms trung vị (307 hình sửa: mí 238; phần vượt 60 báo riêng), 52 núm dày 0,185 ms; rig chuẩn 0,418 (máy rảnh) – 0,525 ms. **MAT-7.2 ĐẠT (vòng 6):** 52/52; Close 0,035 mm; nướng 9–15 ms; bảng khe Close theo mức hàm chỉ in: đường chéo lệch 0,64/0,89/0,64/0,03 mm so ngưỡng 0,521 -> TỒN có kế hoạch (điều phối 2026-12-12: Close theo ARKit, Close <= jaw, khép hẳn khi Close = jaw; rig phim hiện Close = 1 khép ở mọi jaw sẽ đổi; chấm 7.2 theo lời hiện tại; sau khi đổi phải chấm lại 5.6, 6.3, 7.2, 8.3).
- **MAT-5.7 vẫn ĐẠT; `ham_xuyen_that` = tồn NGOÀI phạm vi lời 5.7** (lời chỉ đòi môi–môi do hàm; ngưỡng chung chỉ đếm da ngoài; test dựng VungHam một mình): cấu hình app 0 cặp môi–môi (jawOpen 7220 mức, jawL/R/F 400 mức, Close x jaw x Press 13 664 ca). PHÁT HIỆN MỚI (cũng có ở đợt 16): răng/lưỡi xuyên da MÔI khi hàm lệch (VungHam + VungMoi): jawLeft 18 cặp / 1,08 mm, jawRight 17 / 0,69, jawForward 91 / 1,79, jawOpen + Close 32 / 1,80; jawOpen một mình 0. Câu cho điều phối: "hàm–môi" của 5.7 có gồm răng/lưỡi–môi không (nếu có thì 5.7 TRƯỢT).
- **MAT-10.1 TRƯỢT (vòng 2):** bảng đủ số (52 núm, biên độ mm 52 núm, đối xứng, xuyên 0, L3, ms), 0 chưa chạy, đã ghi `04_mat.md` mục 9; còn 1 dòng TRƯỢT (5.7/ham_xuyen_that) -> thoát 1; cổng `mat.toml` thiếu `--bat ham,phoi_hop`. Thời gian: do_mat 1031 s; phoi_that 12–16 phút (chậm nhất); cổng > 30 phút vì 44 cổng nối tiếp chạy trùng test; đề xuất: chạy riêng cổng 10.1, song song/chung target, tách lưới dày của phoi_that (chi tiết MAT-10.1.toml).
- **Không hồi quy:** 5.5 (lúm 4,100), 5.6 (Close 0,360, Press 0,289/0,260, Roll 68,7/71,1 %), 5.8, 7.3 (0,000 mm), 8.1–8.4 (âm 40 ms min 0,902, ngưỡng 0,70; đạo hàm 24,50), 9.2 (p95 0,0333 ms), 99.1 (44 cổng = 44 mục, env đủ).
- **TỒN (cập nhật):** `ham_xuyen_that` + răng/lưỡi–môi theo hàm (ở trên); Roll gập cục bộ (lat_moi_that 14/4 tam giác); **Roll × jawOpen** (Funnel × Roll ở jawOpen >= 0,3: có cặp, chỉ in); **mouthClose đường chéo** + đổi định nghĩa Close sắp làm; **thời gian dựng mí** 1,1–2,6 s (181 ms trước) và 238 hình sửa; **giãn núm đơn > 2x** (eyeBlink 2,98x, UpperUp/LowerDown 2,44x, RollUpper 2,38x, RollLower 2,07x); **lót mí khuất:** 583 tam giác lót + 163 đỉnh/bên lún sẵn trong nhãn cầu, cặp da–da qua tam giác lót (25 ca, 0,417 mm) bị bỏ theo lời; khe blink nhìn xuống/vào 0,46–0,86 mm; lệch gương Shrug 0,02–0,03 mm.
- Sao lưu trước đợt 17: `scratchpad\kiem_dot17\bak\` (mọi `MAT-*.toml`, `mat.md`, `04_mat.md`, `handoff.bak`).

### Đợt 16 (kiểm độc lập 2026-12-12; bản chép 00:27 `scratchpad\kiem_dot16\ws`; log `scratchpad\kiem_dot16\*.log`): 7.2, 8.3 ĐẠT; 6.3 TRƯỢT (điểm ngoài lưới); 5.5, 5.6, 5.7 vẫn ĐẠT

- **MAT-7.2 ĐẠT (vòng 5):** `nuong_that` 52/52 (sàn + hướng + kiểm); mã riêng `kiem16_nuong.rs`: mouthClose phim = game 12,799 mm, |khe còn − nghỉ| 0,035 ≤ 0,521 (hai chiều; đợt 15 2,336; gốc: bỏ hình `jawOpen_mouthClose`), mouthDimple L/R 3,396 ≥ 3,126, Press 1,271 ≥ 1,042, Roll 68,66 / 71,06 % (BoDo), kiểm hình học 52/52 bằng bộ đếm riêng, game vs phim w = 1 0/40 > 0,05 mm, nướng 9–11 ms. Số tác giả khớp. Ghi: Close game chỉ đúng ở jawOpen = 1.
- **MAT-8.3 ĐẠT (vòng 3):** `kiem16_viseme.rs`: 15 viseme × 21 mức = 315 ca 0 lật hơn jawOpen cùng mức; lật tuyệt đối 0/15 ("oh" hết lật); PP khe 0,289 mm theo cả bộ khe riêng (mọi cột) lẫn luật bỏ cột; P/B/M → PP; jaw ≤ 0,2 (không cộng hai lần); 1 phút thoại 0,247 ms.
- **MAT-6.3 TRƯỢT (vòng 4):** lưới MOC² đạt 20/20 (0 cặp > 0,1 mm, giãn ≤ ngưỡng từng combo, khe 0,360, núm đơn đổi 0,000000 mm, 37 hình, tất định, gương 1↔2 và 5↔7 giống hệt). Điểm NGOÀI lưới (0,125…0,875, 64 điểm/combo): giãn > 2× ở combo 4 (2,451), 6 (2,450), 10 (2,035), 14 (2,896), 19 (2,373); combo 6 còn 1 cặp 0,167 mm, combo 14 còn 3 cặp 0,158 mm. Luật nhận mới KHÔNG làm tệ điểm MOC² nào, nhưng cho tệ thêm ≤ 0,024 mm ở 5 điểm ngoài lưới vốn đã > 0,1 mm (do chính eyeBlinkRight 0,141 mm). Sinh 20,1 / 18,8 s (cảnh báo biên 20 s), trộn 0,041 ms (8 vùng) / 0,204 ms (mặt thật). Câu hỏi điều phối: lưới chấm chỉ MOC² (→ ĐẠT) hay cả điểm ngoài mốc.
- **5.5, 5.6, 5.7 không hồi quy:** lúm 3,978 mm (pháp tuyến thô), puff 7,000, môi đứng yên 0,0000; 5.6: 0 xuyên tuyệt đối ở mọi lưới (núm đơn, Close × jaw 13 664 ca, Press × jaw), khe Close 0,360 / Press 0,289–0,260, Funnel 40,9 mm² rộng/cao 1,29, Funnel × Pucker 0, Roll 70,2/64,1 %; 5.7: 0 xuyên, giãn jawOpen 2,114× (≤ 5×), + Close 3,733×, jawL/R 1,353×, jawF 1,181×, C1 ≤ 2,43. Roll gập cục bộ 14/4 tam giác ở w cao: lời 5.6 không cấm → nên sửa, không chặn.
- **Chất lượng file đã sửa:** phoi_sinh 135, phoi_kieu 91, phoi_hop 102, bien_do 181, ma 172, moi_truong 105 dòng; hàm dài nhất 52; 0 unwrap/expect ngoài test.

### Đợt 15 (kiểm độc lập 2026-12-11; bản chép 23:05 `scratchpad\kiem_dot15\ws`; log `scratchpad\kiem_dot15\*.log`): 5.5, 5.6, 5.7 ĐẠT; 7.2 TRƯỢT; 6.3, 8.3 TRƯỢT (số lượt test)

- **Gỡ cài (bộ đếm riêng `cap_cat`):** cặp cắt vùng môi 143 → 0 (có nhãn 133 → 0; > 0,1 mm: 78 → 0; sâu 0,524 → 0); dời max 0,489 mm, p95 0,378; 328 đỉnh; ngoài vùng môi 0; đối xứng 0,0; lật 0 (pháp tuyến xoay tối đa 34°); răng/lưỡi 0 → 0; gọi lần hai delta 0; luật chung (không tên/chỉ số).
- **MAT-5.6 ĐẠT (vòng 9):** mọi lưới quét tuyệt đối 0 cặp (26 núm × 21 w; 14 núm × 200 w nhỏ; Close × jaw 13 664 ca; Press × jaw; Press × Close). Khe Close=1 0,316–0,360 (nội suy mặt 0,492: sát); Press L 0,289 / R 0,260 (mặt 0,246/0,194); Roll 70,2 / 64,1 %; Funnel 40,9 mm²; Pucker 7,36. Tổ hợp ngẫu nhiên chỉ in: ALL14 w=1 116 cặp (1,515 mm).
- **MAT-5.7 ĐẠT (vòng 3):** xuyên jawOpen/Left/Right/Forward 0; khe răng cửa 26,64/26,26/25,16; Beyron 0,95; giãn jawOpen 2,114× (3 cạnh ở khoé, ≤ 5×), + Close 1 3,73×, jawL/R 1,353×, jawF 1,181× (≤ 2×); C1: lân cận ≤ 1,88 (ngưỡng 3), đổi bước J(h/4)/J(h) 0,29–0,32. Ép dẹt khoé ghi số/ảnh (`anh_moi\khoe_dong\lat_khoe.png`, `anh_moi\go_cai\lat_cat.png`).
- **MAT-5.5 ĐẠT (vòng 4):** lúm 3,396 mm (pháp tuyến đỉnh thô, hai má), puff 7,000, môi đứng yên (< 8 mm: 0,0000), xuyên mới 0.
- **MAT-7.2 TRƯỢT (vòng 4):** 49/52; mouthClose bản nướng lệch khe 2,336 > 0,521 (rig phim 0,035 mm), mouthDimple L/R 2,899 < 3,13 (biên độ lúm 5,2 → 3,5 mm). **MAT-6.3 TRƯỢT:** 19/20 (combo 6: 13 cặp, giãn 4,22×). **MAT-8.3 TRƯỢT:** viseme "oh" lật 1 (số lượt test, chưa kiểm độc lập).
- **Sửa gom đề nghị:** (1) hằng số test 2× → 5× cho ca há hàm + lời 04_mat.md; (2) nướng lại mouthClose (nền jawOpen); (3) lúm: tăng biên độ dời khoé ≥ 3,82 mm hoặc hạ sàn 7.2; (4) hình sửa cho combo 6 (6.3); (5) viseme "oh"; (6) cảnh báo biên dịch trong test mat-vung (≈ 35); (7) `ham_xuyen_that` răng–răng tồn.

### Phát hiện 2026-12-11 (chưa kiểm độc lập): cheekPuff của vùng má (MAT-5.5) hóp vào thay vì phồng

cheekPuff của vùng má (MAT-5.5) HÓP vào thay vì phồng (dời theo pháp tuyến −3,02 mm, thể tích −4976 mm³) do `vung_truong::truong` kiểu Phong chọn chiều theo tâm MỌI đỉnh da (lưới cả người → tâm ở bụng); kiểm 5.5 cũ không bắt được vì phép đo `vung_that` dùng cùng tâm sai (ra +7,00 'đạt'). Đã sửa ở `ma.rs::huong_ra` (+3,02 mm, +4976 mm³) và sửa phép đo; biên bản MAT-5.5 sẽ được chấm lại ở đợt 12. Phép đo khe blink của bộ sàn đổi sang chiều cao (blink 0,146/0,000 mm); mí không có lỗi mới.

### Cập nhật điều phối (2026-12-10) (đã quyết, xem khối trên)

- **MAT-5.2:** điều phối sẽ hỏi người dùng buổi sáng 2026-12-11; không thêm vòng; mục phụ thuộc làm tiếp trên code hiện có.
- **MAT-6.2 (câu chờ quyết mới):** có đòi sai số ở w trung gian 0,25 / 0,5 / 0,75 so L3 nội suy tuyến tính không — hiện blink max 0,754 / 0,986 / 0,724, RMS 0,216 / 0,289 / 0,214 mm, vượt ngưỡng 0,8 / 0,2; lời tiêu chuẩn hiện chỉ nói ở w=1.

### MAT-6.3 hình sửa phối hợp: kiểm độc lập TRƯỢT (2026-12-11; `MAT-6.3.toml`: `ket_luan = "truot"`, `chat_luong = "dat"`) (đã quyết, xem khối trên)

Mã đo riêng (bản chép, `scratchpad\kiem_dot8\ws\crates\xuong-mat-khop\tests\kiem8.rs`; bộ đếm cặp cắt tự viết: đoạn–tam giác f64, băm lưới, không dùng `phoi_do`/`do_vung`) TÁI LẬP ĐÚNG mọi số tác giả. **Số thật cho ba câu cách chấm** (mục "MAT-6.3 — ba câu về cách chấm" bên dưới):
- **Cách (i) tuyệt đối: không đạt được.** Lưới nghỉ đã có 583 cặp cắt (cả 583 là tam giác không khuất; 141 quanh miệng, 0 quanh mắt, 442 chỗ khác); mọi combo còn ≥ 442 cặp. Đọc đúng lời hiện tại = TRƯỢT 20/20. (Câu cũ ghi "~137 cặp ở môi" là số cũ; số đúng là 583 toàn mặt.)
- **Cách (ii) cặp THÊM so lưới nghỉ, sâu > 0,1 mm, bỏ lót khuất: 18/20 đạt**, giãn ≤ 1,90×. Còn 2/20 trượt: combo 0 há + ngậm môi 47 cặp thêm / 23 sâu > 0,1 / 0,552 mm, giãn 1,92×, khe 0,477 (sát ngưỡng 0,5; chưa sửa: 0 cặp, giãn 3,63×, khe 0,487); combo 18 hàm + môi trái 50 / 34 / 0,640 mm, giãn 2,38× (chưa sửa 195 / 149 / 0,863; giãn 5,81×).
- **Cách "giãn ≤ 2×":** đo trên mọi cạnh tam giác da (77 732 cạnh; chỉ cạnh nhìn thấy 76 890 cho cùng max); tác giả định nghĩa "da ngoài" = tam giác nhóm da có cả 3 đỉnh thuộc mảnh da (51 806 / 71 980 tam giác; không loại quá tay). Giãn do jawOpen MỘT MÌNH đã 19,53× ở khe môi (lỗi vùng hàm/môi); hình sửa phối hợp chỉ dọn khi mọi núm combo ở mốc.
- **Câu mới: combo 0 / 18 ghi tồn hay sửa ở tầng vùng?** Cả hai hỏng ở tầng vùng, không phải hình sửa: jawOpen một mình giãn 19,5×; jawLeft một mình đã 148 cặp thêm > 0,1 mm. Combo 0: hình sửa đổi giãn 3,63× thành 1,92× nhưng đẻ 23 cặp xuyên; khe 0,477 không bền theo cỡ đầu (×0,8: 1,063; ×1,25: 0,625). Đề nghị: sửa ở vùng hàm/môi (đường gãy theo mốc như Close 5.6) hoặc ghi tồn kèm số; chờ điều phối.
- Ngoài tiêu chí: một núm bật → hình sửa đổi 0,000 mm (đúng). Hệ số trung gian 0,5 / 0,5: giãn 5,85× (combo há; không sửa 10,23×), khe combo 0 10,9 mm, hình sửa không đẻ cặp > 0,1 mm mới. Tất định (hash 68919088c9c9cba1 hai tiến trình). Co giãn ×0,8 / ×1,25: vẫn 2/20 trượt theo (ii), combo 0 khe vượt 0,5. Sinh 12 hình sửa 13,3–13,9 s: `04_mat.md` không có ngân sách cho MAT-6.3 (chỉ 6.1 ≤ 10 s, 7.1 ≤ 1,5 ms/khung).
- Chờ quyết: (1) chấm (i) / (ii) / (iii: chỉ vùng chạm tới); (2) combo 0 và 18 ghi tồn hay sửa ở vùng; (3) giãn ≤ 2× chỉ ở w = 1 hay cả trung gian; (4) có ngân sách thời gian cho sinh hình sửa không.

### MAT-5.6 vòng 7: kiểm độc lập TRƯỢT ở một điểm hẹp (Close trung gian × jawOpen nhỏ); điểm vòng 6 ĐÃ SỬA (2026-12-11; `MAT-5.6.toml`, vòng 7 ở đầu, vòng 6 ở `[vong_6]`) (đã quyết, xem khối trên)

Tự đo lại bằng mã riêng (bản chép crate chép đầu đợt 9; `kiem_dot9\d\src\kt56e.rs`, sửa từ mã vòng 6): quét jawOpen bước 0,025 (không trùng lưới k/8 của tác giả) + 12 giá trị trong (0; 0,06) + Close trung gian 0,25/0,5/0,75 + Press + Close + jaw + băm 14 núm. `moi_that` 6/6.
- **Đã sửa đúng:** Close = 1 ở mọi jawOpen: 0 cặp xuyên mới (41 + 12 giá trị jaw); khe 0,491–0,493 mm với jawOpen ≥ 0,05 (0,504 ở 0,049); từ jaw 0 đến 0,05 khe giảm liên tục 1,108 → 0,49 (K kích min(jaw/0,05; 1) × Close). Press 0,230 / 0,292 (tái lập); 14 núm không phụ thuộc hàm: băm bit giống hệt vòng 6 (28/28, đổi 0 mm; Roll do đó giữ 66,86 / 60,42 %, không đo lại). 26 hình sửa.
- **Câu "Close=1 khi jawOpen=0 khe 1,108 mm":** lời MAT-5.6 ('Close ≤ 0,5 mm giữ') không ghi điều kiện jawOpen. 'Giữ' trỏ về tiêu chí các vòng trước, luôn đo ở jawOpen = 1 + Close = 1; MAT-6.3 ghi 'jawOpen=1+mouthClose=1'; `04_mat.md` ghi mouthClose = hình sửa phối hợp với jawOpen. Ở jaw 0, 1,108 mm là khe của lưới nghỉ (Close không có việc phải làm). Theo lời: khe Close ĐẠT (0,493 ≤ 0,5 ở jaw ≥ 0,05). Nếu hiểu 'mọi jawOpen kể cả 0' thì không đạt được mà Close một mình vẫn không dời gì. Cần điều phối chốt điều kiện.
- **Điểm trượt mới (soi theo yêu cầu):** Close 0,25 / 0,5 / 0,75 × jawOpen 0,025–0,1: 7/164 ca của lưới quét có 12–50 cặp xuyên MỚI > 0,1 mm, sâu 0,27–0,44 mm (Close 0,75 × jaw 0,025: 78 cặp / 50 > 0,1 / 0,440). jawOpen một mình ≤ 0,03 cũng đẻ cặp (jaw 0,01: 80 cặp, 0,491 mm; vùng hàm 5.7) nhưng ở jaw 0,05–0,1 jaw một mình sạch, chính Close 0,5–0,75 gây 12–31 cặp. Cùng loại với điểm đã chặn ở vòng 6. Chốt: nếu chỉ chấm trên lưới mốc {0,25; 0,5; 0,75; 1} từng núm (cách của test tác giả) thì vòng 7 ĐẠT; ở mọi w thì TRƯỢT.
- Câu chờ quyết: (1) điều kiện jawOpen của khe Close ≤ 0,5 (đề nghị: jaw ≥ 0,05 với Close = 1); (2) '0 xuyên mới' chấm trên lưới mốc hay ở mọi w.
- **Vòng sửa thứ 3 của tác giả (2026-12-11), SỐ CỦA TÁC GIẢ, CHƯA KIỂM ĐỘC LẬP (biên bản `MAT-5.6.toml` giữ nguyên vòng 7 = trượt):** không đổi `src`. Chẩn đoán: cặp xuyên ở Close lẻ × jaw nhỏ KHÔNG do Close tự thêm mà là cặp của khe môi nhỏ: lưới nghỉ có sẵn 137 cặp môi cài nhau (sâu 0,524 mm); hễ hai môi hé < ~0,85 mm thì các cặp đó trượt sang tam giác bên cạnh thành cặp 'mới'. jawOpen MỘT MÌNH: 0,005 → 59 cặp / 0,41 mm; 0,01 → 81 / 0,49; 0,02 → 54 / 0,33; 0,025 → 45 / 0,27; 0,03 → 21 / 0,06; ≥ 0,035 → 0. Ô hỏng của Close nằm đúng nơi (1 − Close) × jawOpen ≲ 0,031. Khi gộp các cặp của 'jaw một mình khe nhỏ' vào mốc so, mọi ô Close × jaw ≤ 0,018 mm (đạt). Đổi hàm kích chỉ dời vùng hỏng, không xoá. Sửa tận gốc = sửa chỗ cài răng lược của lưới nghỉ (miền NGUON) hoặc thêm hình sửa cho jawOpen khe nhỏ (vùng hàm, vượt hạn số hình sửa). Test: `moi_that` 7 passed, 1 ignored (`quet_luoi_dong` đỏ đã biết), `quet_luoi_dong_tru_khe_ham` passed.
  - **CHỜ QUYẾT:** (A) chấm '0 xuyên mới' so với mốc = lưới nghỉ + jaw một mình khe nhỏ (khi đó MAT-5.6 đạt; đề nghị của miền Mặt); (B) chỉ chấm trên lưới mốc hệ số {0,25; 0,5; 0,75; 1} từng núm (đạt); (C) đòi mọi w tuyệt đối → phải sửa lưới nghỉ/vùng hàm.

### MAT-5.6 vòng 6: kiểm độc lập TRƯỢT chỉ vì Close ở jawOpen KHÔNG trùng mốc (2026-12-11; `MAT-5.6.toml`, vòng 6 ở đầu)

Vùng môi nay dùng trường hàm THẬT (`moi_dong_moc.rs`: Close = đường gãy 4 mốc jawOpen 0,25 / 0,5 / 0,75 / 1). Đo lại độc lập (bản chép, mã `kiem_dot8\d\src\kt56d.rs`): TÁI LẬP mọi số tác giả: Close jaw1 0,492; Press 0,230 / 0,292; Roll 66,86 / 60,42 %; 0 cặp ở 178/180 ca (kể cả jaw 0,25/0,5/0,75 + Close); ALL14 w = 1 giới hạn đã biết; 14 núm môi không phụ thuộc hàm: băm bit giống hệt bản cũ (đổi 0 mm); trộn 0,348 ms/khung. **Điểm trượt (soi riêng):** Close = 1 ở jawOpen giữa hai mốc (0,3 / 0,4 / 0,6 / 0,9 …) cho 14–15 cặp xuyên mới sâu tới 0,43 mm (> 0,1) và khe 0,51–0,52 mm; ở jaw 0,05–0,2 (trước mốc đầu) 10–19 cặp tới 0,43 mm, khe 1,0–0,63 mm. Gốc: nội suy thẳng giữa mốc trên cung hàm. Đạt lại nếu thêm mốc/nội suy theo cung rồi đo ở jaw lẻ. Khe Close 0,492 không bền cỡ đầu (×0,8: 1,044; ×1,25: 0,615). Câu chờ quyết: Close ở jaw trung gian có thuộc "0 xuyên mới" không (nếu chỉ chấm ở mốc thì đạt).

### MAT-7.1 trộn toàn mặt: kiểm độc lập ĐẠT (2026-12-11; `MAT-7.1.toml`: `ket_luan = "dat"`, `chat_luong = "dat"`); cách chấm dùng tạm, chờ điều phối xác nhận (đã quyết, xem khối trên)

Mã đo riêng (bản chép đợt 9; `kiem_dot9\ws\crates\xuong-mat-khop\tests\kiem9.rs`: LBS + hình sửa tham chiếu f64 tự viết, bộ đếm cấp phát, rig xấu nhất). TÁI LẬP mọi số tác giả.
- **Độ đúng:** lệch BoTron so tham chiếu f64 độc lập tối đa 8,7e-4 mm trên 250 bộ w (kể cả w ngoài [0,1] và hình sửa có núm lặp); bỏ qua xương đơn vị chỉ khi t = 0 và R·S − I = 0 đúng bit nên không làm sai (có/không bỏ qua: lệch 0,000 mm). Tất định (hash e071d4f6e721c09b, hai tiến trình).
- **Lái được 52/52:** theo đề nghị (Close và tongueOut so với dáng jawOpen = 1): 52/52, nhỏ nhất mouthPressLeft 1,271 mm. So với lưới nghỉ: 50/52 (Close và tongueOut một mình dời 0,000 mm, bị chặn theo hàm). Không núm nào bị lái hai lần: bỏ nguồn L3 thì 300 w (4 núm Smile/Frown = 0) lệch 0,000 đúng bit; 48 núm w = 1 riêng lẻ không khác. Smile/Frown so L3: 0,0154 / 0,0069 mm.
- **Tốc độ (1 luồng, release, trung vị):** mặt thật (36 030 đỉnh, 298 xương, 64 hình sửa) 0,14–0,18 ms (tắt bỏ-qua xương: 1,02–1,06; lạnh 0,22); rig cỡ chuẩn (b) (15 751 đỉnh, 170 xương × 8, 60 hình sửa; cả 170 xương động, cả 60 hình sửa kích) 0,40–0,45 ms. Ca xấu nhất tôi dựng (60 hình sửa phủ 100 % đỉnh) 2,5 ms; phủ 50 %: 1,4; 20 %: 0,77 (lời không chặn độ phủ; mặt thật ~1,6 %/hình). 32 cấp phát/khung, toàn bộ trong `VungMat::lai` (BoTron 0; vùng Lưỡi 0). Mặt thật vượt cả ba cỡ của lời (36 030 đỉnh / 298 xương / 64 hình sửa) mà vẫn đạt. w = NaN trả Ok với đỉnh NaN (không panic).
- **Cách chấm đề nghị (chờ điều phối xác nhận):** (1) 'lái được' = dời max ≥ 1 mm ở w = 1; mouthClose và tongueOut so với dáng jawOpen = 1. (2) '≤ 1,5 ms' chấm cả mặt thật và rig cỡ chuẩn, mỗi cái ≤ 1,5 ms.
- **Đã tự quyết (kỹ thuật):** (a) 4 núm Smile/Frown chưa vùng nào dựng, nên bộ trộn nhận thêm nguồn L3 (xương 4.3 + trọng số 4.4 + khớp 6.1 + hình sửa 6.2) làm vùng thứ 9, chỉ lái 4 núm đó. (b) **`MatGhep::dang_vao` giữ cách trộn cũ để số MAT-6.3 không đổi; có thêm `dang_vao_bo_tron`; bộ sinh hình 6.3 nhạy sai số làm tròn — nên sửa cùng lúc xử lý combo 0/18.** Người kiểm TÁI LẬP phát hiện của tác giả: đổi `dang_vao` sang BoTron (lệch ~5e-7 m) thì combo 18 từ 50 → 85 cặp thêm (34 → 62 > 0,1 mm), giãn 2,38 → 3,15×; combo 0 từ 33 → 42 cặp. Lưu ý: số combo 0 của MAT-6.3 đã đổi so biên bản vì vùng môi vòng 7 (Close mới): hiện 33 cặp / 17 > 0,1 / 0,326 mm / giãn 1,88 / khe 0,463 (biên bản 6.3: 47 / 23 / 0,552 / 1,92 / 0,477); combo 18 không đổi. 6.3 vẫn trượt 2/20 theo cách (ii).

### Đợt 11: MAT-7.2 TRƯỢT, MAT-8.1 ĐẠT (cách dùng tạm), MAT-9.2 TRƯỢT (kiểm độc lập 2026-12-11; bản chép crate 02:31; mã đo `scratchpad\kiem_dot11\ws\crates\...\tests\kiem11_*.rs`) (đã quyết, xem khối trên)

- **MAT-7.2 (chờ quyết):** (1) biên độ ≥ Python: đổi cách chấm sang phép đo `bien_do.rs` từng núm, hay giao vùng nâng 16 núm (eyeBlink, eyeSquint, eyeWide, mouthPucker, LowerDown, UpperUp, browDown, browInnerUp, cheekSquint; không thước đo nào trong 7 thước cứu được, 11/37 nếu đủ 7 thước); (2) quy ước ARKit cho mouthClose/tongueOut (nền jawOpen=1; một mình trượt 25,7/60,0 mm); (3) có cần xương lưỡi thật không (tongueOut một mình đẩy lưỡi 60 mm khi hàm đóng, trái MAT-5.8); (4) bản game tuyến tính lệch phim ở w < 1 và tổ hợp (combo 6.3 tới 18,9 mm): có đòi khớp không. Phép "0,00012 mm" là vòng tròn ở w=1 (nút gạt định nghĩa bằng phim − LBS).
- **MAT-9.2 (chờ quyết):** tương quan 0,8: hiệu chỉnh bảng 9.1 theo rig (nguyên nhân chính: bảng ước lượng, ví dụ eyeSquint→đuôi mắt 80 vs 4 đo được), đổi tiêu chuẩn, hay cần UV da thật từ miền khác (UV giả chỉ góp nhỏ: UV theo mốc 0,415); "≤ 0,3 ms" tính 8 vùng (0,018 ms) hay mọi đỉnh (0,258 nóng / 0,32 nguội, p95 > 0,3; đề nghị ghi 8 vùng); `opt-level = "s"` của workspace KHÔNG phải nguyên nhân (opt 3 không nhanh hơn ở bản đồ mọi đỉnh).
- **MAT-8.1 (tự quyết của miền, ghi là quyết định, không phải câu hỏi):** kẹp theo từng thành phần như MAT-5.3; trục mắt = đỉnh giác mạc (trọng tâm mống lệch 0,086° làm hội tụ 45 mm); hội tụ chấm với liếc tắt; liếc sóng vuông "rời rồi về" mỗi bước 0,5–2°. Chưa nối liếc vào chớp MAT-8.2. Nên sửa: kiểm tham số GioiHanMat/ThamSoLiec.
- **MAT-10.1** chỉ còn chờ MAT-7.3 (vướng câu MAT-O) và các mục trượt.

### MAT-8.3 (bảng 15 viseme) + MAT-8.4 (đồng phát âm): kiểm độc lập ĐẠT theo cách chấm dùng tạm, chờ điều phối xác nhận (2026-12-11; `MAT-8.3.toml`, `MAT-8.4.toml`: `ket_luan = "dat"`, `chat_luong = "dat"`) (đã quyết, xem khối trên)

Mã đo riêng (bản chép crate lúc 02:05 ngày 2026-12-11; `scratchpad\kiem_dot10\ws\crates\xuong-mat-song\tests\kiem10_dp.rs` và `kiem10_that.rs`; bộ đo khe/cặp cắt/lật tự viết, không dùng `do_cat`, `do_mat`, `dong_phat_do` của tác giả). Núm Close của `xuong-mat-vung/src/moi*.rs` đang được tác giả khác sửa; bản chép biên dịch được và số khe/lật khớp số tác giả. Mọi số tác giả của cả hai mục TÁI LẬP.

**MAT-8.3** (cách dùng tạm: (1) chấm PP, kiểm P/B/M → PP; (2) khe PP ≤ 0,5 theo luật bỏ cột MAT-5.6 ở w = 1; (3) '178 → 0' = không viseme nào lật hơn riêng jawOpen cùng mức; (4) bảng hệ số tự chỉnh):
- 21/21 âm vị ánh xạ, 15 viseme; bảng có núm trái/phải bằng nhau (0 lệch); 14 viseme dời 1,271 (PP) … 28,893 mm (aa); jawOpen chỉ đến từ bảng, đầu ra là `TrongNut`, không kênh hàm riêng.
- **Khe PP: luật bỏ cột 0,415 mm (đạt); MỌI cột 0,537 mm (vượt 37 µm).** 18/25 cột (72 %) bị bỏ quanh cặp cắt sẵn của lưới nghỉ; ở đó PP không hở hơn nghỉ (cột 11: nghỉ 0,623 → 0,537; cột −12: 0,598 → 0,498), nên bỏ có cơ sở, nhưng chính nó đổi kết luận. Khe theo w: 0,25 0,937; 0,5 0,763; 0,75 0,589; 0,9 0,485; ≤ 0,5 cần w ≥ ~0,87. PP + jawOpen 0,02 → 1,14 mm (khép chỉ khi hàm ≈ 0). 0 cặp môi cắt mới ở mọi viseme w = 1.
- **'178 mặt lật → 0': 7/14 viseme còn lật (TH 1, nn 10, DD 17, kk 20, E 24, oh 20, aa 34 tam giác vùng miệng/hàm) nhưng 0 viseme lật hơn riêng jawOpen cùng mức.** Đọc 'lật = 0 tuyệt đối' thì trượt 7/14, nguyên nhân ở vùng hàm 5.7 (jawOpen một mình đã lật).
- 1 phút thoại → 3 601 khung 0,195 ms.
- **Câu chờ quyết MAT-8.3:** (a) luật bỏ cột cho khe PP (đề nghị: giữ); (b) 'lật → 0' tách phần jawOpen riêng (đề nghị: giữ); (c) chấm trên viseme PP duy nhất; (d) chấp nhận bảng hệ số tự chỉnh của tác giả.

**MAT-8.4** (cách dùng tạm: mức đạt = min tỉ số trên núm của viseme, kẹp ≤ 1, khung tốt nhất trong [bắt đầu, kết thúc); 5 ms không tính BoTron; 24 fps chỉ in):
- **Mức đạt 40 ms (200 chuỗi × 60 âm vị, seed của người kiểm):** 30 fps min 0,939; 50: 0,922; 60: 0,902; 120: 0,902 (0 âm vị dưới 70 %). **24 fps: 277/12 000 (2,3 %) dưới 70 %, không tránh được** (25 âm vị/s > 24 khung/s). 25 fps: 130/12 000 nếu chuỗi bắt đầu đúng bội 40 ms (khung sát biên f32), 1/12 000 với pha ngẫu nhiên.
- **Đạo hàm max 24,50 /s** (≤ 25) ở 25–120 fps (24,00 ở 24 fps); gia tốc 1 152–5 880 /s² không chấm.
- **'Lẫn':** cách chiếu α vẫn ≥ 0,908; nhưng nếu đòi mọi kênh lệch ≤ 30 % đỉnh thì 15 % (30 fps) / 11,6 % (60 fps) âm vị 40 ms không đạt (kênh ngoài viseme tới 0,555, hoặc jawOpen vượt bảng).
- **Chuỗi đối kháng:** PP 20–40 ms kẹp aa: Press 1,000; xen nguyên âm 40 ms 0,963; PP–FF–PP 0,939; jawOpen tại PP = 0,0000 mọi ca. Ưu tiên PP ×4 KHÔNG làm nguyên âm kề tụt (min 1,000 ở ưu tiên 1/4/8); ×4 nâng PP min từ 0,88 lên 0,963. Mặt phim: khe PP 0,415–0,457 mm (luật), 0,537–0,543 (mọi cột); 0 cặp môi cắt mới > 0,1 mm.
- **Khung chuyển tiếp có lật hơn riêng jawOpen** ở vài khung (chuỗi 40 ms ngẫu nhiên tới 4 khung, hơn tối đa +8 tam giác); lời MAT-8.4 không đòi mục này.
- Đầu vào xấu: không panic với chồng lấn / khoảng trống / không tăng dần / độ dài 0 / NaN / inf / fps 0, âm, NaN; hàm trả Vec (không Err), đầu ra hữu hạn ∈ [0, 1]. Panic duy nhất: `toc_do` < 0 (`dong_phat_giai.rs:50`); `toc_do` NaN cho đạo hàm 60 /s âm thầm.
- Tốc độ (đường cong TrongNut, không BoTron): 30 fps 0,18 / 1,82 / 12,8 ms cho 1 / 10 / 60 phút; 60 fps 0,15 / 2,97 / 33,0 ms: tuyến tính (chậm hơn chút do bộ nhớ). Số khung = `viseme::viseme`; tất định bit.
- **Câu chờ quyết MAT-8.4:** (1) **có chấm 70 % ở 24 fps không** (đề nghị: chấm từ 30 fps); (2) **khung chuyển tiếp có phải 'không lật hơn riêng jawOpen' không** (lời không đòi; số thật +8); (3) **BoTron mỗi khung có tính vào 5 ms không** (đề nghị: không; BoTron 0,14–0,18 ms/khung ≈ 0,5–0,65 s cho 1 phút 60 fps); (4) định nghĩa 'mức đạt' (dùng tạm / chiếu α / mọi kênh ≤ 30 %).

**MAT-10.1 (tổng kiểm):** tác giả dừng vì phụ thuộc còn giả hoặc chưa làm: MAT-7.2 (đang làm), MAT-7.3 (vướng câu MAT-O chờ người dùng), MAT-8.1, MAT-9.2 (làm kế); và MAT-10.1 đòi 'xuyên môi/mí = 0' nên không đạt được khi MAT-5.2 / MAT-5.6 còn trượt.

### MAT-5.7 vùng hàm + MAT-5.8 vùng lưỡi: kiểm độc lập ĐẠT (2026-12-10; `MAT-5.7.toml`, `MAT-5.8.toml`: `ket_luan = "dat"`, `chat_luong = "dat"`) (đã quyết, xem khối trên)

Mã đo riêng (bản chép crate, `scratchpad\kiem_dot7\ws\crates\xuong-mat-vung\tests\kiem7.rs`; khớp cứng bằng phân rã cực, tâm quay giải 2×2, khe 3 cách). Test sẵn có: lib 45 passed; `ham_that` 1 passed / 1 failed (`ham_xuyen_that` đỏ có chủ ý); `luoi_that` 1/0; `mat_that` 1/0; `mi_xuyen_that` 0/2 (MAT-5.2); `moi_that` 4/0; `vung_that` 1/0.

- **5.7 đạt đúng lời:** khe răng cửa jawOpen 26,00 mm (22–30); tâm quay lệch Beyron 0,95 mm (13 mm; 2,56 / 1,70 / 2,46 ở 10 / 11 / 15 mm; ×1,25 với 10 mm là 3,20); jawForward +6,000 mm; jawLeft/Right 7,0000°; 25° giữ ở 300 tổ hợp (max 24,27°) và ×0,8 kẹp đúng 25,0000°. Răng cứng, đối xứng, rò (vùng của tác giả) khớp số tác giả. Ngoài tiêu chí: xuyên mới (jawOpen trên–lưỡi 1,99 mm; Forward răng dưới–trên 1003 cặp), giãn cạnh khe môi 19,5×, rò rộng: da trên stomion 55–60 mm vẫn dời 0,09–0,37 mm (vùng tác giả chỉ cách chỗ da hết dời 5 mm).
- **5.8 đạt đúng lời:** đầu lưỡi qua môi 18,74 / 19,32 / 18,92 mm (tái lập; theo z cách khác 18,3–18,9; theo hướng thè nghiêng 13,8 ở jawOpen 1); 5 đốt; khép hàm 0 cặp xuyên răng, ra 0,00 mm; không cộng hàm lần hai; jawOpen 1 còn 25 cặp xuyên răng 1,07 mm (ngoài tiêu chí).
- **Câu chờ quyết mới:** (a) MAT-5.8 "tự giới hạn ra 2 mm": hiện g0 = 0 (khoảng trống nghỉ giữa lưỡi và răng chỉ 0,343 mm < biên 0,01 × rộng miệng), nên tongueOut vô tác dụng hoàn toàn khi jawOpen < 0,22 rồi tăng 42 mm trong 0,08 jawOpen; đúng chữ "≤ 2 mm" nhưng có muốn thò thật tới 2 mm không? (b) "đầu lưỡi qua môi" tính theo trục z (đang dùng) hay theo hướng thè? (c) "khe răng cửa" 22–30 mm tính chiều đứng giữa hai mép (26,0; đang dùng) hay khoảng cách 3D gần nhất (17,2)? (d) "lồi cầu ±3 mm": chốt Beyron 13 mm hay dải 10–15 mm (độ bất định của quy tắc ~ bằng dung sai).

### MAT-5.2 mí: kiểm độc lập TRƯỢT (còn đỉnh tồn 0,338 mm); da–da 0,285 đã GHI TỒN theo quyết định người dùng (2026-12-10) (đã quyết, xem khối trên)

**Kiểm độc lập (`MAT-5.2.toml`: `ket_luan = "truot"`, `chat_luong = "dat"`; mã riêng, bản chép crate) tái lập đúng số tác giả:** 163 đỉnh lún sẵn / bên, 583 tam giác lót khuất; khe blink 0,020 / 0,100 mm ĐẠT (ngưỡng 0,3; hai khoé 0,000; ×0,8 / ×1,25 ≤ 0,04); đỉnh sạch nhỏ nhất 0,273 (mẫu ngẫu nhiên 1500 tư thế/bên: 0,204, vẫn ≥ 0,2, lề mỏng); squint 1,85, wide 2,579; đối xứng 0,0002, rò 0,00012; tất định. **Đỉnh tồn lún thêm 0,338 mm (đỉnh 6302 trái / 1994 phải, d0 0,017) so ngưỡng 0,001: TRƯỢT** (thực chất 2 đỉnh/bên; ×1,25: 0,421). **Da–da 29/252 ca > 0,1, sâu nhất 0,285: tái lập đúng** (mọi cặp 35 ca; mẫu ngẫu nhiên 3000 ca: 151 ca / 0,271; ×1,25 sâu nhất 0,351) → **GHI TỒN** theo quyết định người dùng 2026-12-10 ("okie, accepted, please keep going", điểm 4: chỉ khi kiểm độc lập xác nhận số 0,285 — ĐÃ XÁC NHẬN). Quyết định chỉ áp cho da–da; đỉnh tồn 0,338 vẫn chờ quyết (cuối mục này).
**Điểm chờ quyết còn lại của MAT-5.2/5.3:** (a) đỉnh tồn 0,338 mm: ghi tồn lưới nguồn (nâng ngưỡng ~0,35 mm ở ×1; 0,45 ở ×1,25) hay thêm vòng sửa; (b) có đòi khe blink ≤ 0,3 mm khi nhìn lên không (blink 1 + nhìn lên 1: khe 1,68 mm, ngoài tiêu chí hiện tại); (c) MAT-5.3: xác nhận "mí trên theo nhìn xuống" = đỉnh giữa viền mí trên quanh tâm khớp mắt (quanh tâm khớp 59,7 %, quanh trọng tâm đỉnh mảnh cầu 71,8 %, cả hai ≥ 40 %).

**Vòng sửa cuối (số của TÁC GIẢ; ĐÃ kiểm độc lập, xem trên).** Cách chấm mới người dùng đã đồng ý: bỏ đỉnh lót lún sẵn trong nhãn cầu ở lưới nghỉ khỏi phép chấm xuyên; da–da đếm trên da nhìn thấy (bỏ 583 tam giác lót khuất); ngưỡng khe 0,3 và da–da 0,1 giữ nguyên; lời tiêu chuẩn MAT-5.2 trong `04_mat.md` đã sửa.
- Bản để lại trong crate gốc (so bản trước): khe blink 0,02 / 0,04 mm (trước 1,30 / 1,28) ĐẠT; khoé trong/ngoài 0 / 0; đỉnh sạch 0,273 mm (≥ 0,25) ĐẠT; nhãn cầu 25/30/35° và mí theo nhìn xuống 71,8 % giữ; đối xứng 0,0002 mm.
- CHƯA ĐẠT: da–da trên da nhìn thấy 29/252 ca > 0,1 mm, sâu nhất 0,285 (trước 32 ca / 0,321; đếm cũ 35 / 0,285); 8 đỉnh tồn ngoài cầu mỗi bên (0 ≤ d < 0,2 mm ở nghỉ) lún thêm 0,338 mm (ngưỡng 0,001; trước 0,383).
- Test: lib 32 passed; `mat_that` 1 passed; `mi_xuyen_that` 0 passed / 2 failed (đúng hai điểm chưa đạt).
- Nguyên nhân còn lại: nêm gấp ở khoé — hai lớp cùng một mí cách ~0,5 mm nhưng hệ số quay chênh ~0,25 nên cắt qua nhau, chủ yếu ở tổ hợp nhắm × nhìn và mắt phải (lưới hai mắt không đối xứng); lỗi có sẵn ở bản gốc. Hướng nếu làm tiếp: làm dịu độ dốc hệ số theo x ở khoé; đòi khe cho 8 đỉnh tồn theo lưới nhãn cầu thật có giới hạn. Bản thử R6 (lún thêm 0,005 nhưng da–da 40 ca / 0,451) không để lại, nằm ở `scratchpad\sua_mat52\thu_R6\`.
- File sửa: `mi.rs` 180, `mi_day.rs` 133, `mi_truong.rs` 166, `nhan_cau_hinh.rs` 131, mới `mi_khe.rs` 100, `mi_khuat.rs` 15, `mi_truoc.rs` 159, `tests\mi_xuyen_that.rs` 146.
- ĐÃ TRẢ LỜI một phần: da–da 0,285 ghi tồn (xem đầu mục); đỉnh tồn lún thêm 0,338 mm ở 2 đỉnh/bên vẫn chờ quyết.
- MAT-5.3 (nhãn cầu): kiểm độc lập ĐẠT (`MAT-5.3.toml`): góc lên 25,001 / xuống 30,000 / ra 35,000 / vào 35,000 (≤ 0,001; theo trục khớp 24,90 / 29,88), tuyến tính theo w, quay cứng; mí trên theo nhìn xuống 71,8 % (tâm trọng tâm đỉnh mảnh cầu) / 59,7 % (tâm khớp), ≥ 40 %. Ghi chú: `mi_day.khe` = 0,022 × r là hằng chỉnh theo Antonia (tỉ lệ), `mi_gia.rs` là `pub mod` không `cfg(test)`.

**Bối cảnh vòng 1 (giữ để tra):**


- Một vòng sửa theo luật chung (Opus) KHÔNG đạt; code gốc giữ nguyên, thử nghiệm ở `C:\Users\Ryzen\AppData\Local\Temp\claude\s\365154307367\scratchpad\sua_mat52\`.

| Biến thể | Khe blink (mm) | Khoé trong / ngoài | Da–da: số ca > 0,1 / sâu nhất | Đỉnh sạch nhỏ nhất |
|---|---|---|---|---|
| A. Bản gốc | 1,30 / 1,28 | 0,68 / 1,30 | 43 / 0,321 | 0,252 |
| C. Góc khép chỉ đo trên da ngoài nhãn cầu | 0,70 | 0,73 / 0,34 | 39 / 0,264 | 0,227 |
| E. C + tăng góc từng cột tới kín | 0,00 | 0 / 0 | 98 / tới 0,67 | 0,227 |
| F. Đẩy mép mí ra theo bán kính | 0,00 | 0 / 0 | 97 / tới 1,3 | – |

- Nguyên nhân: ở khoé trong mép mí trên ở bán kính ~9 mm, mép mí dưới ~10,5 mm; mí chỉ quay quanh tâm mắt nên khép kín (ngưỡng 0,3) và không cắt da–da (ngưỡng 0,1) xung đột nhau. Khoé ngoài: mép mí dưới lún sẵn trong nhãn cầu ~0,3 mm ở lưới nghỉ.
- Câu cần quyết:
  1. Cho thêm một vòng (lấy C làm nền + hình sửa đẩy theo bán kính chỉ cho da mặt trước ở khoé trong + chỉnh `DatDay::khe` để đỉnh sạch ≥ 0,25) hay đổi tiêu chuẩn khe ở khoé?
  2. Ngưỡng cho phần tăng xuyên của 163 đỉnh lót/bên vốn nằm trong nhãn cầu ở lưới nghỉ (sâu tới 4,21 mm): hiện chấm "không tăng > 0,001 mm" thì trượt cả 8 ô (tăng 0,31–0,45 mm); bỏ các đỉnh này khỏi phép chấm thì bản gốc đạt (đỉnh sạch 0,252 ≥ 0,2).
  3. Đếm da–da có tính lớp lót khuất không: tính cả 43 ca / 0,321; bỏ tam giác lót khuất 32 / 0,321; bỏ tam giác chạm lớp lót 31 / 0,280 — phần lớn ca hỏng là da mí trên cắt mí dưới ở khoé trong, không phải lớp lót.

### MAT-5.6 vòng 5 (bị vòng 6 ở trên thay thế): ĐẠT (có giới hạn đã biết) theo tiêu chuẩn mới người dùng chốt 2026-12-10; kiểm độc lập (`MAT-5.6.toml`, vòng 5 ở đầu)

Quyết định người dùng (qua điều phối, 2026-12-10, nguyên văn "okie, accepted, please keep going"): (1) khe Press nới 0,3 mm (phương án A), ngưỡng khác giữ; (2) "môi đỏ" = phần nhìn thấy lúc nghỉ; (3) ALL14 w = 1 tự xuyên ~1,4 mm là giới hạn đã biết, không tính trượt. Chấm lại độc lập trên bản chép: khe Press Trái 0,230 (dư 0,070) / Phải 0,292 (dư 0,008, sát nút); Close 0,495 (dư 0,005, sát nút); xuyên thêm 0 cặp ở 178/180 ca (×0,8, ×1,25 cũng 178/180); Roll theo định nghĩa mới trên 60,42 % / dưới 66,86 % (TÁI LẬP 60,4 / 66,9; ×1,25: 60,34 / 67,58); ALL14 w = 1 119 cặp / 1,405 mm (kiểu không nhãn; ghi giới hạn đã biết). `moi_that` gốc còn đỏ vì hằng ngưỡng Press cũ (`NhieuNhat(0.1)` ở `xuong-mat/src/bien_do.rs` dòng 98 → 0,3): giao tác giả sửa (trên bản chép đổi hằng thì 4 passed). Ba số dư mỏng (Close, Press Phải, Roll trên) nên có test khoá. Điểm chờ quyết: không còn.

**Vòng 4 (giữ để tra; ĐÃ được quyết định trên trả lời): TRƯỢT — còn khe Press**

**Kiểm độc lập vòng 4 (`MAT-5.6.toml`: `ket_luan = "truot"`, `chat_luong = "dat"`; đo trên bản chép crate, mã riêng `kiem_v4\chk`).**
- **Xuyên không miễn: ĐẠT trong danh mục.** Phép miễn không còn dùng. Cặp cắt MỚI (cạnh–tam giác, kiểu nhãn và không nhãn, sâu > 0,1 mm) = 0 ở 178/180 ca: mọi núm môi × {0,25; 0,5; 0,75; 1}, jaw+Close, jaw+Close+Press L/R/LR, Press L+R, Roll+Funnel/Pucker, Roll hai môi… Rò 0,00006 mm. NGOÀI danh mục: 14 núm môi cùng w = 1 (ALL14) kiểu không nhãn 119 cặp / 1,405 mm (w = 0,75: 7 / 0,100; kiểu nhãn 0).
- **Khe (luật bỏ cột R = 0,02 × rộng miệng): Close 0,495 mm (≤ 0,5, sát nút) ĐẠT; Press Trái 0,230 (cột 6), Phải 0,292 (cột −7) so ngưỡng 0,1 TRƯỢT.** Mọi cột không bỏ: Close 0,563, Press 0,537 / 0,498. Luật bỏ 72 % cột Close và 83 % cột Press.
- **Lập luận của tác giả "không khép được cột 6 / −7; suy biến ở cả hai bên": XÁC NHẬN MỘT PHẦN.** Đỉnh giới hạn v11945 (x +6,50) và v18272 (x −6,50) gương nhau (đúng "cả hai bên"); cạnh (18272,27334) cách cạnh môi dưới 0,0062 mm ở nghỉ; kéo riêng đỉnh đó 50 % về mặt môi dưới đã sinh 8 cặp / 0,458 mm (phải: 7 / 0,405), 100 %: 10 / 0,546 (16 / 0,584). Chưa kết luận: có cách dời nhiều đỉnh cùng lúc khép được hay không.
- **Roll (kiểu cuộn, 4 hình mốc): xuyên 0 cặp ở 4 hệ số và tổ hợp ĐẠT; giảm môi đỏ độc lập 66,9 % (dưới) / 59,7 % (trên; 60,4 % nếu chỉ tính phần thấy ở nghỉ) so ≥ 60 %** — tác giả báo 65,4 / 67,9, không tái lập; số rất nhạy định nghĩa tập "môi đỏ" (59,7 → 25,6 % khi s ≤ 2×mốc). Các núm khác vs vòng 3: 11 núm 0,0000; Close đổi 0,217 mm và Press 0,215 mm (> 0,05; hệ quả bỏ miễn). (a) w ≤ 0,15: cặp "mới" theo khoá 28–76 cặp sâu ≤ 0,505 mm (không vượt sâu nghỉ 0,524; nhiều khả năng là cặp cắt sẵn đổi khoá), hết từ w ≈ 0,2 (hai môi từ 0,1); (b) dáng liên tục (bước ≤ 0,143 mm / 0,01 w), gãy nhẹ ở các mốc (≤ 24 % vận tốc); test đổi sang "so dáng mốc 0,5" hợp lý nhưng yếu — nên thêm test liên tục; (c) test giả "phải dời" miễn cho Roll (`moi_truong_thu.rs` dòng 37–38): xác nhận.
- Tiêu chí cũ giữ: biên độ 15/15, rò ≤ 0,05, đối xứng, Funnel hộp bao 1,41, Press dẹt 1,06 mm. Luật chung (không hằng Antonia; co giãn ×0,8/×1,25 tỉ lệ đúng). `chat_luong` đạt: file lớn nhất 217 dòng, 0 hàm > 100, 0 unsafe/todo/unwrap sản xuất.
- **Phương án đổi tiêu chuẩn (người kiểm không tự chọn): (A)** ngưỡng khe Press 0,3 mm (cùng ngưỡng MAT-5.2; 0,230 / 0,292 qua); **(B)** chuẩn "khe giảm ≥ X % so nghỉ" ở các cột giữ (hiện 37 % / 21 %); **(C)** coi hai đỉnh suy biến là tồn lưới nguồn (bỏ thêm cột → hết cột giữ, vô nghĩa); **(D)** giữ 0,1 và giao miền NGUỒN sửa cạnh suy biến; **(E)** chốt định nghĩa "môi đỏ" (tập theo mặt vật liệu) rồi chấm lại ≥ 60 %.
- ĐÃ TRẢ LỜI (2026-12-10): chọn A (0,3 mm) cho Press, "môi đỏ" = phần nhìn thấy lúc nghỉ, ALL14 w = 1 ghi giới hạn đã biết.

### MAT-6.2 hình sửa từ phần dư: đạt ở w=1 (kiểm độc lập 2026-12-10); w trung gian vượt ngưỡng, chờ quyết (đã quyết, xem khối trên)

`MAT-6.2.toml`: `ket_luan = "dat_hien_nhien_theo_thiet_ke"`, `chat_luong = "dat"` (LBS và áp hình sửa tự viết f64; khe mắt, lún, da–da tự cài). Bảng 24 núm tái lập: max da lớn nhất 0,0154 mm (Smile 3,152 → 0,0154), RMS lớn nhất 0,0002 (ngưỡng 0,8 / 0,2); đỉnh sửa ngoài da 0; răng không dời (0,000000 mm); ×0,8 / ×1,25: 0,0119 / 0,0211 mm. Khe mắt eyeBlink = 1 sau khép theo dáng 0,000 mm ở gốc, Eyes big ±1, Eyes round +1 và Eyes big ±0,25 / 0,5 / 0,75 (ngưỡng 0,3; chỉ-xương Eyes big +0,25/0,5/0,75: 0,10/0,78/1,42 mm, tuyến tính).
- **Nhận xét chính:** hình sửa = phần dư L3 − xương nên sai số còn lại chỉ là ngưỡng bỏ 0,005 × dư lớn nhất (đo sai số / ngưỡng = 0,995–1,000); lời tiêu chuẩn không đòi giới hạn nào cho bản thân hình sửa. Đo để biết: 614–1857 đỉnh sửa / núm, tổng 23 553 (~368 KiB), phần dư xương max 3,152 (Smile) … 0,658 mm.
- **Khép theo dáng ở Eyes big +1 (ngoài tiêu chí 6.2):** da–da mới 0,499 mm (trái) / 0,824 mm (phải) (đích L3 ở gốc đã chồng 0,386; chỉ-xương 0,236 / 0,198) và lún nhãn cầu 6 đỉnh sâu 0,477 mm (đích gốc 0,233; trước khép 0,638): đạt khe nhưng mí chồng nhau.
- Luật chung: không hằng/chỉ số đỉnh riêng (hằng là tỉ lệ), ×0,8 / ×1,25 khe 0,000, cặp khép 61/21 không đổi; đầu vào xấu không panic (một số trả Ok lặng lẽ: ty_le_bo NaN, delta NaN, nhãn cầu NaN, delta_khung ngắn…). Thời gian: 24 núm 37 ms, cặp khép 150 ms, `sua_theo_dang` 9 ms; tất định. File ≤ 179 dòng, hàm ≤ 65 dòng; trùng ~17 dòng nội suy điều hoà với `khep_lan::lan`.
- **Điểm chờ quyết (mới):** có đòi hình sửa ở dáng khác phải da–da ≤ 0,1 mm và không lún nhãn cầu thêm không (hiện 0,499 / 0,824 mm và 0,477 mm)? Nên đổi `khop_l3_that` (đỏ vĩnh viễn 22/24) thành chấm xương + sửa hoặc ghi rõ test thông tin.

### MAT-6.1 vòng 3: TRƯỢT theo `ket_luan` (đạt 22/24, max da Smile 3,152 > 3; xương răng KHOÁ; phần dư giao MAT-6.2) (kiểm độc lập 2026-12-10)

Câu "răng trượt cứng hay khoá xương răng" ĐÃ CHỐT: điều phối chọn KHOÁ (`khoa_rang.rs`: xương gốc tên `teeth` không được dời). Kiểm độc lập (`MAT-6.1.toml`: `ket_luan = "dat_22_24_giao_MAT-6.2"`, `chat_luong = "dat"`; LBS tự viết f64, cùng crate gốc, chỉ đổi mặt nạ xương được dời):

| | Khoá xương răng (áp dụng) | Răng được dời |
|---|---|---|
| max da ≤ 3 mm | 22/24 (Smile L/R **3,152**; Pucker 2,381; Frown 1,426) | 24/24 (Smile 1,985; Pucker 1,545; Frown 1,208) |
| RMS vùng đích da ≤ 1,0 | 24/24 (lớn nhất Pucker 0,715) | 24/24 (lớn nhất 0,799) |
| Kabsch răng ≤ 0,05 | 0,0000 | 0,0001 |
| Khối răng dời (trên / dưới, Smile) | **0,000000 mm ở cả 24 núm** | 3,598 / 4,765 mm (Pucker ~3,0 / 2,9; Frown ~2,1 / 2,6) |
| Rò da / mọi đỉnh lớn nhất | 1,659 / 1,659 | 1,855 / 4,492 |
| Thời gian song song / một luồng | 1,72 s / 4,84 s | 2,04 s / 5,40 s |

- Đổi chác: khoá làm da Smile xấu đi 1,985 → 3,152 mm (đã không còn xương răng để bù), đổi lấy răng đứng yên. Tất định (song song = một luồng = 3 luồng, từng bit).
- `khop_l3_that` đỏ CÓ CHỦ Ý (thông báo "đạt 22/24 … phần dư giao MAT-6.2"); test chấm đúng lời tiêu chuẩn mới trong `04_mat.md`. Phần dư 0,152 mm ở Smile giao MAT-6.2 (hình sửa).
- MAT-4.4 kiểm lại: KHÔNG ĐỔI (tổng 4,56e-8; ≤ 8 ảnh hưởng; mất 0,339 % / tệ nhất 12,01 %; 0/5 248 đỉnh da mặt có cổ; đối xứng 0,0094; hàm quay 15° cạnh môi 3,72 mm, cằm p95 8,913) — `[sua_nho_3]` trong `MAT-4.4.toml`. `rang_cung` là luật chung (mảnh da theo cạnh da; xương gốc `teeth`; trường `manh` là đầu vào `VaoTrongSo`); đầu vào `manh` sai độ dài trả `Err`.


### MAT-5.6 vòng 3 (bối cảnh; đã được vòng 4 ở trên thay thế): TRƯỢT (kiểm độc lập, 2026-12-10)

**Kết quả kiểm độc lập vòng 3 = TRƯỢT. Quyết định ĐÃ CHỐT:**
- Người dùng: điều 1 = (i) bỏ cột trong vùng lưới nghỉ đã cài sẵn; điều 2 = duyệt phép miễn "trượt cạnh chung" có điều kiện. Điều kiện KHÔNG thoả: đúng một chỗ bị miễn nhưng xuyên thêm thật 0,39–0,42 mm (lưới nghỉ 0,034), ngưỡng 0,02 mm không tỉ lệ cỡ đầu → điều phối quyết: KHÔNG dùng phép miễn để đạt.
- Khe (i) với bán kính bỏ cột 2 % rộng miệng: bỏ 72 % cột Close, 83 % cột Press; Close 0,495 (ngưỡng 0,5, sát); Press 0,267 / 0,359 (ngưỡng 0,1) trượt. Chấm mọi cột: Close 0,639, Press 0,612 / 0,542.
- Vòng 4 đã chạy và đã kiểm độc lập: xem mục "MAT-5.6 vòng 4" ngay trên (khe Press vẫn trượt 0,230 / 0,292; không dùng phép miễn).
- Roll viết lại kiểu cuộn (tác giả tự đo, CHƯA kiểm độc lập): 0 cặp tự cắt mới ở 0,25/0,5/0,75/1 và tổ hợp; giảm môi đỏ 67,9 % / 65,4 %. Ba điều người kiểm phải soi: (a) w ≤ 0,125 còn 36–56 cặp mới sâu 0,35–0,43 mm (ngoài 4 hệ số tiêu chí); (b) Roll nay là 4 hình sửa theo mốc 0,25/0,5/0,75/1, không tuyến tính theo hệ số — MAT-7.2 cần biết; (c) tác giả sửa cả `moi.rs` và nới unit test "phải dời" cho Roll trên môi giả.

**Phần dưới là bối cảnh vòng 3 (ba điều đã được trả lời ở trên).** Số dưới là lời agent sửa vòng 3.

**Bối cảnh chung.** Lưới nghỉ của Antonia có hai môi cài răng lược ở |x| ≈ 10–16 mm: 137 cặp cạnh–tam giác cắt sẵn, sâu tới 0,524 mm. Vòng 3 dùng một "trường khép" dựng một lần lúc dựng hình (dùng chung cho Close và Press; đỉnh ở chỗ đã cài thì không dời); lúc trộn không có bước thêm. Bước chiếu tách môi sau trộn (phương án b của vòng 2) đã thử và làm tệ hơn: Press ×0,25 lên 0,93 mm, Press ×1 vẫn 0,21 / 0,32 mm. Nên không dùng.

Đã đạt theo agent sửa:
- Press, Close, há hàm và mọi tổ hợp: 0 cặp cắt mới ở hệ số 0,25 / 0,5 / 0,75 / 1 (với phép miễn ở điều 2).
- Funnel rộng/cao hộp bao 1,38 (≤ 1,5); lỗ 51,4 mm² (≥ 40).
- Bất biến co giãn ×0,8 / ×1,25 / ×1,5 (mọi độ dài tính theo rộng miệng).
- Rò ngoài 40 mm: 0,0001 mm. Đối xứng max 0 (Shrug 0,028 mm).
- Biên độ: Pucker 7,36; Left/Right 5,98; Shrug 4,01; LowerDown/UpperUp 5,02; Press dẹt 1,06 mm; Roll giảm môi đỏ 92,6 % / 83,2 %.
- Thời gian: dựng vùng môi 144–177 ms; trộn 15 núm 0,39–0,54 ms.
- Test `moi_that`: 2 đạt, 2 trượt (`bien_do_va_khe` vì khe; `xuyen_cap_moi` vì Roll).

**Điều 1 — Khe môi mâu thuẫn với "không xuyên thêm".**
- Hiện tượng: khe cột 1 mm khi Press Trái/Phải là 0,612 / 0,542 mm (ngưỡng ≤ 0,1); Close 0,639 mm (ngưỡng ≤ 0,5). Ở lưới nghỉ, khe cả miệng 1,108 mm, vùng u ∈ [0,15; 0,75) 0,623 mm.
- Chỗ vướng: cột x = ±11–12 mm, khe 0,6 mm kẹp giữa hai chỗ cài răng lược. Ép khép thì sinh cặp cắt mới 0,13–0,5 mm. Đã thử giảm dần độ dời: cột x = 11 chỉ xuống 0,54 mm mà vẫn còn cặp 0,13 mm.
- Phương án: (i) giữ "không xuyên thêm", khi chấm khe bỏ các cột nằm trong vùng lưới nghỉ đã cài sẵn; (ii) giữ ngưỡng khe mọi cột, cho phép cặp cắt mới trong vùng đã cài sẵn; (iii) sửa lưới nguồn (đang cấm).
- Đề xuất của miền Mặt: (i).
- Loại quyết định: ĐỔI TIÊU CHUẨN (cách chấm khe) → người dùng quyết.

**Điều 2 — Phép miễn trong phép đo "cặp mới".**
- Hiện tượng: Antonia có đúng một chỗ hai cạnh (10464–11675 và 18272–27334) cách nhau 0,006 mm ở lưới nghỉ; dời 0,01 mm là cạnh trượt sang tam giác kề qua cạnh chung và bị đếm là cặp mới. Agent sửa thêm ngoại lệ trong `DoCat::cap_moi`: cạnh chỉ trượt sang tam giác kề qua cạnh chung, và ở lưới nghỉ hai cạnh cách nhau < 0,02 mm, thì không tính là mới (mỗi ca bị miễn in ra "trượt cạnh chung 2/2"). Không miễn thì Close ×1, Press ×0,5–1 và các tổ hợp còn 2 cặp sâu 0,39–0,42 mm.
- Phương án: duyệt phép miễn (luật hình học chung, ngưỡng 0,02 mm); hoặc bác, khi đó Press/Close coi như chưa đạt.
- Đề xuất của miền Mặt: duyệt, với điều kiện người kiểm độc lập xác nhận chỉ có đúng một chỗ bị miễn và độ sâu thật tại đó.
- Loại quyết định: ĐỔI TIÊU CHUẨN (cách đo xuyên thêm) → người dùng quyết.

**Điều 3 — Roll tự gập (đo không nhãn: mọi cạnh da × mọi tam giác không chung đỉnh).**
- Hiện tượng (cặp mới / độ sâu): RollLower ×0,75 38 / 1,217 mm; ×1 209 / 2,527 mm. RollUpper ×0,75 23 / 1,691 mm; ×1 107 / 1,935 mm. Hai môi ×0,75 65 / 3,384 mm; ×1 354 / 3,206 mm. RollUpper+Funnel 129 / 1,449 mm; RollLower+Pucker 129 / 3,078 mm. Ở ×0,25 và ×0,5 là 0.
- Quét góc cuộn (giảm môi đỏ / xuyên ở ×1, môi dưới rồi môi trên): π/2 đang dùng 83 % / 2,53 mm và 93 % / 1,94 mm; 1,2 rad 58 % / 1,64 mm và 86 % / 0,72 mm; 0,9 rad 35 % / 0 và 77 % / 0,54 mm. Giảm góc thì hết xuyên nhưng môi dưới không đạt ≥ 60 %.
- Phương án: (i) viết lại kiểu cuộn (không chỉnh tham số được), khoảng 1 lượt tác giả + kiểm; (ii) không áp kiểu đo không nhãn cho Roll (chỉ chấm trên–dưới); (iii) hạ ngưỡng giảm môi đỏ.
- Đề xuất của miền Mặt: (i).
- Loại quyết định: (i) là quyết định KỸ THUẬT; (ii) và (iii) là ĐỔI TIÊU CHUẨN → người dùng quyết.

**Ghi thêm.**
- File `xuong\crates\xuong-mat-vung\src\moi_tach.rs` (bước chiếu đã bỏ, không còn nối vào đâu) cần hỏi người dùng trước khi xoá.
- Chưa thử trên nhân vật khác Antonia.
- Chưa đo thời gian trộn cả mặt so với ngân sách 1,5 ms/khung.

### MAT-6.3 — ba câu về cách chấm (chờ điều phối quyết; số thật đã có ở mục 'MAT-6.3 hình sửa phối hợp: kiểm độc lập TRƯỢT' ở trên) (đã quyết, xem khối trên)

1. "0 cặp tam giác da ngoài tự cắt" tính tuyệt đối hay chỉ tính cặp THÊM so lưới nghỉ? Lưới nghỉ có sẵn 583 cặp cắt (141 quanh miệng) nên đếm tuyệt đối thì không combo miệng nào đạt. Đề nghị: dùng luật MAT-5.6 (xuyên thêm ≤ 0,1 mm), bỏ tam giác lót khuất như MAT-5.2.
2. Combo đỏ chỉ vì tồn đọng đã biết của vùng môi/mí/hàm (ALL14 môi, đỉnh tồn mí 0,338 mm, da–da mí 0,285 mm, xuyên răng–răng/lưỡi của vùng hàm) thì ghi tồn kèm số hay tính MAT-6.3 trượt? Đề nghị: ghi tồn kèm số.
3. "Mặt lật" là tiêu chí phải = 0 hay ghi chú? "Cạnh giãn ≤ 2×" hiểu là so lưới nghỉ trên mọi cạnh da ngoài — lưu ý tác giả MAT-5.7 đo jawOpen=1 một mình đã giãn cạnh khoé miệng tới 19,5× (jawForward 2,95×, jawLeft/Right 5,8×), nên tiêu chí 2× cần xem lại phạm vi (đề nghị: chấm p99 hoặc loại cạnh trong khe miệng/lót, chờ số kiểm độc lập).

### MAT-5.7 — câu hỏi mở của tác giả (đã kiểm độc lập: xem trên) (đã quyết, xem khối trên)

- (a) "Lồi cầu" là điểm nào — kiểm độc lập: lệch ≤ 2,56 mm với mọi quy tắc 10–15 mm ở ×1 (xem trên).
- (b) jawForward/Left/Right thuần làm răng dưới xuyên răng trên (cắn phủ 4,6 mm) — có cho há kèm ~3° không? (chưa quyết; ngoài tiêu chí 5.7, liên quan MAT-6.3).
- (c) Xuyên mới của vùng hàm chưa đạt ở cả 16 ca (sâu tới 2 mm, lưỡi–răng trên/túi miệng và răng–răng): kiểm độc lập tái lập đúng; ngoài tiêu chí 5.7, giao MAT-6.3.

### Các câu còn lại của mục 0

- **MAT-5.6 vòng 2, TRƯỢT chỉ vì xuyên thêm (cạnh–tam giác, cặp mới so với nghỉ, ≤ 0,1 mm).** Ba ca tác giả báo, và số của người kiểm (kiểm độc lập tái lập đúng): jawOpen 1 + Close 1: tác giả 0,323 mm, người kiểm 0,323 mm (32 cặp mới); PressLeft × 0,5: 0,223 / 0,223 mm; PressRight × 0,5: 0,218 / 0,218 mm — cả ba vẫn vượt 0,1. Người kiểm đo thêm hệ số 0,25 và 0,75 mà test tác giả chưa thử: Press ×0,25 0,268 / 0,296 mm (Trái/Phải), ×0,75 0,152 / 0,117 mm; jaw 0,5 + Close 1 0,307 mm, jaw 0,75 + Close 1 0,172 mm; kiểu không nhãn: Roll ×0,75 và ×1 tự gập 1,2–2,5 mm. Mọi tiêu chí khác ĐẠT (rò 0, Close đối xứng, khe Close 0,269 / Press 0,080 / 0,091, biên độ 15/15).
  - Hướng đã chốt (điều phối): (a) hình sửa trung gian cho núm ép môi ở hệ số 0,5, sinh cùng thủ tục như hình ở w = 1, không số riêng Antonia; (b) nếu (a) không đủ, bước chiếu tách môi sau trộn, chỉ trong vùng môi, có test chứng minh không đổi các núm đã đạt quá 0,05 mm. KHÔNG chọn: nới ngưỡng 0,1 mm, chỉ chấm ở w = 1, loại 3 ca khỏi test, giảm biên độ dưới ngưỡng.
  - Nhận định người kiểm: (a) KHÔNG đụng interface `RaVung`/`HinhSua` (mốc `kich` đã cho dựng đường gãy khúc bằng nhiều hình sửa cùng núm, `xuong_mat::tron::kich_hoat`), chỉ phá tính tuyến tính "w 0,5 = nửa trường" và nướng mức game 7.2 (nút gạt tuyến tính). Nhưng (a) KHÔNG ĐỦ vì Press vượt cả ở 0,25 và 0,75: cần ≥ 3 nút mỗi bên (+6 hình sửa, vẫn < 60) và vẫn có thể hỏng giữa các nút; không cứu Close (jaw 0,5/0,75 + Close 1) và tổ hợp Press+Close+jaw (721 cặp / 1,8 mm). Close 0,323 mm hợp (b) hơn (hoặc ép tách ngay lúc dựng hình Close cho w = 1); (b) đụng hợp đồng `xuong_mat::tron` (hiện cộng thuần Σ hình sửa) và ngân sách 1,5 ms/khung của 7.1. Khuyến nghị: Close = ép tách lúc dựng; Press = (b). Đây là nhận định, không phải kết quả đo.
- **MAT-5.6: Funnel rộng/cao.** Hộp bao lỗ 15,40 × 8,90 mm = 1,73 (kế hoạch ≤ 1,5), mô-men của tác giả 1,24. Đọc đúng chữ kế hoạch là hộp bao → trượt; chờ người dùng chốt cách đo. **Roll dời tới 25 mm** (dải 15–25 mm cách tâm miệng; 0 ở > 40 mm; vùng |s| ≤ 12 mm): đúng về hình học xoay 90° nhưng lớn so với môi đỏ dày ~5–6 mm; người kiểm chưa kết luận hợp lý, cần xem hình dựng. **Luật chung:** cổng vùng miệng 30/40 mm là hằng số TUYỆT ĐỐI, không theo rộng miệng (co giãn đầu ×1,25 → Left ở khoé còn 3,12 mm, ×1,5 → 0); biên độ/suy giảm cũng là mét tuyệt đối chọn trên Antonia; không có nhánh tên Antonia.
- **MAT-6.1, tập đỉnh tính RMS.** Tác giả tính RMS trên "vùng đích" (đỉnh có |L3| ≥ 2 % mức lớn nhất), max trên mọi đỉnh; kế hoạch không ghi. Mặc định đề xuất: giữ cách này.
- **MAT-6.1, "chạy ≤ 10 s" tính song song hay một luồng?** Người kiểm đo: song song 24 luồng 1,69 s (trung vị 3 lần); **một luồng 10,78 s** (9,39–12,59; tác giả báo ~8,8 s). Mặc định điều phối: chấm theo song song (ĐẠT), ghi số một luồng.
- **MAT-6.1, hai núm cười chưa đạt (mouthSmileLeft/Right).** Sửa ở tầng code chung trong `xuong-mat-xuong` (thêm/chia xương khoé miệng, hoặc luật trọng số tách khoé với môi dưới). Mặc định của điều phối: làm cách này sau khi MAT-5.6 vòng 2 đạt, rồi đo lại cả 24 núm. Nguyên nhân đã đo (kiểm độc lập): trọng số `teeth.B`/`jaw.L.001` chung với xương thân — không phải luật chọn xương; xem mục 2b.
- **MAT-6.1 núm cười: A hay B.** (2026-12-10) Điều phối đã cho ÁP phương án A: răng cứng bằng cấu trúc (đỉnh lưới răng chỉ nghe xương răng/hàm), kiểm cứng ≤ 0,05 mm TUYỆT ĐỐI (không dùng dạng "≤ L3 + 0,05"), lưỡi không áp; chấm chỉ trên da 3 mm / RMS 1,0; thử `nang_ngoai` 1 nếu Smile da còn > 3; vẫn ≥ 3 thì ghi "đạt 22/24, phần dư giao MAT-6.2". Tác giả đang chạy; sẽ sửa lời tiêu chuẩn MAT-6.1 trong `04_mat.md` và test `khop_l3_that`. Lưu ý: các số dưới đây là lời agent sửa, đã được kiểm độc lập ở vòng 2 (xem 'Kết quả kiểm độc lập vòng 2' ngay dưới); người dùng đã chọn A.
  - Hiện trạng sau lượt sửa luật chung (xương `teeth*`/`tongue*` không lái đỉnh da; ép nghiệm gương L/R; phạt rò `nang_ngoai` = 1,5): mouthSmileLeft/Right RMS vùng đích 0,992 mm (trước 1,223 / 0,876; ngưỡng ≤ 1,0), RMS mọi đỉnh dời 0,836, max 4,052 mm (trước 4,071 / 4,085; ngưỡng ≤ 3), rò ngoài vùng đích 2,95 mm (751 đỉnh; trước 4,05), lệch L/R p95 0,000 / max 0,147 mm (trước 1,542 / 3,428). 22 núm khác vẫn đạt (xấu đi nhiều nhất: Pucker RMS +0,05, noseSneer max +0,11). 4 tiêu chí MAT-4.4 giữ nguyên (mất trung bình 0,323 %, tệ nhất 12,01 %, 0 cổ ở da mặt, biên 15,22 mm), vẫn 177 xương. Thời gian: song song 1,0–1,25 s; một luồng 3,0–4,0 s (có ghép cặp gương).
  - Vì sao còn kẹt: max 4,05 mm nằm trên LƯỚI RĂNG (2 mảnh loại Răng, ~8 000 đỉnh); max trên da là 3,01 mm (2,92 nếu `nang_ngoai` = 1). Hình mẫu L3 của núm cười làm răng biến dạng không cứng: đỉnh chỉ nghe xương răng vẫn dời tới 2,6 mm, đỉnh trộn với xương má/cằm dời tới 9,1 mm — nghi lỗi dữ liệu nguồn. Đã thử: cả 177 xương, cho dời xương răng, đổi điều hoà, đổi cánh tay đòn, minimax tới 30 lần, phạt rò — vẫn ~4,0 mm.
  - **Phương án A — coi răng là vật cứng, chấm MAT-6.1 chỉ trên đỉnh DA:** đổi LỜI TIÊU CHUẨN của MAT-6.1 trong `04_mat.md` (tập đỉnh tính max) và test `khop_l3_that`; không đổi thuật toán. Số dự kiến: da max 3,01 mm (vẫn vượt 3 một chút) hoặc 2,92 mm nếu hạ `nang_ngoai` về 1 (khi đó phải đo lại RMS — ở mức 3 RMS lên 1,014; ở mức 1 chưa có số RMS đầy đủ); răng không chấm. Chi phí: ~0,5 lượt tác giả + kiểm. Rủi ro: biên rất mỏng (2,92 so với 3,0); cần quyết định của người dùng vì đổi tiêu chuẩn.
  - **Phương án B — thêm 2 xương "khoé răng" L/R** chỉ gắn với đỉnh lưới răng có trọng số xương da tràn sang: đổi code `xuong-mat-xuong` (lớp xương, trọng số) và tổng xương 177 → 179 (vẫn trong khoảng 150–200 của MAT-4.3; đụng câu MAT-G); phải kiểm lại MAT-4.3, MAT-4.4 và chạy lại 24 núm. Số dự kiến: CHƯA đo. Chi phí: ~1–2 lượt tác giả + 1 lượt kiểm. Rủi ro: bắt xương chạy theo biến dạng răng không cứng của dữ liệu nguồn.
  - **Đề xuất của phiên quản lý miền Mặt: A** (răng thật là vật cứng; không nên thêm xương để đuổi theo hình mẫu làm răng méo), kèm chỉnh `nang_ngoai` theo luật chung để da có biên rõ hơn dưới 3 mm; nếu da không xuống được dưới 3 mm với RMS ≤ 1,0 thì phần dư giao hình sửa MAT-6.2. Trong lúc chờ: KHÔNG đổi tiêu chuẩn.
  - Hàm quay 15° (MAT-7.3) sau khi đổi trọng số da môi–cằm: ĐÃ KIỂM, trung tính (cạnh môi max 3,75 → 3,72 mm; cằm p95 8,913 mm không đổi); xem dưới.
  - **Kết quả kiểm độc lập vòng 2 (người kiểm, `MAT-6.1.toml` vòng 2, ket_luan = "truot", chat_luong = "dat"; mã riêng `kiem_dot5`, LBS tự viết, không dùng hàm đo của bộ giải):**
    - Số tác giả được TÁI LẬP: Smile L/R RMS vùng đích 0,992 mm, max mọi đỉnh 4,052 mm, lệch L/R p95 0,0000 / max 0,147 mm; 22 núm còn lại đạt; thời gian song song 0,994 s (0,978–0,998), một luồng có ghép gương 3,04 s, một luồng giải riêng 24 núm 4,72 s; tất định từng bit (song song = 1 luồng = 3 luồng).
    - **Điều kiện 1 của phương án A — XÁC NHẬN:** max 4,052 mm nằm trên LƯỚI RĂNG (mảnh rang_duoi; đỉnh v13760 tại (27,9; 1566,4; 45,3) mm, |L3| 9,05 mm, đạt 5,06 mm). Theo mảnh: da 3,012; rang_tren 3,473; rang_duoi 4,052; lưỡi, nhãn cầu 0. Chỉ 1 đỉnh da và 9 đỉnh lưới răng sai > 3 mm.
    - **Điều kiện 2 của phương án A — XÁC NHẬN (và là đặc tính của DỮ LIỆU NGUỒN, không do cách nạp):** khớp biến đổi cứng tốt nhất (Kabsch, từng thành phần liên thông răng dưới/răng trên) giữa lưới nghỉ và nghỉ + L3 cho phần dư lớn nhất / RMS: Smile 8,904 / 0,495 mm (răng dưới), 6,923 / 0,263 (răng trên); Frown 4,782 / 0,236 và 3,904 / 0,111; Pucker 5,925 / 0,389 và 5,130 / 0,224; LowerDown 0,629, UpperUp 1,339; núm mắt/mày/má/mũi 0. Chỉ 135/3 924 đỉnh răng dưới (3,4 %) có L3 ≠ 0, tập trung ở khoé miệng (x 9–31 mm). Đỉnh chỉ nghe xương răng: L3 dời tối đa 2,60 mm; đỉnh trộn xương răng với xương môi/má (216 đỉnh): L3 dời tới 9,13 mm, lỗi giải 4,052 mm. L3 cộng thẳng vào lưới nghỉ, không qua biến đổi nào của ta.
    - **Da (cho quyết định A):** max chỉ da 3,012 mm (> 3 một chút, 0,012 mm); RMS vùng đích chỉ da 0,848. Ở `nang_ngoai` = 1,0: max da 2,920, RMS vùng 0,984 (chỉ da 0,837), max mọi đỉnh 4,033, rò 3,143 mm (mặc định 2,951). Chỉ đo Smile và Frown ở nang_ngoai = 1; 22 núm kia chưa đo.
    - **24 núm theo tiêu chí 'chỉ da' (3 mm / 1,0 mm):** RMS vùng chỉ da ≤ 1,0: 24/24; max chỉ da ≤ 3: 22/24 (Smile trượt 0,012 mm ở nang_ngoai = 1,5). Phép kiểm 'lưới cứng vẫn cứng' (Kabsch sau khớp, mm): 13/24 núm vượt 0,05 tuyệt đối (Smile 5,273; Pucker 3,370; Frown 2,501; UpperUp 1,234; LowerDown 0,836; noseSneer 1,521; cheekSquint 0,173); chỉ 6/24 vượt hình mẫu L3 hơn 0,05 mm (LowerDown, noseSneer, cheekSquint L/R; hai núm sau có L3 cứng mà nghiệm làm răng lệch vì đỉnh lưới răng nghe xương da). Ngưỡng tuyệt đối 0,05 mm không đạt được; nên đo 'Kabsch(sau khớp) ≤ Kabsch(L3) + 0,05' (18/24 đạt) hoặc phải tách đỉnh trộn.
    - **Luật trọng số mới (MAT-4.4 `[sua_nho_2]`, đạt):** luật chung (theo gốc tên teeth/tongue + đỉnh có cạnh da); 101 đỉnh da đổi (TV trung bình 0,145, lớn nhất 0,301), 0 đỉnh lưới răng đổi, 0 đỉnh da mất hết xương, không đổi đột ngột (TV giữa đỉnh kề tăng ≤ 0,273); 4 tiêu chí giữ (mất 0,339 % / 12,01 %, 0/5 248 cổ, biên 15,22 mm); đối xứng trọng số max 0,0094 (hoà hạng 8/9).
  - **Quyết định người dùng (qua điều phối): "Chọn A"**, kèm điều kiện: chỉ áp dụng sau khi người kiểm xác nhận hai điều trên (ĐÃ XÁC NHẬN cả hai). Phương án B bỏ (không thêm xương khoé răng). Ngưỡng da KHÔNG nới (3 mm / 1,0 mm). Nếu da không xuống dưới 3 mm với RMS ≤ 1,0 thì MAT-6.1 ghi "đạt 22/24, phần dư hai núm cười giao MAT-6.2", không tự coi là đạt. Hiện trạng: da max 3,012 mm ở nang_ngoai = 1,5 (chưa đạt); 2,920 mm ở nang_ngoai = 1,0 (đạt cho Smile, nhưng 22 núm kia chưa đo ở mức đó). Kế tiếp: đo 24 núm ở nang_ngoai = 1 (luật chung, không riêng núm cười) rồi quyết; chọn dạng kiểm cứng (tuyệt đối 0,05 không đạt, xem trên). Lời tiêu chuẩn trong `04_mat.md` sẽ sửa ở lượt giấy tờ cuối đợt (người kiểm không sửa file đó). Trong lúc chờ MAT-6.1 vẫn "truot" theo tiêu chí hiện hành.
- **MAT-O** (cây cha cằm/hàm), **MAT-L, MAT-M, MAT-N** còn chờ: xem `mat_cau_hoi.md`. (MAT-O đã quyết, xem khối trên; MAT-L: mốc 'môi dưới' = viền môi, đã quyết; MAT-M, MAT-N vẫn chờ.) Hai câu MAT-6.1 ở trên cũng nằm ở đó (câu MAT-Q).

## 1. Tóm tắt

- **Cập nhật đợt 17 (2026-12-12): 44 biên bản: 43 đạt, 1 trượt (MAT-10.1).** Xem mục "Đợt 17". Dòng tiếp theo là đếm đợt 16.
- **Cập nhật đợt 16 (2026-12-12): 43 biên bản: 39 đạt, 4 trượt (MAT-5.2, 6.1, 6.3, 10.1); chưa có biên bản: MAT-0.0.** Đợt 16 thêm MAT-5.5/5.6/5.7 (đạt lại, không hồi quy), MAT-7.2 và MAT-8.3 đạt; MAT-6.3 trượt riêng điểm ngoài lưới. Hai dòng sau là đếm cũ (đợt 14 và 12), giữ để tra cứu.
- Trên 44 mục (đếm theo `ket_luan` trong `kiem/bien_ban/MAT-*.toml`: 43 biên bản; cập nhật đợt 14): **35 đạt** (đợt 14 thêm MAT-4.4 vòng 3; đợt 13 thêm MAT-7.3, MAT-9.2, MAT-99.1; MAT-6.2 đạt ở w=1, w trung gian vượt chờ quyết; MAT-7.1 đạt; MAT-8.1, MAT-8.3, MAT-8.4 đạt theo cách chấm dùng tạm, chờ xác nhận), **8 trượt**: MAT-5.5 (vòng 3, lúm 2,89 mm theo pháp tuyến thô), MAT-10.1 (bảng thiếu số), MAT-5.2 (da–da 0,285 ghi tồn; đỉnh tồn lún thêm 0,338 mm), MAT-5.6 (vòng 8, cấu hình có răng), MAT-5.7 (vòng 2, hàm–môi jawLeft/Right/Forward), MAT-6.1 (22/24, max da Smile 3,152 > 3), MAT-6.3 (18/20, combo 0 và 18), MAT-7.2 (mouthClose); **1 chưa có biên bản** (MAT-0.0). Chi tiết cũ của đợt 12: **33 đạt** (MAT-6.2 đạt ở w=1, w trung gian vượt chờ quyết; MAT-7.1 đạt; MAT-8.1, MAT-8.3 và MAT-8.4 đạt theo cách chấm dùng tạm, chờ xác nhận), **8 trượt**: đợt 12: MAT-5.7 vòng 2 (hàm–môi jawLeft/Right/Forward, mượt chỉ C0), MAT-7.3 (chưa kết luận: định nghĩa tập môi–cằm), MAT-7.2 vòng 2 (kiểm hình học chưa cài; RollUpper không tái lập) và MAT-9.2 vòng 2 (chưa kết luận: "thứ xuất" chưa tồn tại), cùng MAT-5.2 (khe đạt, da–da 0,285 ghi tồn theo quyết định người dùng, còn đỉnh tồn lún thêm 0,338 mm so 0,001; điều phối hỏi người dùng sáng 2026-12-11), MAT-5.6 vòng 8 (ở cấu hình thật có răng: Close × jaw 28/328 ô hỏng 0,329 mm, Press × jaw nhỏ 0,895 mm, Roll/Up/Down w < 0,15 0,521 mm), MAT-6.1 (đạt 22/24, max da Smile 3,152 > 3; phần dư giao 6.2) và MAT-6.3 (lời hiện tại: 0 cặp tuyệt đối không đạt được vì lưới nghỉ 583 cặp; theo cách đếm thêm 18/20 đạt, trượt combo 0 và 18); **3 chưa có biên bản** (MAT-0.0 kế hoạch ghi xong, MAT-10.1 (chờ 7.2, 7.3, 8.1, 9.2 + các mục trượt), MAT-99.1).
- **Kiểm độc lập đợt này (2026-12-10):** MAT-5.1/5.4/5.5 **đạt** (biên độ mày 5–6 mm, mũi lên 3,83, nheo má 3,00, phồng 7,00, lúm 3,69 theo −z, kéo 5,00; đối xứng max 0,00028 mm = nhiễu f32; xuyên thêm 0 cặp ở 0,25–1 trừ 2 cặp sâu 0,0003 mm ở mouthStretchLeft ×1 và tổ hợp có nó; mí không bị đẩy vào nhãn cầu; phồng má không dời gờ môi < 8 mm). Ghi chú: biên độ và bán kính là mét tuyệt đối (không bất biến co giãn đầu), bên phải = gương hàm trái, Dimple/Stretch mở khe môi 0,41–0,79 mm, Dimple đo −z có lợi (theo pháp tuyến không đạt); xem `mat_cau_hoi.md` câu MAT-R. MAT-4.4 `[sua_nho_2]` đạt. MAT-6.1 vòng 2: trượt (xem mục 0).
- Điều phối cho phép chạy MAT-5.1–5.5 song song. Đang chạy tác giả 5.1/5.4/5.5 (mày, mũi, má); 5.2/5.3 (mí, nhãn cầu) mở sau. Quy tắc chất lượng code mới của người dùng: file ≤ 300 dòng, hàm ≤ 100 dòng, biên bản có dòng `chat_luong`; lượt dọn gom sau MAT-6.3.
- Quyết định đã chốt (người dùng, qua điều phối, nguyên văn "Chấp nhận xuyên thêm"): tiêu chí xuyên môi MAT-5.6 = xuyên THÊM so với lưới nghỉ ≤ 0,1 mm, đo kiểu cạnh–tam giác (cặp giao cắt mới), tính cả vùng khoé. Xuyên sẵn của lưới nghỉ (0,69 mm vùng môi, 0,47 mm sát khoé) là tồn của lưới nguồn, không sửa lưới. Lời tiêu chuẩn trong `04_mat.md` sẽ sửa ở lượt giấy tờ cuối đợt.
- Lượt sửa nhỏ MAT-4.4 (đối xứng trọng số, bù không áp vùng môi, `hang_rigify`/`y_moi_duoi` trả `Result`, bỏ mã chết) đã được kiểm lại độc lập: **đạt** (mục `[sua_nho_1]` cuối `MAT-4.4.toml`). 4 tiêu chí giữ nguyên (tổng lệch 4,56e-8; ≤ 8 ảnh hưởng; mất 0,352 % / tệ nhất 12,01 %; 0/5 248 đỉnh da mặt có cổ, biên 15,22 mm). Đối xứng p95 0,183 → 0,0000, max 0,643 → 0,0094 (14 đỉnh nằm trên mặt phẳng giữa, trọng số xếp hạng 8 và 9 hoà tuyệt đối nên cắt không thể đối xứng; không phải lỗi). Đỉnh môi dưới v27336 không còn bị bù. Không đổi: cây cha cằm/hàm (cằm lệch khỏi hàm p95 8,91 mm, câu MAT-O) và 3/5 dáng có mất tệ nhất > 15 % (câu MAT-N). Số tác giả sửa báo mà người kiểm chưa tái lập: cạnh môi giãn tối đa 2,10 mm (đo 3,75 mm).
- Trong 21 mục chưa làm có MAT-0.0. Kế hoạch ghi nó là "xong" (Python khảo sát, `pytest bo_xuong/tests/test_arkit.py` 7/7), nhưng nó không có biên bản kiểm. Biên bản MAT-0.3 chỉ xác nhận lại 7/7.
- Đường găng: MAT-4.1–4.4 đạt; **MAT-5.6 vòng 7 trượt riêng Close trung gian × jawOpen nhỏ** (vòng 5 đạt: Press 0,230 / 0,292; Roll 60,4 / 66,9 %; ALL14 giới hạn đã biết). **MAT-6.1 đạt 22/24, MAT-6.2 đạt** (Smile da 0,0154 mm sau sửa; khe Eyes big +1 0,000). MAT-6.3 trượt chờ quyết cách chấm. **MAT-7.1 đạt** (tốc độ 0,14 ms mặt thật / 0,4 ms rig chuẩn). 8.3 và 8.4 đã kiểm (đạt, cách chấm dùng tạm). Tiếp: 10.1 (tác giả dừng: chờ 7.2 đang làm, 7.3 vướng MAT-O, 8.1, 9.2; và đòi 'xuyên môi/mí = 0' nên không đạt được khi 5.2/5.6 còn trượt); MAT-5.2 còn đỉnh tồn chờ quyết, không chặn đường găng.
- Quyết định người dùng 2026-12-10 (qua điều phối, "okie, accepted, please keep going"): khe Press 0,3; môi đỏ = phần nhìn thấy lúc nghỉ; ALL14 giới hạn đã biết; da–da MAT-5.2 0,285 ghi tồn (kiểm độc lập xác nhận).
- Ba mục ngoài đường găng đã đạt sớm: MAT-7.4 (VRM), MAT-8.2 (chớp), MAT-9.1 (vùng nếp).
- Cột "trạng thái" trong `04_mat.md` chưa cập nhật: mọi mục vẫn ghi "chưa" trừ MAT-0.0.

## 2. Bảng 44 mục

Lệnh kiểm là lệnh chính trong biên bản. Mọi lệnh chạy trong `D:\single-person-v4\xuong`. Biên bản nằm ở `xuong/kiem/bien_ban/`.

| ID | Tên mục | Trạng thái | Lệnh kiểm | Kết quả | Biên bản |
|---|---|---|---|---|---|
| MAT-0.0 | Khảo sát + lái ngay 37 núm bằng Python | **đạt** (vòng 1, đợt 17) | `pytest bo_xuong/tests/test_arkit.py` | 7 passed, 0 skip, thoát 0 | MAT-0.0.toml |
| MAT-0.1 | Interface `kieu.rs` + `gia.rs` | đạt | `cargo test -p xuong-mat` | 18/18 test; 52 tên ARKit trùng Python từng ký tự và đúng thứ tự | MAT-0.1.toml |
| MAT-0.2 | Khung 7 crate con | đạt | `cargo test -p <crate>` (8 crate, chạy từng cái) | 70 test xanh, 8/8 crate; 0 cảnh báo code MAT | MAT-0.2.toml |
| MAT-0.3 | Python sinh golden 37 núm | đạt | `python xuong/vang_py/sinh_mat.py` + `pytest bo_xuong/tests/test_arkit.py` | 370 lưới (37×2×5), chạy lại trùng bit (lệch 0,0); 15/15 sha256 nguồn khớp; pytest 7/7 | MAT-0.3.toml |
| MAT-1.1 | Bảng 52 núm + đối xứng + đặc tả | đạt | `cargo test -p xuong-mat` | 52/52 tên khớp; 20 cặp L/R, 0 đổi bên sai; hướng lệch Python tối đa 2,9e-8 | MAT-1.1.toml |
| MAT-1.2 | Công thức lái ngay + áp | đạt (trên đáp án giả) | `cargo test -p xuong-mat --test vang_mat` | 370 lưới; lệch tối đa 5,98e-8 m (f32), 2,2e-16 m (f64); ngưỡng 1e-6 m | MAT-1.2.toml |
| MAT-1.3 | Báo cáo khả năng | đạt (trên đáp án giả) | `cargo test -p xuong-mat --test kha_nang_that` | Rust ra 37 ngay / 8 cần xương / 7 cần xương + sửa, trùng Python; 0 núm lệch mức | MAT-1.3.toml |
| MAT-1.4 | Cặp đỉnh gương + đo đối xứng | đạt | `cargo test -p xuong-mat --test doi_xung_that` | 13 704/13 704 đỉnh mặt có cặp (100 %); p95 0 mm, max 0,00024 mm; toàn lưới 36 030/36 030 | MAT-1.4.toml |
| MAT-1.5 | Bảng ngưỡng biên độ + combo 20 | đạt | `cargo test -p xuong-mat --lib -- bien_do` | đủ 52 dòng, 20 combo, 0 trùng, 0 lệch so với kế hoạch | MAT-1.5.toml |
| MAT-2.1 | Trắc địa + mặt nạ Gauss | đạt (vòng 3) | `cargo test -p xuong-mat-hinh --offline` | ~71 triệu cặp, 0 cặp vượt 3 % (max 2,11 %); 1 nguồn 15 k đỉnh chậm nhất 8,47 ms (ngưỡng 20) | MAT-2.1.toml |
| MAT-2.2 | Khung đỉnh | đạt | `cargo test -p xuong-mat-hinh` | trực chuẩn lệch max 8,9e-8; xoay 37° lệch 2,2e-7 m (ngưỡng 1e-6) | MAT-2.2.toml |
| MAT-2.3 | Toán tử trượt / phồng / xoay | đạt | `cargo test -p xuong-mat-hinh --offline` | trượt sai tương đối max 1,1e-4; phồng 5 mm lệch ≤ 0,001 mm; xoay lệch 7,5e-5 mm; 15 ca xấu, 0 panic | MAT-2.3.toml |
| MAT-2.4 | Ràng buộc khép | đạt | `cargo test -p xuong-mat-hinh --offline` | khe 8 mm về 0,100 mm; xuyên 0; fuzz 600 ca trong tầm kế hoạch: 0 vi phạm | MAT-2.4.toml |
| MAT-2.5 | Chuyển dáng L3 | đạt (trên lưới giả) | `cargo test -p xuong-mat-hinh --offline` | 12/12 dáng khe sau 0,250 mm (ngưỡng 0,3); mặt gốc lệch L3 0,024 mm (ngưỡng 0,05); fuzz 600: 0 vi phạm | MAT-2.5.toml |
| MAT-3.1 | Tách lưới riêng | đạt (vòng 2) | `cargo test -p xuong-mat-tach` (+ `XUONG_VANG_BAT_BUOC=1`) | 9 mảnh; tổng 36 030 đỉnh / 71 980 tam giác, không mất không nhân; khứ hồi 100 % | MAT-3.1.toml |
| MAT-3.2 | Lọc đỉnh lạc nhóm | đạt | `cargo test -p xuong-mat-tach --offline` | `DEF-tongue` bỏ 52 đỉnh (không phải ~18); toàn bộ bỏ 87 đỉnh ở 11 nhóm; sau lọc mỗi nhóm còn 1 khối | MAT-3.2.toml |
| MAT-3.3 | Xương riêng mắt/răng/lưỡi | đạt | `cargo test -p xuong-mat-tach --offline` | tâm mắt lệch 0,055 mm (ngưỡng 0,5); quay 35° đổi bán kính ≤ 0,000006 mm; răng dưới + lưỡi lệch cứng 1,2e-7 m | MAT-3.3.toml |
| MAT-4.1 | 83 xương rigify | **đạt** (kiểm độc lập vòng 2, đợt 12; mở lại theo quyết định 2026-12-11) | `cargo test -p xuong-mat-xuong --offline --release` | 83 xương; lệch Python max 5,24e-8 m (153 điểm); 41 xương cha `jaw`, cây con jaw 51 (16 `moi.trong`, 2 `moi.khoe`); `cheek.B.*.001` giữ `head` (ép sang jaw: 4.4 tệ nhất 28,99 %); MAT-4.4 12,01 % | MAT-4.1.toml |
| MAT-4.2 | Đường trên bề mặt | đạt (vòng 3) | `cargo test -p xuong-mat-xuong --offline --release` | 16 đường cách da max 0,027 mm (nghỉ), 0,047 mm (4 dáng khác); qua mốc lệch 0 mm | MAT-4.2.toml |
| MAT-4.3 | Rải lớp xương mới | đạt (vòng 2) | `cargo test -p xuong-mat-xuong --offline --release` | 177 xương (83 + 94); đều theo cung thật ≤ 7,5 % (ngưỡng 15 %); xương bờ mí cách da 0,00013 mm | MAT-4.3.toml |
| MAT-4.4 | Trọng số + cắt 8 ảnh hưởng + mặt nạ vùng mặt | **đạt** (vòng 3, đợt 14; vòng 2 trượt ở `[vong_2]`, vòng 1 đạt ở `[vong_1]`) | `cargo test -p xuong-mat-xuong --offline --release --test gian_ham_that` + mã `kiem13_b1.rs`, `kiem14.rs` | tổng hàng lệch 4,56e-8, ≤ 8 ảnh hưởng, mất 0,323 % / tệ nhất 12,01 %, 0 đỉnh da mặt có cổ, cổ cao nhất viền − 15,9 mm; há 25° và 11,63°: 0 cạnh > 1,5× (tệ nhất 1,315× / 1,149× = gốc); cúi 35° 56 cạnh > 2× (gốc 56); ngửa 30° 0; phối ngửa30+nghiêng20+xoay45 72 (gốc 69); bước nhảy trọng số = gốc | MAT-4.4.toml |
| MAT-5.1 | Vùng mày | **đạt** (kiểm độc lập) | `cargo test -p xuong-mat-vung --offline --release --lib -- may mui ma:: vung` ; `--test vung_that -- --nocapture` | biên độ browDown 5,00 (hạ 4,79) / InnerUp 6,00 / OuterUp 6,00 (sàn 4); đối xứng max 0,00028 mm; rò 0 ngoài 26,9 mm; 0 cặp cắt mới ở 0,25–1; biên độ tuyệt đối theo mét | MAT-5.1.toml |
| MAT-5.2 | Vùng mí | **đạt** (vòng 2, đợt 17; vòng 1 trượt ở `[vong_1]`) | `cargo test -p xuong-mat-vung --offline --release --test mat_that --test mi_xuyen_that` + mã `kiem_dot17\b` (kb.exe) | khe blink 0,140 / 0,240 mm; đỉnh sạch 0,210 mm; đỉnh tồn lún thêm 0 (lưới), <= 0,038 mm (ngẫu nhiên); da–da 0/252 ca; đối xứng 0,0002 mm; dựng 1,1–1,4 s, 238 hình | MAT-5.2.toml |
| MAT-5.3 | Vùng nhãn cầu | **đạt** (kiểm độc lập; ghi chú định nghĩa tâm quay) | `cargo test -p xuong-mat-vung --offline --release --test mat_that` | góc lên 25,001 / xuống 30,000 / ra, vào 35,000 (≤ 0,001); mí trên theo nhìn xuống 71,8 % (quanh tâm khớp 59,7 %) ≥ 40; đối xứng, rò, tuyến tính, quay cứng | MAT-5.3.toml |
| MAT-5.4 | Vùng mũi | **đạt** (kiểm độc lập) | như 5.1 | cánh mũi lên 3,83 (sàn 2,5); đối xứng max 0,00028 mm; rò 0 ngoài 17,1 mm; 0 cặp cắt mới | MAT-5.4.toml |
| MAT-5.5 | Vùng má | **đạt** (vòng 4, đợt 15; xác nhận lại đợt 16, không vòng mới) | `cargo test -p xuong-mat-vung --offline --release --test vung_that` + mã `kiem13_ma.rs` | lúm pháp tuyến đỉnh thô 3,978 mm cả hai má (≥ 3), cheekPuff +7,000 mm, môi đứng yên 0,0000 mm, 0 xuyên mới > 0,1 mm | MAT-5.5.toml |
| MAT-5.6 | Vùng môi | **đạt** (vòng 9, đợt 15; xác nhận lại đợt 16) | `cargo test -p xuong-mat-vung --offline --release --test moi_that` + mã `kiem12_*`, `kiem15_*`, `kiem16_f` | gỡ cài 143 → 0; xuyên tuyệt đối 0 ở mọi lưới quét; khe Close 0,360, Press 0,289/0,260; Roll 70,2/64,1 %; Funnel 40,9 mm² rộng/cao 1,29; Roll gập cục bộ 14/4 (không cấm, nên sửa) | MAT-5.6.toml (vòng 9 ở đầu; `[vong_8]` … bên dưới) |
| MAT-5.7 | Vùng hàm | **đạt** (vòng 3, đợt 15; xác nhận lại đợt 16) | `cargo test -p xuong-mat-vung --offline --release --test ham_that -- --nocapture --test-threads 1` + mã `kiem12_*`, `kiem15_c` | 0 xuyên hàm–môi; khe 26,64/26,26/25,16; giãn jawOpen 2,114× (≤ 5×), + Close 3,733×, jawL/R 1,353×, jawF 1,181× (≤ 2×); C1 ≤ 2,43 | MAT-5.7.toml |
| MAT-5.8 | Vùng lưỡi | **đạt** (kiểm độc lập vòng 1, 2026-12-10; có ghi chú cổng) | `cargo test -p xuong-mat-vung --offline --release --test luoi_that -- --nocapture` | đầu lưỡi qua môi 18,74 / 19,32 / 18,92 mm ở jawOpen 0,3 / 0,5 / 1 (≥ 15; cách đo khác theo z 18,3–18,9; theo hướng thè 17,3 / 16,8 / 13,8); 5 đốt; khép hàm 0 cặp xuyên răng, lưỡi ra 0,00 mm (≤ 2; g0 = 0 vì khoảng trống nghỉ 0,343 mm, tongueOut vô tác dụng khi jawOpen < 0,22); không cộng hàm lần hai (≤ 1,2e-4 mm); ngoài tiêu chí: jawOpen = 1 còn 25 cặp xuyên răng sâu 1,07 mm; ×0,8 qua môi 14,99 | MAT-5.8.toml |
| MAT-6.1 | Khớp bảng lái theo L3 | **đạt** (vòng 4, đợt 17; vòng 3 trượt 22/24) | `cargo test -p xuong-mat-khop --offline --release --test khop_l3_that` | 24/24; Smile max da 2,038 (đợt 16: 3,149); RMS <= 0,709; răng 0,000; 1,75 s song song | MAT-6.1.toml |
| MAT-6.2 | Hình sửa từ phần dư | **đạt** (vòng 2, đợt 17) | `cargo test -p xuong-mat-khop --offline --release --test sua_that` | 24/24; max 0,0103 mm; RMS < 0,0001; khe Eyes big 0,000 | MAT-6.2.toml |
| MAT-6.3 | Hình sửa phối hợp | **đạt** (vòng 5, đợt 17; vòng 4 trượt ở `[vong_4]`) | `cargo test -p xuong-mat-khop --offline --release --test phoi_that` + mã `kiem17_phoi.rs`, `kiem17_thap.rs` | 0 cặp > 0,1 mm mọi điểm; giãn <= ngưỡng ở a, b >= 0,125; w < 0,125 = giãn núm đơn (ghi tồn); 43 hình; sinh 16,7–18,4 s | MAT-6.3.toml |
| MAT-7.1 | Trộn toàn mặt | **đạt** (vòng 2, đợt 17) | `cargo test -p xuong-mat-khop --offline --release --test tron_that` + `-p xuong-mat --test tron_toc_do` | 52/52; mặt thật 0,157 ms (307 hình); rig chuẩn 0,418–0,525 ms | MAT-7.1.toml |
| MAT-7.2 | Nướng mức game | **đạt** (vòng 6, đợt 17) | `cargo test -p xuong-mat-khop --offline --release --test nuong_that` + `kiem16_nuong.rs` | 52/52; Close 0,035 mm; nướng 9–15 ms; đường chéo Close lệch 0,64/0,89/0,64 mm (tồn có kế hoạch) | MAT-7.2.toml |
| MAT-7.3 | Luật chặn B1 (môi dưới khi cúi đầu) | **đạt** (vòng 3, đợt 14; vòng 2 đạt ở `[vong_2]`, vòng 1 trượt ở `[vong_1]`) | `cargo test -p xuong-mat-xuong --offline --release --test b1` + mã `kiem13_b1.rs` | tập 189 đỉnh lệch 0,00036 mm (10 tư thế tên + 300 ngẫu nhiên × 7 góc há; gốc 6,54 mm); cổ cao nhất thấp hơn viền môi dưới 15,9 mm; đo lại sau sửa 4.4: không đổi | MAT-7.3.toml |
| MAT-7.4 | Bảng ARKit → 18 preset VRM 1.0 | đạt | `cargo test -p xuong-mat --lib -- vrm_preset` | 18/18 tên đúng chính tả VRM 1.0; 17/17 preset (trừ neutral) có núm; trọng số 0,15–1,0 | MAT-7.4.toml |
| MAT-8.1 | Nhìn theo + liếc nhỏ | **đạt** (cách chấm dùng tạm: trục = đỉnh giác mạc, kẹp theo thành phần, hội tụ chấm với liếc tắt; kiểm độc lập 2026-12-11) | `cargo test -p xuong-mat-song --offline --release --test nhin_theo_that` | hội tụ 1 m/20° 0,0048 mm (đầu quay/dời 0,0064); kẹp 35/24,96/−29,98°; liếc 0,50–2,0°, 1,563 lần/s, cửa sổ trượt 1 s: 1–3; 0 cấp phát, 194 ns/khung; tất định | MAT-8.1.toml |
| MAT-8.2 | Chớp tự động | đạt | `cargo test -p xuong-mat-song` | 6 seed lạ: khoảng cách trung bình 3,985–4,017 s (4 ± 0,5); 150 lần chớp/10 phút; đóng 60 ms, mở 90 ms; trùng bit | MAT-8.2.toml |
| MAT-8.3 | Âm vị → viseme → núm | **đạt** (vòng 3, đợt 16) | `cargo test -p xuong-mat-song --offline --release --test viseme_that` + mã `kiem16_viseme.rs` | 0 lật (15 viseme × 21 mức); PP khe 0,289 mm (mọi cột và luật bỏ cột); P/B/M → PP; jaw ≤ 0,2; 1 phút 0,247 ms | MAT-8.3.toml |
| MAT-8.4 | Đồng phát âm | **đạt** (cách chấm dùng tạm; 24 fps không đạt được) | `cargo test -p xuong-mat-song --test dong_phat_that` | âm 40 ms min 0,902–0,939 (30–120 fps); đạo hàm 24,50 /s; PP khe 0,415–0,457 mm; 1 phút 0,15–0,18 ms (không tính BoTron); tuyến tính 1/10/60 phút | MAT-8.4.toml |
| MAT-9.1 | Vùng nếp + trọng số theo núm | đạt | `cargo test -p xuong-mat-nep` | `browInnerUp`=1 → trán ngang 1,0, 7 vùng còn lại 0; 8/8 vùng có mặt nạ UV (dữ liệu giả); 12 test xanh | MAT-9.1.toml |
| MAT-9.2 | Độ nén cạnh | **đạt** (vòng 3, đợt 13; vòng 1–2 trượt ở `[vong_N]`) | `cargo test -p xuong-mat-nep --offline --release --test nen_canh_that -- --nocapture` + mã `kiem12_92*.rs` | nén 20 % → 1,0, giãn → 0; p95 `do_dam` 8 vùng 0,0178 / 0,0216 / 0,0183 ms (≤ 0,3); đủ mọi đỉnh 0,27–0,34 ms chỉ in; 0 cấp phát; `gop` sai độ dài → Err; chưa có yêu cầu nối sang miền xuất | MAT-9.2.toml |
| MAT-10.1 | Tổng kiểm miền | **trượt** (vòng 2, đợt 17) | `cargo run -p xuong-mat --offline --release --example do_mat -- --chay-test --bat ham,phoi_hop` (1031 s) | bảng đủ số, 0 chưa chạy, đã ghi `04_mat.md` mục 9; còn 1 dòng TRƯỢT (5.7/ham_xuyen_that, ngoài lời) -> thoát 1; cổng thiếu --bat | MAT-10.1.toml |
| MAT-99.1 | File cổng `mat.toml` | **đạt** (vòng 1, đợt 13) | `cargo run -p xuong-kiem --offline -- cong --mien mat --muc <ID>` | 44 cổng = 44 mục; 3 cổng chạy thật ĐẠT (7.4, 1.1, 99.1); 0 `--test` thiếu, 0 bộ lọc không khớp; thiếu `XUONG_VANG_BAT_BUOC=1` | MAT-99.1.toml |

## 2b. MAT-6.1 — kết quả tác giả + kiểm độc lập vòng 1 (TRƯỢT)

- **Crate** `xuong-mat-khop`. Thuật toán: Levenberg–Marquardt 6 bậc mỗi xương (dời + xoay), Jacobian thưa theo ≤ 8 ảnh hưởng/đỉnh, Cholesky dày tự viết, điều hoà Tikhonov, 4 lần nâng trọng số kiểu Lawson để hạ sai số lớn nhất; chọn xương khi ≥ 25 % tổng trọng số rơi vào vùng đích. Không cần crate ngoài. TRS lưu theo hệ thế giới quanh đầu xương nên không phụ thuộc cây cha (chốt MAT-O không phá interface).
- **Lưới giả có nghiệm biết trước:** RMS 3,6e-6 mm, max 1,5e-5 mm.
- **Dữ liệu thật** (Antonia, mặt gốc, L3 từ `vang/nguon/mat_l3.npz`, 177 xương, mọi xương mặt là ứng viên vì chưa có vùng 5.x): thời gian 2,0 s song song / ~8,8 s một luồng (ngưỡng 10 s).
- **Bảng 24 núm theo phép đo của người kiểm** (LBS tự viết; vùng đích = đỉnh |L3| ≥ 2 % mức lớn nhất; ngưỡng RMS vùng đích ≤ 1,0, max ≤ 3 mm; mọi số mm). Số của tác giả tái lập đến 3 chữ số:

| Núm | Xương chọn | RMS vùng đích | RMS mọi đỉnh bị dời | max mọi đỉnh | Rò ngoài vùng đích (max; số đỉnh > 0,05 mm) | Đạt |
|---|---|---|---|---|---|---|
| eyeBlinkLeft | 23 | 0,568 | 0,458 | 1,292 | 1,127; 299 | đạt |
| eyeSquintLeft | 13 | 0,352 | 0,260 | 0,759 | 0,717; 330 | đạt |
| eyeWideLeft | 24 | 0,316 | 0,243 | 0,966 | 0,782; 257 | đạt |
| eyeBlinkRight | 23 | 0,567 | 0,457 | 1,323 | 1,130; 299 | đạt |
| eyeSquintRight | 13 | 0,352 | 0,260 | 0,759 | 0,717; 330 | đạt |
| eyeWideRight | 24 | 0,316 | 0,243 | 0,966 | 0,782; 257 | đạt |
| mouthPucker | 64 | 0,827 | 0,705 | 2,976 | 2,580; 612 | đạt |
| **mouthSmileLeft** | 66 | 1,223 | 1,124 | 4,071 | 4,046; 795 | **KHÔNG** |
| **mouthSmileRight** | 66 | 0,876 | 0,723 | 4,085 | 3,377; 729 | **KHÔNG** |
| mouthFrownLeft | 47 | 0,566 | 0,901 | 1,699 | 1,625; 4455 | đạt |
| mouthFrownRight | 47 | 0,568 | 0,901 | 1,699 | 1,625; 4455 | đạt |
| mouthLowerDownLeft | 32 | 0,282 | 0,235 | 0,869 | 0,869; 239 | đạt |
| mouthLowerDownRight | 32 | 0,282 | 0,235 | 0,869 | 0,869; 238 | đạt |
| mouthUpperUpLeft | 22 | 0,255 | 0,199 | 0,740 | 0,653; 480 | đạt |
| mouthUpperUpRight | 22 | 0,255 | 0,198 | 0,723 | 0,646; 480 | đạt |
| browDownLeft | 20 | 0,427 | 0,267 | 1,356 | 0,849; 347 | đạt |
| browDownRight | 20 | 0,427 | 0,267 | 1,356 | 0,849; 347 | đạt |
| browInnerUp | 35 | 0,586 | 0,367 | 1,552 | 0,963; 629 | đạt |
| browOuterUpLeft | 18 | 0,476 | 0,304 | 1,303 | 0,808; 362 | đạt |
| browOuterUpRight | 18 | 0,476 | 0,304 | 1,303 | 0,808; 362 | đạt |
| cheekSquintLeft | 16 | 0,509 | 0,309 | 1,240 | 0,698; 537 | đạt |
| cheekSquintRight | 16 | 0,509 | 0,309 | 1,240 | 0,698; 537 | đạt |
| noseSneerLeft | 22 | 0,466 | 0,431 | 1,406 | 1,406; 732 | đạt |
| noseSneerRight | 22 | 0,467 | 0,432 | 1,416 | 1,416; 733 | đạt |

  Lệch L/R của nghiệm xương (p95 / max mm): eyeBlink 0,038 / 0,124; eyeSquint, eyeWide, brow*, cheekSquint ≈ 0; mouthFrown 0,021 / 0,100; mouthLowerDown 0,030 / 0,089; mouthUpperUp 0,030 / 0,063; noseSneer 0,042 / 0,163; mouthPucker tự đối xứng 0,026 / 0,235; **mouthSmile 1,542 / 3,428** (L3 nguồn đối xứng p95 0,001 / max 0,100). 22/24 đạt, 2 núm cười chưa đạt (max 4,07 / 4,09 mm; RMS trái 1,223).
- **Nguyên nhân tác giả nêu:** đỉnh môi dưới v31111 nghe 3 xương, trong đó có xương khoé miệng mà Smile kéo mạnh; bộ xương + trọng số hiện tại không tách được khoé miệng với môi dưới. L/R lệch nhau vì lần minimax được chọn khác nhau.
- **Kiểm độc lập (2026-12-10, `MAT-6.1.toml`): `ket_luan = "truot"`, `chat_luong = "dat"`.** Thời gian song song (24 luồng) 1,69 s trung vị (3 lần); **một luồng 10,78 s** (9,39–12,59; tác giả báo ~8,8 s) — vượt 10 s nếu tính một luồng (chấm theo song song như điều phối). Tất định: 2 lần chạy trùng từng bit; song song = một luồng từng bit. Rò ngoài vùng đích: Frown 1,63 mm (4 455 đỉnh > 0,05), Smile trái 4,05 (795), Smile phải 3,38, Pucker 2,58, các núm khác ≤ 1,42 mm. RMS mọi đỉnh bị dời: đều ≤ 1,0 trừ Smile trái 1,124. Cholesky tự viết: ngang Gauss có chọn trụ với ma trận gần suy biến tới ~1e-15, trả `Err` (không panic/NaN) ở trụ ≤ 0; hàng da có xương lặp (vd [1, 1]) cho `Err` "không xác định dương" gây hiểu lầm. 60+ ca đầu vào xấu: không panic.
- **Nguyên nhân hai núm cười (đo):** lỗi dồn ở đỉnh L3 ≈ 0 mà bị kéo 3,3–3,5 mm: vùng góc hàm (v32453, v13311, v6174, v15656; x 26–35 mm, y 1525–1533 mm) nặng ở `jaw.L.001` (0,38–0,62, xương ĐƯỢC dời, chung với neck/head không dời), và đỉnh môi dưới/cằm (v31111, v13760 …) có 0,29–0,50 trọng số ở `teeth.B`/`teeth.T` (xương thân, không dời) nên chỉ tới ≤ 71 % đích. Cho phép MỌI xương mặt (177) hay hạ `ty_le_chon` 0,10/0,05 **không cải thiện** (max 4,05–4,08 mm): nguyên nhân là cấu trúc trọng số, không phải luật chọn xương. Hướng luật chung: giảm trọng số `teeth.*` trên da môi dưới–cằm–khoé (há hàm đã có xương `ham.*` riêng), hoặc thêm xương da khoé dưới; ép nghiệm gương L/R (hiện lệch p95 1,54 mm); phần dư còn lại giao hình sửa MAT-6.2.
- **Phương án sửa và chi phí** (ước lượng của phiên quản lý miền, chưa đo):
  1. Luật trọng số tách khoé với môi dưới trong `xuong-mat-xuong`: đụng mục MAT-4.4 đã đạt, phải kiểm lại 4.4 và chạy lại 24 núm; cỡ vừa.
  2. Thêm/chia xương khoé miệng trong lớp xương mới: đổi tổng 177 xương (MAT-4.3, câu MAT-G), phải kiểm lại 4.3/4.4; cỡ lớn.
  3. Để phần dư cho hình sửa ở MAT-6.2: không đụng mục đã đạt, nhưng MAT-6.1 vẫn trượt tiêu chí "chỉ xương" ở hai núm; cỡ nhỏ.
  4. Bộ giải chọn nghiệm đối xứng L/R (ép cùng lần minimax): nhỏ, chỉ giảm lệch L/R, không đủ để đạt.
  - Mặc định của điều phối: (1) hoặc (2) theo luật chung, không ngoại lệ cho hai núm cười, không sửa lưới/dữ liệu nguồn, làm sau khi MAT-5.6 vòng 2 đạt.
- **Vòng 2 (kiểm độc lập sau lượt sửa núm cười):** xem mục 0 "MAT-6.1 núm cười: A hay B" (số người kiểm). Bảng 24 núm vòng 2 nằm ở đầu `MAT-6.1.toml` (`[[bang_24_nut]]`), vòng 1 ở `[vong_1]`.
- **Còn thiếu:** chạy lại theo mặt nạ xương từng vùng khi MAT-5.1–5.6 xong. Test thật `khop_l3_that` đang đỏ có chủ ý (đòi 24/24).
- **File** (dòng): `src\kieu.rs` 100, `khop_l3.rs` 143, `lib.rs` 18, `bai_khop.rs` 137, `giai_khop.rs` 147, `cholesky.rs` 63, `khop_vung.rs` 64, `gia_luoi.rs` 111, `khop_l3_thu.rs` 158, `tests\khop_l3_that.rs` 120.

## 3. Ghi chú quan trọng

**(a) MAT-2.5 mới đo trên lưới giả.** Phải đo lại khi có dữ liệu L3 thật (NGUON-7.1). Các mục 2.4, 5.2 và 6.2 dựa vào kết quả này.

**(b) Nên chạy lại với bộ đọc `xuong-nguon::doc_mat` thật.** MAT-1.2, 1.3, 1.4 và 4.1 hiện đạt trên dữ liệu lấy từ đáp án (`vang_mat.npz`: 25 hình L3, 25 nhóm, 7 khớp), chưa phải đủ 33 hình L3, 93 nhóm, 250 khớp.

**(c) Blender.** Phép chạy Blender 1 lần đã dùng hết: lấy vật liệu từng mặt, ghi ra `xuong/vang/mat/vat_lieu_mat.npz`. Việc xác nhận 13 đầu chuỗi và cha của `pupil.*` bằng `metarig.blend` cần phép mới (câu MAT-I trong `mat_cau_hoi.md`). Hiện 13 đầu chuỗi suy từ `rigify/metarigs/human.py` và khớp 13/13.

**(d) Trắc địa nhiều nguồn.** Kế hoạch chỉ đặt ngưỡng 20 ms cho 1 nguồn, đo được 8,5 ms. Khi gọi nhiều nguồn thì chậm hơn: 30 nguồn có lần 21 ms, 100 nguồn 22–33 ms, 200 nguồn tới 48 ms. Nếu MAT-4.x hay MAT-5.x gọi nhiều nguồn mỗi khung thì phải đo lại.

**(e) Khác biệt giữa kế hoạch và số đo.**
- `DEF-tongue`: kế hoạch ghi bỏ ~18 đỉnh, đo thật 52 (câu MAT-B).
- Tổng xương: kế hoạch ghi ~178, thực 177 (câu MAT-G).
- Viền môi ngoài: đều theo cung thật 0 %, nhưng theo khoảng cách thẳng 3D lệch 84,3 % vì góc khoé 11,8° (câu MAT-F).

## 4. Sửa gom cuối đợt (chưa làm)

1. Dùng `pub use` `NhomTrongSo` và `KhopRigify` từ `xuong_kieu::kieu` thay bản riêng trong `xuong-mat/src/tam.rs`.
2. Test golden còn bỏ qua im lặng khi thiếu file, ở `xuong-mat/tests/vang_mat.rs`, `xuong-mat/tests/doi_xung_that.rs`, `xuong-mat-tach/tests/tach_that.rs` (và `xuong-mat-xuong/tests/rigify_that.rs`). Cổng nên đặt `XUONG_VANG_BAT_BUOC=1`.
3. `bien_do.rs` dài 230 dòng, vượt trần mềm 200: tách file. (`bang_arkit.rs` 198 và `kha_nang.rs` 200 cũng sát mép.)
4. Cargo.toml của 8 crate khai `glam` thừa; code chỉ dùng ở test (`khung_dinh.rs:30`). Chuyển sang `[dev-dependencies]` hoặc bỏ.
5. `cap_guong` không ép hai chiều (i→j thì j→i). Dữ liệu thật đạt 100 %, nhưng lưới không đối xứng thì có thể sai.
6. Biên bản `MAT-1.2.toml` có khoá nằm sau bảng `[so_do]` (sai chỗ).
7. Clippy: cảnh báo `chunks_exact` ở `xuong-mat-tach/tests/chung/mod.rs` (2 cảnh báo cùng một chỗ).
8. `trac_dia_mo::cap_nhat_tam` công khai nhưng không dùng.
9. `LoiHinh::VuotNguong` không còn nơi sinh trong code hiện tại. Xoá biến thể, hoặc dùng lại cho ngưỡng 0,9 × bán kính lan (xem MAT-2.5 ở điểm 17).
10. `dung_xuong_phu` panic khi chỉ số đỉnh vượt số đỉnh: nên trả `LoiMat::KichThuoc`.
11. Dừng sớm trắc địa trả ∞ cho đỉnh có khoảng cách đúng bằng bán kính cắt (lệch 1 ulp f32, 5 đỉnh trong 4 400 lần thử): so sánh sau khi làm tròn f32 hoặc nới `gh` một ulp.
12. Lọc đỉnh lạc ở ca hoà (hai đảo bằng trọng số) bỏ một đảo, mất 50 % trọng số, không cảnh báo. Nên cảnh báo khi khối chính < 50 % + ε.
13. `BeMat::moi` nhận đỉnh NaN mà vẫn trả Ok.
14. Hai bản `BeMat` trùng tên: ở `xuong-mat-hinh` và `xuong-mat-xuong`. Gộp hoặc đổi tên.
15. File nháp cũ `truot.rs`, `phong.rs`, `xoay.rs`, `khep.rs` (xuong-mat-hinh) còn song song bản mới (`truot_mat.rs`, `phep_mem.rs`, `mem.rs`, `khep_lan.rs`). Xoá hoặc ghi chú, và cập nhật tên file trong `04_mat.md`.
16a. Mặt nạ gáy (từ MAT-4.4): nên chỉ áp mặt nạ ở nửa trước, hoặc nới dải chuyển tiếp ở gáy. Cúi đầu 20° làm cạnh ở gáy giãn tối đa 9,74 mm, so với 2,56 mm của da thân gốc.
16. Cặp xương môi cách nhau < 1 mm ở khoé (0,638 mm giữa `moi.ngoai.R.09` và `moi.trong.R.14`; còn 0,918; 1,171; 1,181 mm): cần xét khi viết trọng số MAT-4.4 và vùng môi MAT-5.6.
17. Thêm từ `ghi_chu` các biên bản (mỗi điểm một dòng):
    - MAT-0.1: `nut.rs` dùng `unsafe transmute` u8 → NutArkit (có kiểm), có thể thay bằng bảng `const [NutArkit; 52]`.
    - MAT-0.1/0.2: còn `.expect`/`.unwrap` ngoài test có thể panic với đầu vào rỗng: `xuong-mat-xuong/src/rai.rs:18`, `duong.rs:21`, `xuong-mat-khop/src/gia.rs:20`, `xuong-mat-vung/src/gia.rs:10`.
    - MAT-0.2: tên xương trong `VungMat::theo()` của vùng giả chưa khớp danh sách xương giả; MAT-5.x phải khớp tên thật.
    - MAT-0.3: `sha256` cả file `vang_mat.npz` không trùng giữa hai lần chạy vì `_mo_ta.ngay`; ghi chú "zip ghi giờ" trong `sinh_mat.py` sai. Cố định hoặc bỏ `ngay` nếu muốn trùng bit cả file.
    - MAT-1.5: cờ `KHE_MI` và `EyeBlink` ghi nguồn sai (số 0,2 lấy từ dòng MAT-5.2).
    - MAT-2.2: delta khung phụ thuộc thứ tự đỉnh (đổi thứ tự thì tiếp tuyến đổi ở ~50 % đỉnh); đỉnh cô lập không xoay theo lưới. Tính khung trên toạ độ trừ tâm lưới sẽ giảm sai số f32 (1,09e-6 m ở lưới 15 k).
    - MAT-2.1: lời chú thích `trac_dia.rs:20` ("đa − min đơn ≤ 2e-6") sai; đo thật tới 1,89e-2. Sửa chú thích hoặc nới `DAI_CANH`.
    - MAT-2.3: trượt dừng ở đường may khi lưới có đỉnh trùng vị trí (glTF tách đỉnh theo UV): cần hàn đỉnh trước khi nạp lưới kiểu đó. Phồng ở nếp gấp dốc lệch 0,2–0,56 mm do pháp tuyến đỉnh.
    - MAT-2.4: thêm kiểm `khe·ty < 0,9·bán_kính_lan`; chặn tham số không hữu hạn (`khe_lon_nhat` có thể báo 0 sai khi `tam_xoay` NaN); ghi rõ trong doc `CapKhep` rằng hai bờ phải đúng cột đối ứng (lệch cột gây xuyên 0,17–3,0 mm).
    - MAT-2.5: ngưỡng 0,9 × bán kính lan chặn nhầm 95 % (1 422/1 500 ca): hạ `VuotNguong` xuống cảnh báo, hoặc nới lên ≥ 1,0–1,25 ×, hoặc tự nới bán kính lan.
    - MAT-3.1: mảnh lợi có 2 311 tam giác nối (24 %) trỏ đỉnh răng/lưỡi; muốn vẽ lợi thành primitive riêng thì phải nhân đỉnh ở bước xuất (báo XEM/XUAT). Ô 2 (khoé mắt trong) nằm trong da, liên quan Q16.
    - MAT-3.2: ghi rõ trong chú thích `CauHinhLoc` rằng "cạnh trung bình" gồm cả đường chéo (ngưỡng 10 ≈ 11,3 cạnh lưới vuông); `BaoCaoLoc.ty_le_chinh` là tỉ lệ trước lọc, test `loc_that` kiểm lần lọc thứ hai nên luôn 1,0.
    - MAT-3.3: nếu cầu mắt ít đỉnh hơn mống thì mống bị coi là cầu và báo lỗi gây nhầm (không xảy ra trên Antonia).
    - MAT-4.1: viền hàm bên (`chin.L/R`, `jaw.L/R`, `cheek.B.*`) nằm dưới `temple` → `forehead` → `head`, không dưới `jaw`: lưu ý cho MAT-4.4 và MAT-7.3 (luật B1). Cây `cay.rs` đổi `lip.B.L/R`, `teeth.B`, `tongue` sang `jaw` theo kế hoạch, khác `human.py`.
    - MAT-4.2/4.3: viền môi trong chạy trên da hở cạnh khe; vài mẫu sát khoé còn cách tam giác đối diện ≤ 0,5 mm, theo dõi ở MAT-5.6. Luật loại khe 0,5 mm loại 1 đỉnh ở mắt (22,4; 1632,6; 53,4) mm chưa xác minh được. `nep_mi_tren` lệch đối xứng 2,74 mm, `bo_mi_duoi` 1,38 mm do mốc nguồn.
    - MAT-7.4: trọng số 18 preset VRM là lựa chọn của tác giả, kế hoạch không ghi số (câu MAT-J).
    - MAT-8.2: `do_nham(NaN)` trả NaN: nên kẹp hoặc đổi NaN thành 0. `t` là f32, với `t` khoảng 1e6 s bước 0,0625 s làm mất lần chớp 150 ms: phiên dài nên truyền `t` theo phiên hoặc f64. Khoảng cách chớp phân bố tam giác (0,15–7,85 s), có thể chớp đôi sát nhau. `chop.rs` viết `xorshift01` riêng, trùng với `bam01` đã có ở `kieu.rs`. Chưa nối liếc với `nhin_theo`/`liec`.
    - MAT-9.1: mặt nạ UV vùng nếp là dữ liệu giả, phải thay bằng UV da thật và kiểm lại quy ước L/R (u > 0,5 = trái); hệ số bảng FACS chưa hiệu chỉnh (MAT-9.2 sẽ đo).
18. Từ MAT-5.6 (không chặn, sửa cùng đợt sửa 5.6): test `moi_that` thêm kiểm rò ngoài vùng, đối xứng Close, hệ số 0,5, tổ hợp, cột khe 1 mm, giao cắt cạnh–tam giác; `moi_truong::truong` và `moi_khep::ep_khep` panic khi kích thước lệch; Roll 2,0 rad (115°) vượt 90° nên mặt đỏ quay lưng; Close dựng trên trường hàm tạm, phải dựng lại khi MAT-5.7 đổi jawOpen; `dung_hinh_moi` (54 dòng) làm 5 việc, nên tách; tập `co` lặp ở `sua_dong`/`ep_khep`.
19. Từ kiểm lại sửa nhỏ MAT-4.4 (không chặn): 14 đỉnh trên mặt phẳng giữa có w8 = w9 nên cắt 8 lệch tới 9,4e-3: phá hoà đối xứng nếu cần 0; `ho_xuong`/`doi_ben`/`guong_dinh` trong `doi_xung.rs` trùng một phần `cap_guong` của `xuong-mat` (gộp khi dọn cuối đợt); `trong_so_that` hàm test 99 dòng (sát trần 100); `Ke::tu_tam` còn panic với chỉ số tam giác ≥ n (ngoài crate).

## 5. Yêu cầu gửi miền khác

- `xuong/ke_hoach/yeu_cau/mat_gui_loi.md`: MAT → LOI. Xin `NhomTrongSo` và `KhopRigify` ở lõi (việc 1, 2); tuỳ chọn kênh trọng số hình theo tên cho `HoatAnh` (việc 3).
- `xuong/ke_hoach/yeu_cau/mat_gui_nguon.md`: MAT → NGUON (mục NGUON-7.1).
  - Mục #1–#5: 33 hình L3, 93 nhóm trọng số giữ riêng, khớp rigify dạng tổ hợp đỉnh, vật liệu từng mặt, 48 mốc mặt.
  - Mục #6: `xuong-nguon::doc_mat` đọc vật liệu thật từ `vat_lieu_mat.npz` (hiện chỉ có vật liệu suy).
  - Mục #7: sắp tam giác ổn định theo loại vật liệu thành khoảng liền và giữ hoán vị (tam mới → tam gốc).
  - Mục #8: bảng ô vật liệu → loại theo chỉ số ô cho từng nhân vật (ô 4, 13, 14 cùng tên `cm_antonia_mouth`, không suy được từ tên).

## 6. Chờ người dùng quyết

Chi tiết ở `xuong/ke_hoach/bao_cao/mat_cau_hoi.md`:

- MAT-A: "đỉnh lạc" của nhóm xương mặt hiểu thế nào (liền mở rộng hay liền chặt).
- MAT-B: số đỉnh lợi gắn nhầm vào lưỡi là 52 hay "~18".
- MAT-C: lớp lót trong miệng có đi theo mũi, má dưới và cằm không.
- MAT-D: 7 đường xương mỗi bên do tác giả tự chọn, có giữ không.
- MAT-E: viền môi lấy mốc từ khớp rigify `lip.T/B`; viền môi trong chạy trên da hở; có thêm mốc ¼ môi không.
- MAT-F: "rải đều ±15 %" đo theo cung dọc đường hay khoảng cách thẳng 3D.
- MAT-G: tổng 177 xương hay ~178 (hiểu là tổng hay riêng lớp mới).
- MAT-H: có đưa 10 xương tai vào bộ rigify mặt không.
- MAT-I: cho chạy Blender nền thêm một lần, chỉ đọc `metarig.blend`.
- MAT-J: cách hiểu "Lips full +1", "jawForward 6 mm", "jawLeft/Right 7°" và trọng số 18 preset VRM.
- MAT-K: có xoá thư mục nháp `kiem_mat11` (~670 MB) của người kiểm không.
- MAT-L: "môi dưới" trong tiêu chí 15 mm là viền môi hay rãnh dưới môi; cằm có thuộc "da mặt" không.
- MAT-M: "mất trung bình < 1 %" tính trên 15 751 đỉnh đầu hay chỉ 5 248 đỉnh da mặt.
- MAT-N: trọng số dựng một lần ở dáng gốc hay dựng lại theo từng dáng.
- MAT-O: cây cha `chin.L/R`, `jaw.L/R.001`, `cheek.B.*`, `moi.trong` theo đầu hay theo hàm (ảnh hưởng MAT-7.3).
- MAT-P: các quyết định tự chọn của tác giả MAT-5.6: xuyên tính theo phần tăng, bỏ vùng khoé, cách đo khe/tỉ số lỗ miệng, ThamSoMoi, jawOpen tạm, làm bằng hình sửa thay vì xương.
- (mới 2026-12-10, đợt kiểm 6) MAT-5.2: ghi tồn hay thêm vòng cho đỉnh tồn lún thêm 0,338 mm (ngưỡng 0,001); khe blink nhìn lên có đòi ≤ 0,3 không; MAT-5.3: định nghĩa "mí trên theo nhìn xuống" (tâm khớp 59,7 % / trọng tâm mảnh cầu 71,8 %); MAT-6.2: hình sửa ở dáng khác có phải đạt da–da ≤ 0,1 và không lún nhãn cầu thêm không (hiện 0,499 / 0,824 mm; 0,477 mm).

- (2026-12-14, người chẩn đoán cổng MAT-6.1) Cổng trượt 101 vì lệnh thiếu `--release`: debug song song 36 s (3 lần: 36,6 / 35,8 / 36,0 s, không phụ thuộc tải máy) so với ngưỡng 10 s; release 1,53 s song song / 4,3 s một luồng, 24/24, số đo trùng biên bản vòng 4; không có hồi quy mã.
- Đã thêm `--release` vào hai lệnh cargo của MAT-6.1 trong `kiem/cong/mat.toml` (ngưỡng và test không đổi); chạy lại lệnh cổng mới: mã 0. Biên bản `kiem/bien_ban/MAT-6.1.toml` thêm vòng 5 (do người chẩn đoán ghi). Câu MAT-Q2 ("<= 10 s" song song hay một luồng) vẫn treo.
- **MAT-6.3 (2026-12-14, người chẩn đoán):** lệnh cổng thiếu `--release` (như MAT-6.1) nên đo sạch ở debug quá giờ 1800 s (debug chạy lại: 2029 s, xanh). Thêm `--release` vào `kiem/cong/mat.toml`; chạy lại lệnh mới: 725,6 s, thoát 0, phoi_that + 8 test lib xanh. Biên bản `MAT-6.3.toml` vòng 8 (chưa kiểm độc lập); không đổi ngưỡng, hạn, test, mã.
- **MAT-6.3 (2026-12-14, người kiểm độc lập):** ĐẠT việc thêm `--release` vào lệnh cổng. Chạy lại một lần lệnh mới: phoi_that xanh 694,0 s, lib phoi 8/8 xanh, tổng 702,6 s, thoát 0 (trong hạn 3600 s; đầu lượt 4 cargo/rustc khác, CPU 82%, nên là số lúc máy bận). `mat.toml` chỉ đổi dòng lệnh; test/mã không sửa hôm nay; biên bản thêm `[kiem_doc_lap_vong_8]`.

## Tối ưu thời gian cổng 2026-12-14
- Tổng miền Mặt qua trình cổng: 3763 s (debug, 11:05) -> ~495 s (release, 13:38 và 13:46); 44/44 đạt cả ba lượt, mã thoát cổng đều 0 (chi tiết: `mat_toi_uu_cong_2026-12-14.md`).
- Việc A: `kiem/cong/mat.toml` thêm `--release` cho cổng cargo test (42/44 có; ngưỡng, `tang`, `qua_gio_giay` không đổi); 23 chú thích `tang` ghi giây mới.
- Việc B: `xuong-mat-vung/tests/do_vung/mod.rs` viết lại `cap_cat` (lưới ô phẳng, mỗi cặp một lần, hộp bao nới 10 µm); `phoi_that.rs` chỉ thêm dòng in `GIO`. phoi_that 659,7 s -> 54,5 s.
- Kiểm độc lập: phoi_that 135/135 dòng số trùng bản cũ; mi_xuyen_that + ham_that debug = release (152 dòng, 0 khác); fuzz 80 triệu cặp: 0 ca hộp bao loại nhầm; xuong-mat-vung release xanh. `cap_cat` đối xứng, kết quả HashSet nên không phụ thuộc thứ tự.
- Điểm nhỏ: hàm `phoi_hop_combo_20` nay 106 dòng (> 100) do dòng `GIO`.
- Tồn: 13 cổng `cham` nay chạy < 10 s nên trình tổng thoát 1 (LỖI TẦNG) - điều phối quyết chuyển tầng; opt-level 3 nhanh thêm ~17 % chưa áp dụng; đề xuất bỏ trùng ở `mat_de_xuat_bo_trung.md`. Sao lưu: `mat_sao_luu_toi_uu_2026-12-14/`.

## Refactor 2026-12-14 (thuần cấu trúc, miền Mặt)
- Tách file (dòng trước → gốc sau + file con): mi_tiep_ho 282 → 175 (+doc, do_hinh, tich); mi_truoc 248 → 175 (+o2); cong_mat_test 259 → 127 (+bang, ton); tron_bo 246 → 172 (+sua, cot).
- Tổng dòng 8 file gốc+con: 1035 → 1097 (dòng code chuẩn hoá 828 → 865, chủ yếu use/mod/pub(super)); không dòng code, hằng số hay assert nào bị đổi; tên pub không đổi; không thêm trait/generic.
- 6 #[ignore] trống nay có lý do (số attribute toàn miền vẫn 9, không cái nào bật/tắt). Vòng kiểm đầu phát hiện một lý do sai (trac_dia_thu.rs:101 ghi "không chấm" dù có chốt < 20 ms); đã sửa và kiểm lại, đạt.
- Cổng MAT 44/44 đạt, mã thoát 0 (lượt 13:46 và 19:32). "Lỗi khung tầng" 13 → 3 do mat.toml (16:29) bỏ tang="cham" của 16 cổng chạy < 10 s; 3 lỗi còn lại (MAT-0.2, 8.4, 9.2) là cổng nhanh chạy ≥ 10 s lúc máy nặng.
- Test: xuong-mat 67 xanh; xuong-mat-vung 97 xanh / 7 ignored; 0 đỏ. Kiểm độc lập: ĐẠT (không chạy cargo).
- Bỏ lại: danh sách bỏ được ở bo_duoc_mat_2026-12-14.md (630 dòng chắc chắn + 443 cần hỏi).
- 2026-12-14 (bỏ thừa): đã chuyển 7 tệp / 996 dòng khỏi crates\xuong-mat-vung vào ke_hoach\bao_cao\bo_sao_luu_2026-12-14\mat\ theo lời người dùng "Đồng ý xoá A–E" (qua điều phối); không xoá hẳn.
- Cổng mat 44/44 đạt (kiem\ra_tong\20261214_233723), cargo test xuong-mat 67 xanh, xuong-mat-vung 97 xanh / 7 ignored; kiểm độc lập (băm SHA-256, chỉ 7 tệp bị bỏ, chú thích đổi không đụng dòng mã) đạt.
- Tổng dòng .rs miền: 38.087 → 37.091.

## dung_mat_game 2026-12-15
- Chữ ký: `xuong_mat_khop::dung_mat_game(nv: &NhanVat, du: &DuLieuMat) -> Result<(MatGame, Vec<Vec3>), LoiMat>` (Vec<Vec3> = lưới nghỉ đã gỡ cặp môi cài); lõi `dung_tu_vao(&VaoMatGoc)`.
- File mới ở xuong-mat-khop: `src/dung_mat_game.rs` (88 dòng, 71 code, mới), `src/mat_ca.rs` (135) và `src/mat_phoi.rs` (126) dời từ test `dung`/`tron_mat` (thuật toán không đổi), test `tests/mat_game_that.rs` (3 test). Sửa `Cargo.toml`, `lib.rs`, 2 mod test. Chỉ đụng đúng 8 file của xuong-mat-khop (file ngoài crate đổi cùng ngày là của miền Xem/Tóc–vải).
- Số thật: lõi golden lệch 0 m so đường test cũ (nền, hình, bảng lái 15 dòng). Nguồn thật Antonia: 36 030 đỉnh, 52 hình, kiem_game ok, 10,6–11,3 s; khe mouthClose nghỉ 12,834 / jaw1 55,766 / jaw1+close1 12,035 mm; 0/52 núm xuyên thêm. Suy: chưa có đáp án — mảnh từng đỉnh suy từ nhóm lưới, 85 đỉnh lệch mảnh so golden.
- Cổng: mat 44/44 đạt (`kiem\ra_tong\20261215_171641`). 5 LỖI TẦNG (MAT-5.3, 7.1, 8.4, 9.2, 99.1 chạy ≥ 10 s phải `tang = "cham"`) là lỗi khung tầng, không phải trượt. Cargo: xuong-mat-khop 45 xanh, xuong-mat 67, xuong-mat-vung 97 / 7 ignored, check nep+song sạch.
- Kiểm độc lập đạt: so dòng dời không đổi thuật toán/ngưỡng/assert (thêm assert loai_manh = [0,1,1,1,1,2,2,3]); MatDo giống bản xuong-mat-vung; không test cũ nào đổi.
- Rủi ro: dựng 10–11 s so với GD-7.1 ≤ 3 s (cần chạy nền/đệm); `MatDo` có 2 bản (xuong-mat-vung tests và mat_phoi.rs); mảnh từng đỉnh là suy.

### gan_mat_game + lai_xuong_mat 2026-12-15
- Chữ ký: `xuong_mat_khop::gan_mat_game(nv:&mut NhanVat, g:&MatGame, nen:&[Vec3]) -> Result<usize, LoiMat>` và `lai_xuong_mat(g:&MatGame, khung:&BoKhung, w:&TrongNut, so_xuong_goc:usize, tt:&mut TuThe) -> Result<(), LoiMat>`. File mới `src/gan_mat_game.rs` (118 dòng, ~99 code, hàm dài nhất 37); test `tests/gan/mod.rs` (73); sửa `Cargo.toml` (+dep xuong-phu, không vòng), `lib.rs`, `tests/mat_game_that.rs`.
- Số đo thật (Antonia): w=0 `lbs` vs `nen` 3,687e-7 m; núm không xương w=1 vs `chay_game` 3,687e-7 m; jawLeft/Right lớn nhất 0,449 mm, jawOpen/jawForward và 8 eyeLook < 0,0005 mm; 58 xương (54+4), tên không trùng, cha trước con, Σw=1 mỗi hàng (36 030 hàng, ≤ 6 xương/đỉnh); `kiem_game`, `nv.kiem` đạt.
- Cổng: mat 44/44 đạt (`kiem\ra_tong\20261215_175527`); 7 LỖI TẦNG (MAT-4.4,5.3,6.1,6.2,7.1,8.4,9.2 chạy ≥ 10 s khi máy tải, phải `tang = "cham"`) là lỗi khung tầng, không phải trượt. Cargo: xuong-mat-khop xanh, xuong-mat 67, xuong-mat-vung 97 / 7 ignored, check nep+song sạch.
- Kiểm độc lập đạt: đúng phạm vi (5 file); toán da và đổi trục khớp `cong_lbs`; nv giữ nguyên khi lỗi; không unsafe/unwrap/expect; Σk ngoài [0,1] hoặc k âm trả lỗi (không sửa lặng lẽ).
- Rủi ro: núm có xương (jaw*, eyeLook*) lệch ≤ 0,449 mm giữa đường app (hình cộng TRƯỚC skin) và `chay_game`. Cách gọn nhất để khớp tuyệt đối: với 12 núm có xương đặt `tt.hinh = 0` khi `lbs` rồi cộng `w·delta` sau skin; app phải tự đặt `tt.hinh[vi_tri_hinh(tên)] = w`.
- Rủi ro: da ≤ 6 xương/đỉnh — app cắt 4 xương/đỉnh cho GPU sẽ lệch mặt. Nhánh "hình trùng tên được THAY" chưa thử trên dữ liệu thật vì `MayHinh` cho `nv.hinh` rỗng.