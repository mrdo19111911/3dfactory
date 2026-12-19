# DA: KIỂM ĐỘC LẬP "bảng đề xuất rà ngưỡng P" (2026-12-12) — chỉ đọc + đo

Tài liệu kiểm: `da_nguong_de_xuat.md` (+ `da_nguong_nguon.md`, `da_nguong_moc.md`). Không sửa `src/`, ngưỡng, cổng, golden, `.md` tác giả.
Test của người kiểm (`#[ignore]`, release): `crates/xuong-do-da/tests/kiem_nguong.rs` + `kiem_nguong/{ctx,bang,ap,moc,pha,pha_xuyen,nhay}.rs`
(≤ 136 dòng/file). Mức A và "dải nếp"/B1/B2 được VIẾT LẠI từ định nghĩa trong báo cáo, không dùng `bang_a.rs`/`do_them.rs`.
Ở mọi ô, số đo thước của tôi khớp từng bit với cổng (assert `ChiSo` và danh sách trượt trùng `chay_cong_k`).
Chạy: `MOC_THU_MUC=<scratch>\moc KN_AP_MD=.. KN_MOC_MD=.. KN_PHA_MD=.. KN_NHAY_MD=.. cargo test -p xuong-do-da --release --test kiem_nguong -- --ignored --nocapture --test-threads=1`.
Số liệu thô: `<scratch>\kiem\{kn_ap,kn_moc,kn_pha,kn_nhay}.md` (scratch = `...\8746f1d7-...\scratchpad`).

## 0. Kết luận một đoạn

Số của tác giả TÁI LẬP ĐÚNG (mốc /67, mức A đổi 0 ô, mức B +3 ô, dải 29 %), nhưng:
- Mức A: đúng là "không đổi ô nào"; phần SIẾT (A5–A7) có căn cứ và phá thử xác nhận; phần NỚI (A1–A3) không có căn cứ độc lập và
  không đổi ô nào ⇒ chưa cần làm.
- Mức B1: KHÔNG nên áp. +3 ô chỉ là kết quả của một tham số (w = 0,05) — đổi w là mất hoặc thêm ô; dải được định nghĩa bằng chính độ
  trộn trọng số của da đang được đo (vòng tròn); và nó biến 16–30 % vùng thành vùng mù cho lỗi thật (lật 80 tam giác, xuyên 5 tam giác
  sâu 20 mm vẫn lọt).
- Câu "không mốc nào vượt app nên ngưỡng quá cao" KHÔNG đứng vững (mốc yếu hơn app theo cấu trúc). Ngưỡng chỉ chứng minh được là
  quá cao ở thumb.02 (V, lồi) và (một phần) cạnh min/max vai 150.
- Thiếu hẳn một việc: ở háng 90 / ngồi xổm / vai 150 KHÔNG có ngưỡng lồi nào, nên phồng 25 mm lọt mọi bảng (cũ, A, B).

## 1. Nguồn ngưỡng — xác nhận "không ngưỡng P nào từ đo thật"

Tự đọc `ke_hoach/02_da.md` mục 5 (Bảng A) + `src/nguong/bang_p.rs`: XÁC NHẬN. Cột "Cổng P" ghi "mức phim (đích cuối)", không có công thức,
không có dữ liệu da người. Cột "Nền" là số đo của chính bản Python (nền ≠ ngưỡng). `bang_p.rs` chép nguyên ("bảng A cột Cổng P", dòng
"tạm: như dòng gần nhất"). Soát 5 ngưỡng bất kỳ:
| ngưỡng | giá trị | quan hệ với nền Python | loại |
|---|---|---|---|
| háng 90 lật / xuyên / bẹp | 20 / 30 / 60 | nền 51 / 89 / 96 ⇒ 0,39× / 0,34× / 0,63× | đặt theo tỉ lệ nền (c*) |
| vai 150 bẹp, cạnh max | 37, 3,0 | nền 112, 4,79 ⇒ 0,33×, 0,63× | c* |
| vai 150 cạnh min | 0,43 | không có số nền nào | không nguồn (d) |
| cổ ngửa V | [0,97; 1,03] | nền 0,96 (chặt hơn chính bản Python) | c |
| nắm tay V ∈ [0,93; 1,05], lồi ≤ 2, lật 0 | | Python không có ngón; 02_da.md ghi "tạm" | d |
| khuỷu 90 lồi | ≤ 4 | nền 4,9 (P thấp hơn nền, app 3,19 đạt) | c (tác giả ghi "≈ nền + …" chưa đúng ở dòng này) |
Ngưỡng của 18 ô trượt (APP_E_CAI): đều thuộc các dòng trên (háng/ngồi xổm: c*, ngồi xổm là bản sao háng "tạm"; vai 150: c*/d; cổ ngửa: c;
nắm tay: d). Không dòng nào là (a) đo thật hay (b) tài liệu. Giữ nguyên nhận xét tác giả.

## 2. Mốc — tái lập và độ công bằng

Chạy lại `moc_tham_chieu` và `nguong_de_xuat::mo_phong`: TÁI LẬP ĐÚNG: APP 32, APP_E 48, APP_E_CAI 49, A14 26, AV1 16, B_LBS 18, B_DQS 13,
B_GOC 11, B_GOC_LBS 16, C_A18 11, C_A18_DQS 13.

Mật độ lưới (`KN_MOC_MD`): số tam giác trong cùng một vùng ô của A18 so với Antonia:
| ô | Antonia | A18 | tỉ lệ | bẹp Antonia(LBS thuần) → A18 | A18 quy về mật độ Antonia |
|---|---|---|---|---|---|
| khuỷu 140 | 805 | 590 | 0,73 | 31 → 14 | 19 |
| gối 120 | 942 | 685 | 0,73 | 156 → 120 | 165 |
| háng 90 | 2209 | 2058 / 1976 | 0,89–0,93 | 179 → 87 | 93 |
| vai 150 | 2208 | 4032 / 3759 | 1,70–1,83 | 124 → 41 | 22 |
| ngồi xổm | 2209 | 2058 / 1976 | 0,89–0,93 | 226 → 52 | 56–59 |
Hệ quả: (1) mọi ngưỡng ĐẾM tuyệt đối lấy từ A18 lệch tới ×2,5 giữa các ô — đây là bằng chứng độc lập cho B3 (đổi sang %), cần làm trước
khi dùng nhân vật khác. (2) A2 "bẹp ≤ 45 từ A18 40" không quy về mật độ: A18 thật ra ≈ 22 trên mật độ Antonia, nên 45 là nới gấp đôi mức A18;
app 66/55 vẫn gấp 2,5–3 lần A18 ⇒ kết luận "bẹp vai 150 là lỗi app" đứng vững. (3) bẹp ngồi xổm của A18 (≈ 56–59) ≈ ≤ 60 thật: mốc
này cho thấy 60 đạt được nếu chấp nhận xuyên cao (A18 xuyên 259/135), nghĩa là "bẹp ≤ 60 mâu thuẫn xuyên ≤ 30" chỉ dựa vào MỘT thuật toán
(`nep_chan` của app), chưa phải bất khả chung.
- A18 lệch T/P "0,000": là RỖNG, không phải đối xứng. Lưới A18 không có đối xứng gương: chỉ 31/22 947 đỉnh có ảnh gương trong 1 mm
(Antonia 34 604/35 250). `lech_trai_phai` chỉ so cặp "gần nhất lúc nghỉ"; không cặp ra thì = 0. Không ảnh hưởng /67 (toàn cục) nhưng
đừng dùng 0,000 làm dấu hiệu gì (cả tốt lẫn xấu).
- Tư thế vai 150 của A18: xoay hơn Antonia (nghỉ A18 ≈ 17° so với buông, Antonia 36,9°; 133° so với 113°) ⇒ bất lợi cho A18, nên
  bẹp 40 của A18 là số "khó hơn". Háng/khuỷu/gối cùng góc tương đối ⇒ công bằng.
- Gộp 160 DEF → 54 xương, bỏ B-bone: làm A18 yếu đi, không làm tốt lên ⇒ chỗ A18 ĐẠT mà app trượt (bẹp vai/ngồi xổm, lồi index/ring) là
  bằng chứng mạnh; chỗ A18 TRƯỢT không phải bằng chứng ngưỡng sai.
- A18 trả giá thể tích: V thân 5,07 % (> 2 %) ở cổng toàn cục; bẹp thấp một phần là "đổi V lấy bẹp". Lật/xuyên háng của A18 vẫn tệ hơn
  app (quy mật độ: lật 73–76 so 47–49).
- B_GOC (11) < B_GOC_LBS (16) < app: khi thêm trộn DQS thì tệ đi ⇒ bản dựng lại rig gốc không trung thực (tự tác giả cũng ghi xấp xỉ).
- Câu "không mốc nào vượt app nên ngưỡng quá cao": KHÔNG đứng vững. App = sản phẩm có xương phụ + hình sửa; mốc = nền thấp hơn theo thiết
  kế (A14 là tiền thân, B_* là rig gộp 54 xương, A18 gộp mất B-bone). Mốc thua app không nói gì về độ cao ngưỡng. Chỉ chứng cứ kiểu
  "ngay cả phép đốt cứng/rig xấp xỉ đều vượt ngưỡng" mới chứng minh ngưỡng cao.
Phân loại độ tin: ĐỦ TIN làm căn cứ: A14, AV1, B_LBS (cùng trọng số, không phụ thuộc dựng lại), A18 chiều "A18 đạt" (đặc biệt bẹp, lồi ngón).
CHỈ THAM KHẢO: B_GOC/B_GOC_LBS (xấp xỉ), A18 chiều "A18 trượt", A18_DQS (vai 150 V 1,71 hỏng), mọi số đếm tuyệt đối của A18 chưa quy mật độ.

## 3. Mô phỏng độc lập (`ap_bang`)

Viết lại bảng A1–A7 theo văn bản (`kiem_nguong/bang.rs`) và áp lên kết quả cổng của 3 cấu hình app:
| cấu hình | P cũ | mức A | mức B (A+B1+B2) | ô đổi A | ô đổi B |
|---|---|---|---|---|---|
| APP | 32 | 32 | 35 | 0 | 3 |
| APP_E | 48 | 48 | 51 | 0 | 3 |
| APP_E_CAI | 49 | 49 | 52 | 0 | 3 |
TRÙNG tác giả. Mức A đổi 0 ô: đúng; kèm lý do ở bảng 18 ô (§6): mỗi ô được nới đều còn trượt chỉ số khác.
Dải nếp (định nghĩa viết lại): háng 90 T/P 29 %/29 % (634/632 trên 2209), ngồi xổm 30 %, vai 150 16–17 % ⇒ khớp "29 %". Số tự tính lại:
háng T lật 47→14, bẹp 97→7, xuyên 91→29; háng P xuyên 83→33 (trượt); vai T bẹp 66→4, vai P 55→2 — trùng tác giả.
Lưu ý quan trọng: dải chứa 94 % số tam giác bẹp ở vai (62/66) trong 16 % diện tích, và 70 % lật ở háng (33/47) trong 29 %: dải trùng đúng chỗ
lỗi vì được định nghĩa bằng độ trộn trọng số (vùng bị gộp/hoà trộn là nơi LBS "kẹo" xảy ra) — nên "ngoài dải" gần như tự động sạch.

Độ nhạy B1 theo bề rộng đệm w của dải (`nhay_dai`, app; "đạt B" = số ô trong 6 ô háng/ngồi xổm/vai thành đạt):
| w | 0,00 | 0,02 | **0,05** | 0,10 | 0,15 | 0,25 |
|---|---|---|---|---|---|---|
| APP / APP_E_CAI | 4 | 4 | **3** | 2 | 2 | 1 |
Nghĩa là "+3 ô" tại w = 0,05 là một điểm tuỳ ý: háng T đạt với xuyên 29 so 30 (dư 1 cặp), háng P trượt 33; w = 0,02 cho 4 ô, w = 0,10 chỉ 2. Với
mốc (B_LBS, A18) B không nhảy ở mọi w (đúng như tác giả).

## 4. Phá thử độc lập (biến dạng tự viết: mảng BFS N tam giác, thước cổng)

Quy ước: BẮT = chỉ số đó VỪA chuyển từ đạt sang trượt; sẵn = ô đã trượt chỉ số này trước phá; lọt = không phát hiện. (Chi tiết `kn_pha.md`.)

(a) LBS thuần (không xương phụ): V = 0,863 khuỷu 140 / 0,794 gối / 0,786 vai 150 ⇒ cả ba bảng đều BẮT bằng V (V không đổi giữa các bảng).
Lưu ý: ở B, bẹp vai 150 của LBS thuần chỉ còn tính ngoài dải ⇒ bẹp không còn là chỉ số bắt kẹo; chỉ còn V và cạnh phân vị 0,301 < 0,43.

(b) Lật mảng N = 5/10/20/40/80 tam giác (lật tổng):
| ô, chỗ | bảng cũ | mức A | mức B |
|---|---|---|---|
| vai 150, ngoài hoặc trong dải, N ≥ 5 | LỌT (không có ngưỡng lật) | BẮT (lật ≤ 0) | BẮT (lật tổng, không bỏ dải) |
| khuỷu 140, N = 5 (ngoài và trong) | LỌT (cũ cho lật ≤ 10; N ≥ 10 mới bắt) | BẮT (≤ 2) | BẮT |
| gối 120, N = 5 | BẮT | BẮT | BẮT |
| đùi háng 90, NGOÀI dải | sẵn | sẵn | BẮT (ngoài 14→22 ≥ 7 tam giác là bắt) |
| đùi háng 90, TRONG dải, N = 5…80 | sẵn | sẵn | **LỌT** (lật tổng 47→128 nhưng ngoài dải 14→14) |
| ngồi xổm | sẵn | sẵn | sẵn (đã trượt) |
| mu bàn tay index/middle, N ≥ 5 | sẵn | sẵn | sẵn |
Kết luận (b): A5/A6 siết ĐÚNG (bắt thêm lật 5 tam giác ở khuỷu 140, vai 150). B1 biến dải thành VÙNG MÙ: ở háng 90 lật cả 80 tam giác
(3,6 % vùng, 12 % dải) vẫn "lọt"; ngoài dải chỉ cần 7 tam giác là bắt, trong dải không có kích cỡ nào bắt (đến khi trượt sẵn xuyên). Cả
dải là 29 % vùng đùi háng/ngồi xổm.

(c) Xuyên: tịnh tiến mảng N tam giác để đỉnh hạt giống sâu D mm dưới da đối diện:
| ô | cũ | A | B |
|---|---|---|---|
| gối 120 (cẳng→đùi), N 5–20, D 5–20 mm, mọi chỗ | LỌT (ô cũ không có chỉ số xuyên; xuyên tăng 0→6…40 cặp) | BẮT (> 2) | BẮT |
| khuỷu 90 | BẮT | BẮT | BẮT |
| háng 90, mảng NGOÀI dải | sẵn | sẵn | BẮT |
| háng 90, mảng TRONG dải (đối diện cách 9 mm) | sẵn | sẵn | **LỌT với N = 5 ở D = 5/10/20 mm và N = 10–20 ở D = 5 mm** (tổng xuyên 91→131 nhưng ngoài dải 29→29; chỉ bắt khi cặp lan ra ngoài dải) |
| ngồi xổm | sẵn | sẵn | sẵn |
Kết luận (c): A7 ĐÚNG (ngưỡng cũ cho lọt cẳng xuyên đùi tới 40 cặp ở gối vì ô không có chỉ số xuyên). B1: mảng 5 tam giác (≈ 0,2 % vùng)
đẩy SÂU 20 mm qua da đối diện vẫn lọt — nặng hơn phép "8 mm" của tác giả. Tác giả nói "lọt đúng 1 phép" là yếu: kích cỡ lọt rộng.

(d) Phồng/lõm cục bộ (chuông ρ = 30 mm, ±2…25 mm), ΔV thước cổng:
- háng 90 / ngồi xổm / vai 150: phồng +25 mm cho lồi 22 / 18,5 / 27,8 mm, ΔV chỉ +0,001…+0,017; KHÔNG bảng nào có ngưỡng lồi ở ba ô này ⇒
  cũ/A/B đều LỌT. (Thước lồi không mù — các ô này đơn giản là không có ngưỡng lồi.) V không phải máy dò: bẹp ngồi xổm còn GIẢM khi lõm 25 mm.
- gối 120: A bắt phồng +5 mm (lồi 7,97 > 7) mà cũ lọt ⇒ A7 hữu ích; lõm không đổi trạng thái.
- thumb.02: ΔV +0,31 chỉ với bump 2 mm (bán kính 30 mm) vì vùng nhỏ ⇒ "V ≤ 1,25 so với 1,05" tương ứng ≈ 1,3 mm phồng — A4 (V) KHÔNG để lọt
  phồng nhìn thấy; lồi ≤ 4 mm vẫn giữ.
(e) Ép co 0,5× cạnh mảng N tam giác (đối với A1): ngồi xổm, bẹp tổng 129→169 ở N = 40: A bắt (165), cũ trượt sẵn. Dư của A1 ≈ 36 tam giác ≈ 1,6 %
vùng. NHƯNG ở mức B (A1 + B1 chồng nhau) ngưỡng 165 áp lên số "ngoài dải" (nền 34): dư 131 tam giác ≈ 6 % vùng, N = 100 vẫn lọt. Ở háng/vai
B còn nới: N = 40 vẫn lọt.

## 5. Từng đề xuất

| # | verdict | lý do (số) |
|---|---|---|
| A1 bẹp ngồi xổm ≤ 165 | KHÔNG (hoãn) | Không đổi ô nào (lật 105, xuyên 227 còn). 165 ≈ 162 = số bẹp của CHÍNH `nep_chan` lúc xuyên về 0 (+2 %) ⇒ khớp số theo ứng viên của app; mốc A18/B_GOC đạt ≤ 60 (xuyên cao) ⇒ chưa chứng minh bất khả. Nới 2,75×, dư 36 tam giác (1,6 % vùng) |
| A2 vai 150 | CẦN SỬA | bẹp ≤ 45: A18 ≈ 22 sau quy mật độ ⇒ 45 lỏng gấp đôi (không đổi ô nào: app 66/55 vẫn trượt). Cạnh min ≥ 0,30 và max ≤ 3,9: đúng bằng số app/A18 hiện có ⇒ tuỳ ý; thay bằng phân vị B2 |
| A3 lật ≤ 4 gốc 4 ngón | ĐỒNG Ý có sửa | nguyên tắc dung sai tuyệt đối 0 trên 4000+ tam giác là vô lý, nhưng làm theo % (B3) và áp luôn thumb.01 (lật 1/1244 = 0,08 % ⇒ thumb.01 P sẽ đạt, đề xuất bỏ sót ô này). App đo 5/9 (không phải 6/10) > 4, không đổi ô nào |
| A4 thumb.02 V ≤ 1,25, lồi ≤ 4 | ĐỒNG Ý | đốt cứng V 1,243/1,207, LBS 1,20, app 1,49 ⇒ V ≤ 1,05 vô nghĩa với thước hiện tại (sàn đo ≈ 1,2); 1,25 ≈ 1,3 mm phồng (phá thử d). Lồi ≤ 4 nằm giữa A18 3,64–3,71 và app 7,66. Ô vẫn trượt lồi |
| A5 khuỷu 120/140 lật ≤ 2, xuyên ≤ 4 | ĐỒNG Ý, LÀM NGAY | phá thử: lật 5 tam giác ở khuỷu 140 cũ lọt, A bắt; app 0/0 |
| A6 vai 90/150 lật ≤ 0 | ĐỒNG Ý, LÀM NGAY | cũ không có chỉ số lật; lật 5–8 tam giác vai 150 chỉ A bắt. Lưu ý dung sai 0 giống nắm tay — đổi % khi làm B3 |
| A7 gối 120 xuyên ≤ 2, lồi ≤ 7, lõm ≥ −4 | ĐỒNG Ý, LÀM NGAY | xuyên cẳng→đùi 5–20 mm: cũ lọt, A bắt; phồng 5 mm: A bắt (7,97 > 7). Lõm ≥ −4 CHƯA kiểm được độc lập (không có phá thử lõm có kết quả) |
| B1 đếm ngoài dải | KHÔNG | xem §3–4: tham số w quyết định +3 ô (w = 0,05 → +3; 0,10 → +2; 0,25 → +1); dải tự đặt theo trọng số rồi miễn đếm trong đó (chứa 94 % bẹp vai); lật 80 tam giác / xuyên 5 tam giác sâu 20 mm lọt; chồng A1 → dư bẹp 131 tam giác |
| B2 phân vị cạnh 0,5/99,5 % | ĐỒNG Ý có sửa | cực trị một cạnh/6 600 là mong manh; nhưng app T p0,5 = 0,43 chạm mép và 0,5 % = 33 cạnh bỏ qua — hiệu chuẩn lại giá trị, thêm phá thử kéo giãn đơn lẻ. B_LBS vẫn bị bắt (0,301) |
| B3 đổi sang % vùng | ĐỒNG Ý, cần trước nhân vật mới | A18 có 0,73–1,83× số tam giác ở cùng vùng ⇒ số đếm lệch tới ×2,5; không đổi trạng thái trên Antonia |
| B4 lồi theo đỉnh nền | ĐỒNG Ý hướng; trước hết bổ sung ngưỡng lồi cho háng 90/ngồi xổm/vai 150 | hiện không có ⇒ phồng 25 mm lọt tất cả (phá thử d) |
| B5 V thumb.02 đo đoạn xương | ĐỒNG Ý hướng | đốt cứng 1,24 chứng minh vùng đo chứa da kẽ; A4 chỉ là tạm |
| B6 độ sâu xuyên mm | ĐỒNG Ý (là lối đúng thay B1) | tác giả đã tự bác xấp xỉ; cần khoảng cách có dấu thật |
"Cho đẹp số" thuần: B1 (w tuỳ ý; +3 ô), A1 (số = bẹp của ứng viên app), cạnh min 0,30 / max 3,9 của A2. Siết nên làm ngay: A5, A6, A7 (+ ngưỡng
lồi cho háng/ngồi xổm/vai nếu có nền).
Trần 63–67: lập luận KHÔNG chặt. 67 là tầm thường (không ô nào chứng minh bất khả); 63 gộp "dưới luật hình sửa hiện hành", tức giả định về cách
sửa, không phải chứng minh. Chặt hơn tác giả nói: thumb.02 ×2 với ngưỡng HIỆN TẠI (V ≤ 1,05 ∧ lồi ≤ 2) trượt ở MỌI mốc kể cả đốt cứng (V 1,21–1,24;
lồi tốt nhất 3,6) ⇒ gần như bất khả theo nghĩa thước ⇒ trần với ngưỡng hiện tại ≤ 65. Ngược lại "ngồi xổm đùi bẹp ≥ 101–122" chỉ dựa một thuật toán
và A18 đạt bẹp ≈ 56 ⇒ chưa phải chứng minh.

## 6. Thực trạng 18 ô trượt (APP_E_CAI 49/67, ngưỡng hiện tại)

| nhóm | ô | số | căn cứ |
|---|---|---|---|
| (i) lỗi thật app, có mốc/ứng viên làm được — vững | háng 90 ×2 (ứng viên `nep` vòng 2 lật 0/xuyên 0/bẹp 50–56 — nội bộ, chưa tái lập ở đây), vai 150 ×2 (bẹp: A18 ≈ 22 quy mật độ; T còn cạnh = nhóm ii), cổ ngửa V 0,960 (B_DQS/B_GOC/A18 đạt) | 5 | |
| (i) yếu — mốc đạt nhưng lưới/thước khác | index ×2 (lồi 12,6: A18 0,75), middle ×2 (V 0,83: B_DQS đạt V, lật 5/9 > 4) | 4 | thước lồi/V ngón nhạy lưới tay; A18 là mesh khác |
| (ii) ngưỡng/cách chấm có vấn đề ĐÃ chứng minh | thumb.01 P (lật 1 trên 1244; dung sai 0 tuyệt đối) | 1 | ô duy nhất sẽ đạt chỉ nhờ đổi dung sai (A3 mở rộng) |
| (iii) chưa rõ | ngồi xổm ×2 (lật 105 và xuyên 227 vẫn lỗi thật; bẹp mâu thuẫn xuyên chỉ qua `nep_chan`), ring ×2, little ×2 (V ≥ 0,93 ∧ lồi ≤ 2 chưa mốc nào đạt cả hai), thumb.02 ×2 (ngưỡng hiện tại bất khả theo thước; A4 nới vẫn trượt lồi 7,66) | 8 | |
Tổng 18. Không có cặp ô nào được CHỨNG MINH là "ngưỡng sai làm trượt oan" ngoài thumb.01 P (1 ô) và phần V của thumb.02; mọi bảng
A hay B của tác giả đều không đổi trạng thái ô nào một cách bền (A: 0; B: +3 phụ thuộc w). Con đường tăng /67 là sửa app (hình sửa háng, bẹp
vai, thể tích ngón), không phải đổi ngưỡng.

## 7. Giới hạn của lần kiểm

- Không chạy lại `xuong-hinh-sua` (`nep` 49/67 với hình sửa) ⇒ nhóm "háng 90 ứng viên nep" dựa trên báo cáo tác giả.
- Phá thử là mảng BFS soi gương/tịnh tiến, hạt giống chọn xa chỗ xấu sẵn có; kết quả lọt/bắt tuỳ vị trí (mỗi ô một hạt giống cho mỗi lớp
  trong/ngoài dải). Chưa quét nhiều vị trí.
- Lõm của gối (A7) và phá thử "sụp thể tích 10 %" thật sự (cần nhiều tâm) chưa làm; thay bằng ΔV theo biên độ.
- Không đối chiếu ảnh dựng hình (nhìn thấy hay không) — "nhìn thấy" chỉ suy từ mm và % vùng.
