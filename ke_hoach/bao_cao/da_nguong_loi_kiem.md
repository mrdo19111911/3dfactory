# DA: kiểm độc lập đề xuất ngưỡng lồi/lõm háng 90°, ngồi xổm, vai 150° + số đo lệch pháp tuyến phía thân (2026-12-12)

Chỉ đọc + đo. Test tự viết: `crates/xuong-do-da/tests/kiem_nguong_loi.rs` + `kiem_nguong_loi/{doi,phap,o,ab,ung,pha}.rs` (`#[ignore]`, mỗi file < 300 dòng). Chạy: `MOC_THU_MUC=... KNL_DIR=<thư mục> cargo test -p xuong-do-da --release --test kiem_nguong_loi -- --ignored --nocapture kiem_ab|kiem_c|kiem_d` (mỗi cái 15-30 s). Số thô: scratchpad `knl/{ab,c,d}.md`. Số đo lệch pháp tuyến tự cài lại từ định nghĩa (không chép code tác giả).

## a. Tuyên bố (1): ĐÚNG
Nền v6 có lồi/lõm 6 ô (đùi lồi 0,00, lõm −5,35/−5,34 hang_90, −7,37/−7,35 ngoi_xom; vai 150 4,78/−4,28 và 4,96/−5,30). Chạy `chay_cong_k` mức N: ngưỡng thật của cổng lồi ≤ 0,10 (đùi) / 5,11 / 5,31 (vai); lõm ≥ −5,71 / −7,84 / −4,60 / −5,67; ép lồi 50 hoặc lõm −50 thì cổng báo trượt `loi` / `lom` (cả 6 ô). Đo lại APP: lồi/lõm khớp bảng tác giả (đùi 0,00 / −5,11…−6,79; vai 4,78/−4,28 và 4,96/−5,30).
**Phát hiện mới quan trọng:** 6 ô này đã TRƯỢT mức P vì chỉ số khác (hang_90, ngoi_xom: lat, xuyen, bep05; vai_150: bep05, canh_min, canh_max), nên lớp (i) KHÔNG THỂ đổi P /67 hiện nay — kết quả "32→32, 48→48, 0 ô đạt→trượt" là hiển nhiên, không chứng minh lề hợp lý. Lớp (i) chỉ có nghĩa khi các chỉ số kia được sửa.

## b. Lớp (i) ngưỡng P
- Số đo lại khớp: APP/APP_E 32/48, A14 26, AV1 16, B_LBS 18, A18 13; G19 32, G20 32, GOC4 48, CO 33 (P /67 trước = sau lớp (i) ở cả 10 đối tượng, 0 ô đạt→trượt).
- Lề: lồi 1,0 mm với lồi thật 0,00 (đùi) — mốc A14/AV1 đều 0,00; nhưng G20 (ứng viên ngồi xổm) lồi 0,77/0,99 mm: sát 1,0. Lõm −6,5 vs mốc −5,35 (hang_90, +22 %), −8,5 vs −7,37 (+15 %), vai ±6,5 vs 5,74/−5,30. Hợp lý, không sát nhiễu: pose tất định bit (xem c), lồi/lõm không đổi theo k = 0/4/6/8 (đùi bất biến; vai lõm đổi 0,33 mm ở k = 4 (−4,28 → −4,61), vẫn trong lề). Lõm đùi lề 1,15 mm lớn hơn chênh lệch A14/AV1 vs APP (0,26/0,6 mm).
- Thật sự bắt được cái gì (phá thử d, cột P+(i)): bắt lún/phồng pháp tuyến mảng 500 từ 3-5 mm ở háng (2-4/4), mảng 30-8 đỉnh chỉ 1-4/4 từ 10-20 mm; BẮT được cả dời tiếp tuyến 10-20 mm ở háng (3-4/4 ở mảng ≥ 30). MÙ hoàn toàn với "trượt trên mặt cầu quanh tâm khớp" (0/4 mọi cỡ) — vì trượt cầu giữ nguyên khoảng cách tới tâm, đúng đại lượng lồi/lõm đo.

## c. Lớp (ii) lệch pháp tuyến phía thân
- Cỡ tập (tự cài): háng 1 072 đỉnh (cả hai bên, cả hai tư thế); vai 622 (T) / 610 (P). Khớp tuyên bố.
- Tự so chính nó = 0 (APP_E, GOC4 cũng 0,00 vì chỉ đổi ngón).
- Tất định: dựng 17 tư thế APP 3 lần (cùng luồng, luồng phụ) trùng bit (băm 52cdd50ca7151685); pose không dùng song song (BVH chỉ ở xuyên). Chạy lại ở tiến trình khác với RAYON_NUM_THREADS = 1 và 24: cùng băm 52cdd50ca7151685 (bit-identical). Nhiễu số học = 0 so với ngưỡng 1,5 mm.
- Lệch so ảnh chụp APP, qua cả 17 tư thế: A14 / AV1 ≤ 1,02 mm (vai_150 phải; đùi ≤ 0,72). Khớp tuyên bố.
- **Hỏi khó: "chất lượng" hay "khác hôm nay"?** Là "khác hôm nay". Cải tiến hợp lệ lệch thế nào (max|d| mm, tập thân, theo ảnh chụp APP):
  | ứng viên | hang_90 | ngoi_xom | vai_150 | kết quả với max ≤ 1,5 / đếm 0 |
  |---|---|---|---|---|
  | DE_XUAT_19 (cải vai) | 0,02-0,05 | 0,03-0,07 | 1,84 (T) / 3,15 (P), gần như toàn phồng (lún ≤ 0,06) | TRƯỢT OAN ở vai (3,15 > 1,5) dù là cải tiến mục tiêu |
  | DE_XUAT_CO (cổ ngửa) | 0 | 0 | 2,01 / 2,06 (lún −1,5/−1,6) | TRƯỢT OAN (không liên quan vai) |
  | DE_XUAT_20 (đùi) | 24-25 | 36-37 | 0 | trượt; ĐÚNG: lõm thật −28/−43 mm, N cũng trượt |
  | GOC_GON, GOC4 | 0 | 0 | 0 | đạt |
  | A14, AV1 | ≤ 0,25 | ≤ 0,72 | ≤ 1,02 | đạt, lề 47 % |
  Vậy ngưỡng 1,5 mm trượt oan hai ứng viên hợp lệ (G19, CO). Đây là hệ quả đóng băng; cần quy trình chụp lại nền khi chốt thay đổi (đúng như tác giả nêu mục (5)), nhưng mức này là chướng ngại thực.
- Tham chiếu "quay cứng theo xương thân" (cha của gốc chi): KHÔNG dùng được: APP lệch 194 mm (hang_90) / 235 mm (ngoi_xom) / 21-29 mm (vai) so với nó — xương phụ chủ ý dời da; ngưỡng N rút ra 204/247/22 mm ⇒ mù (chỉ bắt lún ≥ 10-20 mm ở vai, hầu như không ở háng).
- Phương án ít đóng băng hơn: (A) một phía "lún vào trong": `min d < −x` so với ảnh chụp. Dữ liệu: lún thật của ứng viên hợp lệ: A14/AV1 −1,02, CO −1,61, G19 −0,06, (G20 −24 là lỗi thật). Phồng của G19 3,15 không bị phạt. Với x = 2,5 mm: mọi ứng viên hợp lệ đạt, vẫn bắt lún pháp tuyến 3 mm (hạt giống w = 1) 4/4 vị trí ở mọi cỡ mảng 500…8 đỉnh và cả trượt cầu lún (4/4 mảng ≥ 30; 2-4/4 mảng nhỏ); mù với phồng thuần. (B) bao các cấu hình hợp lệ (min/max theo đỉnh qua APP, A14, AV1, G19, G20, GOC4, CO, APP_E): không giải quyết được ca G19 khi ngoài bao (bao loại chính nó vẫn ra 3,15); chỉ hữu ích khi đã có nhiều mốc. Kết luận: dùng (A) hạ mức chấm "phồng" (giới hạn rộng, ví dụ 6-8 mm) và "lún" chặt (2,5 mm) thay cho |d| ≤ 1,5 đối xứng.

## d. Phá thử độc lập (APP, ô trái, 4 vị trí/ô: bụng dưới, bẹn trong mỏm, mông, hông ngoài | vai: ngực bên, ngực trong mỏm, lưng dưới nách, nách). Bắt / 4 vị trí. Chi tiết d.md, cột: P · N mọi chỉ số · N lồi/lõm · P+(i) · (ii) snapshot 1,5/0 · bao · quay cứng · một phía lún<−1,5.
Tóm tắt (hang_90 / ngoi_xom; vai tương tự):
| kiểu | N hiện lồi/lõm | P hiện | P+(i) | (ii) snapshot | một phía lún |
|---|---|---|---|---|---|
| pháp tuyến ±3 mm mảng 500 | 4/4 lún (ngoi_xom 2/4) | 0 | 2-3/4 | 4/4 cả hai dấu | 4/4 lún, 0 phồng |
| pháp tuyến ±5 mm mảng 30/8 | 1-2/4 lún, 3-4/4 phồng | 0 | 1-3/4 | 4/4 | 4/4 lún |
| pháp tuyến 35 mm mọi cỡ | 3-4/4 | 0-4 | 3-4/4 | 4/4 | 4/4 lún |
| tiếp tuyến 10/20 mm | 1-4/4 (mảng lớn 4/4) | 0 | 1-4/4 | **0/4** | 0/4 |
| trượt cầu 20/35 mm (ca thật: da trượt giữ bán kính tới tâm khớp, lún ~35 mm) | **0/4** | 0 | **0/4** | 4/4 (mảng 500…8 đỉnh, cả dấu) | 4/4 lún; 1-4/4 dấu kia |
- Ca thật (trượt trên mặt cầu): thước lồi/lõm mù hoàn toàn (đại lượng bất biến), lớp (ii) bắt 100 %. Đây là giá trị chính của lớp (ii).
- Lớp (ii) mù: dời tiếp tuyến thuần 10-20 mm (0/4 ở cả hai ô); lồi/lõm (N/(i)) lại bắt phần lớn nó ⇒ hai lớp bổ sung nhau, nên giữ cả hai.
- P hiện = 0 gần như mọi trường hợp (không ngưỡng lồi/lõm; ô đã trượt sẵn vì lat/xuyen/bep05 nên chỉ số mới không tính "trượt thêm").
- Quay cứng: vô dụng ở háng (0-4/4 chỉ ở ≥ 20 mm), ngoài ra bất định ở vai.

## e. Verdict
1. Lớp (i) ngưỡng P: ĐỒNG Ý, CÓ ĐIỀU KIỆN. Giá trị đề xuất giữ nguyên (hang_90 1,0/−6,5; ngoi_xom 1,0/−8,5; vai_150 6,5/−6,5), lề hợp lý; tác dụng hiện bằng 0 vì ô đã trượt P bởi lat/xuyen/bep05/canh — nên áp (rẻ, không rủi ro) nhưng không tính là cải thiện. Giá trị thực: bắt lún/phồng pháp tuyến ≥ 10 mm mảng lớn và dời tiếp tuyến. Mù: < 5 mm, mảng nhỏ, trượt cầu.
2. Lớp (ii) lệch pháp tuyến: CẦN SỬA trước khi áp. (a) bắt chắc ca "da trượt cầu lún 35" (lớp (i) mù) và mọi lún/phồng pháp tuyến ≥ 3 mm; (b) nhưng |d| ≤ 1,5 đối xứng trượt oan DE_XUAT_19 (3,15 mm phồng vai) và DE_XUAT_CO (2,0 mm vai): sửa thành bất đối xứng — lún ≥ −2,5 mm (so ảnh chụp, lề trên 2× mốc hợp lệ 1,02-1,61), phồng ≤ ~6-8 mm (lề trên G19 3,15), đếm > 5 mm của lún = 0; (c) vẫn cần chụp lại nền mỗi khi đổi xương phụ ở khớp gốc (nền = ảnh chụp 6 ô × 17 tư thế); (d) tập thân cho vai phụ thuộc cây xương (xương cha của cánh tay) — đúng với Antonia, chưa kiểm nhân vật lạ.
3. Thứ tự áp: (1) chụp ảnh nền APP + lớp (ii) bất đối xứng ở mức N (rẻ, không phụ thuộc ô trượt khác, bắt ca thật); (2) lớp (i) ở P cùng lúc (rẻ) — kèm sửa lat/xuyen/bep05/canh thì mới có tác dụng; (3) giữ N lồi/lõm hiện có (đã bắt tiếp tuyến, thứ lớp (ii) mù).
4. Vẫn mù sau khi áp cả hai: dời tiếp tuyến < 10 mm hoặc nhỏ mà không đổi pháp tuyến; thay đổi < 2,5 mm lún / < 6 mm phồng; phía chi (đùi, cánh tay) ngoài lớp (i); da ngoài R_mỏm với thước lồi/lõm (ca trượt cầu ngoài mỏm chỉ lớp (ii) bắt); phồng thuần nhỏ nếu dùng phương án một phía; nhân vật khác Antonia.
