# Bảng sàn biên độ MAT-7.2 (miền Mặt đề xuất 2026-12-11 theo quyết định người dùng qua điều phối; chờ kiểm độc lập)

Hai chỉnh sửa so với đề xuất gốc: (1) cheekPuff đo theo PHÁP TUYẾN cục bộ của má; (2) khe mắt (blink/wide/squint) đo bằng CHIỀU CAO y mí trên − y mí dưới. Roll chấm bằng phép đo diện tích môi đỏ như MAT-5.6 (quyết định người dùng 2026-12-10); mày giữ tỉ lệ 0,13 × rộng khe mắt. Cột 'Hiện tại' đã cập nhật 2026-12-11 sau sửa gom (đo `nuong_that`); xem mục cuối.

Ngày 2026-12-11. Tác giả MAT-7.2. Mã: `xuong/crates/xuong-mat/src/san_do.rs`, `san_mat.rs` và `san_mieng.rs` (dùng lại được cho MAT-10.1). Test: `xuong-mat-khop/tests/nuong_that.rs`, đo trên **đường chạy game** (`chay_game`).

## Nguyên tắc

- **Cách đặt sàn.** Sàn là tỉ lệ theo kích thước mặt, đo trên lưới nghỉ của chính nhân vật. Tỉ lệ = ngưỡng mm của MAT-1.5 (`bien_do.rs`, không đổi số) chia cho kích thước người lớn trung bình. Kích thước trung bình dùng: khe mắt cao 10 mm, khe mắt rộng 30 mm, miệng rộng 50 mm, cánh mũi rộng 35 mm. Như vậy mặt trung bình ra đúng số MAT-1.5, còn mặt to hay nhỏ thì sàn co giãn theo. Sàn không lấy từ số đo hiện tại.
- **Ngoại lệ.** Hàm (khe răng cửa, đưa trước) và nhãn cầu giữ mm hoặc độ của MAT-5.7 / MAT-5.3, vì biên độ khớp thái dương–hàm và nhãn cầu không tỉ lệ với cỡ mặt.
- **Kích thước Antonia đo được:** khe mắt cao 8,94 / 9,12 mm (trái / phải), rộng 37,16 mm; miệng 52,12 mm; cánh mũi 37,22 mm. Mắt Antonia rộng hơn trung bình 24 % (mặt cách điệu).
- **Mốc.** Dùng tên chuẩn của NGUON (`mat_moc`: 48 mốc + 8 mốc ước lượng) và 6 mốc môi lấy từ khớp rigify (`MOC_TU_KHOP`).
- **Điểm đo.** Giá trị = thành phần dời lớn nhất theo hướng giải phẫu, trong lân cận da quanh mốc. Bán kính lân cận: 0,25 × rộng khe mắt cho mắt, mày, má, mũi; 0,1 × rộng miệng cho môi.
- **Đúng hướng.** Hướng chủ đạo = tổng dời của các đỉnh lân cận có |dời| ≥ ½ max. Đạt khi cos với hướng giải phẫu ≥ 0,5 (lệch ≤ 60°).
- **Hệ trục:** glTF, y lên, +z ra trước. s = +1 cho Left (+x), −1 cho Right.
- **Dung sai làm tròn f32:** 1e-3 (mm hoặc °). Đây không phải nới ngưỡng.
- **Núm ngữ cảnh** mouthClose và tongueOut: đo trên dáng jawOpen = 1, đúng quy ước ARKit đã quyết.
- **Số Python** (dời max mọi đỉnh) chỉ in để chẩn đoán.

## Bảng

Cột "Hiện tại" là số đo trên rig game Antonia. Cột "Max / Python" là dời max mọi đỉnh của game / của Python, tính bằng mm.

| Nhóm | Núm | Sàn | Hướng | Kiểm hình học | Lý do | Hiện tại (giá trị; kiểm) | Max / Python | KQ |
|---|---|---|---|---|---|---|---|---|
| Mí | eyeBlink L/R | mí trên xuống ≥ 0,8 × cao khe mắt | −y | khe mắt còn, đo bằng CHIỀU CAO y mí trên − y mí dưới (không phải khoảng cách 3D giữa mốc), ≤ 0,03 × cao khe | Khi chớp, mí dưới chỉ lên 1–2 mm trên khe ~10 mm, nên mí trên phải đi ≥ 80 % khe. Khe ≤ 0,03 H (≙ 0,3 mm ở H = 10) là MAT-1.5 | 8,80 ≥ 7,15 / 7,30; khe còn 0,146 / 0,000 mm (≤ 0,268 / 0,274) | 8,98 / 10,60 | đạt (đo 2026-12-11 sau sửa mí) |
| Mí | eyeWide L/R | mí trên lên ≥ 0,2 × cao khe | +y | khe (chiều cao y mí trên − y mí dưới) / khe nghỉ ≥ 1,15 | Ngạc nhiên lộ lòng trắng trên mống ~2 mm (MAT-1.5: 2 mm / 10) | 2,58 ≥ 1,79; 1,24 / 1,22 | 2,72 / 4,23 | đạt |
| Mí | eyeSquint L/R | mí dưới lên ≥ 0,15 × cao khe | +y | khe (chiều cao y mí trên − y mí dưới) / khe nghỉ ≤ 0,9 | Vòng mi phần mí đẩy mí dưới (MAT-1.5: 1,5 mm / 10) | 1,92 ≥ 1,34; 0,84 | 2,64 / 3,32 | đạt |
| Nhãn cầu | eyeLookUp / Down / In / Out | góc ∈ [θ − 0,5°, θ + 0,5°]; θ = 25 / 30 / 35 / 35° | Up +y, Down −y, Out s·x, In −s·x (cos ≥ 0,5, thực tế ≥ 0,92) | nhãn cầu quay cứng: lệch khoảng cách tới đồng tử ≤ 0,01 mm | Biên độ nhìn MAT-5.3; nhãn cầu là vật cứng | 24,90 / 29,87 / 35,00 / 35,00°; 0,000 mm | 5,9–8,2 / bằng nhau | đạt 8/8 |
| Mày | browInnerUp | đầu mày lên ≥ 0,13 × rộng khe mắt (bên kém) | +y | đầu mày lên / đuôi mày lên ≥ 1,5 | Mày giữ tỉ lệ 0,13 × rộng khe mắt. AU1 nâng phần TRONG của mày. 4 mm / 30 (MAT-1.5); mày nằm trên ổ mắt nên co giãn theo bề ngang ổ mắt | 6,00 ≥ 4,83; tỉ số ≥ 99 | 6,00 / 10,70 | đạt |
| Mày | browOuterUp L/R | đuôi mày lên ≥ 0,13 × rộng khe | +y | đuôi / đầu ≥ 1,5 | AU2 nâng phần NGOÀI | 6,00 ≥ 4,83 | 6,00 / 5,65 | đạt |
| Mày | browDown L/R | đầu mày xuống ≥ 0,13 × rộng khe mắt W (W chung, xem mục dưới) | −y (cho phép kéo vào giữa) | khoảng mày–mí còn ≥ 0,5 × nghỉ | AU4 hạ mày nhưng không sập vào mí | 5,41 ≥ 4,40; 0,508 (dư 0,008, mỏng) | 5,64 / 5,65 | đạt (W = 33,86 mm; với W theo mốc NGUON 37,16 mm tỉ số 0,462 < 0,5 sẽ TRƯỢT, xem mục W) |
| Má | cheekSquint L/R | điểm má trên lên ≥ 0,15 × cao khe | +y | mí dưới không bị kéo xuống (Δy ≥ 0) | MAT-1.5: 1,5 mm / 10 | 1,55 ≥ 1,34 / 1,37 | 3,00 / 5,89 | đạt |
| Má | cheekPuff | má dưới phồng ra theo PHÁP TUYẾN cục bộ của má ≥ 0,1 × rộng miệng | ra ngoài (pháp tuyến má) | khe môi đổi ≤ 0,01 × rộng miệng (môi mím = môi đứng yên) | MAT-1.5: 5 mm / 50 | 6,58 ≥ 5,21 (lân cận quanh mốc `ma_duoi`, theo pháp tuyến); khe môi 0,000; đỉnh dời max 7,00 mm theo pháp tuyến | 7,00 / — | đạt |
| Mũi | noseSneer L/R | cánh mũi lên ≥ 0,07 × rộng cánh mũi | +y | cánh mũi bên kia / bên này ≤ 0,5 | Cơ nâng môi trên–cánh mũi (MAT-1.5: 2,5 mm / 35) | 3,83 ≥ 2,61; 0,00 | 4,00 / 3,77 | đạt |
| Hàm | jawOpen | khe đứng răng cửa ∈ [22, 30] mm (đo như `ham_rang::khe_o_goc`) | −y | góc mở ≤ 25° (giới hạn cứng) | MAT-5.7. Há tối đa của người 40–50 mm; w = 1 là há rộng tự nhiên | 26,00; góc 23,25° | 47,94 / 39,81 | đạt |
| Hàm | jawForward | răng cửa dưới ra trước ≥ 6 mm | +z | \|dời y\| / dời z ≤ 0,81 (cũ 0,2 → mới 0,81; người dùng duyệt 2026-12-12, "Có, 0,81 / 0,47") | MAT-5.7. Đưa hàm tối đa ~7–10 mm | 6,00; 0,00 | 6,00 / 6,00 | đạt |
| Hàm | jawLeft/Right | xoay ngang ≥ 7° | s·x | \|dời y\| / \|dời x\| ≤ 0,47 (cũ 0,2 → mới 0,47; duyệt 2026-12-12, "Có, 0,81 / 0,47") | MAT-5.7 | 7,00°; 0,00 | 11,65 / 10,54 | đạt |
| Khoé | mouthSmile L/R | khoé dời theo hướng (s, 1, 0) ≥ 0,12 × rộng miệng | lên–ra | khoé lên (Δy ≥ 0) | Cơ gò má lớn kéo khoé lên–ra (MAT-1.5: 6 mm / 50) | 11,77 ≥ 6,25; Δy 9,68 | 14,87 / 14,87 | đạt |
| Khoé | mouthFrown L/R | khoé xuống ≥ 0,06 × rộng miệng | −y | khoé kia / khoé này ≤ 0,5 | Cơ hạ góc miệng, một bên (MAT-1.5: 3 / 50) | 8,26 ≥ 3,13; 0,06 | 8,26 / 8,26 | đạt |
| Khoé | mouthDimple L/R | theo hướng (s, 0, −1) ≥ 0,06 × rộng miệng | lùi–ra | \|Δy\| / \|Δ\| khoé ≤ 0,5 (chủ yếu ngang) | Cơ mút kéo khoé ra sau (MAT-1.5: 3 / 50). Trường lúm đã đổi 2026-12-11: hướng lùi của pháp tuyến cục bộ làm mượt (MAT-5.5) | 4,91 / 4,89 ≥ 3,13; 0,00 | 5,20 / — | đạt |
| Khoé | mouthStretch L/R | theo hướng (s, −1, 0) ≥ 0,08 × rộng miệng | ra–xuống | rộng miệng tăng ≥ 0 | Cơ cười / bám da cổ (MAT-1.5: 4 / 50) | 4,97 ≥ 4,17; +3,99 mm | 5,00 / — | đạt |
| Miệng | mouthPucker | mỗi khoé vào giữa ≥ 0,12 × rộng miệng (bên kém) | −s·x | môi giữa ra trước (Δz ≥ 0) | Cơ vòng môi thu hẹp và chu (MAT-1.5: 6 / 50) | 7,39 ≥ 6,25; Δz 4,01 | 7,39 / 16,17 | đạt |
| Miệng | mouthFunnel | khe môi giữa mở thêm ≥ 0,117 × rộng miệng | môi ra trước (+z) | rộng miệng không tăng | Lỗ ≥ 40 mm² (MAT-1.5) với rộng/cao ≤ 1,5 ⇒ cao ≥ 5,8 mm ở miệng 50 mm | 8,15 ≥ 6,10; −7,33 mm | 5,91 / — | đạt |
| Miệng | mouthLeft/Right | môi giữa trên và dưới dời ngang ≥ 0,1 × rộng miệng | s·x (Left = +x) | hai khoé cùng chiều (≥ 0) | MAT-1.5: 5 / 50 | 6,52 ≥ 5,21; 6,37 | 6,52 / — | đạt |
| Miệng | mouthRollLower / Upper | diện tích môi đỏ nhìn thẳng giảm ≥ 60 % (`BoDo` của MAT-5.6; định nghĩa môi đỏ ở mục dưới) | cuộn vào–sau (cos mốc 1,00 / 0,60) | môi giữa lùi (Δz ≤ 0) | Roll chấm bằng `BoDo` của MAT-5.6 (quyết 2026-12-10 và 2026-12-11 lần 2: một thước cho 5.6 và 7.2). Phép mốc (0, ±1, −1) ≥ 0,6 × cao môi đỏ chỉ in chẩn đoán | Lower 65,38 %; Upper 67,90 % (phép mốc chẩn đoán: 5,89 ≥ 3,65; 3,33 < 4,88) | 12 / —; 8 / — | đạt (Upper nhạy định nghĩa môi đỏ, xem mục dưới) |
| Miệng | mouthShrugLower | môi dưới lên ≥ 0,06 × rộng miệng | +y | cằm lên (Δy pogonion ≥ 0) | Cơ cằm đẩy môi dưới và cằm lên (MAT-1.5: 3 / 50) | 4,01 ≥ 3,13; 0,17 | 4,02 / — | đạt |
| Miệng | mouthShrugUpper | môi trên lên ≥ 0,06 × rộng miệng | +y | môi lên hơn chân mũi ≥ 0 | MAT-1.5: 3 / 50 | 4,01; 4,01 | 4,03 / — | đạt |
| Môi một bên | mouthPress L/R | khoảng CAO (y mốc trên − y mốc dưới) cùng bên giảm ≥ 0,02 × rộng miệng | ép vào nhau (+y theo hiệu dời) | môi trên vẫn cao hơn môi dưới (không vượt qua nhau) | MAT-1.5 phụ: "môi dẹt ≥ 1 mm" / 50 | 1,064 ≥ 1,04 (dư 0,024 mm, mỏng); 5,36 | 1,27 / — | đạt |
| Môi một bên | mouthLowerDown L/R | môi dưới xuống ≥ 0,08 × rộng miệng | −y | môi trên không bị kéo xuống (Δy ≥ −0,02 × rộng miệng) | MAT-1.5: 4 / 50 | 5,02 ≥ 4,17; 0,00 | 5,02 / 5,58 | đạt |
| Môi một bên | mouthUpperUp L/R | môi trên lên ≥ 0,08 × rộng miệng | +y | môi dưới không bị kéo lên (Δy ≤ 0,02 × rộng miệng) | MAT-1.5: 4 / 50 | 5,02; 0,00 | 5,02 / 6,70 | đạt |
| Ngữ cảnh | mouthClose (trên jawOpen = 1) | khoảng môi giữa giảm ≥ (khe ở jawOpen − khe nghỉ) − 0,01 × rộng miệng | ép vào nhau | \|khe còn − khe nghỉ\| ≤ 0,01 × rộng miệng (HAI chiều từ 2026-12-11: khép quá tay → môi chồng nhau cũng trượt) | MAT-6.3: khe ≤ 0,5 mm / 50 khi jawOpen = 1 + mouthClose = 1 | sàn 46,57 ≥ 42,41 đạt; **\|Δ\| 3,64 mm > 0,52** (khe còn nhỏ hơn khe nghỉ 3,64 mm: môi ép sâu hơn lúc nghỉ) | 31,36 / — | **trượt KIỂM** (trước đây kiểm một chiều nên −4,17 lọt; tồn tầng hàm–môi 5.6 / 6.3) |
| Ngữ cảnh | tongueOut (trên jawOpen = 1) | đầu lưỡi trước môi ≥ 0,3 × rộng miệng | +z | đầu lưỡi lệch đường giữa ≤ 0,05 × rộng miệng | MAT-1.5: 15 / 50 | 19,93 ≥ 15,64; 0,00 | 59,99 / 20,00 | đạt |

**Tổng (đo `nuong_that`, 2026-12-11 sau sửa gom): 51/52 đạt.** 1 núm trượt:
- mouthClose: kiểm hai chiều (|khe còn − khe nghỉ| 3,64 mm > 0,52).

Kiểm hình học "game không tệ hơn phim" (cài trong `nuong_that.rs` + `tests/kiem_hinh/mod.rs`, dùng `BoDoPhoi::do_dang`): 52/52 núm đạt (game = phim ở mọi núm). Các số tuyệt đối vốn ở rig phim: giãn max jawOpen 4,03×, jawLeft/Right 1,95×, jawForward 1,56×, eyeBlinkRight 3,26×, mouthClose 3,69×; lật jawOpen 43, mouthRollLower 186, eyeBlinkRight 24.

Không núm nào trượt do bước nướng: rig game khớp rig phim ≤ 0,00012 mm ở w = 1. Mọi chỗ trượt đều nằm ở các vùng phim.

## Số tham khảo, không chấm

- **tongueOut = 1 khi jawOpen = 0** (game, đúng quy ước ARKit): lưỡi ra trước 58,7 mm, trong khi MAT-1.5 phụ đòi ≤ 2 mm. Phải chặn ở runtime theo độ há, như Codex đề nghị.
- **Game vs phim ở tổ hợp nhiều núm:** w ∈ [0, 1] lệch max 37,5 mm; [0, 0,5] 29,5 mm; [0, 0,2] 11,0 mm.

## Câu cần điều phối / người dùng quyết

1. **Mày theo bề rộng khe mắt (0,13 × W) hay giữ 4 mm tuyệt đối?** browDown trượt 0,04 mm chỉ vì mắt Antonia rộng 37 mm.
   - Tôi chọn bề rộng khe mắt vì khoảng mày–mí đo từ mốc đầu mày ước lượng chỉ 9,3 mm. Dùng khoảng này thì sàn còn 1,9 mm, quá lỏng.
   - Không chỉnh tỉ lệ sau khi thấy kết quả.
2. **Roll chấm bằng phép đại diện mốc (≥ 0,6 × cao môi đỏ) hay bằng diện tích ảnh thẳng của MAT-5.6** (`moi_anh`, nằm trong `xuong-mat-vung/src`, nên tôi chưa nối)? Hai cách cho kết luận khác nhau ở RollUpper.
3. **Blink:** khe theo mốc còn 1,33 / 2,42 mm, lệch trái–phải. Cần người làm MAT-5.2 xác nhận đây là lỗi mí thật, không phải do mốc nằm lệch bờ mí.
4. **cheekPuff đi ngược chiều** (má hóp vào). Đây là lỗi thật của vùng má MAT-5.5 (`xuong-mat-vung/src/ma.rs`), ngoài phạm vi của tôi.

## Thay đổi 2026-12-11

- **Roll (Upper/Lower): chấm bằng DIỆN TÍCH môi đỏ nhìn thẳng (MAT-5.6, ngưỡng ≥ 60 % của `bien_do.rs`)**, đo trên đường chạy game bằng `do_moi::BoDo` của `xuong-mat-vung/tests` (gắn vào `nuong_that.rs` bằng `#[path]`, không chép mã; `xuong-mat` không phụ thuộc `xuong-mat-vung`). Phép mốc ≥ 0,6 × cao môi đỏ chỉ in chẩn đoán. Lý do: quyết định người dùng 2026-12-10 ("môi đỏ" = phần thấy lúc nghỉ). Kết quả game: RollUpper 67,90 % (phép mốc 3,33 < 4,88 mm), RollLower 65,38 % (mốc 5,89). Ghi chú (sửa 2026-12-11): 60,42 / 66,86 % trong báo cáo 5.6 là số CŨ (trước khi `moi*.rs` đổi), KHÔNG phải do đường game trộn 9 nguồn + hình sửa phối hợp: người kiểm đợt 12 chạy `BoDo` trên 6 tổ hợp nguồn và trên `moi_that` hiện tại đều ra 67,90 / 65,38 %.
- **Press L/R: đổi đại lượng từ khoảng cách 3D hai mốc gờ môi sang CHIỀU CAO (y mốc trên − y mốc dưới)** (`san_mieng.rs`). Lý do hình học: Press là ép dẹt theo chiều dọc ("Press dẹt" MAT-5.6 đo theo trục dọc miệng); hai mốc gờ môi không cùng cột (môi trên nhô trước theo z) nên Δ khoảng cách 3D < Δ chiều cao — cùng lý do đã dùng cho khe mắt. Hình dạng Press không đổi (khe Press 0,230 / 0,292 mm và xuyên giữ nguyên). Kết quả: 0,89 (3D) → 1,064 mm ≥ 1,04 (dư 0,024 mm, mỏng).
- **browDown (và nâng mày): biên độ vùng mày đổi từ mm tuyệt đối sang tỉ lệ bề rộng khe mắt W đo trên lưới nghỉ** (`xuong-mat-vung/src/may.rs`: hạ = 5/30 × W, nâng = 6/30 × W; W = góc ngoài → góc trong chuỗi khớp mí trên, Antonia 33,9 mm). Lý do: luật chung "không hằng riêng nhân vật", cùng cách quy sàn MAT-7.2 (mặt trung bình W = 30 mm ra đúng 5 / 6 mm cũ). Sàn không đổi. Kết quả: browDown 4,79 → 5,41 mm ≥ 4,83 (kiểm mày–mí còn / nghỉ 0,56 → 0,508 ≥ 0,5, dư mỏng); browInnerUp / OuterUp 6,00 → 6,77 mm. `vung_that`, `mat_that` đạt (0 cặp cắt mới, đối xứng, rò 0,0002 mm). **Tổng sau thay đổi: 52/52 đạt.**

## Cập nhật sau sửa gom (2026-12-11)

### W chung (độ rộng khe mắt)

- Định nghĩa (giải phẫu): khoảng cách góc ngoài (exocanthion) – góc trong (endocanthion) của khe mắt = hai đầu chuỗi bờ mí trên. Một hàm `xuong_mat::san_do::rong_khe_mat(ngoai, trong)`; vùng mày (`may.rs`) và sàn đều gọi nó trên CÙNG hai điểm (đầu/cuối chuỗi mí trên của khớp rigify, nguồn của xương mí). `nuong_that` ghi đè W của sàn bằng `may::rong_khe_hai_ben` (`BoDoSan::dat_rong_khe_mat`). Antonia: 33,86 mm.
- Số theo mốc NGUON `khoe_mat_ngoai/trong` (37,16 mm) chỉ còn là số in. Lý do chọn khớp: lib `xuong-mat-vung` chỉ có khớp, không có mốc NGUON, nên chỉ khớp là nguồn chung dùng được ở cả hai nơi; góc mắt của rig là chỗ gắn xương mí.
- Trung thực: nếu dùng 37,16 cho cả hai thì sàn mày 0,13 × 37,16 = 4,83 mm, browDown 5/30 × 37,16 = 6,19 mm và tỉ số mày–mí còn 0,462 < 0,5, TRƯỢT. Không chỉnh hệ số nào cho vừa; nguồn W được chọn vì lý do dữ liệu ở trên. Kết quả đạt cả hai (sàn 5,41 ≥ 4,40 và 0,508 ≥ 0,5) nhưng biên tỉ số mỏng (0,008). Người kiểm nên xem lại lựa chọn nguồn W.

### Roll: định nghĩa môi đỏ và vì sao số người kiểm khác

- Thước chính thức: `BoDo` của MAT-5.6 (`xuong-mat-vung/tests/do_moi`). Môi đỏ = tam giác THẤY ĐƯỢC ở lưới nghỉ (ảnh nhìn thẳng), |u| ≤ 1 (u = toạ độ ngang chuẩn hoá theo hộp khoé miệng), cao trên đường miệng trong trong (0, 1,3 × cao của mốc giữa môi] (môi dưới đối xứng xuống); chấm diện tích còn thấy so với nghỉ, ô 0,1 mm.
- Số người kiểm (52–53 % Upper) đến từ z-buffer RIÊNG với định nghĩa khác: |x| ≤ W/2 theo mét và 0 < y − y_stomion ≤ 1,3 × cao môi đỏ; đổi |x| ≤ 0,3 W → 66,95 %, hệ số 1,6 → 36,89 %. Upper nhạy định nghĩa (45–69 %); Lower luôn ≥ 63,8 %. Quyết định người dùng: `BoDo` là thước, nên 7.2 ghi 67,90 / 65,38 %. Cảnh báo: Upper có thể dưới ngưỡng nếu dùng định nghĩa khác.

### cheekPuff: "+3,02 mm" là gì

- Số "+3,02 mm (+4976 mm³)" ở bản trước là số tạm của lần sửa `huong_ra`; người kiểm đợt 12 không tái lập dưới mọi cách đo (đỉnh dời max theo pháp tuyến 7,00 mm; trung bình trên đỉnh dời 1,46 mm; trên đỉnh |d| > 1 mm 3,61 mm; thể tích +11 013 mm³). Sai chiều (hóp) đã sửa tận gốc ở `vung_truong.rs` (pháp tuyến theo chiều quấn, bỏ so với tâm mọi đỉnh da; `huong_ra` ở `ma.rs` đã bỏ). Số dùng nay: 6,58 mm (sàn, lân cận mốc `ma_duoi`) và 7,00 mm (đỉnh).
