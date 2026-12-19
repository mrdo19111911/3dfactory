# Câu hỏi miền MẶT chờ người dùng quyết (để thêm vào `CAU_HOI.md`)

Ghi ngày 2026-12-10. Nguồn: tác giả MAT-3.2/3.3 (chưa qua kiểm độc lập).

## MAT-A. "Đỉnh lạc" của một nhóm xương mặt được hiểu thế nào? (MAT-3.2)

- **Vấn đề.** Mỗi xương mặt kéo một nhóm đỉnh. Kế hoạch bảo bỏ những đỉnh "không liền" với khối chính của nhóm.
  Nhưng trên mặt thật, khe môi, nếp mí và mống mắt cắt nhiều nhóm thành vài khối hợp lệ: 19 nhóm có khối chính
  dưới 95 % (ví dụ má dưới 51 %, cánh mũi 56 %).
- **Lựa chọn.**
  1. "Liền mở rộng": hai khối cách nhau không quá 10 lần cạnh lưới trung bình thì vẫn coi là một nhóm.
  2. "Liền chặt": chỉ giữ khối lớn nhất nối bằng cạnh lưới.
- **Đang dùng: 1.** Chỉ bỏ 87 đỉnh ở 11 nhóm, trái/phải khớp nhau. Nếu chọn 2: 19 nhóm mất 5–49 % vùng ảnh hưởng,
  má/mũi/cằm sẽ chỉ còn kéo một nửa.

## MAT-B. Số đỉnh lợi bị gắn nhầm vào lưỡi: 52 hay "~18"? (MAT-3.2)

- **Vấn đề.** Kế hoạch ghi phải bỏ "khoảng 18 đỉnh" lạc của nhóm lưỡi; con số đó là ước bằng mắt.
  Đo trên dữ liệu thật ra 52 đỉnh (50 trên lợi, 2 trên da), nằm cao hơn lưỡi khoảng 1 cm.
- **Lựa chọn.**
  1. Nhận 52 là đúng, sửa chữ trong kế hoạch.
  2. Giữ "~18", coi 52 là sai và phải soát lại luật lọc.
- **Đang dùng: 1.** Không đỉnh nào của chính lưỡi bị bỏ. Nếu chọn 2: mục MAT-3.2 không thể đạt đúng chữ,
  và khoảng 34 đỉnh lợi sẽ còn bị lưỡi kéo theo khi lưỡi cử động.

## MAT-C. Lớp lót trong miệng có đi theo mũi, má dưới và cằm không? (MAT-3.2, ảnh hưởng MAT-4.4)

- **Vấn đề.** Dữ liệu gốc gắn 60 đỉnh lót miệng sau môi trên vào xương mũi dưới (44 % trọng số nhóm đó)
  và 41 đỉnh lót lợi dưới vào xương cằm (10 %). Chúng nằm rất gần nên luật ở câu MAT-A không coi là lạc.
  Người kiểm đo thêm: `DEF-cheek.B.L/R` giữ 86 đỉnh lót miệng (49,1 % trọng số nhóm, nhiều nhất);
  `DEF-chin.001` giữ 43 đỉnh (14,3 %). Vậy không chỉ mũi dưới và cằm mà cả má dưới cũng bị ảnh hưởng.
- **Lựa chọn.**
  1. Giữ như dữ liệu gốc: lót miệng cử động theo mũi/cằm.
  2. Bỏ (hạ ngưỡng khoảng hở từ 10 xuống 4–6 cạnh): lót miệng chỉ theo đầu/hàm.
- **Đang dùng: 1.** Nếu chọn 2: nhăn mũi, nhếch cằm không còn kéo phần bên trong miệng (ít nguy cơ lòi lợi qua môi),
  nhưng khác với bản CharMorph gốc và phải đo lại MAT-3.2.

## MAT-D. Bảy đường xương mỗi bên có đúng ý không? (MAT-4.2, 4.3)

- **Vấn đề.** 7 đường xương mỗi bên do tác giả tự chọn: bờ mí trên, bờ mí dưới, nếp mí trên, cung mày,
  rãnh mũi–má, gò má, viền hàm. Cung mày và gò má dựa trên mốc ước lượng, không phải mốc có sẵn.
  Chưa có nếp mí dưới.
- **Lựa chọn.**
  1. Giữ 7 đường này.
  2. Đổi hoặc thêm đường (ví dụ nếp mí dưới), rồi rải lại xương và đo lại 4.2/4.3.
- **Đang dùng: 1.** Nếu chọn 2: số xương mới đổi, các mục 4.4 và 5.x phải làm lại theo đường mới.

## MAT-E. Viền môi lấy theo gờ môi, viền trong chạy trên da hở (MAT-4.2)

- **Vấn đề.** Viền môi lấy mốc từ khớp rigify `lip.T/B`; các khớp này đi dọc gờ môi, không phải viền đỏ môi thật.
  Viền môi trong là đường hở khoé → giữa → khoé, chạy trên da hở cạnh khe môi (không chui vào khe).
  Ở 8 mm cuối mỗi bên khoé, viền trong gần viền ngoài (< 1 mm, 54/103 điểm).
- **Lựa chọn.**
  1. Giữ như hiện tại.
  2. Thêm mốc ¼ môi để viền bám sát viền đỏ thật hơn.
- **Đang dùng: 1.** Nếu chọn 2: phải có thêm mốc ở dữ liệu NGUON và đo lại 4.2, 4.3.

## MAT-F. "Rải đều ±15 %" đo theo cung hay theo đường thẳng 3D? (MAT-4.3)

- **Vấn đề.** Theo cung dọc đường: đạt, lớn nhất 7,5 %. Theo khoảng cách thẳng 3D: viền môi ngoài lệch 84 %
  vì khoé miệng là góc nhọn (~11,8°). Muốn đạt cả hai: rải hai nửa môi riêng và đặt xương cố định ở hai khoé.
- **Lựa chọn.**
  1. Đo theo cung dọc đường.
  2. Đo theo khoảng cách thẳng 3D (kéo thêm việc rải môi hai nửa).
- **Đang dùng: 1.** Nếu chọn 2: sửa `rai.rs`/`lop.rs` cho viền môi ngoài và đo lại MAT-4.3.

## MAT-G. Số xương mặt: 177 là tổng hay 178 là riêng lớp mới? (MAT-4.3)

- **Vấn đề.** Hiện có 177 xương = 83 rigify + 94 mới. Kế hoạch ghi "~178", ta hiểu là tổng. Nếu 178 là riêng
  lớp mới thì tổng ~261, vượt trần 200. Chưa rải xương trán, mũi, cổ, tai. Số xương mỗi đường và đuôi xương
  nằm dọc đường là tự chọn.
- **Lựa chọn.**
  1. 177 là tổng (trong khoảng 150–200).
  2. 178 là riêng lớp mới (phải nâng trần hoặc đổi kế hoạch).
- **Đang dùng: 1.** Nếu chọn 2: trần 200 xương phải đổi, kéo theo MAT-7.1 (≤ 1,5 ms/khung) và giới hạn 8 ảnh hưởng.

## MAT-H. Có đưa 10 xương tai vào bộ rigify mặt không? (MAT-4.1)

- **Vấn đề.** 93 nhóm trọng số đầu trừ 10 nhóm tai còn 83 xương. Tai hiện không có xương.
- **Lựa chọn.**
  1. Không đưa tai vào (83 xương).
  2. Đưa vào (93 xương), tai theo `head`.
- **Đang dùng: 1.** Nếu chọn 2: tổng xương thành 187, `rigify.rs` và 4.1 phải đo lại.

## MAT-I. Cho chạy Blender nền thêm một lần để đọc `metarig.blend`? (MAT-4.1)

- **Vấn đề.** Cha của 13 đầu chuỗi và của `pupil.*` hiện suy từ `rigify/metarigs/human.py`. 13/13 khớp metarig
  chuẩn, nhưng chưa xác nhận bằng `metarig.blend` của nhân vật. `pupil` không có trong `human.py`
  (cha `eye.*` là lựa chọn của tác giả). Phép chạy Blender một lần trước đó đã dùng hết (lấy vật liệu từng mặt).
- **Lựa chọn.**
  1. Cho chạy thêm một lần, chỉ đọc `metarig.blend`, ghi ra JSON.
  2. Không chạy, giữ bảng suy ra.
- **Đang dùng: 2.** Nếu chọn 1: xác nhận cây xương; nếu khác bảng suy ra thì sửa `cay.rs` và đo lại 4.1.

## MAT-J. Cách hiểu một số chữ trong kế hoạch (MAT-0.3, 1.5, 7.4)

- **Vấn đề.**
  - "Lips full +1": nguồn không có thanh "Lips full" đơn, hiểu là cả môi trên và môi dưới +1.
  - "jawForward 6 mm", "jawLeft/Right 7°": hiểu là mức tối thiểu.
  - Trọng số 18 preset VRM (ví dụ `aa` = jawOpen 0,7 + lowerDown 0,3) là lựa chọn của tác giả; kế hoạch không ghi số.
- **Lựa chọn.**
  1. Giữ cách hiểu hiện tại.
  2. Đổi (ví dụ jawForward đúng 6 mm, hoặc đổi trọng số preset).
- **Đang dùng: 1.** Nếu chọn 2: sửa golden (MAT-0.3), bảng ngưỡng (MAT-1.5) hoặc `vrm_preset.rs` rồi đo lại.

## MAT-K. Có xoá thư mục nháp của người kiểm không?

- **Vấn đề.** Thư mục `C:\Users\Ryzen\AppData\Local\Temp\claude\s\365154307367\scratchpad\kiem_mat11`
  chứa khoảng 670 MB file `.bin` của người kiểm. Chiếm chỗ nhưng chưa ai cần.
- **Lựa chọn.**
  1. Giữ.
  2. Xoá (chỉ khi người dùng đồng ý).
- **Đang dùng: 1.** Không xoá. Nếu chọn 2: người dùng cho phép rồi mới xoá, không hoàn tác được.

## MAT-L. "Môi dưới" trong tiêu chí 15 mm là viền môi hay rãnh dưới môi? Cằm có thuộc "da mặt" không? (MAT-4.4)

- **Vấn đề.** Tiêu chí: đỉnh có trọng số cổ phải nằm thấp hơn "môi dưới" ít nhất 15 mm. Tác giả lấy môi dưới là viền môi
  (y 1557 mm). Nếu hiểu là rãnh dưới môi (`sublabiale`, y 1546,5 mm) thì cổ cao nhất chỉ cách 4,8 mm, không đạt.
  Còn "da mặt" có gồm cằm hay không thì số đỉnh có cổ khác nhau rất nhiều:
  - Cách hiện tại (da vùng đầu cao hơn môi − 15 mm): 0 / 5 248 đỉnh có cổ.
  - Da có nhóm xương mặt rigify: 234 / 4 199 đỉnh có cổ (cổ lớn nhất 0,857).
  - Da có tổng trọng số xương mặt ≥ 0,5: 56 / 3 433 đỉnh (lớn nhất 0,491).
  - Da cao hơn rãnh dưới môi − 15 mm: 54 đỉnh (lớn nhất 0,464).
- **Lựa chọn.**
  1. "Môi dưới" là viền môi; da mặt là vùng cao hơn môi − 15 mm (cằm nằm trong dải chuyển tiếp).
  2. "Môi dưới" là rãnh dưới môi, hoặc cằm phải nằm hẳn trong mặt nạ (mở rộng mặt nạ xuống hết cằm).
- **Đang tạm dùng: 1.** Biên chỉ dư 0,22 mm theo mốc `moi_duoi_giua`. Nếu chọn 2: phải hạ mặt nạ, đo lại 4.4
  và cây cha cằm/hàm; MAT-7.3 (cằm lệch khỏi chuyển động cứng của hàm) cũng phụ thuộc chỗ này.

## MAT-M. "Mất trọng số trung bình < 1 %" tính trên quần thể nào? (MAT-4.4)

- **Vấn đề.** Cắt còn 8 ảnh hưởng thì mỗi đỉnh mất một phần trọng số. Kế hoạch không nói tính trung bình trên đỉnh nào.
- **Số đo.**
  - 15 751 đỉnh đầu (đúng quần thể ở MAT-7.1): 0,355 %, đạt.
  - Chỉ da mặt 5 248 đỉnh: 1,065 %, vượt 1 %.
  - Da có nhóm xương mặt 4 199 đỉnh: 1,331 %, vượt.
- **Lựa chọn.**
  1. Tính trên 15 751 đỉnh đầu.
  2. Chỉ tính trên da mặt (cần giảm mất thêm, ví dụ nâng giới hạn ảnh hưởng ở vùng mắt/môi hoặc nới tiêu chí).
- **Đang tạm dùng: 1.** Nếu chọn 2: MAT-4.4 chưa đạt tiêu chí này và phải sửa thuật toán cắt.

## MAT-N. Trọng số dựng một lần ở dáng gốc hay dựng lại theo từng dáng? (MAT-4.4)

- **Vấn đề.** Tiêu chí "mất tệ nhất < 15 %" chỉ đạt khi dựng ở dáng gốc (12,28 %). Nếu dựng lại trên lưới từng dáng
  (cùng bộ xương) thì trượt ở 3/5 dáng:
  - `eyes_big_p1`: 27,89 %
  - `eyes_big_m1`: 27,91 %
  - `eyes_round_p1`: 15,43 %
  - `lips_full_p1`: 12,28 % (đạt)
  Ở các dáng này bù phân tán không với tới nổi một số đỉnh quanh mắt (rigify thuần cũng mất 27,9 % ở đó).
- **Lựa chọn.**
  1. Dựng trọng số một lần ở dáng gốc, dùng chung cho mọi dáng.
  2. Dựng lại theo từng dáng (phải tăng khả năng bù, hoặc chỉ áp tiêu chí 15 % ở dáng gốc).
- **Đang tạm dùng: 1.** Nếu chọn 2: sửa bước bù ở 4.4 rồi đo lại cả 5 dáng.

## MAT-O. Cây cha `chin.L/R`, `jaw.L/R.001`, `cheek.B.*`, `moi.trong` theo đầu hay theo hàm? (MAT-4.1, 4.4, ảnh hưởng MAT-7.3)

- **Vấn đề.** Trong cây xương hiện tại (`cay.rs`, MAT-4.1 đã đạt) các xương này có cha là đầu, không phải `jaw`.
  Khi hàm quay 15°, 118 đỉnh cằm (|x| < 30 mm, từ menton tới rãnh dưới môi) lệch khỏi chuyển động cứng đầu∘hàm:
  trung vị 1,89 mm, p95 8,91 mm, max 9,20 mm (96/118 đỉnh > 0,05 mm); rigify thuần cũng p95 8,82 mm. Đo của người kiểm
  khớp con số hiện tại của agent sửa. MAT-7.3 đòi lệch ≤ 0,05 mm.
- **Số đo thử của agent sửa (người kiểm chưa tái lập).** Trên 103 đỉnh cằm, hàm quay 15°:
  hiện tại p95 8,91 mm; cho cằm + hàm (`chin.*`, `jaw.*.001`) theo hàm: 0,90 mm; thêm má dưới (`cheek.B.*`): 0,12 mm;
  thêm `moi.trong`: 0,05 mm (max vẫn 0,16 mm, MAT-7.3 đòi ≤ 0,05 mm).
- **Lựa chọn.**
  1. Giữ cha là đầu (không sửa MAT-4.1). Chấp nhận MAT-7.3 trượt ở cằm, hoặc xử lý bằng hình sửa ở MAT-5.7/6.2.
  2. Đổi cha của nhóm xương này sang `jaw` (theo hàm). Phải tách "cha biến đổi" (xương mang chuyển động) khỏi
     "xương nối suy vị trí" trong `cay.rs` của MAT-4.1 đã đạt, rồi đo lại 4.1, 4.4 và các cạnh giãn khi cúi đầu/hàm 15°.
- **Đang dùng: 1.** Nếu chọn 2: mở lại MAT-4.1 (`cay.rs`) và đo lại 4.4/7.3; việc này cũng nên chốt trước MAT-5.7.

## MAT-P. Các quyết định tự chọn của tác giả MAT-5.6 cần người dùng chốt (MAT-5.6)

- **ĐÃ CHỐT (người dùng, qua điều phối, "Chấp nhận xuyên thêm"):** phần "xuyên tính theo phần tăng hay tuyệt đối" và "có tính vùng khoé không" của P1/P2 đã chốt: xuyên THÊM so với lưới nghỉ ≤ 0,1 mm, đo kiểu cạnh–tam giác (cặp giao cắt mới), tính cả vùng khoé; xuyên sẵn của lưới nghỉ (0,69 mm vùng môi, 0,47 mm sát khoé) là tồn của lưới nguồn, không sửa lưới. Các phần còn lại (P3–P6) vẫn chờ.
- **P1. Xuyên tính theo phần tăng. [ĐÃ CHỐT: phần tăng, đo cạnh–tam giác]** Kế hoạch: "0 xuyên môi trên–dưới > 0,1 mm". Lưới nghỉ Antonia đã tự xuyên 0,69 mm
  (vùng môi; 0,47 mm sát khoé), nên tác giả đo "xuyên THÊM so với lưới nghỉ ≤ 0,1 mm". Theo đỉnh: Press +0,085 mm (đạt),
  nhưng theo cạnh–tam giác cắt nhau: Press có 30–97 cặp mới sâu tới 0,2–0,48 mm.
  1. Chấp nhận "phần tăng" (cần đo bằng cạnh–tam giác). 2. Đúng chữ: sửa lưới nghỉ cho hết 0,69 mm rồi mới đo.
- **P2. Bỏ vùng khoé |u| ≥ 0,75. [ĐÃ CHỐT: tính cả khoé]** Tác giả báo khoé xuyên 0,8–1,42 mm ở Funnel/Pucker/Press nhưng không chấm. Người kiểm
  không tái lập số đó bằng hai cách đo khác, nhưng Roll làm khoé giao cắt sâu tới 3,95 mm. 1. Loại khoé khỏi tiêu chí.
  2. Tính cả khoé (kế hoạch không loại khoé).
- **P3. Cách đo.** Ngưỡng bảng lấy từ kế hoạch (không phải tác giả tự đặt). Tự chọn là cách đo: khe theo 14 cột rộng 2,8 mm
  (người kiểm: cột 1 mm cho Press 0,58 mm so với ngưỡng 0,1 và Close 1,65 mm so với ngưỡng 0,5); tỉ số rộng/cao lỗ miệng
  (mô-men 1,24, hộp bao 1,73, ngưỡng 1,5); Roll tính khi bỏ mặt sau (96 %) hay không (50–85 %). Cần chốt cách đo chính thức.
- **P4. `ThamSoMoi` do tác giả đặt.** Biên độ chọn vừa đủ trên ngưỡng (Left 5,96/5; Pucker 7,33/6; dẹt 1,34/1; Roll 2,0 rad).
  Kế hoạch chỉ nêu sàn tối thiểu. Giữ hay đòi biên độ rộng hơn (có thể xuyên nhiều hơn).
- **P5. `jawOpen` tạm.** MouthClose dựng trên trường hàm của MAT-1.2 (`cong_thuc` + `ap`, dự phòng quay 22°). MAT-5.7 sẽ có
  jawOpen thật (khe răng cửa 22–30 mm, giới hạn 25°). 1. Close chỉ đạt khi 5.7 xong, dựng lại sau đó. 2. Giữ trường tạm.
- **P6. Làm bằng hình sửa thay vì xương.** Tác giả gán mọi đỉnh 100 % cho một xương `moi.goc` và đổi lưới chỉ bằng
  hình sửa tuyến tính theo núm (quyết định tạm chờ MAT-6.1/6.2). Kế hoạch (dòng 157-161) viết "mức phim làm bằng xương + sửa"
  (Left/Right = dời 34 xương môi, Funnel/Roll = xoay vòng môi quanh trục chân môi, Press = khép + dẹt, Shrug kèm ụ cằm).
  Bản này không có xương lái môi (chỉ 4 xương theo dõi) và không nội suy xoay (Roll 115° nội suy thẳng).
  1. Chấp nhận hình sửa tạm tới 6.1/6.2. 2. Đòi xương thật ngay ở 5.6.
- **Đang dùng:** P1: phần tăng (đã chốt); P2: tính cả khoé (đã chốt, thay cho "loại khoé" của tác giả); P3: cách đo của tác giả; P4: giữ; P5: giữ trường tạm; P6: hình sửa tạm.
  Người kiểm đề nghị: sửa rò ra sau đầu và Close trước khi bàn P3–P6, vì chúng chặn dù chọn thế nào.

## MAT-Q. Hai cách hiểu tiêu chí của MAT-6.1 (khớp bảng lái theo L3)

- **Q1. RMS tính trên tập đỉnh nào?** Tác giả tính RMS trên "vùng đích" (đỉnh có |L3| ≥ 2 % mức lớn nhất), còn max tính trên mọi đỉnh. Kế hoạch không ghi. Nếu tính RMS trên mọi đỉnh thì số RMS nhỏ đi (nhiều đỉnh đứng yên), tiêu chí dễ đạt hơn nhưng kém ý nghĩa.
  1. Giữ cách của tác giả (RMS trên vùng đích, max trên mọi đỉnh). 2. RMS trên mọi đỉnh.
- **Q2. "Chạy ≤ 10 s" tính song song hay một luồng?** Đo: song song 24 luồng 2,0 s; một luồng ~8,8 s (cả hai dưới ngưỡng 10 s, nhưng một luồng sát mép).
  1. Tính theo cách chạy thật của app (song song), vẫn ghi số một luồng. 2. Đòi một luồng ≤ 10 s.
- **Q3. Hai núm cười (đã quyết: "Chọn A").** Người dùng chọn phương án A (răng là vật cứng, MAT-6.1 chấm max/RMS trên đỉnh DA, ngưỡng 3 mm / 1,0 mm giữ nguyên; bỏ phương án B thêm xương khoé răng) với điều kiện người kiểm xác nhận hai điều: (1) max 4,05 mm nằm trên lưới răng — ĐÃ XÁC NHẬN (rang_duoi 4,052; da 3,012); (2) hình mẫu L3 làm răng biến dạng không cứng — ĐÃ XÁC NHẬN (Kabsch răng dưới 8,904 mm cho Smile; đặc tính dữ liệu nguồn). Nếu da không xuống dưới 3 mm với RMS ≤ 1,0 thì MAT-6.1 ghi "đạt 22/24, phần dư hai núm cười giao MAT-6.2", không tự coi là đạt. Số vòng 2: da max 3,012 (nang_ngoai = 1,5; chưa đạt), 2,920 (nang_ngoai = 1,0; RMS 0,984; đạt cho Smile, 22 núm khác chưa đo ở mức này); lưới răng cứng ≤ 0,05 mm tuyệt đối không đạt (13/24 núm; chỉ 6/24 vượt L3 hơn 0,05) nên cần chốt dạng tương đối so với L3. Lời tiêu chuẩn `04_mat.md` sửa ở lượt giấy tờ cuối đợt.
- **Đang tạm dùng: Q1 = 1, Q2 = 1.** Nếu chọn 2: Q1 đo lại 24 núm theo tập đỉnh mới; Q2 phải tối ưu tiếp bộ giải khi máy chậm hơn hoặc nhiều xương ứng viên hơn.

## MAT-R. Các lựa chọn tự đặt của tác giả vùng mày / mũi / má (MAT-5.1, 5.4, 5.5)

Người kiểm độc lập: cả ba mục ĐẠT. Các điểm dưới đây là lựa chọn của tác giả mà kế hoạch không ghi rõ; cần người dùng chốt.

- **R1. Biên độ cao hơn sàn.** Mày 5–6 mm (sàn 4: +25…50 %), mũi 4,0 mm (cánh mũi lên 3,83; sàn 2,5: +53 %), nheo má 3,0 (sàn 1,5: +100 %), phồng má 7,0 (sàn 5: +40 %), lúm 4,5 (đo −z 3,69; sàn 3), kéo 5,0 (sàn 4: +25 %). Kế hoạch chỉ đặt sàn tối thiểu. 1. Giữ (biên độ thấy rõ, không xuyên thêm). 2. Giảm sát sàn. 3. Đặt theo ý nghệ thuật khác.
- **R2. Cách đo từng núm.** Mày đo bằng độ dài dời (browDown 5,00; thành phần hạ −y 4,79); mũi đo thành phần lên +y; nheo đo +y; phồng đo theo pháp tuyến (mốc giữa má); LÚM đo theo −z (3,69; theo −pháp tuyến thì khoé dời RA ngoài 1,93 mm, không đạt sàn 3); KÉO đo bằng độ dài (5,00; thành phần ra 3,90, xuống 3,12 đều < 4). Cách đo của lúm và kéo có lợi cho tác giả. 1. Chốt theo trục (lúm −z, kéo độ dài). 2. Đo theo hướng giải phẫu (lúm vào má theo pháp tuyến, kéo theo từng thành phần) và đòi tăng biên độ.
- **R3. Bên phải là gương bên trái, không dùng mốc phải.** Trường bên phải = gương hàm của trường bên trái; mốc phải chỉ đặt xương theo dõi. Hợp với bộ thử đối xứng của kế hoạch (p95 ≤ 0,1 mm đạt ở 0,00028 mm, mức nhiễu f32) và Antonia (mốc L/R lệch gương 0,0 mm), nhưng với nhân vật bất đối xứng thì mày/mũi/má phải đặt theo mốc trái lật, lệch bằng độ bất đối xứng thật. 1. Giữ (nhân vật nguồn đối xứng). 2. Dựng riêng hai bên theo mốc từng bên rồi đối xứng hoá có kiểm soát.
- **R4. Biên độ và bán kính tuyệt đối theo mét.** σ, bán kính cắt (17–32 mm), biên độ là mét tuyệt đối: co giãn đều đầu x0,8/1,25/1,5 thì biên độ giữ nguyên (tỉ lệ 1,000) và trường lệch so với "co theo đầu" tới 1,56 / 1,95 / 3,84 mm (browDown). Khác vùng môi 5.6 (tính theo rộng miệng). 1. Giữ (ngưỡng kế hoạch là mm tuyệt đối). 2. Tính theo khoảng cách hai mốc để dùng cho nhân vật khác.
- **R5. Dimple/Stretch dựng ở vùng má.** `VungMa` dựng 4 hình sửa mouthDimple*/mouthStretch* nhưng `VungMa::nut()` chỉ khai CheekPuff, CheekSquintL/R; `VungMoi::nut()` vẫn liệt kê cả 4 núm này (nhưng `VungMoi::dung` không dựng hình nào kích bằng chúng, đã kiểm). Hiện không dựng trùng; nếu vùng môi dựng sau này thì `tron` cộng hai hình sửa (gấp đôi). Dimple/Stretch mở khe môi tới 0,41–0,79 mm. 1. Khai vào `VungMa::nut()` và gỡ khỏi `VungMoi::nut()`. 2. Để vùng môi dựng và bỏ khỏi vùng má. 3. Giữ như hiện tại, thêm test chống trùng.
- **R6. Làm bằng hình sửa thay vì xương.** Giống P6 của vùng môi: mày/mũi/má là một xương gốc đứng yên + xương theo dõi + một hình sửa tuyến tính theo núm (da 100 % xương gốc); kế hoạch nói mức phim bằng xương + sửa. Chờ MAT-6.1/6.2 khớp xương theo hình. 1. Chấp nhận tạm. 2. Đòi xương lái thật.
- **Đang dùng:** R1 giữ; R2 cách của tác giả; R3 giữ; R4 giữ; R5 hiện không trùng; R6 hình sửa tạm. Bất kể chọn gì không chặn ba mục này.

