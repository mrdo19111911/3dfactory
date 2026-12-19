# DA: đề xuất ngưỡng lồi/lõm háng 90°, ngồi xổm, vai 150° + số đo "da phía thân khớp gốc chi" (2026-12-12)

Chỉ đo + đề xuất; không sửa `src/`, ngưỡng, nền, golden. Test: `crates/xuong-do-da/tests/nguong_loi.rs` (+ `nguong_loi/{sv,do_loi,phap,pha,de_xuat}.rs`, ≤ 175 dòng/file, `#[ignore]`).
Chạy: `MOC_THU_MUC=<scratch>\moc NL_MD=<file> cargo test -p xuong-do-da --release --test nguong_loi do_loi|pha_loi -- --ignored --nocapture` (mỗi cái ≤ 10 s).
Số thô: scratchpad `nl_do.md`, `nl_pha.md`.

## 1. Số đo thật (thước cổng hiện có), ô UpperLeg/UpperArm, mm
| ô | APP = APP_E | A14 | AV1 | B_LBS (xấu) | A18 (tham khảo) |
|---|---|---|---|---|---|
| hang_90 lồi/lõm | 0,00 / −5,11…−5,17 | 0 / −5,35 | 0 / −5,35 | 0 / −40,5 | 0 / −26,6 |
| ngoi_xom | 0 / −6,75…−6,79 | 0 / −7,37 | 0 / −7,37 | 0 / −69,1 | 0 / −44,9 |
| vai_150 (T/P) | 4,78/−4,28 · 4,96/−5,30 | 4,35/−4,28 · 1,35/−5,30 | 5,74/−4,28 · 1,35/−5,30 | 0 / −20,2 | 0 / −44,7 |
Lồi = 0,00 ở đùi vì da cứng theo xương (mọi mốc tin). GOC_GON không đổi ô nào.
**Hiệu chỉnh tiền đề:** nền N v6 CÓ ghi lồi/lõm các ô này (đùi: lồi 0,00, lõm −5,35 / −7,37; vai 150: 4,78/−4,28 và 4,96/−5,30) và mức N CÓ chấm (đùi lồi ≤ 0,10, lõm ≥ −5,71 / −7,84; vai ≤ 5,11/5,31, ≥ −4,60/−5,67). Chỉ mức P là X (không ngưỡng) — đúng với phát hiện của người kiểm. Hệ quả: ở N phồng/lún HƯỚNG TÂM đã bị bắt khá nhiều; mù thật là (a) mức P, (b) phần tiếp tuyến, (c) ngoài bán kính mỏm R_mỏm (0,16·s đùi; 0,12·s vai), (d) vùng thân phía bẹn/bụng bị "đo" cùng thước bán kính.

## 2(i). Ngưỡng lồi/lõm MỨC P đề xuất (cỡ Antonia, cổng tự nhân s; áp cả trái và phải)
| ô | lồi ≤ | lõm ≥ | căn cứ | lề |
|---|---|---|---|---|
| hang_90 / UpperLeg | 1,0 | −6,5 | mốc tin: lồi 0,00; lõm xấu nhất −5,35 (A14/AV1) | lồi 1,0 (nhiễu); lõm 1,15 mm = +22 % |
| ngoi_xom / UpperLeg | 1,0 | −8,5 | lồi 0,00; lõm xấu nhất −7,37 | 1,13 mm = +15 % |
| vai_150 / UpperArm | 6,5 | −6,5 | lồi xấu nhất 5,74 (AV1), app 4,96; lõm −5,30 | lồi +13 %, lõm +23 % |
Mô phỏng tác động (6 đối tượng, cùng một lần chạy): P /67 trước → sau: APP 32→32, APP_E 48→48, A14 26→26, AV1 16→16, B_LBS 18→18, A18 13→13 (0 ô đạt→trượt). N /67 không đổi (lớp (i) chỉ ở P): APP 67, APP_E 37, A14 57, AV1 46, B_LBS 39, A18 2. Mốc trượt lớp (i): B_LBS (lõm −40/−69/−20) và A18 (−27/−45/−45) — đúng chẩn đoán (nếp háng/vai sập của LBS thuần); A14, AV1 đạt.

## 2(ii). Số đo MỚI mức N: `lech_phap_than` = lệch pháp tuyến da phía thân khớp gốc chi
Tập: đỉnh cùng bên, cách tâm khớp (nghỉ) < R vùng (0,22·s háng, 0,18·s vai), < 0,5 trọng số trên cây con "gốc chi" (háng: xương đùi; vai: xương đòn, vì đòn quay). Đùi 1 072 đỉnh, vai 610–622. d_v = (p_test − p_ref)·n_ref / s (mm), n_ref = pháp tuyến đỉnh của lưới tham chiếu. Chỉ số: max|d|, số đỉnh |d| > 5 mm. `phap.rs` (~120 dòng).
Tham chiếu thử ba cách (cùng lưới):
- R1 da LBS thuần không xương phụ: **KHÔNG dùng được ở háng/ngồi xổm** — chính xương phụ chủ ý dời da thân: APP lệch R1 tới 35,7 mm (hang_90, 332 đỉnh > 5 mm) và 63 mm (ngoi_xom); ngưỡng N rút từ đó = 37,5/66,3 mm ⇒ mù với lún 35 mm (30 đỉnh lún 5–10 mm: 0/… bắt; mảng 500 chỉ bắt nhờ đếm). Vai 150: lệch 9,65/16,25 mm (R1) → dùng được nhưng thô; thu tập thân thuần (w < 0,1, R3) còn 2,61 mm, ngưỡng 2,84/đếm ≤ 1, bắt 8/8 vị trí từ ±5 mm.
- **R2 ảnh chụp nền APP (vị trí đỉnh tập thân ở 6 ô × 17 tư thế đã chốt, ~40 kB, giống golden hiện có)**: baseline 0,00 mm. Mốc: A14/AV1 lệch ≤ 1,02 mm (vai_150 phải), ≤ 0,72 (đùi); B_LBS 37–65 mm (đùi), 17–26 mm (vai 150); APP_E = APP (0,00). **Đề xuất: max|d| ≤ 1,5 mm và số đỉnh > 5 mm = 0** (lề 47 % trên mốc tin xấu nhất; số 0,10 mm theo luật ×1,05 quá chặt, A14 trượt).
Chi phí: chỉ nội suy ~1 100 đỉnh/ô × ≈ 6 ô × 17 tư thế (< 1 ms/tư thế) — cổng đã gắn da cả lưới; R1/R3 cần thêm bộ trọng số da gốc (không có trong NhanVat của app) + 1 lần gắn da/tư thế (~10 ms).

## 3. Phá thử (cấy phồng/lún theo pháp tuyến, mảng ~150 đỉnh có rìa mượt; 12 vị trí/ô trái; app mặc định; bắt/tổng)
Cột: P hiện · N hiện (đã có) · P+lớp(i) · lớp(ii)R2 (chỉ tập thân). "thân" = 8–9 vị trí, "chi" = 3–4.
| ô, tập, ±mm | P hiện | N hiện | P+(i) | (ii) R2 |
|---|---|---|---|---|
| hang_90 thân lún 25/10/5 | 3/9, 0, 0 | 9/9, 9/9, 6/9 | 9/9, 7/9, 5/9 | 9/9 mọi mức |
| hang_90 thân phồng 25/10/5 | 4/9, 0, 0 | 9/9 mọi mức | 9/9 mọi mức | 9/9 |
| hang_90 chi lún 25/10/5 · phồng 25/10/5 (3 vị trí) | 0 (phồng 25: 1/3) | 3/3 mọi mức | 3,3,1 · 3,3,2 | – |
| ngoi_xom thân lún 25/10/5 · phồng | 3/9,0,0 · 4/9,0,0 | 9,8,5 · 9,9,9 /9 | 9,6,3 · 9,9,9 | 9/9 |
| vai_150 thân lún 25/10/5 · phồng | 3/8,0,0 · 1/8,0,0 | 8,6,3 · 8,5,1 /8 | 8,3,0 · 8,1,0 | 8/8 |
| vai_150 chi lún 25/10/5 · phồng (4 vị trí) | 4,4,3 · 4,2,1 | 4,4,4 · 4,3,2 | 4,3,0 · 4,2,0 | – |
Cấy vào bụng dưới (hạt giống cách tâm háng 176 mm, ngoài R_mỏm 160 mm) mảng 500 / 30 đỉnh, lún 5/10/20/35 mm: hang_90 N hiện bắt 500 đỉnh 4/4 (lõm −6,5…−22,6), 30 đỉnh chỉ từ 20 mm (2/4); P hiện chỉ bắt 35 mm (1/4); P+(i): 500 đỉnh ≥ 10 mm (3/4), 30 đỉnh chỉ 35 mm (1/4); lớp (ii) R2: 16/16 (cả hai cỡ, cả hai dấu, từ 5 mm); ngoi_xom, vai_150 tương tự (vai 30 đỉnh: N hiện từ 20 mm, P+(i) 0/4, (ii) 4/4).
**Vẫn mù:** (1) phía chi (đùi, cánh tay) không có lớp (ii); ở P chỉ lớp (i) và nó mù < 10 mm (vai chi ±5 mm: 0/4); (2) mảng nhỏ (30 đỉnh) và mảng nằm ngoài R_mỏm với thước bán kính (P+(i) bắt 0–1/4); (3) dời tiếp tuyến thuần (trượt trong mặt da); (4) mọi thứ < 1,5 mm hoặc ngoài tập (R vùng); (5) lớp (ii) R2 là "đóng băng": một cải thiện đúng cũng trượt cho tới khi chụp lại nền (cần quy trình chốt nền, như bảng nền v6); (6) ca hình sửa nếp bẹn 35 mm: lớp (ii) bắt chắc chắn (max|d| 35 > 1,5; 467 đỉnh > 5 mm). Tôi KHÔNG chạy lại chính hình sửa (`xuong-hinh-sua`), chỉ tái tạo bằng cấy.

## 5. Bảng đề xuất cuối
| ô / tư thế | chỉ số | mức | giá trị | căn cứ | lề | bắt phá thử |
|---|---|---|---|---|---|---|
| hang_90 UpperLeg T/P | lồi, lõm | P | ≤ 1,0 · ≥ −6,5 | mốc 0 / −5,35 | +22 % | thân ±10: 7–9/9; ±5: 5–9/9 |
| ngoi_xom UpperLeg T/P | lồi, lõm | P | ≤ 1,0 · ≥ −8,5 | mốc 0 / −7,37 | +15 % | lún 10/5: 6/9, 3/9; phồng 9/9 |
| vai_150 UpperArm T/P | lồi, lõm | P | ≤ 6,5 · ≥ −6,5 | AV1 5,74 / −5,30 | +13 % / +23 % | thân lún 10: 3/8; 5 mm: 0 |
| 3 tư thế, ô thân | max\|d\| ≤ 1,5 mm; #>5 mm = 0 (R2) | N | nền = APP chốt (ảnh chụp tập thân) | A14/AV1 ≤ 1,02 | +47 % | 100 % từ 5 mm |
Rủi ro: (a) lớp (i) rất yếu < 10 mm, nên giá trị chính là ở lớp (ii); (b) R2 cần chụp/duy trì nền; đổi xương phụ đúng cũng phải chốt lại; (c) lớp (ii) chưa có chuẩn cho nhân vật lạ (chỉ Antonia); (d) A14/AV1 chỉ chứng minh lề 47 %, chưa có mốc nào ngoài họ Antonia. Chi phí đo thêm: lớp (i) 0; lớp (ii) < 1 ms/tư thế/ô khi đã có da gắn; nền: ~40 kB.
