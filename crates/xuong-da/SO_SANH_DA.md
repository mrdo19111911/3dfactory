# SO_SANH_DA — chốt cấu hình da mặc định (DA-5.2) — 2026-12-10

Tổng kết miền DA: cấu hình gắn da mặc định đã chốt, lý do, các phương án đã so, việc còn tồn. Mỗi số ghi nguồn:
**[BB x]** = biên bản kiểm độc lập `xuong/kiem/bien_ban/DA-x.toml`; **[da.md]** = `xuong/ke_hoach/bao_cao/da.md`;
**[đo 5.2]** = tự đo ở DA-5.2 (lệnh ở mục 9). Antonia = nhân vật mặc định; "3 dáng" = Antonia + 2 cực trị thanh trượt
(`xuong/vang/da/dang_cuc_tri_{1,2}.npz`).

## 1. Cấu hình da mặc định (ĐÃ CHỐT)

| thành phần | mặc định | lý do chính | nguồn |
|---|---|---|---|
| cách gắn | **LBS** | đạt P nhiều ô nhất, nhanh nhất (≈ 0,36 ms/khung, 1 luồng, 36k đỉnh), là đường duy nhất xuất GLB/VRM | [BB 1.8], [đo 5.2] |
| xương phụ | **bật**, cấu hình **#14** (`CauHinhPhu::default()` = `DE_XUAT_14`) | P 14 → 24/67 (Antonia), tăng P ở cả 3 dáng, lệch T/P 4,30 → 2,88 mm | [BB 2.9], [đo 5.2] |
| #14 = | K_TRAN 0,10 · RONG 2 · SO_VONG 3 · nới vùng trộn mức 1 | đạt tiêu chuẩn dò DA-2.9 trên CẢ 3 dáng (7/7/5 chỉ tiêu tốt hơn, 0 tệ hơn > 5 %) | [BB 2.9] |
| số xương (Antonia) | 206 = 54 chính + 24 xoắn + 96 sửa + 32 vành | V1 cũ: 174 | [đo 5.2] |
| cắt trọng số | **k = 6** (`K_MAC_DINH`) | lệch LBS 0,179 mm (17 tư thế), 0,198 mm (23 tư thế ngoài bộ); k = 4 không đạt 1 mm | [BB 1.7] |
| ngưỡng P "w cắt" | **5 %** (nới từ 3 %) | k = 6 bỏ 3,94 % trọng số | [da.md 6b.3], [BB 3.15] |
| DQS / CoR | **tuỳ chọn**, không mặc định | thua LBS+phụ về số ô P; CoR lật nhiều, lệch T/P 6,06 mm khi không phụ | [BB 1.8], [đo 5.2] |
| xương sửa đốt ngón (DA-2.10) | **TẮT** | không đạt (nắm tay 17/30 ô P); người dùng quyết GHI TỒN 2026-12-10 | [BB 2.10] |
| cân bằng lặp (`can_lap`) | **TẮT** | gây hại toàn cục (V thân 1,09 % → 8,19 %, lệch cắt 0,18 → 1,51 mm) | [BB 5.1] |
| nền cổng N | **v5** (`nen_antonia_phu14_k6_v5`, Python = Rust 67/67) | đo lại vì đổi mặc định xương phụ; v4 (V1) giữ tra cứu | [đo 5.2] |

Cách gọi trong code: `xuong_phu::cau_hinh::them_mac_dinh(nv)`; cổng `xuong_do_da::cong::chay_cong_k(..., &CauHinhCong::default())`.
Tái lập số cũ (V1, 174 xương, nền v4): `CauHinhPhu::V1` (= `chuoi::them_chuoi(nv, &ba_loai())` từng bit) + `CauHinhCong::v1()`.

## 2. Ba cách gắn (Antonia, k = 6, 67 ô)

| cách | xương | N đạt | P đạt | lật Σ | xuyên Σ | \|V thân−1\| | lệch T/P mm | ms/khung | nguồn |
|---|---|---|---|---|---|---|---|---|---|
| **LBS + phụ #14** | 206 | 67/67 | **24/67** | 1023 | 5610 | 0,0046 | 2,883 | ≈ 0,36 | [đo 5.2] |
| DQS + phụ #14 | 206 | 18/67 | 19/67 | 653 | 4488 | 0,0049 | 3,036 | ≈ 1,47 | [đo 5.2] |
| CoR + phụ #14 | 206 | 14/67 | 17/67 | 1586 | 6214 | 0,0029 | 2,923 | ≈ 0,97 | [đo 5.2] |
| LBS + phụ V1 | 174 | 67/67 (nền v4) | 14/67 | 1024 | 5727 | 0,0109 | 4,299 | ≈ 0,36 | [BB 1.8] |
| LBS (không phụ) | 54 | 39/67 | 16/67 | 1832 | 6243 | **0,0761** | 0,048 | ≈ 0,31 | [BB 1.8], [đo 5.2] |
| DQS (không phụ) | 54 | 5/67 | 11/67 | 1124 | 5072 | 0,0190 | 0,048 | ≈ 1,37 | [đo 5.2] |
| CoR (không phụ) | 54 | 2/67 | 11/67 | 3000 | 7138 | 0,0152 | 6,060 | ≈ 0,90 | [BB 1.8], [đo 5.2] |

- Cột N: nền N là chính LBS+phụ nên LBS+phụ đạt 67/67 theo định nghĩa; so công bằng là cột P và các cột số đo.
- LBS không phụ trượt toàn cục |V thân − 1| = 7,6 % (> 2 %), nên không chọn dù P 16/67.
- DQS chỉ lợi ở nắm tay (V 0,488 → 0,701, lật 717 → 370) nhưng vẫn trượt 30/30 ô ngón, giãn>2 123 → 470, và mất ô ở
  cổ/đầu. Chi tiết từng tư thế: `xuong/crates/xuong-do-da/SO_SANH_GAN_DA.md`.

## 3. Cắt trọng số k (Antonia + phụ V1, 17 tư thế) [BB 1.7]

| k | lệch LBS lớn nhất (17 tư thế) | ngoài bộ 17 | kết luận |
|---|---|---|---|
| 4 | 2,618 mm (vòng 1) → 2,588 mm (vòng 2) | — | không đạt (đích ≤ 1 mm) |
| 5 | 0,833 mm | tới 1,74 mm | không chọn |
| **6** | **0,179 mm** | 0,198 mm (23 tư thế) | **ĐẠT**, người dùng chốt; w bỏ 3,94 % |

Với #14, cắt k = 6 cho cùng số: w bỏ 3,94 %, lệch 0,179 mm [đo 5.2] (vành nới không làm hàng nào vượt 6 thêm đáng kể).

## 4. Xương phụ: V1 (cũ) vs #14 (mặc định mới) trên 3 dáng

| chỉ số | Antonia V1 → #14 | cực trị 1 V1 → #14 | cực trị 2 V1 → #14 | nguồn |
|---|---|---|---|---|
| ô P / 67 | 14 → **24** | 11 → **18** | 18 → **26** | [BB 2.9], [đo 5.2] |
| ô N / 67 (V1 so nền v4; #14 so nền v5) | 67 → 67 | 15 → 23 | 8 → 14 | [BB 2.9], [đo 5.2] |
| ô P bảng 17 × 10 / 170 | 147 → **154** | 144 → **149** | 149 → **155** | [da.md 6c.3], [đo 5.2] |
| ô N bảng 17 × 10 / 170 | 170 → 170 | 122 → 126 | 123 → 130 | [da.md 6c.3], [đo 5.2] |
| lệch T/P mm | 4,299 → 2,883 | 6,432 → 6,032 | 3,046 → 2,264 | [da.md 6c.3], [đo 5.2] |
| \|V thân − 1\| | 0,0109 → 0,0046 | 0,0092 → 0,0041 | 0,0037 → 0,0037 | [BB 2.9], [đo 5.2] |
| lồi max mm | 8,39 → 5,42 | 9,34 → 9,34 | 6,19 → 5,14 | [BB 2.9] |
| Σ giãn > 2 | 876 → 770 | 833 → 771 | 950 → 891 | [BB 2.9] |
| Σ lật gối 120° (hai bên) | 0 → 0 | 0 → 0 | 32 → 8 | [BB 2.9] |
| Σ lật vai 150° (hai bên) | 0 → 0 | 22 → 21 | 0 → 0 | [BB 2.9] |
| lệch cắt k mm | 0,179 → 0,179 | 0,332 → 0,325 | 0,186 → 0,186 | [BB 2.9], [đo 5.2] |
| xương | 174 → 206 | 174 → 206 | 174 → 206 | [BB 2.9] |

- Gần như toàn bộ lợi ích đến từ nới vùng trộn DA-2.8 (khuỷu 120° V 0,928 → 0,966; gối 120° giãn>2 35/36 → 11 [BB 2.8]);
  hạ K 0,15 → 0,10 chỉ giảm thêm lồi (#41 cùng nới, K 0,15: lồi 6,23 mm) [BB 2.9].
- Ở dáng cực trị, N vẫn trượt toàn cục (dáng 1: lệch T/P, lệch cắt; dáng 2: w cắt, lệch cắt) vì nền N đo trên Antonia
  (nền × 1,05); P toàn cục w cắt (≤ 5 %) và lệch cắt (≤ 1 mm) đạt ở cả 3 dáng [đo 5.2].

## 5. Tuỳ chọn đã thử, để TẮT

| tuỳ chọn | bật thì được | bật thì mất | quyết | nguồn |
|---|---|---|---|---|
| xương sửa đốt ngón (DA-2.10 vòng 2, đo trên V1) | nắm tay P 0 → 17/30; lật 717 → 166; V nhỏ nhất 0,488 → 0,658 | N 67 → 43/67; xương 174 → 414; giãn>2 không giảm (123) | TẮT, GHI TỒN (người dùng 2026-12-10) | [BB 2.10] |
| cân bằng lặp (đo trên V1) | gối 120° dáng 2 không giảm (17) | N mặc định 170 → 160/170; háng 90° V 0,998 → 0,772; V thân 0,0109 → 0,0819; lệch cắt 0,179 → 1,51 mm | TẮT | [BB 5.1] |
| DQS ở bàn tay (chưa đo bản trộn theo vùng) | nắm tay lật 717 → 370 | giãn>2 123 → 470; vẫn 0/30 ô ngón | chưa làm | [BB 1.8] |

## 6. Chấm tiêu chí DA-5.2 (`02_da.md`)

Tiêu chí: "`SO_SANH_DA.md`: cách gắn + phụ + (hình sửa) đạt cổng P ≥ 90 % ô; ô trượt có lý do".

| dòng tiêu chí | kết quả | chấm |
|---|---|---|
| có `xuong-da/SO_SANH_DA.md` chốt cấu hình | file này; cấu hình ở mục 1 đã vào code (mặc định #14, nền v5, test `xuong-do-da/tests/chot_da.rs`) | ĐẠT |
| cách gắn + phụ + (hình sửa) đạt cổng P ≥ 90 % ô | LBS + phụ #14, không hình sửa (DA-4 chưa làm): **24/67 ô = 35,8 %**; toàn cục P trượt lệch T/P 2,883 mm > 0,05 mm | **CHƯA ĐẠT** |
| (tham khảo) cùng cấu hình, đếm theo bảng 17 × 10 (tư thế × chỉ số, giá trị tệ nhất) | Antonia 154/170 = 90,6 %; cực trị 1 149/170 = 87,6 %; cực trị 2 155/170 = 91,2 % | không thay cho dòng trên |
| ô trượt có lý do | 43/43 ô trượt đã xếp nhóm ở mục 7 | ĐẠT |

Không nới ngưỡng, không sửa gì thêm để ép đạt. Ô của cổng P là 67 ô (tư thế × vùng, đạt khi MỌI chỉ số đạt); cách đếm
17 × 10 cho số cao hơn vì mỗi ô chỉ xét một chỉ số.

## 7. Ô P còn trượt (Antonia, LBS + phụ #14, k = 6) theo nhóm nguyên nhân [đo 5.2]

| nhóm | ô | chỉ số trượt (đo / ngưỡng P) | nguyên nhân |
|---|---|---|---|
| luật: chưa có xương sửa đốt ngón | nắm tay 30/30 | V tới 0,49 ở 28 ô (≥ 0,93); lật > 0 ở 20 ô (cho phép 0); lồi ring.01 3,2 mm (≤ 2) | DA-2.10 không đạt, TẮT (ghi tồn). Kể cả bật, vẫn còn 13 ô (gốc ngón, ngón cái) [BB 2.10] |
| luật: trần K (thà hụt thể tích còn hơn gồ) | khuỷu 120°/140° (4) | V 0,915 / 0,863 (\|V−1\| ≤ 0,05) | trần K 0,10 giới hạn phồng bù; hạ trần thì lồi tăng |
| luật: khớp cầu vai | vai 90° (2), vai 150° (2) | V 0,935 (≤ 0,03) / 0,858 (≤ 0,05); vai 150° bẹp 112 (≤ 37), cạnh max 4,72 (≤ 3), cạnh min | khớp cầu không nới, trần K; vai 150° là tư thế cực trị |
| luật: cổ không có xương phụ | cổ ngửa 40° (1) | V 0,960 (\|V−1\| ≤ 0,03) | LBS thuần ở cổ |
| tiếp xúc da–da thật / ngưỡng (chưa tách) | háng 90° (2), ngồi xổm (2) | lật 49 / 107 (≤ 20), xuyên 89 / 237 (≤ 30), bẹp 100 / 134 (≤ 60) | đùi ép vào bụng/bắp chân là tiếp xúc thật; thước xuyên/lật chưa phân biệt va chạm hợp lệ; cần va chạm hoặc hình sửa (DA-4) |
| lưới / trọng số nguồn | toàn cục | lệch T/P 2,883 mm (≤ 0,05) | lưới nách/sườn và trọng số vai Antonia không đối xứng (soi gương rồi chạy lại: lệch 0) [da.md 2] |

Tổng: 30 + 4 + 4 + 1 + 4 = 43 ô; 24 ô đạt (khuỷu 45/70/90, gối 120, cổ cúi/xoay/nghiêng, cổ ngửa vùng đầu, ngồi xổm
cẳng chân/bàn chân, vặn thân, vặn cẳng tay).

## 8. TỒN (ghi lại, chưa sửa)

1. **Lệch trái/phải vai** do lưới/trọng số nguồn: V1 4,30 mm (vai 150°) [da.md 2], #14 2,883 mm (Antonia), 6,032 mm (dáng 1)
   [đo 5.2]. Code đối xứng (soi gương cả nhân vật → lệch 0,000000 mm) [da.md 2].
2. **Lật ở dáng cực trị (nhóm B)**: vai 150° dáng 1 lật 15 (tệ nhất một bên; do tam giác hỏng lúc nghỉ ở nách); gối 120°
   dáng 2 lật 5 (V1: 17; do luật, #14 giảm nhưng không về 0) [BB 5.1], [đo 5.2].
3. **Nắm tay** (DA-2.10): 0/30 ô P ở mặc định; bật xương ngón được 17/30 nhưng mất 24 ô N [BB 2.10].
4. **Cổng P**: 43/67 ô trượt ở mặc định (mục 7); toàn cục trượt lệch T/P.
5. Nền N đo trên Antonia nên dáng cực trị trượt N nhiều ô (126/170, 130/170) dù P gần như mặc định [đo 5.2].
6. Ngưỡng P cho gối 60°/140°, háng 45° chưa đặt (`nguong::P_CHUA_DAT`) [da.md 7].

## 9. Chờ người dùng quyết

- (đã quyết 2026-12-10) đổi mặc định xương phụ sang #14 → ĐÃ LÀM, nền N v5 đã sinh lại (Python `sinh_da_do_nen.py --phu
  bat14 --k 6`, Rust = Python 67/67).
- (đã quyết 2026-12-10) DA-2.10: ghi tồn, ngón mặc định tắt.
- (đã quyết 2026-12-10) DA-1.8: LBS + xương phụ là mặc định.
- **Còn chờ:** xoá `xuong/crates/xuong-phu/src/ngon/gian_k.rs` (không dùng ở mặc định; xoá phải sửa kèm `ngon.rs`,
  `tests/ngon.rs`) [da.md 6d.8].
- **Còn chờ:** P mới 35,8 % < 90 % → có làm hình sửa DA-4 (đích: khuỷu/vai V, háng/ngồi xổm, nắm tay) hay nới tiêu chí?
- **Còn chờ:** đối xứng hoá trọng số vai nguồn (tồn lệch T/P) [da.md 7 (b)].

## 10. Ghi chú cho miền XUẤT

- Da mặc định cắt **k = 6** xương/đỉnh; VRM/GLB chỉ nhận **4** xương/đỉnh. Cắt tiếp về 4 bằng `xuong_da::cat_k` lệch
  ≈ **2,6 mm** (2,618 / 2,588 mm) so với **0,18 mm** ở k = 6 [BB 1.7]. `02_da.md` mục 7 ghi XUAT dùng k = 8 mặc định và
  `cat_k` cho k = 4 — cần chọn lại theo k = 6 hoặc chấp nhận lệch ≈ 2,6 mm.
- Xương phụ mặc định là 206 xương (32 xương vành mới so V1); khi xuất phải nướng vào chuyển động (`xuong_phu::kieu::nuong`)
  như các xương phụ khác; các xương vành không có tên VRM humanoid.

## 11. Tái lập

Chạy trong `xuong/`:
```
cargo test -p xuong-do-da --release --test chot_da -- --include-ignored --nocapture --test-threads=1   # mặc định, 67/67, P
cargo test -p xuong-do-da --release --test ba_dang -- --ignored --nocapture --test-threads=1           # 3 dáng (#14)
cargo test -p xuong-do-da --release --test so_sanh -- --ignored --nocapture --test-threads=1           # 3 cách gắn
cargo test -p xuong-do-da --release --test tim_he_so -- --ignored --nocapture --test-threads=1         # V1 vs #14, 108 cấu hình
```
Golden Python (từ `D:\single-person-v4`, env `OPENBLAS_NUM_THREADS=1 PYTHONIOENCODING=utf-8 PYTHONPATH=D:/single-person-v4`):
`python xuong/vang_py/sinh_da_do_nen.py --phu bat14 --k 6` → `phu14_antonia_f32.npz`, `nen_antonia_phu14_k6_v5.npz`.

## 12. DA-1.9 vòng 3 — pháp tuyến đa luồng nhanh hơn (2026-12-12)

Vướng cũ: 500k đỉnh/8 luồng p90 sát 4 ms (3,94–4,07 ms; dưới tải 4,2–5,5 ms). Pháp tuyến chiếm ~2/3 (2,3 ms).
Bản cũ hai lượt ghi 12 MB pháp tuyến mặt (1 triệu mặt) ra RAM rồi đọc lại → bị giới hạn băng thông.

| Cách | Ý | Kết quả (đo xen kẽ cùng tiến trình, máy đang tải 55–100 %) |
|---|---|---|
| A. Hai lượt (cũ) | mặt cả lưới → đỉnh | 500k/8 luồng p50 2,95–5,56 ms |
| B. Tính thẳng | mỗi đỉnh tự tính tích có hướng các mặt kề (3×) | đã thử vòng 1: 1 luồng chậm ~2×, 8 luồng ngang A |
| **C. Theo lát (chọn)** | lát 4 096 đỉnh: tính mặt trong khoảng `[t0,t1]` vào bộ đệm nhỏ (L2), rồi cộng | p50 nhanh hơn A 12–25 % (2,52 vs 2,95; 2,69 vs 3,36; 3,24 vs 3,85; 3,72 vs 4,92; 4,91 vs 5,56 ms) |
| C′. Lát 8 192 | ít mặt tính lặp hơn | không hơn C (máy tải 100 %, nhiễu) → giữ 4 096 |
| D. Chia nhỏ khối | 4 khối/luồng, giới hạn đúng k luồng (`be_luong` có `toi_da`) | luồng bị HĐH dừng chỉ giữ 1/4k việc thay vì 1/k → đỡ đuôi p90 |

Chốt: đa luồng + lưới cục bộ → C; một luồng hoặc lưới không cục bộ (`phap::luoi_cuc_bo`, xét 8 lát mẫu) → A.
Lý do giữ A cho một luồng: Antonia 36k KHÔNG cục bộ theo thứ tự đỉnh → C rơi về tính thẳng, chậm 2,3× (1,70 vs 0,72 ms).
Mọi đường trùng `phap_tuyen_gather` từng bit (cùng `phap_mat`, cùng thứ tự cộng); thứ tự khối không ảnh hưởng.
Chưa đo được cổng ≤ 4 ms lúc máy rảnh (khi đo: 25 tiến trình cargo/rustc, tải 55–100 %); tái lập:
`cargo test -p xuong-da --release --test song_song -- --ignored --exact do_phap_cu_moi do_song_song --nocapture`.
