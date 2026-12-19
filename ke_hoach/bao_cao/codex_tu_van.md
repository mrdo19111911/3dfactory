# Tư vấn Codex cho các câu chờ quyết (2026-12-11)

Nguồn: OpenAI Codex CLI 0.175.0 (`codex exec`, sandbox chỉ đọc, cwd `xuong/`), 3 lần gọi song song. Prompt chỉ chứa nội dung kỹ thuật lấy từ `ke_hoach/bao_cao/{mat,mat_cau_hoi,toc_vai,dong,da}.md`, `kiem/cong/da.toml`, `ke_hoach/0{2,3,4,5}_*.md`. Ràng buộc đã quyết được đưa vào prompt: chỉ đếm xuyên THÊM so với lưới nghỉ (> 0,1 mm); MAT-5.2 đã ghi tồn; sửa code, không sửa model; không nới ngưỡng.

| Lần gọi | Câu | Kết quả | Token (vào + ra) |
|---|---|---|---|
| A (Mặt) | A1–A6 | xong, mã 0 | 24 161 |
| B (Tóc-vải + Chuyển động) | B1–B2 | xong, mã 0 | 75 322 |
| C (Da + kiểm thử) | C1–C2 | xong, mã 0 | 137 387 |

Mỗi câu gồm 3 phần: tóm tắt câu hỏi, trả lời NGUYÊN VĂN của Codex (không cắt, không sửa; các link trong câu C trỏ tới file của workspace) và nhận xét của agent.

## A1

**Câu hỏi:** MAT-O: cây cha `chin.*`, `jaw.*.001`, `cheek.B.*`, `moi.trong` theo `head` hay `jaw` (chặn MAT-7.3 luật B1 → MAT-10.1); kèm MAT-L (mốc "môi dưới" 15 mm).

**Codex trả lời (nguyên văn):**

<blockquote>

### A1 · Cây cha hàm và MAT-7.3

- **Phương án chọn** — (2). Tách cha biến đổi khỏi liên kết dùng để suy vị trí xương trong `cay.rs`. Mở lại MAT-4.1, đo lại 4.4, 7.3 và độ giãn cạnh. Giữ viền môi dưới làm mốc 15 mm, đo trong hệ tọa độ đầu ở tư thế nghỉ.
- **Lý do (ngắn)** — Chuyển động cứng `head∘jaw` phù hợp với lõi cằm và phần mô thực sự đi theo hàm. Khóa tập đỉnh theo mốc giải phẫu ở dáng nghỉ trước khi đo. Vùng chuyển tiếp má, khoé và môi trên cần phép kiểm biến dạng riêng vì chúng phải chuyển động tương đối với hàm. Rãnh dưới môi là mốc khác với viền môi.
- **Rủi ro** — Gắn cả nhóm vào hàm có thể kéo quá mức má dưới hoặc khoé. Max 0,16 mm vẫn trượt dù p95 đạt. Biên dư 0,22 mm của mốc cổ cũng nhỏ, nên giữ nguyên cách lấy mốc giữa các phép đo.

</blockquote>

**Nhận xét của agent:** đồng ý. Dữ kiện Codex dùng khớp báo cáo (kể cả max 0,16 mm vẫn trượt khi p95 đạt). Chọn (2) nghĩa là mở lại MAT-4.1 (`cay.rs`) và đo lại 4.4/7.3. Codex giữ "môi dưới" = viền môi (MAT-L phương án 1).

## A2

**Câu hỏi:** MAT-5.6: điểm trượt Close trung gian × jawOpen 0,025–0,1 (xuyên mới 0,27–0,44 mm, do 137 cặp môi cài răng lược của lưới nghỉ khi khe < ~0,85 mm); chọn (A) mốc = nghỉ + jaw một mình / (B) chỉ lưới mốc hệ số / (C) mọi w tuyệt đối; điều kiện jawOpen của khe Close ≤ 0,5.

**Codex trả lời (nguyên văn):**

<blockquote>

### A2 · Xuyên môi và mouthClose

- **Phương án chọn** — (C) cho miền trọng số hỗ trợ. Giữ mốc lưới nghỉ, quét dày quanh dải há nhỏ và ghi các ca hiện tại là trượt. Chấm khe ≤ 0,5 mm tại `Close=1` và `jawOpen≥0,05`, tức miền kích hoạt đầy đủ của hình sửa hiện tại.
- **Lý do (ngắn)** — Mốc jawOpen riêng giúp quy lỗi về tầng hàm, còn lưới mẫu thưa dễ bỏ lọt dải lỗi. Ở `jawOpen=0`, Close giữ nguyên khe nghỉ 1,108 mm theo thiết kế. Nên thử hiệu chỉnh tiếp xúc chung ở tầng hàm–môi, dùng khoảng cách có dấu và hướng tách cục bộ, với chuyển tiếp mượt theo độ mở.
- **Rủi ro** — Bật phép chiếu theo một ngưỡng khe cứng dễ gây giật, đẩy hở môi hoặc dồn lỗi sang khoé. Chỉ giữ cách sửa nếu giảm xuyên theo mốc lưới nghỉ đồng thời giữ được khe Press/Close và độ giãn cạnh.

</blockquote>

**Nhận xét của agent:** đồng ý một phần. Codex chọn (C) nhưng KHÔNG đòi sửa lưới nghỉ (bị cấm): hướng là hiệu chỉnh tiếp xúc ở tầng hàm–môi bằng khoảng cách có dấu, mượt theo độ mở, tức là code theo luật chung. Codex không bàn việc jawOpen MỘT MÌNH ở 0,005–0,03 cũng đã đẻ 21–81 cặp (lỗi vùng hàm 5.7). Chấm (C) ở MAT-5.6 vì thế sẽ phạt 5.6 cả cho phần lỗi của 5.7. Điều phối nên ghi phần đó cho MAT-5.7/6.3. Điều kiện khe Close (Close=1, jawOpen ≥ 0,05) thì Codex đồng ý với đề nghị của miền.

## A3

**Câu hỏi:** MAT-6.3: cách chấm (i) tuyệt đối / (ii) cặp thêm > 0,1 mm / (iii) chỉ vùng chạm tới; combo 0 (há+ngậm môi) và 18 (hàm+môi trái) còn trượt theo (ii): sửa tầng vùng hay ghi tồn; bộ sinh hình sửa nhạy nhiễu 5e-7 m.

**Codex trả lời (nguyên văn):**

<blockquote>

### A3 · Hình sửa phối hợp

- **Phương án chọn** — (ii), với mặt da ngoài và khoé được tính, mặt lót khuất được xác định trước. Sửa tầng hàm–môi trước khi sinh lại hình sửa. Trong lúc đó, giữ combo 0 và 18 ở trạng thái trượt kèm số đo.
- **Lý do (ngắn)** — JawOpen đã làm cạnh giãn 19,5× và jawLeft đã có 148 cặp xuyên mới sâu > 0,1 mm. Ưu tiên sửa trường biến dạng hoặc đường chuyển động theo mốc ở tầng vùng. Sau đó đo lại combo và khe trên các cỡ đầu đã thử.
- **Rủi ro** — Nhiễu 5e-7 m có thể làm cặp gần tiếp xúc đổi danh tính, nhưng giãn từ 2,38× lên 3,15× là dấu hiệu bất ổn đáng điều tra. Kiểm tra thứ tự xử lý, các quyết định sát ngưỡng và độ ổn định của nghiệm trước khi tinh chỉnh thêm hình sửa.

</blockquote>

**Nhận xét của agent:** đồng ý. Chọn (ii); sửa tầng hàm–môi trước, trong lúc chờ giữ combo 0/18 là trượt (không ghi tồn); Codex coi độ nhạy 2,38× → 3,15× là dấu hiệu bất ổn cần điều tra. Đúng dữ kiện.

## A4

**Câu hỏi:** MAT-7.2: giữ hay bỏ "37 núm cũ biên độ ≥ Python" (hiện 21/37); kèm quy ước mouthClose/tongueOut và khớp game–phim ở w<1/combo.

**Codex trả lời (nguyên văn):**

<blockquote>

### A4 · Nướng mức game

- **Phương án chọn** — Thay điều kiện “37 núm ≥ Python” bằng sàn biên độ theo vùng, đúng hướng và đúng vùng tác động, kèm kiểm tra xuyên, mặt lật và giãn. Kiểm qua đường chạy game thực tế, kể cả các núm giữ xương.
- **Lý do (ngắn)** — Biên độ Python là số tham chiếu chẩn đoán. Với mouthClose và tongueOut, nướng **phần delta tăng thêm** so với `jawOpen=1`, rồi kích theo hàm tại runtime, riêng tongueOut theo khoảng hở. Ở trọng số trung gian và combo, kiểm các mốc chức năng và lỗi hình học. Chỉ đặt dung sai khớp phim cho những ca cần tái hiện sát.
- **Rủi ro** — Sai hệ tọa độ hoặc thứ tự áp delta có thể cộng hàm hai lần. Lệch 0,00012 mm ở đầu mút chủ yếu kiểm phép tái tạo. Mức lệch 18,9 mm ở combo cần được định vị trên mặt trước khi chấp nhận.

</blockquote>

**Nhận xét của agent:** đồng ý. Codex bỏ "≥ Python" làm điều kiện đạt (Python chỉ còn là tham chiếu chẩn đoán), thay bằng sàn biên độ theo vùng + hướng + kiểm hình học. Codex đề nghị nướng mouthClose/tongueOut thành delta trên nền jawOpen=1 (khớp quy ước ARKit). Lưu ý: đổi tiêu chí phải qua người dùng.

## A5

**Câu hỏi:** MAT-9.2: tương quan độ nén cạnh với bảng trọng số 9.1 = 0,435 (ngưỡng 0,8); sửa code, sửa phép đo hay đổi tiêu chí; "≤ 0,3 ms" tính 8 vùng hay mọi đỉnh.

**Codex trả lời (nguyên văn):**

<blockquote>

### A5 · Độ nén cạnh

- **Phương án chọn** — Bỏ ngưỡng tương quan 0,8 với bảng ước lượng 9.1. Chấm đáp ứng nén/giãn bằng biến dạng có nghiệm biết trước, rồi kiểm vị trí và cường độ tương đối trên một tập tư thế được gán nhãn độc lập. Chấm 0,3 ms theo p95 của đường chạy thực tế.
- **Lý do (ngắn)** — Nếu sản phẩm xuất tám hệ số vùng, đo tám vùng. Nếu mỗi khung cần bản đồ từng đỉnh, tính cả đường xuất từng đỉnh. Bảng 9.1 có thể hiệu chỉnh để điều khiển hiệu ứng, còn dữ liệu kiểm định phải độc lập với phép hiệu chỉnh đó.
- **Rủi ro** — Dùng chung số đo để sinh và chấm bảng tạo kiểm định vòng tròn. UV giả có thể làm sai vị trí nếp, và số đo nóng trung bình có thể che các khung vượt ngân sách.

</blockquote>

**Nhận xét của agent:** đồng ý. Codex bỏ ngưỡng tương quan 0,8 với bảng ước lượng, nêu đúng rủi ro vòng tròn nếu hiệu chỉnh bảng 9.1 từ chính rig. Về 0,3 ms, Codex không chọn hẳn 8 vùng hay mọi đỉnh mà bảo tính theo thứ sản phẩm thật sự xuất ra (đo p95). Điều phối cần biết app dùng 8 hệ số vùng hay bản đồ từng đỉnh.

## A6

**Câu hỏi:** Xác nhận/bác các cách chấm dùng tạm: a) MAT-7.1, b) MAT-8.3, c) MAT-8.4, d) MAT-6.2 ở w trung gian, e) 4 câu định nghĩa MAT-5.7/5.8, f) giãn ≤ 2× chỉ ở w=1?, g) ngân sách thời gian sinh hình sửa 6.3, h) khe blink khi nhìn lên.

**Codex trả lời (nguyên văn):**

<blockquote>

### A6 · Cách chấm tạm

- **a) Xác nhận có điều kiện.** Dùng mốc `jawOpen=1` cho Close và tongueOut, đo cả hai cỡ rig. Max ≥ 1 mm chỉ là kiểm tra núm có tác động. Cần kiểm đúng vùng và hướng, vì một đỉnh lỗi cũng có thể đủ 1 mm. Mặt thật 64 hình sửa cần báo riêng phần vượt giới hạn 60.
- **b) Bác cách chấm đạt.** Báo PP toàn bộ cột là 0,537 mm và báo 0,415 mm như số chẩn đoán. Bỏ 18/25 cột làm mất phần lớn phép đo. Mốc jawOpen riêng giúp quy lỗi mặt lật, nhưng bảy viseme còn lật vẫn là lỗi đầu ra. Bảng hệ số tự chỉnh dùng được nếu kiểm trên mẫu thoại khác mẫu dùng để chỉnh.
- **c) Xác nhận có điều kiện.** Dùng min tỉ số ở khung tốt nhất để đo đỉnh viseme, ghi rõ mốc 30 fps và báo riêng 24 fps. Tách BoTron nếu 5 ms là ngân sách riêng bộ đồng phát âm, đồng thời báo tổng runtime. Vẫn chấm +8 mặt lật ở chuyển tiếp vì khung đó xuất hiện trong đầu ra.
- **d) Xác nhận chấm 6.2 tại `w=1`.** Dùng L3 tuyến tính ở trọng số giữa để chẩn đoán. Muốn chấm độ khớp giữa hành trình, cần mẫu trung gian có chủ đích, vì chớp mắt theo cung có thể lệch nội suy thẳng mà vẫn đúng hình học.
- **e1) Bác việc buộc thò đủ 2 mm.** Đây là trần an toàn. Cần tăng mượt theo khoảng hở răng–môi. Dồn 42 mm vào 0,08 jawOpen dễ làm lưỡi bật ra đột ngột.
- **e2) Chọn hướng thè trong hệ đầu.** Đo độ vượt từ biên môi ở cùng tư thế theo hướng đã định. Trục z chỉ phù hợp nếu trùng hướng đo, nếu lệch sẽ làm sai số vượt môi.
- **e3) Chọn khoảng cách đứng giữa hai mép răng cửa tương ứng trong hệ đầu.** Dùng 26,0 mm cho tiêu chí độ há. Giữ 17,2 mm cho phép kiểm khoảng hở 3D, vì cặp điểm gần nhất có thể đổi khi hàm trượt.
- **e4) Chọn 13 mm làm mốc danh định cho phép dựng hiện tại.** Giữ ±3 mm là dung sai sai lệch, dùng dải 10–15 mm để thử độ nhạy. Đóng cứng mốc 13 mm cho mọi đầu dễ đặt tâm quay sai.
- **f) Bác chấm riêng ở `w=1`.** Áp dụng ≤ 2× cho cả miền combo hỗ trợ, tối thiểu lấy mẫu trung gian và lấy dày quanh cực trị. Ca 0,5/0,5 giãn 5,85× đã đủ kết luận trượt.
- **g) Chưa cần ngưỡng loại.** Nếu cần bắt hồi quy, đặt cảnh báo tạm 20 s cho 12 hình sửa trên máy và cấu hình chuẩn. Ghi điều kiện đo, vì khác phần cứng dễ gây cảnh báo giả.
- **h) Có.** Ở `blink=1`, áp dụng ≤ 0,3 mm trong dải hướng nhìn hỗ trợ, gồm `lookUp=1`. Khe 1,68 mm làm mắt vẫn hở khi đã nhắm hết. Kiểm cả xuyên mí khi sửa, vì ép khép khe có thể đổi hở thành xuyên.

</blockquote>

**Nhận xét của agent:** đồng ý phần lớn. Khác đề nghị của miền ở ba chỗ. (b) Codex BÁC luật bỏ cột cho khe PP và đòi chấm 7 viseme còn lật. Lưu ý luật bỏ cột vốn đang dùng ở MAT-5.6 (câu P3 chưa chốt), nên bác ở 8.3 thì cũng phải xét lại 5.6. (c) Codex đòi chấm +8 mặt lật ở khung chuyển tiếp, trong khi lời MAT-8.4 không đòi việc này. (f) Codex đòi giãn ≤ 2× cả ở w trung gian, khi đó 6.3 trượt chắc (5,85×). Ở (h) Codex đòi khe blink ≤ 0,3 khi nhìn lên: đây là tiêu chí mới, ngoài lời hiện tại. Dữ kiện Codex dùng khớp báo cáo.

## B1

**Câu hỏi:** Q-VAI-B: VAI-2.2 "khớp bảng tay do người duyệt ≥ 90 %" nhưng không có bảng do người duyệt; thay bằng phép đo tự động nào vẫn có giá trị kiểm.

**Codex trả lời (nguyên văn):**

<blockquote>

### B1 — Q-VAI-B

- **Phương án chọn:** Giữ ngưỡng **≥ 90% khớp đồng thời loại và lớp**, chấm tự động trên nhãn mù do agent kiểm lập từ hình học và ảnh GLB trước khi xem luật, bảng nháp hay kết quả. Chốt tập kiểm theo **cả bộ đồ** trước khi chỉnh luật. Nếu giữ nguyên yêu cầu “do người duyệt”, cần người duyệt xác nhận bảng trước khi nghiệm thu.
- **Lý do (ngắn):** Bảng regex cũ chỉ kiểm hồi quy **giữ/bỏ** trên các bộ đã xác nhận và ghép được định danh. Với nhánh hình học, yêu cầu **100% bất biến khi đổi tên** trên cùng đầu vào, gọi trực tiếp `theo_hinh` vì luồng đầy đủ ưu tiên tên. Yêu cầu **100% ca ghi đè hợp lệ thắng luật**, kể cả khi chỉ ghi đè một trường. Vị trí theo xương, khoảng cách tới da và đối xứng L/R giúp bắt lỗi, nhưng không xác nhận được nhãn loại/lớp.
- **Rủi ro:** Thiếu 17/26 GLB có thể làm lệch mẫu. Báo số bộ và số mảnh kiểm được, số `chua_ro` và lỗi theo từng lớp. Chốt lý do gắn `chua_ro` trước khi chạy và chỉ kết luận trên phần có nhãn độc lập. Khi chưa đọc được GLB thật, VAI-2.2 vẫn **chưa đủ bằng chứng nghiệm thu**.

</blockquote>

**Nhận xét của agent:** đồng ý, kèm lưu ý về tính khả thi. Codex giữ 90 % (loại + lớp) và đổi người lập nhãn thành agent kiểm, lập nhãn mù TRƯỚC khi xem luật. Bảng giữ/bỏ cũ chỉ dùng kiểm hồi quy. Codex đòi thêm 100 % bất biến khi đổi tên cho nhánh hình học và 100 % ghi đè thắng luật. Codex tự nêu: khi chưa đọc được GLB thật (XUAT-8.1) và còn thiếu 17/26 nguồn thì VAI-2.2 chưa đủ bằng chứng.

## B2

**Câu hỏi:** DONG-1.2: hàm quay một trục không thể vừa sai < 0,5° vừa đổi trục mượt ở ca gập sẵn gần thẳng (0,8–2,9°); có port `phan_ra`/`q_gap` của Python vòng 2 làm đường chính không, khi Python đang đổi API và một pytest đỏ.

**Codex trả lời (nguyên văn):**

<blockquote>

### B2 — DONG-1.2

- **Phương án chọn:** Port `phan_ra`/`q_gap` vòng 2 ngay theo một commit Python cố định. Bỏ yêu cầu **< 0,5°** của hàm một trục và giữ **±0,01°** cho góc thực đo sau khi áp phép quay mới. Chốt đối chiếu golden khi Python xanh và sinh lại dữ liệu. Giữ API `khop_tn` cho các caller hiện hữu, không dùng làm đường dự phòng cho DONG-1.2.
- **Lý do (ngắn):** Một trục đã trộn để tránh nhảy gần tư thế thẳng có thể khiến góc đích nằm ngoài quỹ đạo quay. Agent kiểm nên tính góc trực tiếp từ hai đoạn xương **sau** khi quay, quét 0–150° cho khuỷu/gối hai bên, gồm ca ngang 2°/5°, chéo 2° và quét hai phía qua 0° gập sẵn. Kiểm thêm tính tất định, liên tục của phép quay cuối và chiều gập khi xác định được. Dùng ngưỡng **0,2/°** cho trục gập có nghĩa hình học với quy ước dấu cố định. Tại điểm trục suy biến, đo độ trơn bằng khoảng cách góc giữa các phép quay đầu ra khi giảm bước quét.
- **Rủi ro:** Golden tạm có thể giúp phát hiện lỗi port nếu gắn commit nguồn. Nghiệm thu vẫn cần golden chính thức, với ngưỡng **< 1e-9 rad** đo trên khoảng cách góc giữa hai phép quay, coi `q` và `−q` là tương đương. Python có thể đổi quy ước dấu, hệ tọa độ hoặc thứ tự nhân. Sau khi chốt nguồn, kiểm lại cả thử biên độ và vai vì báo cáo đã ghi nhận lệch tới **4,96 cm** và **5,77 cm**.

</blockquote>

**Nhận xét của agent:** đồng ý. Port ngay, bỏ yêu cầu 0,5° cho hàm một trục, giữ ±0,01° đo trên góc thực sau khi quay, chấm golden chính thức khi Python xanh. Sai nhỏ về dữ kiện: Codex nói "commit Python cố định", nhưng dự án không có git, nên thay bằng md5 file nguồn (đã có: `_dong_khop.py` md5 b0c0f3ec…).

## C1

**Câu hỏi:** DA-0.3: `sinh_da_do.py` in `LECH` và thoát 1 làm chuỗi `&&` của cổng dừng trước bước so bit; LECH so cái gì, lệch thật không, sửa lệnh cổng hay cách thoát.

**Codex trả lời (nguyên văn):**

<blockquote>

## C1 · DA-0.3

- **Phương án chọn:** Giữ mã thoát nghiêm của `sinh_da_do.py`. Tách cổng thành hai bước có kết quả riêng và chỉ đạt khi cả hai đạt. Với tiêu chí hiện tại trong `02_da.md`, bước đối chiếu SOI_DA vẫn trượt dù bước so golden đạt. Nếu chấp nhận nguồn hiện hành làm chuẩn, ghi rõ phạm vi mới trong `02_da.md` rồi mới thêm chế độ CI trả mã thoát theo tiêu chí đó. [Cổng DA-0.3](D:/single-person-v4/xuong/kiem/cong/da.toml:39) · [Tiêu chí](D:/single-person-v4/xuong/ke_hoach/02_da.md:143)
- **Lý do (ngắn):** `LECH` nghĩa là có ô số sai ngưỡng hoặc thiếu khi đối chiếu với bản chép SOI_DA. `khong_phu` đạt 393/393. Với `dong_tac_doi`, thay đổi góc khuỷu sau lần chạy SOI_DA giải thích vì sao hai nguồn có thể lệch. Với `co_phu`, nhãn chỉ cho biết ô phụ thuộc xương phụ, nên 255 ô trượt vẫn cần đối chiếu với mốc đã duyệt. Việc tái lập golden là một phép kiểm riêng và chưa xác nhận tính đúng của phép port. [So sánh và phân nhóm](D:/single-person-v4/xuong/vang_py/_sinh_da_do_so.py:76) · [Mã thoát](D:/single-person-v4/xuong/vang_py/sinh_da_do.py:136)
- **Rủi ro:** Bắt dòng `khong_phu … ĐẠT` sẽ bỏ lọt thay đổi ở hai nhóm kia. Nếu đổi tiêu chí, yêu cầu `khong_phu` đủ tư thế và đủ ô, `|ΔV| ≤ 0,001`, số đếm trùng tuyệt đối. Với hai nhóm còn lại, khóa từng ô theo mốc đã duyệt, gồm đúng hai golden đi bộ mới, và đánh trượt khi có thay đổi ngoài dự kiến. Kiểm riêng tập tên NPZ và nội dung ổn định của `do_tong.json`, bỏ qua các trường thời gian và trạng thái lần sinh. `so_bit.py` hiện chỉ so các mảng ngoài metadata trong NPZ có tên trong golden. Script sinh còn lọc tư thế gốc theo tư thế đã sinh, nên có thể bỏ sót cả một tư thế. [Bộ so bit](D:/single-person-v4/xuong/vang_py/kiem_da_0_3/so_bit.py:16) · [Đối chiếu tư thế](D:/single-person-v4/xuong/vang_py/sinh_da_do.py:91)

</blockquote>

**Nhận xét của agent:** đồng ý. Codex xác nhận đúng: LECH là so với bảng SOI_DA cũ, gộp cả hai nhóm `co_phu` (255 ô trượt) và `dong_tac_doi` (61 ô trượt). Codex không chọn che bằng cách bắt dòng "khong_phu ĐẠT", mà đề nghị khoá từng ô của hai nhóm kia theo mốc đã duyệt. Agent đã kiểm thêm phát hiện phụ của Codex và thấy đúng: `so_voi_goc` (sinh_da_do.py dòng 96–97) lọc bảng gốc theo các tư thế đã sinh, nên nếu thiếu hẳn một tư thế thì không bị báo.

## C2

**Câu hỏi:** DA-1.9: tốc độ 500k đỉnh/8 luồng chập chờn quanh 4 ms (3,588–4,073); chấm trung vị 5 lần chạy có ổn không.

**Codex trả lời (nguyên văn):**

<blockquote>

## C2 · DA-1.9

- **Phương án chọn:** Ưu tiên tối ưu để có biên 10–15%, tương ứng mục tiêu kỹ thuật khoảng 3,4–3,6 ms. Chạy riêng bản release trên máy CI dành cho benchmark. Khởi động nóng, đo trực tiếp từng khung LBS + pháp tuyến trên cùng lưới, chia thành 20 lô cố định, mỗi lô 100 khung. Nếu chốt tiêu chí theo phân vị, ghi rõ **p90 ≤ 4,000 ms** trên toàn bộ mẫu, báo thêm p50 và max. Nếu 4 ms là trần từng khung thì chấm max ≤ 4 ms. Giữ kiểm trùng bit và đo 36k theo cặp 1/8 luồng, đảo thứ tự, yêu cầu trung vị tỷ lệ thời gian 8/1 ≤ 1,00.
- **Lý do (ngắn):** `do_ms` lấy **trung bình** sau 3 vòng khởi động, 100 vòng mỗi pha ở 500k, rồi cộng hai trung bình. Trung vị 5 tiến trình là **3,757 ms**, hữu ích để theo dõi nhưng sẽ cho qua lần 4,073 ms. `phap_chia` hiện tạo rồi chờ 7 luồng phụ ở **mỗi** lượt, một lượt tính pháp tuyến mặt và một lượt gather. Tôi sẽ đo riêng chi phí này trước, rồi thử tái sử dụng nhóm luồng qua hai lượt và qua các khung, giữ nguyên thứ tự cộng CSR để bảo toàn từng bit. [Bài đo](D:/single-person-v4/xuong/crates/xuong-da/tests/song_song.rs:61) · [Chia luồng](D:/single-person-v4/xuong/crates/xuong-da/src/song_song.rs:35) · [Gather](D:/single-person-v4/xuong/crates/xuong-da/src/phap.rs:87)
- **Rủi ro:** Min-of-N sẽ che các lần chậm. Ghim luồng chỉ đáng thử nếu đo được lợi ích trên máy CI cố định. Hiện 36k chỉ in thời gian và kiểm đường tự rơi về một luồng, chưa chấm tốc độ. Thiếu fixture Antonia còn khiến bài đo thoát trước assertion 500k và bài kiểm bit Antonia cũng trả về sớm. Cổng cần đánh trượt khi thiếu fixture và chấm đủ cả ba điều kiện. [Kiểm Antonia](D:/single-person-v4/xuong/crates/xuong-da/tests/song_song.rs:44) · [Assertion hiệu năng](D:/single-person-v4/xuong/crates/xuong-da/tests/song_song.rs:95)

Đánh giá dựa trên mã nguồn và số đo bạn cung cấp. Không chạy Python/Cargo và không sửa tệp.

</blockquote>

**Nhận xét của agent:** đồng ý. Agent đã đọc code và thấy ba nhận định của Codex đều đúng. (1) `do_ms` lấy trung bình sau 3 vòng khởi động (tests/song_song.rs dòng 61–70). (2) `chia_chay` tạo `std::thread::scope` mới ở mỗi lần gọi (src/song_song.rs dòng 35+), nên mỗi khung phải tạo luồng nhiều lần. (3) `do_song_song` trả về sớm khi không có Antonia, TRƯỚC assert 500k ≤ 4 ms (dòng 94–95), nên thiếu fixture thì cổng đạt giả. Codex KHÔNG nhận trung vị 5 lần làm cách chấm: tối ưu trước, rồi chấm p90 ≤ 4 ms.
