# DA đợt 14 — kiểm độc lập CỔNG ĐO + ứng viên xương phụ (người kiểm, chưa ghi biên bản)

Test của người kiểm: `crates/xuong-do-da/tests/kiem_dot14.rs` + `kiem_dot14/*.rs` (bang, bit, cfg, cong, pha, tro, tro2, co). Chạy:
`cargo test -p xuong-do-da --release --test kiem_dot14 -- --include-ignored --nocapture --test-threads=1 <k1|k2a|k2c|k2d|k2e|k4|k7_bang|k1_pha>`.
Biến: `K_CH=A,B,C,D,E,F,G20,GOC` (cấu hình), `K_KECU=1` (thêm hàng thước kề cũ). Không sửa src/ngưỡng/nền/golden/.md của tác giả.

## 1. Ngưỡng P mức A — ĐỦ
- Đúng 22 ô / 32 giá trị đổi (k1_hai_muoi_hai_o), giá trị đúng đề bài; mọi trường khác trùng `BangP::Cu`; `bang_p.rs` trùng byte bản sao `bang_p_cu_2026-12-12.rs.txt`; mặc định cổng = Moi; N không đổi.
- `02_da.md` vs `.truoc_nguong_2026-12-12`: chỉ đổi các dòng khuỷu 120, khuỷu 140, gối 120, vai 90, vai 150, nắm tay + 1 đoạn ghi chú thêm.
- P /67 cũ → mới (cùng lần chạy): mặc định 32→32; +GOC_GON 48→48; +GOC_GON+CAI 49→50 (thumb.01.R); 0 ô đạt→trượt. Cũng y hệt với thước kề cũ.
- Phá thử độc lập (hạt giống cách đều, không chọn "xa chỗ xấu"), bắt/12 vị trí, bảng cũ → mới:
  vai 90/150, khuỷu 140 lật 3, 5 tam giác: cũ 0/12 (riêng khuỷu 140 L lật 8: cũ 11/12; R lật 5: cũ 2/12) → mới 12/12 mọi ô; khuỷu 120 lật 3: cũ 10/12 → mới 12/12.
  thumb.01 lật 2–40: L cũ 10/10 mới 10/10; R (lật nền 1 nên cũ "sẵn trượt") mới bắt 10/10.
  gối 120 xuyên (mảng 3–24, sâu 4–12 mm): cũ 0/48 → mới 48/48.
  Điểm yếu (không phải lỗi): gối 120 phồng 5/8/12 mm chỉ bắt 2–3/8 tâm (lồi ≤ 7), lõm −5/−8 mm chỉ 1/8.
  Gốc 4 ngón dài: với GOC_GON(+CAI) lật nền 5–9 > 4 nên CẢ 4 ngón × 2 tay vẫn "sẵn trượt" (không đạt nhờ A3). Dung sai ≤ 4 tam giác lật là miễn phí khi nền thấp (không đo được vì không có cấu hình nền ≤ 4).

## 2. Thước vùng kề
(a) ĐỦ: đúng 4 ô đổi (gốc nhẫn T/P: chỉ lồi; gốc trỏ T/P: lồi + lõm); 63 ô còn lại trùng từng bit, 17 tư thế; toàn cục (thể tích thân, lệch T/P) trùng bit; cổng = đường đo lại `chuan_bi_vung_o`; `loi_ke_mm` = 13,339116 = nền.
(b) ĐỦ: `nen_o_k6_v6.rs` vs `_v6e`: 2 dòng (trỏ T/P); vs `_v6d`: 4 dòng (trỏ + nhẫn); vs `_v6b`: 6 dòng (+2 vai 150 đã chốt trước). Golden `nen_antonia_phu18_k6_v6.npz` và `nen_tong_k6_v6.json`: cùng 4 ô (lồi/lõm đúng 6 trường so với v6d). v5 và v6a/b/c không đụng (mtime ≤ 12-12 20:25).
(c) Gốc trỏ, ô đo cũ 228 đỉnh, 25,9 cm², R_mỏm 21,9 mm (mỗi bên):
 | ngưỡng kề | loại % đỉnh | loại % diện tích | lồi còn lại |
 |---|---|---|---|
 | 0,05 | 54,4 | 46,8 | 0,00 |
 | **0,1** | **43,4 (99)** | **33,7** | 0,75 |
 | 0,16 | 34,6 | 23,8 | 2,04 |
 | 0,2 | 32,0 | 21,2 | 3,51 |
 | 0,5 | 7,9 (18) | 4,0 | 12,87 |
 Đường lồi liên tục, không điểm gãy. Đỉnh bị loại ở 0,1: 68 đỉnh xương chủ = bàn tay (nhóm trọng số kề 0,1–0,5, đường mốc khớp quanh gốc trỏ), 20 đỉnh chủ = giữa, 11 đỉnh chủ = chính chuỗi trỏ (lồi 0). Đỉnh lồi 13,3 mm là da kẽ cái–trỏ (xương chủ = bàn tay, trọng số kề ≥ 0,5).
 Tiêu chí hình học khách quan (q = d(trục trỏ) / (d(trục trỏ)+d(trục kề gần nhất)), "kẽ" = q ≥ qc, gần mặt phân đôi): θ tốt nhất 0,02 (qc 0,35) · 0,05–0,1 (qc 0,4, F1 0,87; ở θ = 0,1 độ chính xác 0,97, độ phủ 0,79) · 0,2 (qc 0,45) · 0,3 (qc 0,5). Không có ngưỡng "tự nhiên"; 0,1 là điểm hợp lý cho qc = 0,4. Không phải "chỉnh vừa đủ cho qua" (0,12 và 0,14 cũng qua, tác giả lấy 0,1 có lề 1,25 mm) nhưng cũng chọn trong dải liên tục.
 KẾT LUẬN: ngưỡng 0,1 chấp nhận được về mặt chọn đỉnh; NHƯNG vùng bị loại (34 % diện tích ô, đúng chỗ da kẽ) hiện KHÔNG được ai đo (xem e). Ô gốc trỏ không "gần mù" (66 % diện tích còn đo) nhưng 1/3 là mù thật. Hơn nữa với MỌI cấu hình có GOC_GON ô `f_index.01` vẫn trượt (lật 5–10 > 4 và lồi 3,0–3,2 > 2), tức ô gốc trỏ không thêm ô P nào nhờ thước mới. ĐỀ NGHỊ: hoặc thay chỉ số kẽ bằng thước chặt (mục e), hoặc trả hai ô gốc trỏ về thước cũ (lợi 0 ô P, đổi lại không có vùng mù).
(d) Phồng theo pháp tuyến, mọi đỉnh ô (bắt P lồi > 2 mm), thước MỚI: gốc trỏ 3 mm 27/129 đỉnh đo (21 %), 5 mm 70/129 (54 %), 8 mm 116/129 (90 %); trong đó nhóm xương chủ trỏ 0/60 · 16/60 · 47/60; đỉnh bị loại 0/99 mọi biên độ. Gốc nhẫn: 9/163 (6 %) · 95–100/163 (60 %) · 149/163 (91 %); bị loại 0/36. Thước CŨ: lồi nền 13,34 (trỏ) / 3,23 (nhẫn) đã > 2 nên ô trượt sẵn — không phân biệt được phồng (bắt = n/a). Khớp số tác giả (0/30, 4/30 ≈ nhóm xương chủ).
(e) `loi_ke_mm` (nền 13,339, giới hạn 14,006 mm), 270 đỉnh kẽ (4 ô): phồng 3 mm bắt 0/270; 5 mm 2/270; 10 mm 12/270 (4 %); 15 mm 39/270 (14 %). Cần phồng trung vị 50 mm, p10 17 mm mới bắt. KHÔNG đủ để gọi "không mù". Đề xuất đo chặt hơn: độ gồ Laplace của đỉnh kẽ, g = |p − tb(láng giềng)| ở tư thế trừ lúc nghỉ; nền = max đo lại = 1,337 mm, giới hạn = nền × 1,05 + 0,1 → bắt 265/270 ở 3 mm, 270/270 ở 5/10/15 mm (cần kiểm giả dương trên 17 tư thế và dáng khác trước khi dùng).

## 3. Test người kiểm trước — ĐÃ CẬP NHẬT
`tests/kiem_doi_cong3/pham_vi.rs`: sửa của tác giả thước nhẫn là nới tự-tham-chiếu (`la_vung_ke` loại ô khỏi phép so, chỉ kiểm "loi_mm"). Đã siết lại: đúng 4 ô vung_ke (nhẫn: chỉ loi_mm; trỏ: loi_mm + lom_mm), phần còn lại đúng 2 ô vai_150 (loi, lom); bảng nền v6 vs v6b đúng 6 dòng (2 vai, 2 nhẫn, 2 trỏ). Cả hai test xanh.

## 4. Cổ ngửa `DE_XUAT_CO` — ĐỦ để đề nghị bật (kèm điều kiện nền N)
Tắt = bit `them_mac_dinh` (test xuong-phu xanh). Đo lại: neck ngửa V 0,9602 → 0,9995; P 32 → 33; N 67 → 65 (neck ngửa và neck xoay, chỉ số lồi: 3,30 → 3,62 mm và ~0 → 0,3 mm); 0 ô P đạt→trượt. Ngoài mẫu (11 tư thế cổ × 3 dáng: Antonia + 2 cực trị; ngửa 20/60, cúi 60, xoay ±70, nghiêng ±40, ngửa+xoay, ngửa 60+nghiêng, cúi+xoay 70): 0/66 ô-tư thế tệ hơn (lật/xuyên/nếp không tăng, lật/xuyên có thể GIẢM (cúi+xoay: lật 10 → 7, xuyên 21 → 14), V chỉ tốt lên hoặc đổi < 0,01). Điểm cần ghi: ngửa 60° bẹp tăng (16 → 25 Antonia, 16 → 30 cực trị 1, 38 → 53) và lồi neck +0,5 mm, ngoài dải cổng (40°). Luật theo cấu trúc (VRM `neck`/`head` + cha trực tiếp), không tên model. Điều kiện bật: cần nền N riêng cho 2 chỉ số lồi neck ở `co_ngua_40` (nền mới 3,62 mm, đo ở Antonia; trước 3,30) và `co_xoay_40` (0,14–0,3 mm; dải N chấm ≤ nền × 1,05 nên mọi thay đổi lộ).

## 5. Ứng viên giữ tắt — xác nhận
`DE_XUAT_20` (trên mặc định): ngồi xổm đùi bẹp 129/134 → 99/109, lật 105/108 → 60/63; P 32 → 32; N 67 → 63 (hang_90 + ngoi_xom đùi + chung `cat_k_lech_mm`). Vẫn trượt. `DE_XUAT_GOC` (trên GOC_GON): P 48 = 48, N 37. Giữ tắt/dừng.

## 6. Toàn bộ test (xuong-do-da từng `--test`, 82 target + xuong-phu --release)
Đỏ: 3 target.
- `kiem_lat_mot_o` (2 test: c_pha_thu_antonia, d_bao_toan_va_e_lot) — CÓ TỪ TRƯỚC.
- `kiem_dem_mot_o::f_o_doi_trang_thai` — DO ĐỢT 14: ô `nam_tay/f_index.01.L` đổi trạng thái (lật 4 ≤ 4 của mức A3) trong cấu hình `dem_mot_o`; kỳ vọng "0 ô đổi" đã cũ.
- `kiem_doi_cong3::pham_vi` (2 test) — DO ĐỢT 14; đã sửa xanh (mục 3).
`xuong-phu --release`: xanh toàn bộ. `kiem_nam_tay` bỏ.

## 7. Bảng cổng hiện tại (ngưỡng mới + thước mới)
| cấu hình | P cũ→mới /67 | nắm tay P /30 (cũ→mới) | N /67 |
|---|---|---|---|
| A mặc định | 32 → 32 | 2 → 2 | 67 |
| B + GOC_GON | 48 → 48 | 18 → 18 | 37 |
| C + GOC_GON + CAI | 49 → 50 | 19 → 20 | 38 |
| D mặc định + CO | 33 → 33 | 2 → 2 | 65 |
| E GOC_GON + CO | 49 → 49 | 18 → 18 | 35 |
| F GOC_GON + CAI + CO (tốt nhất) | 50 → 51 | 19 → 20 | 36 |
Toàn cục P luôn trượt `lech_trai_phai_mm`; toàn cục N đạt (kể cả `loi_ke_mm`). Ghép CO lên ngón được.
16 ô còn trượt của F (chỉ số thiếu): hang_90 đùi T/P (lật 47/49 > 20, xuyên 91/83 > 30, bẹp 97/102 > 60); ngoi_xom đùi T/P (lật 105/108, xuyên 227/231, bẹp 129/134); vai_150 cánh tay T/P (bẹp 63/53 > 37, cạnh min 0,297/0,307 < 0,43; T còn cạnh max 4,19 > 3); nắm tay: f_index.01 T/P (lật 5/9 > 4, lồi 3,16 > 2), f_middle.01 (V 0,850/0,846 < 0,93, lật 5/9), f_ring.01 (V 0,907/0,890, lật 5/9), f_pinky.01 (V 0,903/0,886, lật 5/9, lồi 2,92), thumb.02 T/P (lồi 7,66 > 4).

## Sau khi rút gốc trỏ (kiểm lại)
- `nen_o_k6_v6.rs`, `nen_antonia_phu18_k6_v6.npz`, `nen_tong_k6_v6.json` trùng từng byte bản `_v6e`. `O_VUNG_KE` còn đúng 2 ô gốc nhẫn (0,5). Không còn `loi_ke`/`nen_loi_ke`/`dat_ke`/`NEN_LOI_KE` trong `src`.
- `src/bao_cao.rs` so `vang/da/bao_cao_rs_truoc_v6f.rs.txt`: chỉ khác đúng các dòng `loi_ke_mm` (2 chỗ: ghi JSON và đọc JSON).
- `k2a`: chỉ 2 ô gốc nhẫn khác thước cũ (chỉ `loi`), 65 ô còn lại (gồm 2 gốc trỏ) trùng từng bit ở 17 tư thế; toàn cục trùng bit; N trượt mới = cũ = [].
- Test cập nhật (không nới): `kiem_doi_cong3/pham_vi.rs` (đúng 2 ô vung_ke gốc nhẫn chỉ `loi_mm` + 2 ô vai_150; nền v6 vs v6b đúng 4 dòng) — 6/6 xanh; `kiem_dot14/bit.rs` (2 ô, gốc trỏ phải trùng bit cũ), `tro2.rs` (bỏ đo kẽ, chỉ phá thử gốc nhẫn). `kiem_dot14` biên dịch và xanh (k1, k2a, k2c, k2d, k7_bang).
- Bảng cổng hiện tại (P cũ→mới /67 · nắm tay P /30 · N /67): mặc định 32→32 · 2 · 67; +GOC_GON 48→48 · 18 · 37; +GOC_GON+CAI 49→50 · 20 · **39**; mặc định+CO 33→33 · 2 · 65; GOC_GON+CO 49→49 · 18 · 35; GOC_GON+CAI+CO 50→51 · 20 · 37. P không đổi so với trước khi rút (ô trỏ vốn không đạt). N +GOC_GON+CAI = 39 xác nhận: f_ring.01 T/P trượt `loi` ở N (nền 1,50×1,05), đúng lời tác giả.
- Kết luận gốc trỏ: vùng mù ≈ 34 % diện tích đã biến mất; không còn chỉ số kẽ yếu.
