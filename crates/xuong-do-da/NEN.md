# Nền cổng N — 2026-12-10

## Nền ĐANG DÙNG: v5 (DA-5.2) — xương phụ mặc định #14

- Người dùng chốt (2026-12-10, qua điều phối): xương phụ MẶC ĐỊNH = cấu hình #14 của DA-2.9 (`CauHinhPhu::default()` =
  `DE_XUAT_14`: K_TRAN 0,10 · RONG 2 · SO_VONG 3 · nới vùng trộn mức 1; Antonia 206 xương). Cấu hình cũ giữ tên `V1`.
- Golden: `xuong/vang/da/phu14_antonia_f32.npz` (xương phụ #14 do Python dựng: `bo_xuong.phu` + `can_bang` trần 0,10 +
  bản Python của luật nới `vang_py/_sinh_da_do_nen_noi.py`; tự kiểm: cùng đường với cấu hình V1 dựng lại `phu_antonia_f32`
  lệch 0) và `nen_antonia_phu14_k6_v5.npz` + `nen_tong_k6_v5.json`. Lệnh: `python xuong/vang_py/sinh_da_do_nen.py --phu bat14
  --k 6` (~60 s, env như dưới). Thước v4, k = 6. Bảng Rust `src/nen_o_k6_v5.rs` chép máy = `nen_o::BANG`.
- Rust = Python: da #14 |Δw| = 0, 0 hàng khác tập xương; cổng N 67/67 ô trùng golden, toàn cục trùng ± 1e-4
  (`tests/chot_da.rs`). Cổng N mặc định ĐẠT 67/67 + toàn cục; tắt phụ trượt 28/67 + |V thân|; phóng 1,2× giữ kết luận
  (`tests/nen_cong.rs`).
- Nền toàn cục v5 (so v4): lệch T/P 2,883 mm (4,299), |V thân − 1| 0,00463 (0,0109), w bỏ 3,94 % (=), lệch cắt 0,179 mm (=).
- Cổng P mặc định mới: 24/67 ô đạt (v4/V1: 14/67); toàn cục P trượt lệch T/P 2,883 mm > 0,05.
- Bảng v4 (V1) bên dưới giữ để tra cứu (`BANG_K6_V4`); chạy cổng trên nhân vật V1 thì dùng `CauHinhCong::v1()`.

## Nền v4 (DA-3.15 vòng 3; thước v4 từ DA-2.10 vòng 2) — cấu hình xương phụ V1, tra cứu

**Nguồn duy nhất của nền cổng:** golden Python `xuong/vang/da/nen_antonia_phu_k6_v4.npz` (+ mục trong
`nen_tong_k6_v4.json`), sinh bằng `python xuong/vang_py/sinh_da_do_nen.py --k 6` (env `OPENBLAS_NUM_THREADS=1
PYTHONIOENCODING=utf-8 PYTHONPATH=D:/single-person-v4`, ~50 s). Bảng Rust `src/nen_o_k6_v4.rs` CHÉP MÁY bằng
`python xuong/vang_py/_sinh_da_do_nen_rs.py nen_antonia_phu_k6_v4`. `NEN_K = xuong_da::cat_k::K_MAC_DINH = 6` (người dùng chốt).
Bảng thước v3 (`src/nen_o_k6.rs`, golden `nen_antonia_phu_k6.npz`, `nen_tong_k6.json`) giữ để tra cứu.

## Thước v4 — lồi/lõm khớp ngón (DA-2.10 vòng 2)

- Lỗi thước v3: khớp ngón không có trong bảng bán kính nên R_mỏm = 0,07·s (≈ 3 đốt ngón), bao cả mu các khớp kế bên
  đang gập; da cứng hoàn toàn (k = 1) cũng đo lồi > 2 mm ở 18/30 ô nắm tay (người kiểm DA-2.10 vòng 1).
- Thước v4, CHỈ khớp ngón (tên VRM có Thumb/Index/Middle/Ring/Little; các khớp khác giữ nguyên):
  - R_mỏm = `C_MOM_NGON` × dài đốt của vùng, `C_MOM_NGON = 0,5`: khớp kế sau cách tâm đúng 1 dài đốt, nên vùng mỏm
    của hai khớp liền nhau chỉ chạm ở trung điểm đốt. Chọn một lần theo hình học, không dò theo số đo.
  - Bỏ khỏi tập lồi/lõm các đỉnh có ≥ 0,5 trọng số trên CON CHÁU của đốt (trừ chính đốt): da của đốt sau và xương
    sửa của khớp sau (theo cây xương, không dùng tên). Nhóm tam giác đếm (lật, xuyên, nếp, giãn, bẹp, cạnh) không đổi.
  - Rust `cong/ban_kinh_vung.rs` + `cong/do_o.rs::dinh_xa_hon`; Python `_sinh_da_do_nen_thuoc.py` (`C_MOM_NGON`,
    `_dinh_xa_hon`).
- So nền v4 với v3 (`tests/thuoc_ngon.rs`): CHỈ 30/30 ô nắm tay đổi, và chỉ ở lồi, lõm (+ Rm lưu kèm — chỉ hai chỉ số
  này dùng bán kính mỏm); 37 ô còn lại và mọi chỉ số khác, toàn cục, da sau cắt trùng tuyệt đối từng bit. Nền lồi
  nắm tay: 26/30 ô > 2 mm (max 8,74) → 2/30 (max 3,23, đốt gần ngón áp út).
- Đo theo thước v4 (`thuoc_ngon::do_nam_tay_thuoc_moi`): da cứng k = 1 còn 2/30 ô lồi > 2 mm (max 4,68; trước 18/30).
  Nắm tay đạt P: ngón tắt 0/30; ngón bật (`xuong_phu::ngon` KHUYEN_DUNG, DA-2.10 vòng 2, số cuối) **17/30**, cổng N
  ngón bật **43/67** (vòng 1 cũ: 12/30, N 37/67). DA-2.10 vòng 2 vẫn KHÔNG ĐẠT (thiếu 13 ô P), ngón mặc định TẮT.

- Nhân vật: Antonia mặc định + xương phụ 174 xương (golden `phu_antonia_f32`), LBS, **cắt k = 6** bằng bản Python của luật
  `xuong_da::cat_k` (`vang_py/_sinh_da_do_nen_luat.py` + `_cat.py` (mẫu ngẫu nhiên, băm splitmix64 chép nguyên) +
  `_qp.py` (KKT, lặp trọng số nhân)). Dãy phép tính chép đúng Rust (quaternion glam, cộng tuần tự, Gauss trụ "hoà → hàng
  sau"). **Trọng số sau cắt Python = Rust TRÙNG BIT** (|Δw| = 0, cùng cấu trúc hàng; cả trên da phụ do Rust `them_chuoi`
  dựng): `tests/nen_cat.rs`. Da sau cắt lưu ở `ra.da_cat.*`. 36 hàng > 6 xương được cắt; w bỏ 3,94 %, lệch cắt 0,179 mm.
- Thước v3 = v2 + **xuyên mới**: chỉ đếm cặp tự xuyên ở tư thế mà CẢ HAI tam giác không thuộc cặp cắt/gần chạm lúc nghỉ
  (phép thử Möller–Trumbore nới, toạ độ trọng tâm ±1e-3, không thứ nguyên). Python `_sinh_da_do_nen_thuoc.xuyen_them`,
  Rust `xuyen::xuyen_them_bo_cham_nghi` (cổng dùng). Hết lệch ±1 ở đầu/cổ: thử nhiễu ±2 ulp f32 trên mọi tư thế cổ → số
  không đổi (bản hiệu số cũ đổi 7/21 ↔ 0). `xuyen::xuyen_them` (hiệu số) giữ nguyên cho DA-0.3.
- Ngưỡng đo bằng mm (lồi/lõm từng ô; lệch T/P, lệch cắt toàn cục) nhân tỉ lệ cỡ người s = `ti_le_co` (`nguong::nhan_mm`,
  `nhan_mm_chung`), cả N lẫn P. Antonia s = 1 đúng từng bit.

Bảng vòng 2 (k = 0, thước v2) giữ ở `src/nen_o_k0.rs` (golden `nen_antonia_phu_k0.npz`, `nen_tong.json` — không đổi).
LBS thuần thước v4: `nen_antonia_lbs_k0_v4.npz` (`--phu tat`; `tests/cong.rs`; bản v3 giữ để tra cứu). Golden cũ không bị ghi đè (bộ sinh từ
chối ghi file đã có, trừ `--ghi-de`).

## Chênh k = 6 (thước v3) so với k = 0 (thước v2)

| Ô | k0 → k6 | Lý do |
|---|---|---|
| cổ xoay / cổ nghiêng, xuyên (cổ / đầu) | 7 / 21 → 0 / 0 | thước v3: các cặp là mắt/răng/lưới chồng đã chạm lúc nghỉ |
| nắm tay đốt gần (8 ô), xuyên | 781/754/507/295 (T), 781/754/508/299 (P) → 778/751/501/289, 774/753/502/293 | thước v3 bỏ tam giác cắt/gần chạm sẵn lúc nghỉ ở gốc ngón |
| mọi ô V / r / cạnh / lồi-lõm | lệch ≤ 4,4e-6 / 1,2e-7 / 0 / 0 | cắt k = 6 chỉ đổi 36 đỉnh |
| toàn cục |V thân − 1| | 0,0108829 → 0,0108827 | như trên; lệch T/P 4,2992 mm không đổi |
| cắt k toàn cục | chưa có → k = 6: w bỏ 3,9415 %, lệch 0,17915 mm | nền mới (`NEN_CHUNG_O.cat_k*`) |

## Kết quả cổng (release, `cargo test -p xuong-do-da --release --test nen_cong -- --ignored --nocapture --test-threads=1`)

- Bật phụ, k = 6: 67/67 ô có nền, 67/67 ô trùng golden Python (V/r/cạnh ≤ 1e-4, **đếm TRÙNG kể cả xuyên — bỏ ngoại lệ ±1**,
  lồi/lõm ≤ 2e-3 mm), **cổng N ĐẠT 67/67, toàn cục đạt**.
- Tắt phụ (LBS thuần): **cổng N TRƯỢT 28/67 ô** + toàn cục |V thân|.
- Phóng Antonia 1,2× (đỉnh, khớp, dài xương; xương phụ dựng lại): bật phụ ĐẠT 67/67 (trước khi nhân s: trượt 66/67);
  tắt phụ trượt 28/67 — cùng số với 1,0× (`phong_1_2_cung_so_o_dat`).
- Cổng P bật phụ (k = 6): trượt 53/67 ô; toàn cục trượt **lệch T/P 4,299 mm > 0,05**; w cắt 3,94 % ≤ 5 % đạt
  (người dùng nới 3 % → 5 % ngày 2026-12-10 khi chốt k = 6), lệch cắt 0,179 ≤ 1 mm và |V thân| 1,09 % ≤ 2 % đạt. P đo cắt ở k = `NEN_K`
  (bảng A ghi k = 4; ngưỡng P giữ nguyên).

## Còn lại

- ĐÃ QUYẾT 2026-12-10: tiêu chí P "w cắt" nới 3 % → 5 % (chốt k = 6, đo 3,94 % → đạt).
- 5 tư thế `nen_o::CHO_KIEM` vẫn chờ kiểm độc lập. Test người kiểm `tests/kiem_da_3_15_v2.rs` (ignored) còn so với nền
  k = 0 thước v2 — cần người kiểm cập nhật cho vòng 3.

## Số LBS thuần (tham khảo)

Thể tích toàn thân LBS: háng 90 −2,96 %, ngồi xổm −7,61 % … Antonia nghỉ: 5 thành phần, giữ 1 (34 584 đỉnh), bỏ 4 (< 2 % SỐ ĐỈNH).

## Ba dáng người (DA-5.1; chạy lại ở DA-5.2 với mặc định mới)

Lệnh: `cargo test -p xuong-do-da --release --test ba_dang -- --ignored --nocapture --test-threads=1` (~8 s). Cách đo như
DA-5.1: dáng + xương phụ MẶC ĐỊNH (#14, Rust), LBS, k = 6, cổng N so nền v5; ngưỡng P tính lại trên cùng chỉ số; ngưỡng mm
nhân s = cao / 1,7468 m. Ô = giá trị tệ nhất trên các vùng của tư thế. `‡` = có vùng trượt N, `†` = đạt N nhưng trượt P.
Không panic, không NaN, không vô cực ở cả 3 dáng.

| dáng | cao (m) | N 17×10: V1 (nền v4) → #14 (nền v5) | P 17×10: V1 → #14 | toàn cục N (#14) | lệch T/P mm V1 → #14 | \|V thân−1\| V1 → #14 | cắt k (#14): w bỏ / lệch mm |
|---|---|---|---|---|---|---|---|
| mặc định | 1,7468 | 170 → 170 | 147 → **154** | đạt | 4,299 → 2,883 | 0,0109 → 0,0046 | 3,94 % / 0,179 |
| cực trị 1 | 2,0710 | 122 → 126 | 144 → **149** | trượt lệch T/P, lệch cắt | 6,432 → 6,032 | 0,0092 → 0,0041 | 2,02 % / 0,325 |
| cực trị 2 | 1,4859 | 123 → 130 | 149 → **155** | trượt w cắt, lệch cắt | 3,046 → 2,264 | 0,0037 → 0,0037 | 4,23 % / 0,186 |

Số V1: DA-5.1 (`ke_hoach/bao_cao/da.md` mục 6c.3; lệch T/P, V thân, cắt k cùng nguồn). Số #14: đo lại ở DA-5.2. N của
hai dáng cực trị so nền ĐO TRÊN ANTONIA (nền × 1,05), nên phần lớn ô `‡` chỉ là "khác Antonia > 5 %" (xem nhận xét DA-5.1,
vẫn đúng). Ô "trượt thêm so với mặc định": dáng 1 = 45 ô, dáng 2 = 40 ô (in bởi test, `bang::truot_them`).

### Dáng mặc định (#14)

| tư thế | V/V0 | r/r0 | lat | xuyen | nep | gian2 | bep05 | canh | loi mm | lom mm |
|---|---|---|---|---|---|---|---|---|---|---|
| khuyu_45 | 0.998 | 1.000 | 0 | 0 | 0 | 0 | 0 | 1.088 | +0.6 | +0.0 |
| khuyu_70 | 0.990 | 1.000 | 0 | 0 | 0 | 0 | 0 | 1.291 | +2.0 | -0.0 |
| khuyu_90 | 0.983 | 1.000 | 0 | 0 | 0 | 0 | 0 | 1.469 | +3.2 | -0.1 |
| khuyu_120 | 0.915 † | 1.000 | 0 | 0 | 0 | 2 | 3 | 1.512 | +3.5 | -0.6 |
| khuyu_140 | 0.863 † | 1.000 | 0 | 0 | 0 | 2 | 14 | 1.600 | +3.5 | -1.1 |
| goi_120 | 0.978 | 1.000 | 0 | 0 | 0 | 11 | 5 | 2.237 | +5.1 | -1.7 |
| hang_90 | 0.998 | 0.767 | 49 † | 89 † | 43 | 99 | 100 † | 5.510 | +0.0 | -5.3 |
| vai_90 | 0.935 † | 1.000 | 0 | 0 | 0 | 10 | 0 | 2.599 | +3.0 | -0.5 |
| vai_150 | 0.858 † | 1.000 | 0 | 0 | 0 | 51 | 112 † | 4.718 † | +4.6 | -2.3 |
| co_cui_40 | 1.023 | 0.942 | 0 | 0 | 0 | 0 | 12 | 1.390 | +1.0 | -3.3 |
| co_ngua_40 | 0.960 † | 1.003 | 0 | 0 | 0 | 0 | 0 | 1.698 | +3.3 | -1.4 |
| co_xoay_40 | 0.982 | 0.986 | 0 | 0 | 0 | 3 | 10 | 2.209 | +0.2 | -1.0 |
| co_nghieng_40 | 0.988 | 0.988 | 0 | 0 | 1 | 4 | 7 | 2.211 | +2.3 | -2.6 |
| ngoi_xom | 0.954 | 0.747 | 107 † | 237 † | 84 | 140 | 134 † | 7.236 | +5.4 | -7.4 |
| van_than_45 | 0.983 | 0.993 | 0 | 0 | 0 | 0 | 0 | 1.495 | +0.0 | -2.0 |
| van_cang_tay_90 | 0.984 | 1.000 | 0 | 0 | 0 | 0 | 0 | 1.425 | -0.0 | -1.1 |
| nam_tay | 0.488 † | 0.599 | 80 † | 778 | 130 | 13 | 541 | 2.339 | +3.2 † | -4.8 |

### Cực trị 1 (cao 2,071 m, to, đầy đặn) — #14

| tư thế | V/V0 | r/r0 | lat | xuyen | nep | gian2 | bep05 | canh | loi mm | lom mm |
|---|---|---|---|---|---|---|---|---|---|---|
| khuyu_45 | 0.998 | 1.000 | 0 | 0 | 0 | 0 | 0 | 1.098 | +0.8 | +0.1 |
| khuyu_70 | 0.990 | 1.000 | 0 | 0 | 0 | 0 | 0 | 1.319 ‡ | +2.6 ‡ | +0.1 |
| khuyu_90 | 0.981 ‡ | 1.000 | 0 | 0 | 0 | 0 | 0 | 1.503 ‡ | +4.1 ‡ | -0.0 |
| khuyu_120 | 0.912 † | 1.000 | 0 | 0 | 0 | 2 | 4 ‡ | 1.538 | +4.4 | -0.6 |
| khuyu_140 | 0.861 † | 1.000 | 0 | 0 | 1 | 2 | 14 | 1.599 | +4.4 | -1.3 |
| goi_120 | 0.988 | 1.000 | 0 | 0 | 0 | 1 | 0 | 1.831 | +5.6 | -0.4 |
| hang_90 | 0.988 ‡ | 1.000 | 58 ‡ | 115 ‡ | 16 | 102 ‡ | 76 † | 4.415 | +0.0 | -12.7 ‡ |
| vai_90 | 0.933 † | 1.000 | 6 ‡ | 0 | 0 | 12 ‡ | 0 | 1.772 | +1.6 | -1.6 ‡ |
| vai_150 | 0.856 † | 1.000 | 15 ‡ | 0 | 0 | 76 ‡ | 95 † | 3.403 ‡ | +4.2 | -3.8 ‡ |
| co_cui_40 | 1.018 | 0.988 | 0 | 0 | 2 ‡ | 0 | 19 ‡ | 1.397 | +1.9 ‡ | -5.6 ‡ |
| co_ngua_40 | 0.969 † | 0.956 | 0 | 0 | 0 | 0 | 0 | 1.707 | +6.3 ‡ | -1.6 ‡ |
| co_xoay_40 | 0.983 | 1.000 | 0 | 0 | 0 | 3 | 10 | 2.213 | +0.2 | -1.1 ‡ |
| co_nghieng_40 | 0.987 | 0.994 | 0 | 0 | 1 | 4 | 7 | 2.215 | +2.7 | -3.0 |
| ngoi_xom | 0.969 ‡ | 0.954 | 94 † | 137 ‡ | 30 | 153 ‡ | 79 † | 5.634 | +5.9 | -16.8 ‡ |
| van_than_45 | 0.982 | 0.959 ‡ | 1 † | 0 | 5 ‡ | 1 | 13 ‡ | 1.659 ‡ | +0.0 | -2.6 ‡ |
| van_cang_tay_90 | 0.986 | 1.000 | 0 | 0 | 0 | 0 | 0 | 1.447 | -0.0 | -1.3 |
| nam_tay | 0.511 ‡ | 0.605 ‡ | 54 ‡ | 747 ‡ | 98 ‡ | 10 ‡ | 457 ‡ | 2.435 ‡ | +9.3 ‡ | -6.9 ‡ |

### Cực trị 2 (cao 1,486 m, thấp, mảnh) — #14

| tư thế | V/V0 | r/r0 | lat | xuyen | nep | gian2 | bep05 | canh | loi mm | lom mm |
|---|---|---|---|---|---|---|---|---|---|---|
| khuyu_45 | 0.999 | 1.000 | 0 | 0 | 0 | 0 | 0 | 1.068 | +0.5 | +0.0 |
| khuyu_70 | 0.994 | 1.000 | 0 | 0 | 0 | 0 | 0 | 1.231 | +1.4 | -0.0 |
| khuyu_90 | 0.990 | 1.000 | 0 | 0 | 0 | 0 | 0 | 1.378 | +2.3 | -0.2 |
| khuyu_120 | 0.935 † | 1.000 | 0 | 0 | 0 | 1 | 4 ‡ | 1.539 | +2.7 | -0.5 |
| khuyu_140 | 0.884 † | 1.000 | 0 | 0 | 0 | 3 | 18 ‡ | 1.626 | +2.8 | -0.9 |
| goi_120 | 0.968 ‡ | 1.000 | 5 ‡ | 0 | 1 | 0 | 1 | 1.804 | -0.7 | -5.2 ‡ |
| hang_90 | 0.990 ‡ | 0.969 | 52 ‡ | 49 † | 52 ‡ | 107 ‡ | 85 † | 6.919 ‡ | +4.2 ‡ | -4.7 |
| vai_90 | 0.945 † | 1.000 | 0 | 0 | 0 | 5 | 0 | 1.891 | +3.4 ‡ | -0.4 |
| vai_150 | 0.859 ‡ | 1.000 | 0 | 0 | 0 | 42 | 120 ‡ | 3.029 † | +4.3 ‡ | -1.8 ‡ |
| co_cui_40 | 1.027 ‡ | 0.914 ‡ | 0 | 0 | 0 | 0 | 6 | 1.377 | +0.8 | -2.7 |
| co_ngua_40 | 0.954 ‡ | 0.957 | 0 | 0 | 0 | 0 | 0 | 1.620 | +2.8 | -1.1 |
| co_xoay_40 | 0.982 | 1.000 | 0 | 0 | 0 | 4 | 10 | 2.269 | +0.1 | -0.9 |
| co_nghieng_40 | 0.986 ‡ | 0.995 | 0 | 0 | 1 | 4 | 12 ‡ | 2.228 | +1.8 | -2.2 |
| ngoi_xom | 0.959 ‡ | 0.976 | 103 ‡ | 144 † | 95 ‡ | 153 ‡ | 135 † | 9.121 ‡ | +5.1 ‡ | -6.4 ‡ |
| van_than_45 | 0.983 | 0.851 ‡ | 0 | 0 | 0 | 0 | 0 | 1.428 ‡ | +0.0 | -1.3 |
| van_cang_tay_90 | 0.980 ‡ | 1.000 | 0 | 0 | 0 | 0 | 0 | 1.398 | -0.0 | -0.8 |
| nam_tay | 0.462 ‡ | 0.598 ‡ | 182 ‡ | 587 ‡ | 157 ‡ | 36 ‡ | 569 ‡ | 2.587 ‡ | +0.3 | -3.8 ‡ |

### Nhận xét (DA-5.2)

- #14 tăng P ở cả ba dáng (+7, +5, +6 ô / 170), giảm lệch T/P và |V thân − 1|; mặc định vẫn đạt N 170/170 (so nền v5).
- Dáng mặc định còn 16 ô P trượt / 170: V ở khuỷu 120/140, vai 90/150, cổ ngửa, nắm tay; đếm ở háng 90 (lật, xuyên, bẹp),
  ngồi xổm (lật, xuyên, bẹp), vai 150 (bẹp, cạnh), nắm tay (lật, lồi 3,2 mm ở ring.01).
- Lật dáng cực trị (nhóm B, GHI TỒN): gối 120° dáng 2 lật 17 → 5 (bảng, tệ nhất một bên); vai 150° dáng 1 16 → 15 (do lưới
  nghỉ ở nách, biên bản DA-5.1).
- Bảng chi tiết 3 × 17 × 10 của V1 (nền v4) đã thay bằng bảng #14; chỉ giữ tóm tắt V1 ở bảng trên.
