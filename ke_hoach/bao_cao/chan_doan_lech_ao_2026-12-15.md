# Chẩn đoán áo lệch thân sau `mac_nghi` (2026-12-15)

Lượt này chỉ đọc code và đo. Không sửa `src/`, không sửa `Cargo.toml`, không sửa test cũ.

- Phép đo: `xuong/crates/xuong-vai/tests/chan_doan_lech_ao.rs` (176 dòng, `#[ignore = "chẩn đoán lệch áo–thân"]`, không có `assert` ngưỡng).
- Số liệu: `xuong/_thu/vai/lech_ao/manh.csv` (từng mảnh × từng giai đoạn) và `bo.csv` (tỉ lệ co, độ dời cứng, góc tay, thời gian). Log: `xuong/_thu/vai/lech_ao_chay.log`.
- Chạy lại: `bash /d/single-person-v4/xuong/_thu/vai/cargo_2khe.sh test --offline -p xuong-vai --release --test chan_doan_lech_ao -- --ignored --nocapture` (khoảng 70 s).
- Giai đoạn `mac` của phép đo cho ra **đúng** số của miền Xem (váy 138,6/330,3; đồ chiến 29,3/83,6; công sở 38,5/168,8 mm). Vậy phép đo tái hiện đúng đường app đang chạy.

## 1. Gốc lỗi (có số chứng minh)

1. **Áo bị phân loại TRƯỚC khi căn, nên càng lệch càng không được kéo về.** `mac_nghi` gọi `phan_loai_bo` trên hình học thô.
   - Một mảnh chỉ thành Om khi có ≥ 80 % đỉnh cách thân ≤ 3 cm. Mảnh nào lệch cả khối thì rơi vào Rong hoặc Cung.
   - `vua_dang_do` với Rong/Cung **chỉ nở ra, không bao giờ kéo vào**; mảnh Cung chỉ bị đẩy ra.
   - Kết quả với váy `vay_xanh_mu`: thân váy (Object_28) thành Rong, nơ/mũ (Object_29) thành Cung. Toàn bộ đường mặc **không dời đỉnh nào**: p50/p95 trước và sau `mac` giống hệt (138,6/330,3 mm).
2. **Không có bước căn cứng cả khối.** Bộ đồ chỉ được co đều quanh gốc toạ độ theo chiều cao. Tỉ lệ co 0,96–0,99, gần như không làm gì. Phép dời cứng ước lượng cho cả bộ (`lech_cung::uoc_doi_cung` trên mọi đỉnh):
   - váy: (+5,1; −3,5; **−17,2**) cm. Váy nằm trước thân khoảng 17 cm, khớp với ảnh nhìn bên;
   - công sở: (+2,8; −1,1; **−9,0**) cm;
   - đồ chiến: (−6,2; +10,2; −8,6) cm. Riêng trục y ở bộ này bị 4 mảnh đặt lệch trong tệp kéo sai (xem mục 3).

   Hàm này hiện chỉ dùng để **phân loại**: chú thích trong code ghi "không bao giờ tự dời mảnh".
3. **Tư thế của áo nguồn khác thân.** GLB áo không có skin hay xương (đã kiểm phần JSON của cả 3 tệp: 0 skin, 0 animation), nên chỉ suy được tư thế từ hình học.
   - Thân Antonia gần chữ T: góc tay đo theo đỉnh 73°, theo xương 98° (0° = tay buông).
   - Công sở: tay áo phải 41° (tay gần buông). Thực ra nhãn "Gloves" là một mảnh ngang ở y ≈ 1,1 m.
   - Váy: 36°/11°. Ảnh cho thấy một tay co lên mặt, tay kia buông: tư thế "đang diễn", không phải tư thế nghỉ.
   - Đồ chiến: găng Object_30 nằm ngang ở x 0,26–0,82, tức chữ T, gần giống thân. Góc PCA bên trái của bộ này bị các mảnh khác lẫn vào, đừng dùng.
4. **Ủng/giày là Cung nên không bao giờ được dời về bàn chân.** Đôi giày công sở (Object_333, một lưới chứa cả hai chiếc) có hộp x[−0,25; 0,37]: thế đứng nguồn rộng và lệch sang phải. Sau mọi cách thử vẫn còn p50 75 / p95 160 mm. Ủng đồ chiến Object_19 còn p50 56–65 mm.
5. **Vì sao cổng vẫn "đạt":** `ba_bo`/`toan_kho` (`SoBo::chot`) chỉ chấm xuyên (≤ 5 mm, 0 đỉnh) và giãn (≤ 5 %). `vua_dang` chỉ chấm xuyên ≤ 2 mm. Không cổng nào đo khoảng cách áo–thân, nên áo lơ lửng (không xuyên) vẫn đạt.

## 2. Đối chiếu giả thuyết của miền Xem

| Giả thuyết | Kết luận |
|---|---|
| GLB áo thuộc người mẫu khác, tay hạ | **Đúng một phần.** Công sở tay buông, váy có tư thế diễn; đồ chiến gần chữ T như thân. Chiều cao không phải vấn đề (co 0,96–0,99). |
| Gốc toạ độ khác | **Đúng chủ yếu theo trục z** (váy −17 cm, công sở −9 cm), x lệch ít (3–6 cm). Sàn y = 0 dùng chung (công sở và đồ chiến có đáy y = 0,00). Không phải gốc khác hẳn. |
| `vua_dang_do` chỉ co theo chiều cao và chỉnh đỉnh gần, không căn cả khối | **Đúng.** Cộng thêm gốc mới tìm ra: phân loại trước khi căn khiến Rong/Cung không bao giờ bị kéo vào (mục 1.1). |
| `tu_the` tắt mặc định | **Đúng.** Bật lên giúp mảnh Om rõ rệt, nhưng **không cứu được váy** vì váy không có mảnh Om nào. |

## 3. Bảng |khoảng cách áo–thân| p50/p95 (mm), cả bộ (TONG)

| Bộ | thô | sau co | `mac` (app hiện tại) | `tu_the` bật | dời cứng | dời + mac | dời + tu_the | dời (khoá y) + tu_the |
|---|---|---|---|---|---|---|---|---|
| vay_xanh_mu | 141,1/335,4 | 138,6/330,3 | 138,6/330,3 | 138,6/330,3 | 40,9/331,5 | 34,8/331,5 | 34,8/331,5 | (không chạm sàn) |
| do_chien | 132,9/435,8 | 132,2/414,0 | 29,3/83,6 * | 17,5/83,0 * | 97,3/351,1 | 15,2/141,3 | 7,3/141,3 | **5,6/141,1** |
| bo_cong_so | 68,5/175,9 | 65,3/168,8 | 38,5/168,8 | 28,9/168,8 | 28,1/149,5 | 6,4/147,1 | 6,0/130,7 | **6,0/132,1** |

\* Đồ chiến ở `mac` và `tu_the` đã bị `loc_manh_hong` loại 4 mảnh (bra_metal, material_6, panties, stocking), nên chỉ còn 3 310/9 173 đỉnh. Ở giai đoạn có dời, chỉ còn 3 mảnh bị loại. Khi khoá y, material_6 (áo ngực) quay về Om và còn p50 7,6 mm.

Số từng mảnh đáng chú ý (p50/p95 mm):

- **Váy Object_28** (Rong): 165/349 ở mọi giai đoạn không dời; dời cứng còn 62/358. p95 còn cao vì tay áo đang ở tư thế diễn.
- **Nơ Object_29** (Cung): 126/249, dời còn 20/293.
- **Đồ chiến:**
  - găng Object_30: `mac` 9,0/73,4 → `tu_the` 5,3/8,4;
  - Object_16 (Rong): 33/77 → dời + tu_the 5,2/12,0;
  - **ủng Object_19 (Cung): 56/100, không đổi.**
- **Công sở:**
  - áo trên Object_335: `mac` 5,4/127 → `tu_the` 5,2/21,2;
  - LowerBody Object_329 (Rong): 116/172 → dời + tu_the 5,0/30;
  - **giày Object_333 (Cung): 98/172 → dời 75/160, không về được chân.**
- **Dời cứng tự do làm hỏng trục y của đồ chiến** (+10 cm, kéo ủng lên y 0,10–0,34). Khoá y khi bộ chạm sàn thì hết lỗi này và cho số tốt nhất.

## 4. Thời gian mặc (release, trong test, đơn vị ms)

| Bộ | `mac` | `tu_the` | dời + mac | dời + tu_the | dời (khoá y) + tu_the |
|---|---|---|---|---|---|
| vay_xanh_mu | 1 051–1 108 | 1 044–1 118 | 1 027–1 060 | 1 005–1 028 | – |
| do_chien | 6 330–6 899 | 6 489–6 649 | 4 406–4 769 | 4 347–5 003 | 7 337 |
| bo_cong_so | 3 568–3 844 | 3 844–4 220 | 3 530–4 031 | 4 541–5 036 | 6 908 |

Hai lần chạy, máy đang bận. Bật `tu_the` tốn thêm khoảng 5–30 %. App bản debug chậm hơn nhiều (miền Xem đo > 100 s); đó là việc của miền app.

## 5. Phương án sửa theo luật chung, giữ nguyên chữ ký `mac_nghi`

**Bước A: căn cứng cả bộ rồi mới phân loại.** Ưu tiên dùng code sẵn có. Đây là phần có số chứng minh mạnh nhất.

Thứ tự mới trong `mac_nghi`:
1. co theo chiều cao;
2. **dời cứng cả bộ** bằng `uoc_doi_cung` trên mọi đỉnh. Khi đáy hộp sau co < 3 cm (bộ chạm sàn) thì **khoá trục y**;
3. `phan_loai_bo`, rồi `loc_manh_hong` với tỉ lệ 1;
4. `vua_dang_do` với `cao_nguon: None`, **`tu_the: true`**.

Độ dời phải báo ra stderr giống cảnh báo của `loc_manh_hong`, không được dời im lặng.

- Sửa: `src/mac_nghi.rs` khoảng +10 dòng. Thêm `src/can_cung.rs` khoảng 40–60 dòng: hàm `can_ca_bo(bo, s, kc) -> Vec3` có khoá y, cùng test giả (bộ dời 15 cm theo z quay về; bộ chạm sàn không đổi y).
- Có thể cần sửa chú thích ở `lech_cung.rs`/`kiem_dau_vao.rs`, vì chúng đang ghi "không bao giờ dời". Đó là đổi một quyết định cũ, cần chốt.
- Hiệu quả đo được (p50/p95): công sở 38,5/168,8 → 6,0/132; đồ chiến 29,3/83,6 → 5,6/141 (giữ lại thêm 1 443 đỉnh áo ngực); váy 138,6/330 → 34,8/331.
- Ước công: 0,5 ngày, kể cả chạy lại cổng.

**Bước B: giày/ủng (lớp Giay, mảnh Cung) dời cứng về bàn chân.** Tách lưới theo thành phần liên thông (mỗi chiếc giày một khối). Mỗi khối dời x, z về bàn chân gần nhất (điểm thấp nhất của chân thân); y giữ nguyên hoặc đặt đế về sàn.
- Sửa thêm khoảng 60–80 dòng (file mới, ví dụ `dat_giay.rs`), gọi trong `mac_nghi` sau phân loại.
- Ước công: 1 ngày.

**Bước C: tư thế áo khác thân, mảnh Rong một khối (váy có tay áo).** `dat_tu_the` hiện chỉ áp cho mảnh Om. Có hai hướng:
- (a) cho `dat_tu_the` chạy với cả Rong, chỉ trên đỉnh gắn xương tay/vai. Phép xoay theo cây xương đã có sẵn; cần điều kiện chấp nhận riêng để thân váy không bị kéo;
- (b) tách tay áo khỏi thân váy theo xương gần nhất rồi xử lý tay áo như Om.

Ước công 2–3 ngày, rủi ro cao. Váy này có tư thế diễn (tay co lên mặt), góc xoay có thể vượt `GOC_MAX` 100°. Có thể cân nhắc cho bộ này là "đầu vào không hợp lệ" và báo ra, thay vì cố cứu.

**Rủi ro với cổng vải cũ** (mốc 22 đạt / 3 đỏ VAI-2.6, 3.5, 3.6; `ba_bo` giãn 109,11 / 48,72 / 3 409,32 %):
- Áo về sát thân thì nhiều đỉnh nằm trong vùng va chạm hơn, nên xuyên/giãn ở 6 tư thế có thể tăng.
- Đổi phân loại (Rong → Om) đưa mảnh sang đường mô phỏng khác, nên số `ba_bo` sẽ đổi hẳn. Không so được trực tiếp với mốc cũ.
- `tu_the` từng bị tắt vì áo thun/jean xấu đi (cạnh p99 1,36 → 2,09). Bật lại phải chạy `toan_kho` để xem.
- Bắt buộc chạy lại `ba_bo`, `toan_kho`, `vua_dang`, `dau_cuoi` sau bước A.
- Đề nghị thêm (sau khi được duyệt) một chỉ số **khoảng cách áo–thân p50/p95** vào báo cáo cổng. Không có nó, cổng sẽ tiếp tục "đạt" với áo lơ lửng.

## Sau sửa (2026-12-15, bước A + B; không làm C)

Đường mới của `mac_nghi` (chữ ký giữ nguyên): co theo chiều cao, rồi **dời cứng cả bộ** (`can_cung::can_ca_bo`, dùng `uoc_doi_cung` trên mọi đỉnh; khoá y khi đáy bộ cách sàn thân < 3 cm), rồi `phan_loai_bo`, rồi **dời giày về bàn chân** (`can_giay`), rồi `loc_manh_hong` (tỉ lệ 1), cuối cùng `vua_dang_do` (`cao_nguon: None`, `tu_the: true`). `ThamSoVua::default` giữ nguyên (`tu_the` vẫn tắt ở nơi khác). Mọi độ dời in ra stderr (`CĂN CỨNG [...]`, `CĂN GIÀY [...]`).

File:
- mới: `src/can_cung.rs` (76 dòng, 2 test giả), `src/can_giay.rs` (164 dòng, 1 test giả);
- sửa: `src/mac_nghi.rs` (31 dòng), `src/lib.rs` (+2 `pub mod`), `src/lech_cung.rs` (chỉ sửa chú thích đầu tệp);
- test đo: `tests/chan_doan_lech_ao.rs` (199 dòng). Giai đoạn `mac` là đường app CŨ, viết lại ngay trong test; `mac_moi` gọi thẳng `mac_nghi`; `doi_mac` dùng đường cũ. In bảng `SO SÁNH` cũ → mới.
- Sao lưu bản trước khi sửa: `ke_hoach/bao_cao/refactor_sao_luu_2026-12-14/toc_vai_can_cung/crates/xuong-vai/`.
- Log: `_thu/vai/lech_ao_sau_sua.log`; csv ghi đè ở `_thu/vai/lech_ao/` (có thêm cột `ms_mac_moi`).

**Luật nhận giày** (chỉ hình học, cùng ngưỡng với `lop_hinh`):
- Mảnh là Cung, đáy ≤ sàn thân + 10 % cao thân và đỉnh ≤ sàn thân + 35 % cao thân.
- Gom mọi mảnh giày, tách theo thành phần liên thông. Thành phần nào có hộp xz chồng nhau (nới 1 cm) thì gộp thành một chiếc.
- Bàn chân thân là các đỉnh thân trong 4 % cao thân tính từ đáy, chia hai bên theo tâm x.
- Mỗi chiếc chỉ dời x, z, sao cho tâm hộp xz của phần đế trùng tâm bàn chân. Cách chọn bàn chân:
  - số chiếc bằng số bàn chân: ghép theo thứ tự x;
  - chỉ có 1 chiếc: đưa về giữa hai bàn chân;
  - trường hợp khác: về bàn chân gần nhất.

Kiểm: `check --all-targets` sạch (chỉ còn cảnh báo cũ ở `chong_than.rs`). 3/3 test đơn vị mới đạt. Phép đo release mất 75 s.

| Bộ | dời cứng (cm) | TONG p50/p95 cũ → mới (mm) | mặc release cũ → mới (ms) |
|---|---|---|---|
| vay_xanh_mu | (+5,1; −3,5; −17,2), không chạm sàn | 138,6/330,3 → 34,8/331,5 | 978 → 2 178 |
| do_chien | (−6,2; 0; −8,6), khoá y | 29,3/83,6 → 5,6/135,7 | 5 514 → 8 863 |
| bo_cong_so | (+2,8; 0; −9,0), khoá y | 38,5/168,8 → 6,1/71,1 | 3 284 → 4 893 |

Từng mảnh (p50/p95 mm, cũ → mới):
- **Váy:**
  - Object_28 (Rong): 165/349 → 62/358;
  - nơ/mũ Object_29 (Cung): 126/249 → 20/293.
- **Đồ chiến:**
  - ủng Object_19: 56/100 → 16/42 (hai chiếc dời (−3,0; 0; 7,5) và (15,3; 0; 7,5) cm);
  - găng Object_30: 9,0/73 → 5,3/8,5;
  - Object_16: 33/77 (Rong) → 5,2/9,7 (Om);
  - Object_15 và Object_40: Cung 49–66 → Om 5,0–5,3;
  - Object_6: 74 → 5,8;
  - áo ngực Object_22 được giữ lại (không còn bị loại): 7,6/175.
- **Công sở:**
  - giày Object_333: 98/172 → 47/90 (hai chiếc 2 506 và 3 271 đỉnh, dời (−11,8; 0; 10,2) và (−10,8; 0; −1,4) cm);
  - LowerBody Object_329: 116/172 (Rong) → 5,2/24 (Om);
  - Object_330 (Rong): 60/127 → 6,2/41;
  - áo trên Object_335: 5,4/127 → 5,2/10,7 (tay áo về chỗ nhờ `tu_the`).

**Cảnh báo mới (chỗ xấu đi):**
- **Đồ chiến có mảnh vốn đặt đúng nay bị dời lệch theo cả bộ:**
  - Object_44 (đầu, y ≈ 1,57): 6,6 → 78 mm;
  - Object_17 (hông): 28 → 110 mm;
  - Object_4: 5,6 (Om) → 27 (Cung).

  Lý do: tệp nguồn đặt các mảnh không nhất quán. Một nhóm mảnh lệch kéo phép dời cả bộ, trong khi vài mảnh vốn đã đúng chỗ. Một phép dời chung không thể đúng cho cả hai nhóm. Muốn sửa phải căn theo từng mảnh hoặc từng cụm sau bước căn cả bộ; lượt này chưa làm.
- **Thời gian mặc tăng khoảng 1,5–2,2 lần**, do `tu_the` bật và do nhiều mảnh chuyển sang Om, đi đường vừa dáng nặng hơn.
- `mac_nghi` nay in 1–3 dòng stderr mỗi bộ.
- Phân loại đổi hẳn (Rong/Cung → Om) nên số của `ba_bo`/`toan_kho` sẽ khác mốc cũ. Phải chạy lại cổng (lượt riêng).

**Chưa làm được:**
- **Bước C:** p95 váy còn 358 mm, do tay áo đang ở tư thế diễn và mảnh Rong không được đặt lại tư thế.
- **Giày công sở còn p50 47 mm:** giày cao tới y 0,52 m và thế chân nguồn rộng, nghiêng. Phép tịnh tiến x, z không xoay được ống giày theo cẳng chân.
- Chưa chạy cổng/`ba_bo`, theo đúng luật của lượt này.
