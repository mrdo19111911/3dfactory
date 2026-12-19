# DA: bảng ĐỀ XUẤT rà ngưỡng mức P của cổng da (2026-12-12) — CHỈ ĐỀ XUẤT, chưa đổi gì

Không đổi ngưỡng, cổng, tư thế, golden, code `src/`. Mọi số dưới đây từ MỘT lần chạy (cổng P thật `chay_cong_k`, k = 6,
`CauHinhCong::default()`), mỗi ô được đo lại bằng đúng thước cổng và `assert` trùng từng bit với kết quả cổng.

Test: `crates/xuong-do-da/tests/nguong_de_xuat.rs` + `tests/nguong_de_xuat/{bang_a,bang_b,chay,do_them,in_bang,pha}.rs`
(≤ 230 dòng/file, `#[ignore]`), dùng lại `tests/moc_tham_chieu/{nap,gan_goc}.rs`. Chạy (≈ 90 s):
```
MOC_THU_MUC=<SCRATCH>\moc ND_MD=<file>.md ND_PHA_MD=<file>.md cargo test -p xuong-do-da --release --test nguong_de_xuat -- --ignored --nocapture --test-threads=1
```
`<SCRATCH>` = `C:\Users\Ryzen\AppData\Local\Temp\claude\e30642458b71404c\8746f1d7-2962-4242-9739-6253af2fef2b\scratchpad`
(npz mốc của `da_nguong_moc.md`). Bảng chi tiết 67 ô × 11 cấu hình: `<SCRATCH>\nd_mo_phong.md`; phá thử: `<SCRATCH>\nd_pha.md`.

Nguyên tắc dùng: ngưỡng phải bắt lỗi NHÌN THẤY; không nới ở chỗ có mốc đạt mà app trượt; mỗi đề xuất có phá thử.
Luật chọn số ở mức A (chỗ KHÔNG mốc nào đạt): ngưỡng mới = mốc tốt nhất (không tính app) ± ~10 %; chỗ app đã đạt và đạt
với dư lớn mà thước còn lọt lỗi → SIẾT.

## 1. Bảng đề xuất

### Mức A — đổi giá trị, không đổi cách chấm (áp nhanh: sửa `nguong/bang_p.rs`)

| # | ô | chỉ số | hiện tại (nguồn) | vấn đề | đề xuất | căn cứ số | ô đổi (app tốt nhất) |
|---|---|---|---|---|---|---|---|
| A1 | ngồi xổm đùi T/P | bẹp | ≤ 60 (c*) | mâu thuẫn với xuyên ≤ 30 | ≤ 165 (≈ 7,5 % vùng 2 209); GIỮ lật ≤ 20, xuyên ≤ 30 | `nep_chan`: xuyên → 0 thì bẹp 143/162; mức 0,5: xuyên 38/32 thì bẹp 122/138; cận lý thuyết ≥ 101. B_GOC 58, A18 52 ĐẠT bẹp nhưng xuyên 259/135 (đổi bẹp lấy xuyên) | 0 (ô vẫn trượt lật 105, xuyên 227 = lỗi thật, `nep` gỡ được) |
| A2 | vai 150 T/P | bẹp · cạnh min · cạnh max | 37 (c*) · 0,43 (d) · 3,0 (c) | không mốc nào đạt; cạnh = cực trị 1 cạnh / ~6 600 | bẹp ≤ 45 · cạnh min ≥ 0,30 · cạnh max ≤ 3,9 | A18 bẹp 40–41; cạnh min tốt nhất 0,334 (A14 P) ×0,9; cạnh max A18 3,53 ×1,1 | 0 (app bẹp 66/55 > 45: A18 làm được 40 ⇒ lỗi app) |
| A3 | nắm tay gốc trỏ/giữa/nhẫn/út (8 ô) | lật | 0 (d, "tạm") | 0 tuyệt đối trên ~4 000 tam giác | ≤ 4 (≈ 0,1 % vùng) | app_E 6/10 (ở kẽ cái–trỏ do ngón cái); `GOC_KE2` 2/4; "chỉ 4 ngón" 0 | 0 (app_E vẫn 6/10 > 4) |
| A4 | nắm tay thumb.02 T/P | V max · lồi | 1,05 · 2 mm (d) | mọi mốc Antonia trượt; vùng V trùm da kẽ cái–trỏ | V ≤ 1,25 · lồi ≤ 4 mm | V: B_GOC 1,19, A14/B 1,20, đốt cứng 1,24, CAI 1,21; lồi: A18 3,64–3,71 (Antonia 7,2–8,4) | 0 (CAI qua V, trượt lồi 7,66) |
| A5 | khuỷu 120/140 T/P | lật · xuyên | 5/10 · 10/20 | thước lọt: app 0/0 mà ngưỡng cho tới 20 | SIẾT lật ≤ 2, xuyên ≤ 4 | app (mọi cấu hình app) 0/0; phá thử lật 5 tam giác ở khuỷu 140: ngưỡng cũ chỉ bắt nhờ lồi | 0 |
| A6 | vai 90 / vai 150 T/P | lật | không xét | phá thử lật 17 tam giác ở vai: KHÔNG chỉ số nào bắt | SIẾT thêm lật ≤ 0 | mọi cấu hình, mọi mốc = 0 ở 4 ô | 0 |
| A7 | gối 120 T/P | xuyên · lồi · lõm | không xét | phá thử cẳng xuyên đùi 3 cặp: LỌT; phồng 5 mm: bắt 0/12 | SIẾT thêm xuyên ≤ 2, lồi ≤ 7 mm, lõm ≥ −4 mm | app 0 · 5,17 · −1,71 (A14 5,06; AV1 8,39 → AV1 đã trượt sẵn) | 0 |

GIỮ (có căn cứ, không đổi):
- V khuỷu 45–140, vai 90/150, gối 120: app đạt, mốc (A14, B_*, A18) trượt ⇒ ngưỡng đạt được, bắt sụp kẹo (B_LBS 0,79–0,88).
- cổ ngửa V ≥ 0,97: B_DQS/B_GOC/A18 đạt (app 0,960) ⇒ lỗi app.
- lồi Index.01 / Ring.01 ≤ 2 mm: A18 0,7–1,6 ⇒ lỗi app. V Middle/Little.01 ≥ 0,93: B_DQS đạt cả V lẫn lồi (chỉ trượt lật). Ring.01 V: A18_DQS 0,939/0,951.
- thumb.01 V ≥ 0,93: mọi mốc đạt; CAI đạt bên trái.
- háng 90 đùi lật ≤ 20, xuyên ≤ 30, bẹp ≤ 60: `nep` vòng 2 (SO_SANH_HINH_SUA §8b) đạt cả ô hai bên (lật 0, xuyên 0, bẹp 50–56) với |V thân − 1| 1,75 % < 2 % ⇒ đạt được; mâu thuẫn "đạt ô thì V thân vượt" của đợt 1 KHÔNG còn đúng.
- V thân ≤ 2 %, lệch T/P ≤ 0,05 mm (toàn cục, không tính trong /67): giữ, ghi "ước lượng"; lệch T/P cần lưới nguồn đối xứng.

### Mức B — đổi cách chấm (cần code cổng + nền mới)

| # | ô | đổi gì | định nghĩa đo được | mô phỏng | kết quả |
|---|---|---|---|---|---|
| B1 | háng 90 + ngồi xổm đùi (lật, bẹp, xuyên); vai 150 (bẹp) | đếm NGOÀI "dải nếp phía trong", GIỮ giá trị ngưỡng | tam giác có mọi đỉnh phần gập f ∈ [0,05; 0,95], f = ⟨R_v − R_cha, R_con − R_cha⟩ / ‖R_con − R_cha‖² (xoay trộn theo da, gồm xương phụ, không tên) VÀ tâm ở phía gập (hướng dịch của phần f ≥ 0,95); xuyên: bỏ cặp có cả hai tam giác trong dải | có | app hang_90 T: lật 47→14, xuyên 91→29, bẹp 97→7 ĐẠT; P xuyên 33 > 30 trượt; ngồi xổm lật 28, xuyên 135 trượt; vai 150 bẹp 66→4. B_LBS háng vẫn trượt (58/96/102, V 0,81); A18 háng lật 3, bẹp 19, xuyên 95 trượt |
| B2 | vai 150 | cạnh min/max: phân vị 0,5 % / 99,5 % thay cực trị, GIÁ TRỊ CŨ 0,43 / 3,0 | phân vị trên mọi cạnh (theo tam giác) của vùng | có | app T 0,43 / 2,12, P 0,45 / 1,86 ĐẠT (T sát mép); B_LBS 0,30 TRƯỢT; A18 0,55 / 2,05 |
| B3 | mọi ngưỡng đếm | đơn vị → % tam giác vùng | N / số tam giác của vùng ô | tương đương trên Antonia (không đổi trạng thái) | lệch ~40× giữa ô (cổ 12/19 209 = 0,06 %, đùi 60/2 209 = 2,7 %) — cần trước khi dùng nhân vật lưới khác |
| B4 | ô có lồi/lõm + gối/vai | lồi theo ĐỈNH so với nền đã duyệt (|d_v − d_v,nền| ≤ 3 mm) thay cực đại cả ô | d_v như thước lồi; nền theo đỉnh | KHÔNG (cần nền theo đỉnh) | thước hiện tại mù: phồng 5 mm bắt khuỷu 90 9/12, khuỷu 140 1/12, gối 0/12, vai 90 0/12; lõm 5 mm 0–1/12. Thử "gồ cục bộ" (trừ trung bình vành [ρ; 2ρ]) KHÔNG giúp: tự nhiên 12–17 mm ở vai/ngón, Δ gồ ≈ Δ lồi |
| B5 | thumb.02 | V đo trên đoạn xương, bỏ da kẽ cái–trỏ | tập đỉnh ≥ 0,5 họ cái VÀ không thuộc dải kẽ | KHÔNG | nguyên nhân V > 1,05 đã đo (SO_SANH_PHU "Da ngón cái") |
| B6 | xuyên | số cặp → độ sâu xuyên (mm) | cần khoảng cách có dấu thật | thử xấp xỉ (đỉnh ngoại gần nhất): HỎNG (26–29 mm cả ở cổ/khuỷu không xuyên) | không dùng; để mở |

Đã thử và BỎ: (i) loại "chạm da" (hai mảng nghỉ xa > 3 cm, tư thế gần < 1 cm, pháp tuyến dự đoán ngược): chỉ 10 tam giác ở
háng 90, không tách được lật ở nếp bẹn (lật ở nếp là da tự gập trong < 3 cm). (ii) B1 áp cho MỌI ô: dải chiếm 50 % vùng khuỷu 90,
66 % gối 120; phá thử "lật trong dải gối" 9 tam giác thì ngoài dải chỉ 4 ≤ 5 ⇒ lọt ⇒ chỉ áp ở ô gập sâu có da chạm da.

## 2. Bảng P /67 trước / sau (cùng một lần chạy)

| cấu hình | P cũ | mức A | mức B (= A + B1 + B2) | nắm tay cũ/A/B /30 |
|---|---|---|---|---|
| APP (mặc định) | 32 | 32 | 35 | 2/2/2 |
| APP_E (+ GOC_GON) | 48 | 48 | 51 | 18/18/18 |
| APP_E_CAI (+ GOC_GON + DE_XUAT_CAI) | 49 | 49 | 52 | 19/19/19 |
| A14 (Python #14) | 26 | 26 | 29 | 2 |
| AV1 (Python vòng 1) | 16 | 16 | 18 | 2 |
| B_LBS (LBS thuần, kẹo) | 18 | 18 | 18 | 2 |
| B_DQS | 13 | 13 | 13 | 2 |
| B_GOC (rig gốc xấp xỉ) | 11 | 11 | 11 | 2 |
| B_GOC_LBS | 16 | 16 | 16 | 2 |
| C_A18 | 11 | 11 | 11 | 1 |
| C_A18_DQS | 13 | 13 | 13 | 0 |

Ô đổi trạng thái: mức A — KHÔNG ô nào, ở cả 11 cấu hình (không đạt→trượt, không trượt→đạt): mỗi ô được nới đều còn trượt
chỉ số khác (lỗi thật). Mức B — trượt→đạt: app/APP_E/CAI: hang_90 T, vai_150 T, vai_150 P (+3); A14: hang_90 T/P, vai_150 T;
AV1: hang_90 T/P. Không ô nào đạt→trượt ở cấu hình nào (các ô SIẾT của A đều 0 ở app).

## 3. Phá thử (Antonia, app + GOC_GON, thước cổng; chi tiết `<SCRATCH>\nd_pha.md`)

| phép phá | ô | đo trước → sau | cũ bắt? | A bắt? | B bắt? |
|---|---|---|---|---|---|
| (a) sụp kẹo: LBS thuần không xương phụ (dòng B_LBS) | khuỷu 120/140, gối 120, vai 90/150 | V 0,86–0,88 / 0,79 / 0,84–0,86 / 0,74–0,79 | có (V) | có (V) | có (V; vai 150 thêm phân vị cạnh 0,30) |
| (b) lật mảng 0,5–0,6 % vùng, mặt ngoài | khuỷu 90 / khuỷu 140 / gối 120 | lật 0 → 8 / 7 / 8 | có / chỉ nhờ lồi / có | có / có (lật) / có | có / có / có |
| (b) như trên | vai 150 | lật 0 → 17 | KHÔNG chỉ số (ô trượt sẵn vì bẹp) | có (lật ≤ 0 mới) | có |
| (b) như trên | đùi háng 90 / ngồi xổm | lật 47 → 62 / 105 → 120 | trượt sẵn | trượt sẵn | háng: BẮT (ngoài dải 14 → 26 > 20); ngồi xổm trượt sẵn |
| (b) như trên | mu bàn tay index/middle.01 | lật 6 → 36 / 41 | trượt sẵn | trượt sẵn (36 > 4) | trượt sẵn (36 > 4) |
| (b) lật TRONG dải nếp | khuỷu 90 / gối 120 / vai 150 / bẹn | lật 0→10 / 0→9 / 0→14 / 47→63 | có / có / – / sẵn | có / có / có / sẵn | có / có / có / BẮT (xuyên ngoài dải 35) |
| (c) cẳng tay xuyên bắp tay | khuỷu 90 | xuyên 0 → 31 | có | có | có |
| (c) cẳng xuyên đùi | gối 120 | xuyên 0 → 3 | LỌT | có (≤ 2 mới) | có |
| (c) cánh tay xuyên thân | vai 90 | xuyên 0 → 0 (thân ngoài vùng đếm) | chỉ nhờ giãn2 | có (lật) | có |
| (c) đùi xuyên bụng (đẩy 8 mm) | háng 90 | xuyên 91 → 94 | trượt sẵn | trượt sẵn | LỌT (ngoài dải 29 → 27) |
| (d) phồng / lõm 5 mm, 12 tâm | khuỷu 90 | | 9/12 · 1/12 | 9/12 · 1/12 | như A |
| (d) như trên | khuỷu 140 | | 1/12 · 0/12 | như cũ | như cũ |
| (d) như trên | gối 120 | | 0/12 · 0/12 | 4/12 · 1/12 | như A |
| (d) như trên | vai 90 | | 0/12 · 0/12 | như cũ | như cũ |
| (e) mốc xấu dưới bảng mới | B_LBS / A18 / B_GOC | 18 / 11 / 11 | | 18 / 11 / 11 | 18 / 11 / 11 — không nhảy |

Kết luận phá thử: mức A không làm lọt phá thử nào mà ngưỡng cũ bắt, và bắt thêm 3 phép (lật vai, xuyên gối, phồng gối 4/12).
Mức B lọt đúng 1 phép: mảng đùi đẩy xuyên bụng 8 mm ngay ở nếp bẹn (chỉ +3 cặp, nằm trong dải) — đó là giá của việc bỏ đếm
trong dải; muốn bắt cần B6 (độ sâu thật). Thước lồi mù với phồng/lõm cục bộ ở mọi ô (d) — căn cứ cho B4.

## 4. Trần lý thuyết

Với ngưỡng HIỆN TẠI:
- Chứng minh chặt ở mức cổng (mọi lời giải): KHÔNG ô nào.
- Chứng minh dưới luật hình sửa hiện hành (giữ bán kính, phồng ≤ 6 mm): ngồi xổm đùi ×2 (xuyên ≤ 30 ⇒ bẹp ≥ 122 đo, ≥ 101 lý thuyết).
- Gần chặt (mọi cách gắn đã thử): thumb.02 ×2 (V ≥ 1,19 ở mọi da Antonia, kể cả đốt cứng 1,24 — vùng đo trùm da kẽ phải giãn khi dạng 39°).
- Chưa ai đạt nhưng chưa chứng minh: vai 150 cạnh min ×2 (tốt nhất 0,334), gốc 4 ngón lật = 0 (GOC_KE2 2/4, "chỉ 4 ngón" 0).
- ĐÃ BÁC (trước nghi là mâu thuẫn): háng 90 ×2 (`nep` vòng 2 đạt ô, V thân 1,75 %); gốc giữa/nhẫn/út V ≥ 0,93 ∧ lồi ≤ 2 ×6 (B_DQS đạt middle/little, A18_DQS đạt V ring); cổ ngửa (mốc đạt).
- ⇒ Trần: 67 nếu đòi chứng minh chặt; 63 nếu tính 4 ô "dưới luật hiện hành / gần chặt".

Với bảng mức A: app tốt nhất = APP_E_CAI 49/67 (không đổi; mức B: 52). 18 ô còn trượt ở mức A, đều là lỗi thật của app hoặc
chưa chứng minh được ngược lại: háng 90 ×2 (lật/xuyên/bẹp — `nep` gỡ được), ngồi xổm đùi ×2 (lật/xuyên), vai 150 ×2 (bẹp 66/55 >
45, T thêm cạnh 4,19 / 0,30), cổ ngửa V 0,960, nắm tay: index ×2 (lật, lồi 12,6), middle ×2 (V, lật), ring ×2 (V, lật, lồi),
little ×2 (V, lật, lồi), thumb.02 ×2 (lồi 7,66), thumb.01 P (lật 1).

## 5. Rủi ro / điều không chắc

- Ước lượng chứ không đo: "da thật ở nếp bẹn/nách nén ≥ 2×" và "lật/xuyên trong dải nếp không nhìn thấy" — suy luận giải phẫu,
  không có số da người. A1 (bẹp ≤ 165) dựa vào `nep` của chính app (một cách uốn), không phải cận dưới mọi cách.
- Mốc yếu: B_GOC chỉ XẤP XỈ rig gốc (không B-bone, không corrective smooth) — số bẹp ngồi xổm 58 của nó không dùng làm căn cứ
  nới/siết; A18 gộp 160 DEF về 54 xương, bỏ B-bone, lưới khác (23 k đỉnh), lệch T/P ra 0 chưa kiểm. A2 dựa vào A18 nhiều.
- Mức A không đổi ô nào ⇒ trên Antonia nó gần như "đổi số cho đúng nghĩa"; giá trị nằm ở chỗ ngưỡng còn lại bắt lỗi thật.
- B1 bỏ cả lật/xuyên thật nằm trong dải nếp (phá thử háng lọt). Dải định nghĩa theo xoay trộn: rộng (29 % vùng đùi háng 90).
- Phân vị cạnh 0,5 % vai 150 T của app = 0,43 đúng mép.
- Phá thử (c) đùi→bụng chỉ đẩy 8 mm (+3 cặp) — phép phá yếu; (d) 12 tâm/ô, ρ 25 mm (ngón 11 mm), biên độ dọc pháp tuyến nên Δ đo ≤ 5 mm.
- Hình sửa (crate `xuong-hinh-sua`, 49/67) KHÔNG chạy lại ở đây.

## 6. Quyết định của điều phối 2026-12-12

- **Áp mức A3–A7**; **A1, A2 giữ cũ** (người kiểm `da_nguong_kiem.md` §5: A1 không đổi ô nào và 165 ≈ bẹp của chính `nep_chan`, A18 đạt bẹp ≈ 56–59 nên chưa chứng minh bất khả; A2 bẹp ≤ 45 lỏng gấp đôi A18 quy về mật độ Antonia (≈ 22), cạnh min/max chỉ chép số app/A18).
- **A3 mở rộng sang thumb.01** (người kiểm: lật 1/1 244 = 0,08 % nên đề xuất bỏ sót ô này): lật ≤ 1. Người kiểm không nêu số riêng nên dùng cùng tỉ lệ ≈ 0,1 % (không rộng hơn 4).
- **Mức B đã cân nhắc và BÁC**: dải nếp chiếm 29 % vùng đùi (16–17 % vai 150) nên là vùng mù cho lỗi thật — đùi đẩy vào bụng 8 mm lọt, mảng 5 tam giác sâu 20 mm lọt, lật tới 80 tam giác trong dải lọt; "+3 ô" chỉ là kết quả của tham số w = 0,05 (w = 0,10 → +2, 0,25 → +1).
- **Hạn chế đã biết, chưa làm**: thước lồi mù với phồng 5 mm (B4 cần nền theo đỉnh); háng 90/ngồi xổm/vai 150 chưa có ngưỡng lồi.
- Mã: `crates/xuong-do-da/src/nguong/ap_a.rs` (`BangP::{Cu, Moi}`, mặc định `Moi`; `nguong::nguong_p_o`); sao lưu `src/nguong/{bang_p,nguong,nen_o}_cu_2026-12-12.rs.txt` (`nguong_cu`/`nen_o_cu` là bản của `src/nguong.rs` và `src/nen_o.rs`). Test: `tests/nguong_a.rs`.

Bảng ngưỡng ĐÃ ĐỔI (cổng P; "ô" = tư thế + vùng VRM, hai bên T/P):

| ô | chỉ số | cũ → mới | căn cứ |
|---|---|---|---|
| nắm tay: Index/Middle/Ring/Little Proximal (gốc .01, 8 ô) | lật | 0 → ≤ 4 | A3: 0 tuyệt đối trên ~4 000 tam giác; app_E 5/9, GOC_KE2 2/4 |
| nắm tay: ThumbMetacarpal (thumb.01, 2 ô) | lật | 0 → ≤ 1 | A3 mở rộng (điều phối); người kiểm: 1/1 244 = 0,08 % |
| nắm tay: ThumbProximal (thumb.02, 2 ô) | V max | 1,05 → 1,25 | mọi mốc Antonia 1,19–1,24 (đốt cứng 1,24); 1,25 ≈ 1,3 mm phồng |
| nắm tay: ThumbProximal | lồi | 2 → 4 mm | A18 3,64–3,71; app 7,66 vẫn trượt |
| khuỷu 120 cẳng tay (2 ô) | lật | 5 → 2 | A5 siết: app 0; phá thử lật 5 tam giác |
| khuỷu 120 cẳng tay | xuyên | 10 → 4 | như trên |
| khuỷu 140 cẳng tay (2 ô) | lật | 10 → 2 | A5; cũ lọt lật 5 tam giác |
| khuỷu 140 cẳng tay | xuyên | 20 → 4 | A5; app 0 |
| vai 90 cánh tay (2 ô) | lật | không xét → ≤ 0 | A6: mọi mốc 0; cũ lọt lật 17 tam giác |
| vai 150 cánh tay (2 ô) | lật | không xét → ≤ 0 | như trên |
| gối 120 cẳng chân (2 ô) | xuyên | không xét → ≤ 2 | A7: app 0; cũ lọt cẳng xuyên đùi |
| gối 120 cẳng chân | lồi | không xét → ≤ 7 mm | A7: app 5,17, A14 5,06 |
| gối 120 cẳng chân | lõm | không xét → ≥ −4 mm | A7: app −1,71 (CHƯA kiểm độc lập; xem kết quả phá thử bên dưới) |

Kết quả đo sau khi áp (`tests/nguong_a.rs`, cùng một lần chạy cổng P thật): P /67 cũ → mới — APP 32 → 32; APP_E 48 → 48;
APP_E_CAI 49 → 50 (thumb.01.R trượt "lat" → đạt; đúng một ô đổi, không ô nào đạt → trượt). N /67 (APP) 67/67, ngưỡng N và toàn cục không đổi.
Phá thử (bảng cũ → mới, 4–12 vị trí/phép): lật 5 tam giác khuỷu 140 bắt 2–3/6 → 6/6, vai 150 0/6 → 6/6, vai 90 0/6 → 6/6;
cẳng xuyên đùi gối 120 0/4 → 4/4 (3 cỡ mảng); phồng 8 mm gối 120 0/12 → 4/12 (lọt 8/12 — thước lồi mù); lõm 6 mm bắt 1/12, lõm 9 mm bắt 3/12
(ngưỡng lõm −4 mm bắt rất ít vì chuông lõm làm cực trị đo chỉ 5,7–8 mm); phồng làm V thumb.02 > 1,25: bắt 3/8 tâm (5/8 tâm không làm V vượt vì
nằm ngoài kẽ cái–trỏ); lật 20–40 tam giác thumb.01: bắt 4/4 ở cả hai bên; lật 5 tam giác gốc ngón dài: app đã trượt sẵn (lật nền 5–9 > 4).
