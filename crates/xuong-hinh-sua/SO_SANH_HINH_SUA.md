# SO_SANH_HINH_SUA — hình sửa theo tư thế (DA-4.1, DA-4.2) — 2026-12-12, vòng 3

Crate `xuong-hinh-sua`. Mặc định TẮT: không crate nào khác gọi crate này, nên mọi đường mặc định giữ nguyên.
Số đo: Antonia (nguồn mặc định) + xương phụ #14, LBS, k = 6, cổng P, nền v5 — cùng thước `xuong-do-da` như `chot_da.rs`.

## 0. Làm khác chữ kế hoạch (ghi rõ)

| | nội dung |
|---|---|
| chữ kế hoạch CŨ (`02_da.md` DA-4.2) | hình đích = CoR |
| đo đúng chữ cũ (người kiểm, `kiem_da_4_ngoai_mau::cor_thuan_cong_p`) | CoR thuần + phụ làm đích trên mặt nạ mềm MỌI ô: cổng P **17/67** < tắt **24/67** (65 hình, ≤ 5/khớp; lệch T/P 2,923 mm) ⇒ làm TỆ hơn không có hình sửa |
| chữ kế hoạch MỚI (điều phối chốt) | "đích chọn theo luật chung bằng thước, có kiểm ngoài mẫu" |
| cách đang dùng | chọn đích theo ô bằng thước cổng (nguồn LBS/CoR/DQS × mượt/giữ cạnh × thổi), QUA CỔNG "không làm xấu", rồi kiểm chéo ở góc xen giữa |

## 1. Cách làm (cũ → mới)

| phần | cũ (vòng 1–2) | mới (vòng 3) | lý do |
|---|---|---|---|
| nhận ứng viên đích | nhận nếu tăng số ô đạt / giảm mức vượt ngưỡng | như cũ, NHƯNG chỉ trong các ứng viên qua cổng `cham::te_hon`: không chỉ số nào (V, r, lồi, lõm, cạnh max/min, lật, xuyên, nếp, giãn, bẹp) của ô nào trong tư thế tệ hơn lưới TẮT quá 5 % (sàn: V/r 0,001; mm 0,05; cạnh 0,005; số đếm: không được tăng quá 5 %, kể cả từ 0) — kể cả chỉ số không có ngưỡng P ở ô đó | đích "thổi thể tích" từng phá lồi/lật/nếp ở chỗ khác mà thước P không bắt |
| thổi thể tích | đều theo pháp tuyến × mặt nạ về V/V0 = 1 | thêm "bù" (`phong::trong_bu`): đỉnh đẩy ra theo (L − (r1 − r0)), L = lồi sẵn có (Bu) hoặc 0 (BuLom); đích V = ngưỡng V của ô + 0,005; sau MỌI kiểu thổi kẹp lồi (`phong::kep_loi`): không đỉnh nào xa tâm khớp hơn max(L, trước khi thổi) | chặn lồi mm khi thổi |
| nội suy khi áp | RBF Gauss thô (trọng số có thể > 1, âm, tổng > 1) | `Rbf::trong_so_ap`: hàm cơ sở của MỌI tâm (kể cả nghỉ) kẹp [0, 1], chuẩn hoá tổng = 1; xa mọi tâm hơn σ thì mờ dần exp(−((d−σ)/σ)²) | vai 120° cũ cộng hai hình "thổi" quá tay; khuỷu 130° bị hụt (tổng < 1). Tại mẫu vẫn một-nóng (áp lại tại mẫu 9e-5 mm) |
| kiểm chéo ngoài mẫu | không | `giua.rs` + `dich::kiem_giua`: tiền nhiệm của mỗi tư thế = tư thế cùng tập xương, cùng chiều, góc nhỏ hơn gần nhất (hoặc nghỉ); áp ở 1/3, 2/3 khoảng (slerp); điểm có ô tệ hơn tắt → thêm MẪU "giữ nguyên" (đích = tắt) ở đó; lặp ≤ 3 vòng; ≤ 8 hình/khớp | chọn không còn vòng tròn: đích được nhận phải đúng cả ở góc chưa chấm |
| tốc độ | đo lại mọi ô mỗi ứng viên | `Chuan::do_lai`: chỉ đo lại ô có đỉnh phụ thuộc bị đổi (kết quả y hệt) | 27 ứng viên, 17 mẫu + ~166 điểm kiểm: ≈ 128 s (thử đầu chưa tối ưu: 1 804 s) |

Cân nhắc đã thử trong vòng 3: mẫu xen giữa có tự chọn đích (sửa thêm cho đạt P) → dây chuyền không dừng (mỗi mẫu mới sinh hình
mới lại phải kiểm, vai 90–150 và nắm tay còn xấu sau 3 vòng) ⇒ bỏ, dùng mẫu "giữ nguyên". Bu với L > 0 mà không kẹp → vai 90 phải
lồi 0,50 → 0,79 mm ⇒ thêm kẹp. Biên V đích +0,02 → +0,005: không đổi số ô (28).

## 2. Bảng ngoài mẫu (thước người kiểm `kiem_da_4_ngoai_mau::ngoai_mau_tat_bat`, cùng ca)

| ca | ô | TẮT | BẬT cũ (vòng 2) | BẬT mới | ô tệ đi > 5 % cũ → mới |
|---|---|---|---|---|---|
| (mẫu) khuỷu 90 | 2 | 2 | 2 | 2 | 0 → 0 |
| (mẫu) vai 90 | 2 | 0 | 2 | 1 | 2 → 0 |
| (mẫu) gối 120 | 2 | 2 | 2 | 2 | 0 → 0 |
| khuỷu 100 | 2 | 2 | 2 | 2 | có → 0 |
| khuỷu 130 | 2 | 0 | 2 | 0 | 2 → 0 |
| vai 60 | 2 | 2 | 2 | 2 | 2 → 0 |
| vai 120 | 2 | 0 | 0 | 0 | 2 → 0 (cũ: lật 0→7, nếp 0→38, xuyên 0→4, lồi 4,1→9,9 mm) |
| gối 90 | 2 | 2 | 2 | 2 | 0 → 0 |
| cổ ngửa 20 | 2 | 2 | 2 | 2 | 2 → 0 |
| khuỷu 100 + vai 60 | 4 | 4 | 4 | 4 | có → 0 |
| ngồi xổm nửa + khuỷu 90 | 8 | 7 | 8 | 7 | có → 0 |
| **ngoài mẫu (24 ô)** | | **19** | **22** | **19** | **11 → 0** |
| **trong mẫu đối chứng (6 ô)** | | 4 | 6 | 5 | 2 → 0 |

Cổng riêng của tác giả `tests/ngoai_mau_cong.rs` (20 ca, 50 ô, thêm khuỷu 60/110/150, vai 75/135, gối 60, háng 45,
cổ ngửa 30, khuỷu 130 + vai 120; mọi chỉ số kể cả lõm, cạnh, r): **ô tệ đi > 5 % = 0**, ô đạt 32 → 35. Khẳng định = 0.

## 3. Bảng số tại mẫu (Antonia, cổng P, 67 ô)

| tư thế | tắt | bật vòng 2 | bật vòng 3 | ghi chú vòng 3 |
|---|---|---|---|---|
| khuỷu 45/70/90 | 6/6 | 6/6 | 6/6 | |
| khuỷu 120 | 0/2 | 2/2 | **2/2** | LBS + thổi (qua cổng không làm xấu) |
| khuỷu 140 | 0/2 | 2/2 | 0/2 | mọi ứng viên đủ V đều tăng giãn ×2 (2 → 4) hoặc bẹp/nếp |
| gối 120, cổ cúi/nghiêng/xoay, vặn thân, vặn cẳng tay | 13/13 | 13/13 | 13/13 | |
| háng 90, ngồi xổm | 4/8 | 4/8 | 4/8 | tiếp xúc da–da |
| vai 90 | 0/2 | 2/2 | 1/2 | DQS + bù lõm; tay phải: lồi 0,5 mm không cho tăng |
| vai 150 | 0/2 | 1/2 | 0/2 | giữ cạnh từng đạt thì làm lật/nếp tăng |
| cổ ngửa | 1/2 | 2/2 | **2/2** | LBS + bù lõm |
| nắm tay | 0/30 | 7/30 | 0/30 | các cách đạt V đều tăng cạnh max / lồi / lật |
| **tổng** | **24/67** | **39/67** | **28/67** | đánh đổi có chủ ý: "không làm xấu" ưu tiên hơn số ô |

| chỉ số | tắt | bật vòng 2 | bật vòng 3 |
|---|---|---|---|
| ô P / 67 | 24 | 39 | **28** |
| lệch trái/phải (mm, ngưỡng 0,05) | 2,8828 | 2,8828 | **2,8828 (= tắt)** |
| \|V thân − 1\| (ngưỡng 0,02) | 0,00463 | 0,00884 | **0,00463 (= tắt)** |
| số hình / khớp lái | — | 41 / 35 | 11 / 7 |
| hình mỗi khớp lớn nhất (≤ 8) | — | 2 | 2 |
| áp lại tại mẫu, lệch đích lớn nhất (≤ 0,1 mm) | — | 7,0e-5 mm | 9,0e-5 mm |
| thời gian dựng (chọn đích + kiểm chéo, release) | — | ≈ 101–127 s | ≈ 128–154 s |
| dáng cực trị 1 (cùng khung) | 18/67 | 37/67 | 23/67 (lệch T/P, V thân = tắt) |

## 4. Chấm tiêu chí

| tiêu chí | đo | chấm |
|---|---|---|
| DA-4.1 RBF nội suy đúng mẫu ≤ 1e-9 (`trong_so`) | 1,4e-15 | ĐẠT |
| DA-4.1 kích không đổi khi chỉ vặn | 1,06e-7 rad | ĐẠT |
| DA-4.2 áp lại tại mẫu lệch đích ≤ 0,1 mm | 9,0e-5 mm | ĐẠT |
| DA-4.2 ≤ 8 hình/khớp | 2 | ĐẠT |
| DA-4.2 (mới) không ô nào tệ hơn tắt > 5 % ở chỉ số nào, cả ngoài mẫu | 0/24 (thước người kiểm), 0/50 (cổng tác giả), 0 điểm xen giữa còn xấu | ĐẠT |
| DA-4.2 tư thế mẫu đạt cổng P | 28/67 (tắt 24) | KHÔNG ĐẠT |
| số ô đạt ngoài mẫu ≥ 22/24 | 19/24 (= tắt) | KHÔNG ĐẠT |

Người kiểm độc lập (vòng 2, 2026-12-12) xác nhận số: CoR thuần 17/67; ngoài mẫu 19 → 19/24; P tại mẫu 24 → 28/67; 0 ô tệ đi (trong và ngoài mẫu).

## 5. Tồn

1. Khuỷu 140, vai 90 phải, vai 150, nắm tay: chưa có ứng viên vừa đủ V vừa không tăng giãn/cạnh/lồi/lật. Hướng: thổi có
   ràng buộc diện tích (bù thể tích bằng dời dọc trục thay vì pháp tuyến), ARAP đầy đủ, xương sửa đốt ngón (DA-2.10).
2. Háng 90°, ngồi xổm: tiếp xúc da–da — cần va chạm làm nguồn đích.
3. Lệch trái/phải 2,88 mm là của lưới nền (tắt cũng vậy).
4. Khuỷu 130° ngoài mẫu: V 0,890 → 0,931 (chưa tới 0,95) vì mẫu khuỷu 140 không có hình.

## 6. Tái lập

Trong `xuong/`:
```
cargo test -p xuong-hinh-sua --release                                                                            # nhẹ
cargo test -p xuong-hinh-sua --release --test antonia -- --ignored --nocapture --test-threads=1                   # tại mẫu ≈ 2,5 phút
cargo test -p xuong-hinh-sua --release --test ngoai_mau_cong -- --ignored --nocapture --test-threads=1            # cổng ngoài mẫu ≈ 2 phút
cargo test -p xuong-hinh-sua --release --test kiem_da_4_ngoai_mau -- --ignored --nocapture --test-threads=1       # thước người kiểm ≈ 7 phút
```
Đặt `XUONG_HS_GIO=1` để in thời gian dựng từng tư thế.

## 7. Đích có va chạm — nguồn "vc" (đợt 12, cách A của mục 6i `da.md`) — KHÔNG ĐẠT

Đã cài và đo; **không ô nào đổi**: ứng viên vc ở háng 90 bị cổng "không làm xấu" bác, ngồi xổm thì bộ giải không gỡ được.

| phần | cách làm |
|---|---|
| cờ | `CauHinhDich::va_cham: Option<CauHinhVaCham>`; `None` (mặc định) = TẮT ⇒ không gọi `giai_va_cham`, trùng từng bit (antonia cờ tắt: 24 → 28/67 như cũ). Bật: `CauHinhDich { va_cham: Some(CauHinhVaCham::default()), ..Default::default() }` |
| nối | `thu::mot_tu_the`: giải trên lưới tắt (LBS + phụ), mặt nạ = max mặt nạ mềm mọi ô của tư thế ⇒ nguồn "vc" × {thô, mượt} × 4 kiểu thổi; vẫn qua `cham::te_hon`, đối xứng hoá, `kiem_giua`; không nới luật nào. Không đỉnh nào dời ⇒ không thêm nguồn |
| phát hiện (`va_cham/tim.rs`) | tam giác có ≥ 1 đỉnh trong hộp bao (nới 0,05·cỡ) của đỉnh mặt nạ; BVH `xuong_do_da::bvh`; cặp cắt nhau (`xuyen::hai_tam_cat`), ≥ 1 đỉnh động, "khác mảng" = lúc nghỉ mọi cặp đỉnh cách > `xa_nghi`·cỡ (0,03) |
| phía đúng σ | lưới là khối kín (thể tích kín > 1 % hộp bao) → luôn phía trước; tấm mở → n·n < 0 thì phía trước, không thì phía lúc nghỉ. (Bản đầu dùng luật phía lúc nghỉ cả cho khối kín ⇒ 5 hạt σ = −1 loang ra 1 703 đỉnh, phân kỳ.) |
| điểm gần (`va_cham/gan.rs`) | BVH, bán kính 0,25·cỡ; tam giác chỉ là "mảng kia" nếu \|p − q\| < 0,5·khoảng cách nghỉ (loại mặt bên kia của chính khối đó) |
| đỉnh lọt + chiếu (`va_cham/chieu.rs`) | loang BFS qua cạnh không cắt, chỉ nhận đỉnh còn sai phía; hạt chỉ còn cạnh-xuyên-cạnh thì chiếu lên mặt phẳng tam giác nó xuyên. Jacobi, khe 3 mm·cỡ, `chia` = 1 (chỉ đỉnh lọt dời nếu nó động) |
| điều hoà | giữ cạnh 4 lần (λ 0,5) về độ dài cạnh của lưới vào, trên đỉnh dời + 2 vòng kề; bù thể tích có nhưng mặc định tắt (làm tăng cặp) |
| lặp | ≤ 8 vòng; trả bản ÍT CẶP NHẤT; dừng sớm khi số cặp > 2 × bản tốt nhất (phân kỳ) |

**Số đo** (`tests/va_cham_cong.rs`, Antonia + phụ mặc định, không ngón, cổng P, k = 6):

| | hình sửa tắt cờ | bật cờ vc |
|---|---|---|
| ô P / 67 (LBS thuần 24) | 28 | 28 |
| háng 90 đùi T | trượt lat 47, xuyên 89, bẹp 96 | như tắt |
| háng 90 đùi P | trượt lat 49, xuyên 80, bẹp 100 | như tắt |
| ngồi xổm đùi T | trượt lat 103, xuyên 233, bẹp 130 | như tắt |
| ngồi xổm đùi P | trượt lat 107, xuyên 237, bẹp 134 | như tắt |
| ô tệ đi > 5 % trong mẫu (so LBS + phụ) | 0 | 0 |
| ngoài mẫu (bộ `ngoai_mau_cong`, sàn 0,1 mm): ô tệ đi / đạt | — | 0 / 35 trên 50 (tắt LBS 32) |
| lệch T/P (mm), \|V thân − 1\| | 2,883; 0,00463 | 2,883; 0,00463 |
| số hình, hình/khớp max | 11, 2 | 11, 2 |
| giây dựng | 119,0 | 135,4 (**+16,4 s**) |

**Vì sao không đạt** (`tests/va_cham_chan.rs`, đo thẳng lưới vc bằng thước ô):
- Háng 90: bộ giải gỡ cặp "khác mảng" 80 → 10 (dời tối đa 10,4 mm), nhưng **xuyên của thước tăng** (đùi T 89 → 186, P 80 → 125), cùng lật 47 → 69, nếp 43 → 118, lồi 0 → 4,6 mm ⇒ cổng bác (đúng luật). Lý do: xuyên mà thước đếm phần lớn là **nếp gấp ở háng** (hai mặt cách nhau < 3 cm lúc nghỉ), luật "khác mảng" không xét; đẩy phần đùi lọt bụng ra lại tạo nếp/lật mới ở mép vùng đẩy. Hạ `xa_nghi` xuống 0,01 hay 0,005 thì bộ giải phân kỳ ngay vòng 1 ⇒ trả lưới không đổi.
- Ngồi xổm: xuyên sâu (697 cặp); mọi biến thể (chia 0,5/1, khe 0,5–5 mm, giữ cạnh 0–8 lần, bù thể tích) đều làm số cặp TĂNG sau vòng 1 ⇒ trả lưới không đổi. Phù hợp rủi ro (1) và (4) của mục 6i: bẹp/lật do LBS sụp + xuyên sâu cần ICM hoặc implicit skinning.
- Tiêu chí: 4 ô đạt P — KHÔNG ĐẠT (0/4); 0 ô tệ đi trong và ngoài mẫu — ĐẠT; lệch T/P, V thân không tăng — ĐẠT; ≤ 8 hình/khớp — ĐẠT; dựng thêm ≤ 30 s — ĐẠT (16,4 s).

Chạy lại: `cargo test -p xuong-hinh-sua --release --test va_cham_cong -- --ignored --nocapture --test-threads=1` (≈ 6 phút);
chẩn đoán nhanh: `cargo test -p xuong-hinh-sua --release --test va_cham_chan -- --ignored --nocapture` (≈ 10 s, `XUONG_VC_CHAN=1` in từng vòng).

## 8. Uốn góc giữ bán kính — nguồn "nep" (đợt 13, 4 ô da chạm da) — KHÔNG ĐẠT (háng 90 đạt ô, nhưng hỏng V thân + ngoài mẫu)

**Chẩn đoán** (`tests/nep_chan.rs`, Antonia + phụ, k = 6; "chỗ" theo phần góc gập f mà da đỉnh theo, gồm cả xương phụ `thigh.*_khop*`):

| | háng 90 T / P | ngồi xổm T / P |
|---|---|---|
| lật ở dải chuyển tiếp phía trong (nếp bẹn) | 47/47, 49/49 | 103/103, 107/107 |
| bẹp ở nếp bẹn (còn lại: mông) | 95/96, 97/100 | 112/130, 114/134 |
| cặp xuyên nếp bẹn–nếp bẹn / bụng–đùi trước / mông–đùi | 85, 78 / 0 / 2 | 96, 93 / 47, 51 / 30, 31 |
| cặp xuyên theo khoảng nghỉ < 3 cm / 3–10 / ≥ 10 cm | 49 / 40 / 0 | 53 / 86 / 94 |
| LBS → DQS → CoR (lật/xuyên/bẹp) | 47/89/96 → 45/79/100 → 47/86/100 | 103/233/130 → 92/255/118 → 109/232/127 |
| capsule lõi xương (bán kính = phân vị 25 %) chồng thêm | đùi–thân +3 mm | đùi–thân +17 mm, đùi–cẳng (gối 140°) 0 → 30 mm |
| chồng bắt buộc hai phần cứng (đỉnh / tam giác đếm / thể tích) | 191 / 530 / 2,2 % V0 | 307 / 828 / 5,0 % V0 |

Kết luận: KHÔNG do LBS sụp (DQS/CoR như LBS) và không do dải trọng số hẹp (chuyển tiếp trước rộng −9…+17 cm dọc đùi); là
**hình học gập**: phần theo đùi quay θ đè lên phần thân ở bán kính nhỏ. Lõi xương háng 90 gần như không chồng; ngồi xổm
lõi chồng thật (đùi–bụng 6,5 mm, đùi–cẳng 30 mm — cái sau nằm ngoài R = 22 cm của ô đùi).

**Cận dưới.** Luật "không làm xấu" ở ô đùi buộc r1 − r0 ∈ [−lõm LBS, +0,05 mm] trong R mỏm 16 cm (LBS lồi = 0) ⇒ đích
phải GIỮ BÁN KÍNH tới tâm khớp; không xuyên ⇒ ánh xạ góc quanh trục gập đơn điệu; mặt trong rộng π phải hấp thụ θ;
phần nén ≥ 1/2 hấp thụ tối đa nửa bề rộng ⇒ cần dải ω = 2θ − π nén < 1/2. Háng 90: ω = 0 (không buộc bẹp). Ngồi xổm:
ω = 60° ⇒ **≥ ~101–102 tam giác bẹp** (ước lượng, trượt cửa sổ trên tam giác mặt trong) > ngưỡng P 60 ⇒ ngồi xổm KHÔNG đạt
được bằng da dưới luật hiện hành (chỉ đạt nếu cho phồng ra — luật lồi cấm). Thêm: gỡ chồng làm mất thể tích toàn thân
(háng 90: V thân 1,0007 → 0,975 khi uốn đủ 0,75) — không bù được khi cấm lồi, mà ngưỡng V thân P = 2 %.

**Cách làm** (`src/nep.rs`, `src/nep/{khop,uon}.rs`, cờ `CauHinhDich::nep`, mặc định `None` = trùng từng bit — đường tắt
không đổi lệnh nào: không nguồn mới, `rieng` rỗng): trục a, góc θ = xoay xương vùng so với cha; toạ độ trụ (x, r, ψ) lúc
nghỉ; mặt trong ψ ∈ (0, π) quay θ·g(ψ), g tuyến tính 1 → 0 trên dải W = min(π, 2θ) quanh π/2 (song ánh ⇒ không tự xuyên);
chỉ khi có ô chồng (r_c = r lớn nhất của ô (x, r) chồng), tắt dần tới 1,5·r_c, × sin ψ, cùng bên (luật bên của thước);
trộn với LBS theo hướng, bán kính = LBS + k_r·λ·(đích − LBS) với k_r ∈ [−1, 1] chia đôi để V vùng = V LBS (không vượt nghỉ,
không sâu hơn lõm LBS). Mỗi mức độ mạnh {1; 0,75; 0,5} là một nguồn "nepNN" (× mượt, không thổi), chép trên mặt nạ uốn riêng
của khớp ô, rồi qua `cham::te_hon`, đối xứng hoá, `kiem_giua` như mọi nguồn.

**Số đo** (`tests/nep_cong.rs`, cổng P; số LBS/tắt = như mục 7):

| ô | LBS = tắt | bật nep |
|---|---|---|
| háng 90 đùi T | V 0,9984 lật 47 xuyên 89 bẹp 96 nếp 43 giãn 96 cạnh 0,18/5,51 lõm −5,35 — TRƯỢT | V 1,0017 r 1,047 lật 0 xuyên 0 bẹp 45 nếp 2 giãn 97 cạnh 0,33/4,99 lồi 0 lõm −5,35 — **ĐẠT** (`nep75`) |
| háng 90 đùi P | V 0,9980 lật 49 xuyên 80 bẹp 100 nếp 40 giãn 99 — TRƯỢT | V 1,0013 lật 0 xuyên 0 bẹp 45 nếp 4 giãn 98 — **ĐẠT** (`nep75`) |
| ngồi xổm đùi T / P | lật 103/107 xuyên 233/237 bẹp 130/134 — TRƯỢT | không đổi (mọi mức bị cổng bác: bẹp ≥ 125; cận dưới ~101) |
| ô P / 67 | tắt 28 (LBS 24) | **30** |
| ô tệ đi > 5 % trong mẫu (so LBS / so tắt) | — | 0 / 0 |
| **\|V thân − 1\|** (ngưỡng P 0,02) | 0,00463 | **0,0252 — TRƯỢT toàn cục** |
| ngoài mẫu (`ngoai_mau_cong`, 50 ô): đạt / **tệ đi** | tắt 35 | 36 / **3** (ngồi xổm nửa: đùi cạnh min 0,19 → 0,12; bàn chân T/P V, r 1,000 → 0,984) |
| lệch T/P (mm), hình, hình/khớp max | 2,883; 11; 2 | 2,883; 13; 2 |
| giây dựng | 106,8 | 146,3 (+39,5; lượt đầu có thổi: +138,5 và V thân như nhau) |

**Kết luận.** Háng 90 về mặt ô ĐẠT (2/4 ô), nhưng phải trả bằng mất ~2,5 % thể tích toàn thân (vượt ngưỡng chung) và 3 ô
ngoài mẫu tệ đi ⇒ KHÔNG bật. Ngồi xổm không đạt bằng da (cận dưới bẹp ~101 > 60 khi giữ bán kính). Muốn đi tiếp phải người
dùng quyết một trong: cho phép phồng ra ở nếp gập (nới luật lồi của "không làm xấu" ở ô gập sâu — đổi cách chọn, không phải
cổng), hoặc đổi tư thế ngồi xổm; nếu giữ luật thì hai việc kỹ thuật còn lại: k_r tách hai phía (đùi khớp V vùng, thân khớp
V thân) và tìm vì sao bàn chân ngoài mẫu đổi (hình đùi háng 90 không chạm đỉnh bàn chân — nghi do mẫu xen giữa của `kiem_giua`).

Chạy lại: `cargo test -p xuong-hinh-sua --release --test nep_chan -- --ignored --nocapture` (≈ 2 s, chẩn đoán + cận dưới);
`cargo test -p xuong-hinh-sua --release --test nep_cong -- --ignored --nocapture --test-threads=1` (≈ 9 phút; `ngoai_mau_nep`
hiện TRƯỢT assert 3 ≠ 0 — đúng với kết luận).

### 8b. Vòng 2 (cổng mới: phụ #18+#16, tư thế nắm tay mới; P LBS 32, tắt 33/67) — VẪN KHÔNG BẬT

Sửa: (a) chỉ uốn da LIÊN THÔNG qua cạnh với họ xương khớp (`nep/lien.rs`) — trước đó 182 đỉnh cẳng tay buông cạnh hông bị uốn
theo háng (dời 9,5 mm ở "ngồi xổm nửa + khuỷu 90"; ép hình háng 90 vào mẫu để đo: sau sửa 0 đỉnh cẳng tay đổi); (b) hai hệ số
bán kính (`nep/the_tich.rs`): phía con khớp V ô, phía thân khớp V toàn thân, V ô ưu tiên; (c) ứng viên nep bị bác nếu |V thân − 1|
vượt ngưỡng chung của cổng (chỉ nguồn nep; cờ tắt không đổi lệnh nào). Bàn chân ngoài mẫu (lượt 1): KHÔNG tái hiện được với
code vòng 2 (ép hình háng 90: ô bàn chân 0 đỉnh đổi) — không tìm được nguyên nhân bằng số.

| ô | tắt | bật |
|---|---|---|
| háng 90 đùi T | V 1,0009 lật 47 xuyên 91 bẹp 97 nếp 43 giãn 96 cạnh 0,18/5,50 lõm −5,11 TRƯỢT | V 1,0009 r 1,043 lật 0 xuyên 0 bẹp 56 nếp 2 giãn 91 cạnh 0,31/4,96 lõm −5,11 ĐẠT |
| háng 90 đùi P | V 1,0005 lật 49 xuyên 83 bẹp 102 nếp 42 giãn 98 TRƯỢT | V 1,0005 lật 0 xuyên 0 bẹp 50 nếp 3 giãn 92 ĐẠT |
| ngồi xổm đùi T/P | lật 105/108 xuyên 227/231 bẹp 129/134 TRƯỢT | không đổi (nep50 bị chặn vì V thân 3,9 %) |
| P/67; \|V thân−1\|; ô tệ trong mẫu | 33; 0,0096; — | 35; 0,0175; 0 |
| ngoài mẫu 50 ô: đạt / tệ đi | 41 / — | 42 / 1 (ngồi xổm nửa, đùi: cạnh min 0,19 → 0,12; V, lật, xuyên, bẹp đều tốt hơn) |
| kiểm chéo còn xấu sau 3 vòng | — | hang_90..hang_90@0,67; ngoi_xom..@0,33/0,67 |
| dựng | 95,3 s | 149,1 s (+53,8) |

Thử phồng (chỉ in, `XUONG_NEP_PHONG_MM`, ngồi xổm mức 0,6 / 0,75): 2 mm bẹp 122/123 · 141/143; 4 mm 120/122 · 139/144; 6 mm 115/119 ·
137/143; xuyên 0, lật ≤ 4; vẫn TRƯỢT bẹp (> 60) ⇒ phồng ≤ 6 mm không cứu ngồi xổm.

### 8c. Vòng 3 (chỉ háng 90°) — KHÔNG ĐẠT, cờ vẫn TẮT

- Góc xen giữa: thử "mẫu xen giữa chọn đích lại tại chính góc đó" (khi cờ nep bật) — KHÔNG sạch: `kiem_giua` vẫn xấu ở
  hang_90@0,67, ngoi_xom@0,33/0,67, nam_tay@0,33; số hình 5 → 35, dựng +390 s; ngoài mẫu vẫn 1 ô tệ (ngồi xổm nửa, đùi cạnh min
  0,19 → 0,12). ĐÃ GỠ, giữ mẫu "giữ nguyên" như cũ.
- Cổng N (nền v6, cùng lần chạy): ô N 67 → 67, ô đạt → trượt 0; toàn cục N trượt `the_tich_than` CẢ KHI TẮT (0,0105 > ngưỡng 0,00487),
  bật 0,0175. Chặn ứng viên nep theo ngưỡng N của V thân (`cap_v_than = N`): không ứng viên nep nào qua ⇒ P 33 (= tắt), 2 ô háng
  90° trượt lại. Chặn theo ngưỡng P (0,02): P 35, 2 ô háng đạt.
- `thu.rs` 218 dòng (phần nep tách sang `src/nep/chon.rs`).
- Ngồi xổm: giữ kết luận cận dưới (bẹp ≥ ~101 > 60 khi giữ bán kính; phồng ≤ 6 mm không cứu).

## 9. Da kẽ cái–trỏ khi nắm tay — nguồn "kẽ" (đợt 14, DA-5.2) — KHÔNG ĐẠT, cờ TẮT

Nền đo: Antonia + phụ mặc định + `CauHinhNgon::GOC_GON`, LBS, cổng mặc định (k = 6, nền N v6), bảng ngưỡng 2026-12-12.

**Chẩn đoán** (`tests/ke_cd.rs`): lồi 12,69 mm của ô gốc trỏ T/P là da kẽ cái–trỏ (bàn 0,31 + xương sửa đốt 2 cái 0,51), r0 21,7 mm
tới gốc trỏ. Khoảng cách đầu đốt 2 cái ↔ đầu đốt 1 trỏ: **36,7 → 63,2 mm (+26,5)** khi nắm. Lật ô gốc trỏ/giữa: T 6 = 4 tam giác kẽ
nhẫn–út + 2 ở gốc trỏ; P 10 = 8 tam giác kẽ nhẫn–út/xương sửa gốc + 2 ở gốc trỏ ⇒ phần lớn lật KHÔNG do ngón cái.

**Luật** (`src/ke.rs`, `src/ke/vung.rs`; cấu trúc, không tên): chuỗi lệch = đốt 1 lệch ≥ 0,3 rad với đốt 1 kề (`ma_chuoi`/`goc_ke`
của `xuong_phu`), chuỗi kề = đốt 1 cùng bàn gần nhất. Da có trọng số trên chuỗi lệch VÀ ngoài nó trượt về bán kính lúc nghỉ quanh
tâm gốc chuỗi kề (chỉ khi xa hơn r0; dọc tia), độ mạnh f = dốc(r0 / dài đốt 1 kề; 0,6 → 1,0) · min(1, w/τ) · min(1, (1−w)/τ), τ 0,1;
kích λ = smoothstep theo góc tương đối lớn nhất (đốt 1 lệch so với bàn và với đốt 1 kề), đủ ở 0,35 rad, 0 dưới 1e-3 rad. Bọc
`GanDa` (`GanKe`, `boc(trong, Option<CauHinhKe>, nv)`); `None` = trả nguyên bộ gắn ⇒ trùng từng bit (`tests/ke.rs`: 17 tư thế, nghỉ
= 0, tư thế không quay ngón = 0, đối xứng T/P lệch 4,6e-6 m). Móc vào crate: 1 dòng `pub mod ke;` ở `lib.rs`; không đụng `dich`/`thu`/`nep`.

**Đã thử** (ô nắm tay, `KE_THU`): Laplace giữ chi tiết có giữ biên — lồi trỏ 12,7 → 17,2 (tệ hơn: giữ toạ độ vi phân đẩy kẽ ra lại);
lọc đỉnh bằng ngưỡng trọng số cứng — cạnh max 4,0 → 10,5; kéo về vị trí theo bàn cứng thay vì dọc tia — lật 34, lồi cái 33 mm;
giữ da quanh khớp đốt 2 cái (`giu_hai`) — lồi trỏ chỉ còn 10,7 mà vẫn tệ |V−1| cái 2 +12 %, cạnh max +8 %.

**Số đo** (`tests/ke_cong.rs`, cùng lần chạy, mặc định `CauHinhKe`):

| | TẮT | BẬT |
|---|---|---|
| ô gốc trỏ T / P | lồi 12,69 / 12,69 · lật 6 / 10 | lồi **1,98 / 1,98** · lật **13 / 17** |
| ô gốc giữa T / P | lật 6 / 10 · V 0,834 / 0,832 | lật 13 / 17 · V 0,802 / 0,800 |
| ô cái 2 T / P | V 1,49 · lồi 8,42 | V 1,83 · lồi 26,0 |
| P /67 · nắm /30 · N /67 | 48 · 18 · 37 | 48 · 18 · 37 (gốc trỏ còn trượt lật) |
| đạt→trượt P / N (nắm mới) | — | 0 / 0 |
| (ô, chỉ số) tệ > 5 % (nắm mới, P) | — | **66** (gian2, bẹp, cạnh max, lật 12 ô gốc; V/lồi cái 2) |
| nắm CŨ: P · nắm · N | 50 · 20 · 38 | 50 · 20 · 37 — **N: thumb.02.L đạt→trượt** (bẹp); tệ > 5 %: 13 |
| ngoài mẫu (30 ô): đạt · tệ > 5 % | 0,33: 28 · 0,67: 24 · cái riêng: 22 · 4 ngón: 22 | 26 · 22 · 26 · 22; tệ 32 · 44 · 54 · 1 (đạt→trượt: cái 2 ở 0,33; giữa ở 0,67) |
| lệch T/P · \|V thân − 1\| | 2,609 · 0,01047 | như tắt |
| thời gian | | gắn thêm ≈ 0,1 ms/tư thế |

**Vì sao không đạt (cận dưới hình học).** Ô gốc trỏ xét lồi ở đỉnh có r0 < 21,9 mm tới gốc trỏ (+2 mm được phép); ô cái 2 xét đỉnh
r0 < 11,5 mm tới đầu đốt 2 cái (lồi hiện 8,42, "không tệ > 5 %" cho ≤ 8,84). Hai tâm cách 36,7 mm ⇒ dọc đường nối chỉ còn dải ~3,3 mm
da nằm ngoài cả hai vùng; khi tâm cách 63,2 mm, bất đẳng thức tam giác buộc dải đó dài ≥ 26,5 + 3,3 − 2 − 8,8 ≈ 19 mm, tức giãn ≈ ×5,8
(> ngưỡng giãn 2) ⇒ muốn lồi trỏ ≤ 2 mm thì gian2/cạnh max/bẹp ở ô gốc và V/lồi ô cái 2 BẮT BUỘC tệ đi — đúng như số đo; nới
dần (giữ khớp cái 2) thì lồi trỏ chưa xuống đã có chỉ số tệ > 5 %. Lật gốc trỏ/giữa ≤ 4: không với tới bằng luật chỉ của chuỗi
lệch — 4 (T) / 8 (P) tam giác lật nằm ở kẽ nhẫn–út, không dính ngón cái (`GOC_KE2` mới gỡ được chúng). Muốn đi tiếp phải điều phối
quyết: (a) vùng đo lồi ô gốc ngón dài loại da kẽ của chuỗi lệch (việc của cổng), hoặc (b) giảm dạng CMC của tư thế nắm tay
(khoảng cách hai tâm tăng ít hơn), hoặc (c) nhận đánh đổi (gian2/cạnh max kẽ tăng). Cờ giữ TẮT, không crate nào gọi.

Chạy lại (trong `xuong/`): `cargo test -p xuong-hinh-sua --release --test ke` (thường, < 1 s);
`cargo test -p xuong-hinh-sua --release --test ke_cong -- --ignored --nocapture --test-threads=1` (≈ 11 s; `KE_CH="τ,góc đủ,t0,t1[,g0,g1]"`);
chẩn đoán `--test ke_cd -- --ignored --nocapture` (`KE_THU="τ,góc,t0,t1[,g0,g1];…"`).

### 8d. Vòng 4 (đợt 14, chỉ háng 90°) — ĐẠT ĐÍCH Ô + V THÂN; cờ vẫn mặc định TẮT (bật là việc người dùng quyết)

**Vì sao V thân lệch** (`tests/nep_v_than.rs`, ≈ 1 s):
- KHÔNG phải do LBS đếm đôi phần chồng: thể tích theo số cuộn dọc cột 2 mm cho LBS háng 90 V hợp 1,0007, phần chồng 0,00002 V0.
- Phân rã ΔV (mức 0,75, vòng 3): −0,0125 V0 mỗi bên đều ở **thân, phía trước, mặt trong** (bụng dưới); đùi + mông chỉ +0,001.
  Đỉnh bụng trượt theo góc trên mặt cầu quanh tâm khớp (giữ bán kính), mà mặt bụng không phải mặt cầu ⇒ lún vào
  (pháp tuyến trung bình −31 mm, sâu nhất −47 mm, dời tới 68 mm ở r0 12–16 cm). Hệ số bán kính k không cứu được
  (k = −1/0/+1 cho V thân 0,975/0,976/0,977); luật "không lồi" cấm trượt dọc mặt (r1 > r0).
- Mất V gần tỉ lệ với vùng uốn: r_c 0,150 m → thu về 0,65·r_c ⇒ V thân 0,9957, ô vẫn đạt (lat 0, xuyên 0, bẹp 54/56).

**Sửa** (`src/nep.rs`, `src/nep/chon.rs`): `CauHinhNep::giu_v_than = Some(0.9)` — uốn đủ mà |V thân − 1| vượt
max(0,9 × ngưỡng chung cấp `cap_v_than`, |V thân − 1| của lưới vào) thì chia đôi (6 lần) bội h ∈ (0, 1) của r_c, lấy
vùng uốn lớn nhất còn trong ngưỡng. `cap_v_than` mặc định đổi P → N. Chặn sau ở `chon` thành "không vượt
max(ngưỡng, V thân của lưới tắt)". Góc xen giữa: KHÔNG cần thêm code — vùng uốn hẹp hơn làm `kiem_giua` sạch sau
các mẫu "giữ nguyên" sẵn có (hang_90@0,33, @0,67; ngoi_xom@0,33).

**Số đo** (`nep_cong`, một lượt, tắt/bật cùng lần chạy):

| | tắt | bật |
|---|---|---|
| háng 90 đùi T | lật 47 xuyên 91 bẹp 97 nếp 43 giãn 96 cạnh 0,18/5,50 V 1,0009 TRƯỢT | lật 0 xuyên 0 bẹp 54 nếp 5 giãn 98 cạnh 0,31/4,99 V 1,0009 lồi 0 lõm −5,11 **ĐẠT** (`nep75`) |
| háng 90 đùi P | lật 49 xuyên 83 bẹp 102 nếp 42 giãn 98 TRƯỢT | lật 0 xuyên 0 bẹp 55 nếp 6 giãn 96 cạnh 0,33/4,99 **ĐẠT** |
| P /67 (LBS 32) | 33 | **35** |
| N /67, ô đạt → trượt, toàn cục N | 67, —, đạt | **67, 0, đạt** (max \|V thân − 1\| 0,01047 = `vai_150`, có nền riêng) |
| \|V thân − 1\| háng 90 (ngưỡng N 0,004866) | 0,00069 | **0,00426** |
| 16 tư thế còn lại | như nhau từng số (`nep_giua`: goi_120 0,00148 · vai_90 0,00136 · vai_150 0,01047 · cổ 0,0013/0,0020/0,0006/0,0004 · ngoi_xom 0,0026 · vặn thân 0,0042 · khuỷu ≤ 0,00003 · nắm tay 0,0006) |
| ô tệ đi > 5 % trong mẫu (so LBS / so tắt) | — | 0 / 0 |
| ngoài mẫu 50 ô: đạt / tệ đi (so LBS, so tắt) | 41 | 41 / 0, 0 |
| `kiem_giua` còn xấu | [] | [] |
| số hình (max/khớp), lệch T/P | 3 (1), 2,609 mm | 5 (1), 2,609 mm |
| giây dựng | 94,4 | 188,5 (**+94,1** — vượt ngân sách ~60 s) |

Còn lại: (1) thời gian +94 s (chia đôi vùng uốn × 3 mức × tư thế có chồng, và 3 mẫu xen giữa thêm); (2) mức `nep100`
bị cổng bác (giãn 159) — có thể bỏ khỏi `cac_muc` để bớt thời gian, chưa làm; (3) góc NGOÀI lưới kiểm (đo thêm f = 0,8):
hang_90@0,8 đùi P "nếp" và ngoi_xom@0,8 đùi P "cạnh min" tệ > 5 % so LBS — `kiem_giua` chỉ thử 1/3, 2/3 nên không thấy;
(4) bụng dưới vẫn lún tới ~36 mm theo pháp tuyến ở háng 90 (thước ô không đo, nên cần người xem hình trước khi bật cờ);
(5) ngồi xổm: không đổi (để hướng xương phụ). Chạy lại: `--test nep_v_than` (≈ 1 s), `--test nep_giua` (≈ 5 phút),
`--test nep_cong -- --ignored --nocapture --test-threads=1` (≈ 12 phút).

### 8e. Vòng 5 (đợt 14, bụng dưới) — KHÔNG ĐẠT mục bụng; cờ GIỮ TẮT, dừng hướng này

Đích: lún theo pháp tuyến LBS ở da phía thân (theo < 1/2 góc gập háng, trong R vùng đùi) ≤ 5 mm VÀ 2 ô háng 90 vẫn đạt.
Thử 4 cách dời đỉnh phía thân (`CauHinhNep::phia_than`, `src/nep/uon.rs`; đo `tests/nep_v_than.rs::quet_hang_90`,
cột cuối `XUONG_NEP_QUET` = 0/1/2/3), mức 0,75, giữ V thân 0,9:

| cách | lún max | ô đùi T (P tương tự) | cổng "không làm xấu" |
|---|---|---|---|
| `Cau` (vòng 4, mặc định) | 35,1 mm (492 đỉnh > 5 mm) | lật 0 xuyên 0 bẹp 54 — ĐẠT | qua |
| `Bo` — không dời da thân, chỉ uốn da đùi + nếp | 0 | lật 58 xuyên 144 bẹp 80 nếp 57 — TRƯỢT, tệ hơn LBS (47/91) | bác |
| `TiepTuyen` — lên mặt phẳng tiếp xúc nghỉ, cùng bán kính | 18,5 mm | lật 148 giãn 421 cạnh 0,07/11,4 lồi 12 mm | bác |
| `KepLun(5 mm)` — như `Cau` rồi đẩy ra theo pháp tuyến | 5,0 mm | lật 105 xuyên 108 giãn 373 lồi 18,5 mm | bác |

Vì sao: phải nén góc mặt trong (θ = 90° trên dải π) nên da thân buộc dời lên theo góc quanh khớp. Luật lồi/lõm của
thước đo bán kính từng đỉnh tới tâm khớp: trượt dọc mặt bụng lên trên thì r tăng (lồi bị cấm); giữ r thì lún vào
(mặt bụng không phải mặt cầu). Không dời da thân thì lật/xuyên ở nếp còn tệ hơn LBS. Không có cách nào trong 4 cách
vừa ≤ 5 mm lún vừa qua cổng ⇒ muốn đi tiếp cần NỚI LUẬT (cho lồi theo pháp tuyến hoặc đo lồi theo mặt, không theo
bán kính) — việc của người dùng.

Số cho đề xuất ngưỡng (`tests/nep_giua.rs`, da phía thân, 1 640 đỉnh, tắt → bật cùng lần chạy):

| tư thế | tắt: lún max / p99 / > 5 mm / lồi max | bật (`Cau`): lún max / p99 / > 5 mm / lồi max |
|---|---|---|
| hang_90 | 0 / 0 / 0 / 0 | 35,1 mm / 32,3 mm / 492 / 21,6 mm |
| ngoi_xom | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 (nep không được chọn ở ngồi xổm) |

Cùng lượt: dựng tắt 94,7 s, bật 179,6 s (+85 s); |V thân − 1| hang_90 0,00069 → 0,00395; `kiem_giua` sạch; thử thêm
góc 0,8: chỉ ngoi_xom@0,8 đùi P "cạnh min" 0,21 → 0,13 tệ hơn LBS. Mục 2 (thêm 0,8 và 1,0 vào `kiem_giua`) và mục 3
(bỏ `nep100`) KHÔNG làm vì đã dừng hướng này theo quyết định điều phối. Mặc định `phia_than = Cau` (trùng vòng 4).
