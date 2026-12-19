# CÂU HỎI cho người dùng (bản gộp 2026-12-10)

Gom từ mục "câu hỏi mở" của 7 file miền + của bản gộp, đã khử trùng. Mỗi câu có ĐỀ XUẤT mặc định: **nếu bạn chưa
trả lời, các subchat làm theo đề xuất** (người dùng đã cho phép dùng mặc định hợp lý). Xếp theo đợt bị chặn
(xem `CHECKLIST.md` §2). Trả lời ngắn kiểu "Q5: B" là đủ.

**Không câu nào chặn cứng đợt 0–1.** Mọi câu có mặc định; câu ở đợt sau chỉ cần trả lời trước khi tới đợt đó.

## Chặn đợt 0–1 (nên xác nhận sớm, nhưng đã có mặc định)

| # | Câu hỏi | Lựa chọn | ĐỀ XUẤT + lý do | Nếu chưa trả lời |
|---|---|---|---|---|
| Q1 | Bản Python nào là "đáp án"? Các agent Python khác còn đang sửa `bo_xuong`. | A: bản hiện tại (`CHOT_PYTHON.md`) · B: chờ họ xong | **A**: đã chốt + có sha256; nếu sha256 đổi thì sinh lại đáp án | dùng A |
| Q2 | Nhân vật mặc định khi mở app? | D (385 thanh) · E | **D**: đã đo nhiều nhất, là cấu hình M2P mặc định | dùng D |
| Q3 | Tư thế nghỉ của khung xuất ra? | chữ T · chữ A | **T** cho VRM/Unity (bắt buộc với VRM); A chỉ là dáng xem | xuất T, xem A |
| Q4 | Số xương tối đa mỗi đỉnh trong lõi (`so_xuong_moi_dinh`)? | 0 = không giới hạn · 4 · 8 | **0** trong lõi, cắt 4 lúc xuất GLB | lõi 0, xuất 4 |
| Q5 | Chép cả GLB/PNG (vài trăm MB) từ thư mục nháp đo da, hay chỉ script? | tất cả · chỉ .py/.json/.npz | **tất cả**: nháp có thể bị dọn, ảnh là bằng chứng | đã chép tất cả |
| Q6 | Có sao lưu thư mục đáp án `xuong/vang/` ra ngoài không? | có · không | **không** (sinh lại được từ script + sha256) | không |

## Chặn đợt 2–5

| # | Câu hỏi | Lựa chọn | ĐỀ XUẤT + lý do | Nếu chưa trả lời |
|---|---|---|---|---|
| Q7 | Đường xuất GLB dùng da gì? Cửa sổ xem dùng tâm xoay (CoR) đẹp hơn nhưng GLB chỉ có LBS. | A: LBS + hình sửa nướng · B: giống cửa sổ | **A**: mọi động cơ game đọc được; DA-1.8 đo chênh lệch | A |
| Q8 | Tư thế chưa có số đo nền: ngưỡng tạm? | lấy ngưỡng tư thế gần nhất · bỏ qua | **lấy tư thế gần nhất, ghi "tạm"** | như đề xuất |
| Q9 | Làm hình sửa da (DA-4, tuỳ chọn) ngay hay chờ? | ngay · chờ DA-5.2 | **chờ**: chỉ làm khi cổng da còn trượt | chờ |
| Q10 | Ngưỡng giữ thể tích khi gập | 2 % · 3 % · 5 % | **2 %** như bản Python đã đạt | 2 % |
| Q11 | Có file mocap (BVH/FBX) thật để thử nhập không? | có (gửi đường dẫn) · không | — | dùng 6 BVH tự tạo; DONG-6.x vẫn chạy |
| Q12 | Đọc FBX bằng cách nào? | Blender chạy nền (đã có) · crate `fbxcel-dom` (phải tải) | **Blender**: không cần crate mới | Blender; DONG-8.2 chờ duyệt |
| Q13 | Ngồi ghế: ghế có va chạm thật hay chỉ chiều cao? | chỉ chiều cao · hộp va chạm | **chỉ chiều cao** (đủ cho đáp mông ± 5 mm) | chiều cao |
| Q14 | Có `ffmpeg` trên máy để ghép video? | có · không | — | XEM-7.3 báo rõ "thiếu ffmpeg", chỉ xuất dãy PNG |

## Chặn đợt 6–10

| # | Câu hỏi | Lựa chọn | ĐỀ XUẤT + lý do | Nếu chưa trả lời |
|---|---|---|---|---|
| Q15 | Răng/lưỡi nặng (nhiều đỉnh) | giữ · giảm | **giữ**: không sửa dữ liệu model | giữ |
| Q16 | Lưới mắt phụ (lớp nước mắt, màng) | tách riêng · bỏ | **tách riêng**, ẩn mặc định | tách |
| Q17 | Nguồn ảnh nếp nhăn mặt (MAT-9) | tự sinh từ độ nén · ảnh vẽ tay | **tự sinh** (không có ảnh sẵn) | tự sinh |
| Q18 | Âm vị cho nhép môi | tiếng Việt · tiếng Anh · cả hai | **tiếng Anh trước** (bảng viseme chuẩn), tiếng Việt sau | EN |
| Q19 | Chạy Blender MỘT lần để xuất metarig mặt ra JSON? | có · không (đọc thẳng CharMorph) | **có**: một lần, ghi file mới, không sửa nguồn | có |
| Q20 | Dữ liệu L3 (hình mặt) đóng vào gói hay đọc từ `newcharmorph/` | đóng gói · đọc ngoài | **đọc ngoài** lúc dựng, nướng vào dự án | đọc ngoài |
| Q21 | Nguồn lưới tóc | kho tóc trong dự án (`quan_ao/` GLB) · tự sinh | **ĐÃ TRẢ LỜI 2026-12-10: dùng file tóc có sẵn trong kho `quan_ao/`** | — |
| Q22 | Xuất lại kho quần áo kèm thân? | kèm · chỉ áo | **chỉ áo** + bảng vừa dáng | chỉ áo |
| Q23 | Phần thân bị áo che | ẩn (mặt nạ) · xoá tam giác | **ẩn**: không mất dữ liệu, đổi áo được | ẩn |
| Q24 | Váy: lò xo VRM hay nướng mô phỏng | lò xo · nướng | **lò xo** (chạy trong game) | lò xo |
| Q25 | Tự va chạm vải | làm ngay · để sau | **để sau** | để sau |
| Q26 | Ngưỡng tốc độ đo trên card đồ hoạ nào? | máy này · máy tối thiểu | **máy này**, ghi tên card vào mốc | máy này |

## Chặn đợt 11–15 (phát hành)

| # | Câu hỏi | Lựa chọn | ĐỀ XUẤT + lý do | Nếu chưa trả lời |
|---|---|---|---|---|
| Q27 | Giấy phép + meta VRM mặc định | CC-BY · riêng tư · tuỳ người dùng nhập | **riêng tư, cấm thương mại** cho tới khi bạn chọn | như đề xuất |
| Q28 | Gói phát hành kèm dữ liệu `newcharmorph`? | kèm · không | **không** (kiểm giấy phép trước) | không kèm |
| Q29 | Có Unity/Unreal để thử nhập? | có · không | — | chỉ kiểm bằng Blender (XUAT-6.2) |
| Q30 | Tên xương kiểu Unreal | có · không | **không** (chỉ VRM + Unity) | không |
| Q31 | Ngưỡng cỡ GLB web | 6/15 MB · khác | **6 MB thân, 15 MB có áo** | 6/15 |
| Q32 | Bỏ VRM 0.x, chỉ VRM 1.0? | chỉ 1.0 · cả hai | **chỉ 1.0** | chỉ 1.0 |
| Q33 | Validator glTF/VRM chính thức (npm, phải tải) | dùng · không | **không**: có `kiem-vrm` tự viết | không |

## Miền MẶT (MAT-A … MAT-Q, thêm 2026-12-12; MAT-R là câu thêm cùng nguồn)

Nguồn đầy đủ (số đo, hệ quả từng lựa chọn): `bao_cao/mat_cau_hoi.md`; quyết định đã có ghi ở `bao_cao/mat.md` (các khối "ĐÃ QUYẾT") và `bao_cao/codex_tu_van.md`. Không câu nào chặn: tất cả đều có mặc định đang chạy. Trả lời kiểu "MAT-D: 2". "Đang dùng" = lựa chọn code hiện theo nếu bạn chưa trả lời.

**Đã có người quyết (chỉ ghi lại, không cần hỏi nữa)**

| # | Câu hỏi ngắn | Quyết định + nguồn |
|---|---|---|
| MAT-L | "Môi dưới" trong tiêu chí 15 mm là viền môi hay rãnh dưới môi? Cằm có thuộc da mặt không? | **ĐÃ QUYẾT 2026-12-11: "môi dưới" = viền môi** (người dùng qua điều phối, "theo đề nghị của bạn cả các câu"; `mat.md` khối quyết định mục 3; Codex giữ phương án 1). Biên chỉ dư 0,22 mm. |
| MAT-O | Cây cha `chin.*`, `jaw.*.001`, `cheek.B.*`, `moi.trong` theo đầu hay theo hàm? | **ĐÃ QUYẾT 2026-12-11: đổi cha sang `jaw`, mở lại MAT-4.1 và chấm lại** (cùng nguồn; `codex_tu_van.md` A1–A6). Lưu ý đo: `cheek.B.*.001` phải giữ `head` (ép sang jaw thì MAT-4.4 tệ nhất 28,99 %). |
| MAT-P | Các lựa chọn tự đặt của MAT-5.6 (xuyên, khoé, cách đo, biên độ, jawOpen tạm, hình sửa thay xương). | **P1 ĐÃ CHỐT: tính xuyên THÊM so lưới nghỉ ≤ 0,1 mm, đo cạnh–tam giác. P2 ĐÃ CHỐT: tính cả vùng khoé** (người dùng, "Chấp nhận xuyên thêm"; `mat.md`). P3–P6 chưa ghi quyết riêng (đang theo mặc định tác giả); "0 xuyên" từ 2026-12-11 chấm tuyệt đối trên lưới đã gỡ cặp môi cài sẵn. |
| MAT-Q | Hai cách hiểu tiêu chí MAT-6.1. | **Q3 (hai núm cười) ĐÃ QUYẾT: chọn A** (răng là vật cứng, chấm trên da 3 mm / RMS 1,0 mm, bỏ phương án thêm xương khoé răng; điều kiện đã được người kiểm xác nhận; `mat.md` mục MAT-6.1). **Q1, Q2 chưa có quyết riêng**, đang theo mặc định (xem hàng dưới). |

**Còn chờ bạn (mỗi câu có mặc định đang chạy)**

| # | Câu hỏi ngắn | Số đo chính | ĐỀ XUẤT (= đang dùng) | Đổi sang lựa chọn khác thì |
|---|---|---|---|---|
| MAT-A | "Đỉnh lạc" của nhóm xương mặt: liền mở rộng (≤ 10 cạnh) hay liền chặt? | 19 nhóm có khối chính < 95 % (má dưới 51 %, cánh mũi 56 %). Mở rộng chỉ bỏ 87 đỉnh/11 nhóm | **1: liền mở rộng** | Chọn "chặt": 19 nhóm mất 5–49 % vùng ảnh hưởng, má/mũi/cằm kéo nửa vùng. Người kiểm MAT-3.2 xếp mặc định là Đạt. |
| MAT-B | Đỉnh lợi gắn nhầm vào lưỡi: nhận 52 hay giữ "~18" của kế hoạch? | Đo thật 52 (50 trên lợi, 2 trên da), cao hơn lưỡi ~1 cm | **1: nhận 52, sửa chữ kế hoạch** | Giữ "~18": MAT-3.2 không đạt đúng chữ, ~34 đỉnh lợi còn bị lưỡi kéo. |
| MAT-C | Lớp lót miệng có đi theo mũi, má dưới, cằm không? | Má dưới giữ 86 đỉnh lót (49,1 %), mũi dưới 60 (44 %), cằm 43 (14,3 %) | **1: giữ như dữ liệu gốc** | Bỏ (hạ ngưỡng 4–6 cạnh): đỡ nguy cơ lòi lợi qua môi nhưng khác CharMorph gốc, đo lại MAT-3.2. |
| MAT-D | 7 đường xương mỗi bên (mí trên/dưới, nếp mí trên, cung mày, rãnh mũi–má, gò má, viền hàm) có đúng ý không? Thiếu nếp mí dưới. | Cung mày, gò má dựa mốc ước lượng | **1: giữ 7 đường** | Đổi/thêm: rải lại xương, làm lại 4.4 và 5.x. |
| MAT-E | Viền môi bám gờ môi (mốc rigify), chưa sát viền đỏ thật: có thêm mốc ¼ môi không? | 8 mm cuối mỗi khoé, viền trong gần viền ngoài < 1 mm (54/103 điểm) | **1: giữ** | Thêm mốc ở dữ liệu NGUON, đo lại 4.2/4.3. |
| MAT-F | "Rải đều ±15 %" đo theo cung hay theo đường thẳng 3D? | Theo cung: đạt, max 7,5 %. Theo thẳng 3D: viền môi ngoài lệch 84 % (khoé nhọn ~11,8°) | **1: đo theo cung** | Đo thẳng 3D: sửa `rai.rs`/`lop.rs` (rải hai nửa môi, xương cố định ở khoé). |
| MAT-G | 177 xương là tổng, hay "~178" là riêng lớp mới? | 177 = 83 rigify + 94 mới; trần 200 | **1: 177 là tổng** | Nếu là riêng lớp mới: tổng ~261, phải nâng trần 200 (kéo theo MAT-7.1 ≤ 1,5 ms, giới hạn 8 ảnh hưởng). |
| MAT-H | Đưa 10 xương tai vào rigify mặt không? | Hiện 83 xương, tai không có xương | **1: không** | Đưa vào: tổng 187, đo lại `rigify.rs` và 4.1. |
| MAT-I | Cho chạy Blender nền thêm MỘT lần để đọc `metarig.blend` (xác nhận cây xương)? | 13/13 đầu chuỗi khớp `human.py`; `pupil.*` là lựa chọn của tác giả | **2: không chạy, giữ bảng suy ra** (đề xuất của miền; chỉ cần "có" nếu bạn muốn chắc cây xương) | Chạy: nếu khác bảng suy ra thì sửa `cay.rs`, đo lại 4.1. Cùng loại với Q19 ở trên. |
| MAT-J | Giữ cách hiểu "Lips full +1" (cả môi trên + dưới), jawForward 6 mm / jawLeft-Right 7° là mức tối thiểu, và trọng số 18 preset VRM của tác giả? | Kế hoạch không ghi số trọng số preset | **1: giữ cách hiểu hiện tại** | Đổi: sửa golden MAT-0.3, bảng ngưỡng 1.5 hoặc `vrm_preset.rs`, đo lại. |
| MAT-K | Xoá thư mục nháp của người kiểm `...\scratchpad\kiem_mat11` (~670 MB file `.bin`)? | Chiếm chỗ, chưa ai cần | **1: giữ, không xoá** (xoá là việc phải hỏi riêng, không hoàn tác) | Xoá chỉ khi bạn nói rõ "xoá". |
| MAT-M | "Mất trọng số trung bình < 1 %" tính trên quần thể nào? | 15 751 đỉnh đầu: 0,355 % (đạt); chỉ da mặt 5 248: 1,065 % (vượt); da có xương mặt 4 199: 1,331 % (vượt) | **1: tính trên 15 751 đỉnh đầu** (đúng quần thể của MAT-7.1) | Chọn "chỉ da mặt": MAT-4.4 chưa đạt, phải sửa thuật toán cắt. `mat.md`: vẫn chờ. |
| MAT-N | Dựng trọng số một lần ở dáng gốc hay dựng lại từng dáng? | Dáng gốc: tệ nhất 12,28 % (đạt). Dựng lại: eyes_big_p1 27,89 %, eyes_big_m1 27,91 %, eyes_round_p1 15,43 % (trượt 3/5 dáng) | **1: một lần ở dáng gốc, dùng chung** | Dựng lại từng dáng: sửa bước bù ở 4.4, đo lại 5 dáng. `mat.md`: vẫn chờ. |
| MAT-Q (Q1) | RMS của MAT-6.1 tính trên tập đỉnh nào? | Tác giả: RMS trên "vùng đích" (|L3| ≥ 2 % mức lớn nhất), max trên mọi đỉnh | **1: giữ cách của tác giả** | RMS trên mọi đỉnh: số nhỏ hơn, dễ đạt nhưng kém ý nghĩa; đo lại 24 núm. |
| MAT-Q (Q2) | "Chạy ≤ 10 s" tính song song hay một luồng? | Song song 24 luồng ~1,7–2,0 s; một luồng 8,8–10,8 s (sát mép) | **1: tính theo song song như app thật, vẫn ghi số một luồng** (điều phối đã dùng tạm) | Đòi một luồng ≤ 10 s: tối ưu thêm bộ giải. |
| MAT-R | (Câu thêm, ngoài khoảng A–Q) Vùng mày/mũi/má (5.1, 5.4, 5.5): giữ 6 lựa chọn tự đặt của tác giả? Người kiểm: cả ba mục ĐẠT. | R1 biên độ cao hơn sàn 25–100 %; R2 lúm đo −z (3,69), kéo đo độ dài; R3 bên phải = gương trái; R4 biên độ tuyệt đối mét; R5 Dimple/Stretch khai ở vùng má nhưng `VungMoi::nut()` vẫn liệt kê; R6 hình sửa thay xương | **Giữ cả 6** (R5: hiện không dựng trùng; nên thêm test chống trùng) | Không chặn 5.1/5.4/5.5. Đổi R2 (đo theo pháp tuyến) thì phải tăng biên độ lúm/kéo. R3 chỉ hợp khi nhân vật đối xứng. |

Ghi chú: MAT-P phần P3–P6 (cách đo khe 14 cột, tỉ số Funnel 1,24 hay 1,73, biên độ ThamSoMoi, jawOpen tạm, hình sửa thay xương) vẫn chưa có quyết riêng; mặc định: giữ cách của tác giả. Người kiểm đề nghị sửa rò ra sau đầu và Close trước khi bàn P3–P6.

## Việc XOÁ — phải hỏi riêng từng lần (KHÔNG làm theo mặc định)
- X1: xoá crate `xuong-xem` cũ sau khi GD-7.2 đạt.
- X2: dọn code Python cũ sau XUAT-7.4 (bảng đề xuất, mỗi dòng "cần cho phép").
- X3: xoá ảnh/GLB nháp đã chép (GHEP-0.2).

## Crate cần xin phép
- **Bắt buộc: KHÔNG có.** Đã phép: `zip` (+ flate2/miniz_oxide) và crate trong `Cargo.lock`.
- Tuỳ chọn, chỉ hỏi khi số đo vượt: `rayon` (nếu DA-1.5 > 3 s hoặc DA-1.9 không đạt), `nalgebra` (nếu MAT-6.1
  > 10 s), `fbxcel-dom` (chỉ nếu Q12 = crate). Công cụ ngoài: glTF-Validator/vrm-validator qua npm (Q33).

## Đã trả lời (Bậc 4, 2026-12-17) — đừng bàn lại
- **Nhân vật thứ 2: "Chưa, để sau"** — làm xong 17 mục đợt 1 trước. KHÔNG có mục "chưa" cho việc này (muc.txt không có trạng thái hoãn). Ghi nhận ở đây; NGUON-9.2 (alt topology) phụ thuộc thực tế vào nhân vật 2.
- Da: "Dùng ảnh da thật" → DA-7.1/7.2/7.3 (chỉ da vùng thường; không quầng vú, bộ phận sinh dục, lông vùng kín; chế độ người lớn mặc định tắt).
- Công cụ soạn nhân vật kiểu cmedit: "Đưa vào app" (có giao diện) → GD-11.1 là khảo sát phạm vi, hỏi lại người dùng trước khi tách mục con.
- Alt topology, combo morph 2^n, finalize: "Vẫn làm" → NGUON-9.2, NGUON-9.1, XUAT-9.5.
