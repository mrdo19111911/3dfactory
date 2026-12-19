# Sửa nhịp vai–xương đòn và trục dự phòng khuỷu (`_dong_khop.py`)

Ngày 2026-12-10. Nhân vật: chỉ nguồn mặc định `ghep.nap_nguon()`, có xương phụ MỚI (174 xương), cắt 4 xương/đỉnh.
Script đo và ảnh nằm ở `C:\Users\Ryzen\AppData\Local\Temp\claude\s\778102701058\scratchpad\vai2\` (`do_vai.py`, `luoi.py`, `luat.py`, `do_truc2.py`, `so_goc.py`, `ve.py`).
Cách đo giống người kiểm (`do_gio.py`): tam giác lật xét theo xương trội; giãn là số tam giác có cạnh > 2×; "lọt" là số đỉnh đầu/cổ nằm dưới da vai/cánh tay trái và độ sâu lớn nhất.

## 1. Luật vai mới (chung, không ghi số riêng cho model)
- Gọi θ là góc nâng cánh tay tính từ tư thế buông thẳng. Xương đòn **nâng** e = 0,15·(mem(θ−45°) − mem(θ_nghỉ−45°)).
  - mem là dốc mượt C¹ rộng 30°, nên tỉ lệ chia tăng dần từ 0 lên 0,15.
  - Trần 35°. Tay giơ 180° thì e chỉ khoảng 18°.
- Khi tay quá 120°, xương đòn **xoay ra sau** quanh trục dọc của nó (mặt trên cuộn ra sau): a = 0,17·mem(θ−120°), trần 40°.
- Cánh tay bù lại để hướng cuối đúng như yêu cầu.
- Dáng đi có θ < 45° nên không bị ảnh hưởng: `di_bo` cũ và mới lệch 1e-16.
- Quét lưới nâng × xoay dọc × lùi đã cho thấy:
  - Nách giãn chủ yếu do NÂNG (da `spine.003` bị kéo).
  - Đỉnh vai lật khi nâng QUÁ ÍT.
  - Lùi hoặc đưa xương đòn ra trước không có lợi, nên luật bỏ thành phần này.
- Mức 0,4 cũ quá lớn đối với xương phụ mới.

| góc | thể tích vai 0,95–1,05 (không chia → mới) | lật = 0 | giãn ≤ 2× không chia | lọt (số/sâu mm) ≤ không chia | mỏm vai–tai giảm ≤ 25 mm (nghỉ 161) | Bản cũ 0,4 |
|---|---|---|---|---|---|---|
| 90 | 0,967 → 0,986 ĐẠT | 0 → 0 ĐẠT | 8 → 8 ĐẠT | 18/10,9 → 18/9,5 ĐẠT | 157 (−5) ĐẠT | V 1,019, giãn 14 |
| 120 | 0,947 → 0,989 ĐẠT | 0 → 0 ĐẠT | 16 → 16 ĐẠT | 18/10,9 → 16/9,1 ĐẠT | 151 (−10) ĐẠT | V 1,056, giãn 139, lật 1 |
| 150 | 0,903 → 0,985 ĐẠT | 0 → 0 ĐẠT | 44 → 63 ĐẠT | 18/10,9 → 18/9,3 ĐẠT | 149 (−13) ĐẠT | V 1,098, giãn 242, lật 22, mỏm–tai 122 |
| 170 | 0,864 → 0,972 ĐẠT | 20 → 0 ĐẠT | 70 → 130 ĐẠT | 18/10,9 → **20**/9,0 sâu ĐẠT, số +2 | 148 (−13) ĐẠT | V 1,124, giãn 294, lật 39 |

- Khớp vai nâng 10 / 20 / 30 / 37 mm (bản cũ ở 150° là 78 mm).
- Thể tích "do_da" 0,97–0,99 ở cả bốn góc.

## 2. Trục bản lề
- Trục luôn ⟂ đoạn trên: t = chuẩn hoá(s·n + k(g0)·f).
  - n = u×w.
  - f = truc_gap(u, toi).
  - s = ±1, chọn cho n cùng phía với f.
  - k = sin12,5°·(1 − bước mượt(g0; 0; 31°)).
- Hai hằng số 12,5° và 31° được chọn bằng quét số để trục đổi chậm nhất mà góc nhỏ nhất tới được vẫn < 7° với mọi hướng gập sẵn. Ca xấu nhất là gập sẵn ngang.
- Kết quả `do_truc2.py`:
  - Các ca gập sẵn 0 / 2 / 5 / 20°, theo các hướng ra trước / chéo 45 / ngang ra ngoài / ngang vào trong / ngược / chéo sau–ngoài, đều đạt đúng 8, 16, 24, 90°. Sai số lớn nhất 0,0000°.
  - Ví dụ gập sẵn ngang 20°: yêu cầu 8° thì đạt 8,000° (trước khi sửa: vẫn đứng ở 20°).
  - Quét liên tục −25…25°: trục đổi tối đa 0,476° mỗi 0,1° (trước khi sửa: 1,02°). Hướng ra trước và hướng ngược không đổi (0°).
- Giới hạn:
  - Khi mặt phẳng gập sẵn đi qua đúng phương ngang, s phải đổi dấu. Đây là điều bắt buộc về topo.
  - Gập sẵn ngang 20° thì muốn về 8° phải duỗi trong mặt phẳng ngang, nên cẳng tay ra trước ≈ 0°. Đó là hình học, không phải lỗi.
- Model mặc định gập sẵn 33,9° > 31°, nên trục vẫn là pháp tuyến như cũ.
- ~~`thu_bien_do` chỉ hơi đổi ở gối~~ **SAI** (người kiểm): vòng 1 làm ống chân lệch 8,17° / 57,8 mm, rời mặt phẳng dọc 6,35°. Đã sửa ở vòng 2.

## 3. Test
- `test_dong_khuyu.py`:
  - Trục ⟂ đoạn trên.
  - `test_goc_tuyet_doi` có thêm các ca gập sẵn ngang ra ngoài, ngang vào trong (20° và 6,7°), gần thẳng, ngược và chéo sau, với mục tiêu 0/8/16/24/45/120°.
  - Test mới `test_truc_ban_le_doi_muot`.
  - Test dáng đi không còn dùng `KHUYU_NEN/VUNG`. Thay vào đó là cận giải phẫu: khuỷu 5–35°, dao động ≥ 8°, tương quan góc khuỷu với độ vung tay ra trước > 0,8.
- `test_dong_vai.py` (mới; hai test vai cũ được chuyển sang đây):
  - Luật tăng dần và có trần.
  - Cánh tay giữ đúng hướng; xương đòn nâng và xoay ra sau.
  - Trên da thật ở 90/120/150/170°: thể tích, lật = 0, giãn ≤ 2× bản không chia, mỏm vai–tai, độ sâu lọt.
  - Đã thử ép luật cũ (0,4): test hỏng ở 120/150/170°.
- `TAY_NGOAI = 8°`: **chưa suy được từ bộ xương**, vì không có bề dày da hông và cánh tay. Đã ghi chú giới hạn trong `_dong_di.py`.
- Pytest: `164 passed in 34.92s`.

## 4. Ảnh (thư mục scratchpad ở trên, dựng bằng jolteon fast, el 10°; các file `*_can.png` là ảnh cắt cận)
- `gio150_truoc.png`: hai tay giơ cao, cổ dài rõ, vai chỉ hơi nâng, không nhún sát tai. Nách liền, không rách.
- `gio150_sau.png`: lưng và cơ thang trơn; cổ còn thấy rõ giữa hai vai. Gần như giống bản không chia `gio150_khong_sau.png`, chỉ cao hơn nhẹ.
- `gio120_truoc.png`: vai nâng nhẹ, ngực và nách trơn.
- Ở gốc cổ phía phải nhân vật có mảng tối mép cứng kèm vài chấm. Mảng này có cả ở bản KHÔNG chia (`gio150_khong_truoc_can.png`), nên không do luật vai gây ra. Nhiều khả năng là bóng hoặc chỗ lõm có sẵn ở gốc cổ, nhưng chưa tách riêng để kiểm.

## 5. Chưa đạt / ghi chú
- Ở 170°, số đỉnh "lọt" là 20, so với 18 của bản không chia. Độ sâu lớn nhất nhỏ hơn: 9,0 so với 10,9 mm. Vùng này nằm ở gốc cổ giữa ngực, x ≈ 1 cm, và có sẵn từ lúc nghỉ (cũng 18/10,9). Thước đo thô.
- Ngoài bốn góc yêu cầu:
  - 165°: giãn 124, vượt 2× của 58 (là 116).
  - 175°: còn 6 tam giác lật (bản không chia: 24).
- Không có điểm nào làm đạt mọi chỉ tiêu ở 165–180°: nâng thêm thì nách giãn, nâng bớt thì đỉnh vai lật.
- Phần chia cho xương đòn (≤ 18°) thấp hơn mức giải phẫu (~30°). Lý do: xương Shoulder ôm da nách, mà bả vai không có xương riêng.
- File đã đổi, để miền LÕI chốt lại md5:
  - `_dong_khop.py` a947f4a4616d60ac65bf9a2823ddfcfd
  - `_dong_di.py` 665e3baac0f363c249cf2c9495a4a521 (chỉ chú thích TAY_NGOAI)
  - `_dong_thu.py` 0560d67296e3616934cf7665a57ba8ed (chỉ docstring)
  - `dong_tac.py` d7667529b9812d2cbc7296ee1b1b8001 (chỉ docstring)
  - `tests/test_dong_khuyu.py` 2d781a19678c8d13eb552228d818c35a
  - `tests/test_dong_vai.py` (mới) 9cefcf230e81f89feb5c5895cfeaa2d2

## Vòng 2 (sau kiểm `kiem_vai_truc.md`; nhịp vai GIỮ nguyên, không đổi hành vi)
- **Luật gập mới `q_gap`** (dùng cho khuỷu VÀ gối trong `thu_bien_do`, cùng một luật, không rẽ nhánh theo tên xương):
  - Phân rã đoạn dưới lúc nghỉ trong hệ (u, v, f) của đoạn trên. f = truc_gap(u, toi); v = f×u, là phía gập.
  - w = cosλ0·(cosφ0·u + sinφ0·v) + sinλ0·f. Ở đây λ0 là phần lệch ngang (góc mang tay), φ0 là phần gập quanh trục lý tưởng.
  - α ≥ g0: gập quanh f, giữ λ0 như offset cố định.
  - α < g0: λ = λ0·α/g0, và φ = acos(cosα/cosλ).
  - Kết quả là một quaternion, không còn là trục cố định. Không có dấu s nên không có chỗ nhảy.
- Ca × trước (vòng 1) × sau (vòng 2), số đo trên khung giả (`vai2\do_gap.py`), trừ gối là nhân vật thật:
  | Ca | Vòng 1 | Vòng 2 |
  |---|---|---|
  | Gập sẵn ngang 20°, gập tới 90°: cẳng tay (ra trước; ngang) | 0,12; 0,99 | **0,94; 0,34** |
  | Gập sẵn ngang 25° | — | 0,91; 0,42 |
  | Gập sẵn chéo 25° | — | 0,95; 0,30 |
  | Hai bộ xương lệch 0,2° quanh phương ngang: cổ tay ở 90° lệch (gập sẵn 5 / 20 / 40°) | 199 / 492 / 500 mm | **0,08 / 0,30 / 0,56 mm** |
  | Sai góc tuyệt đối: 7 hướng × 0–40° × mục 0–140°, giữ cả góc mang tay và bỏ góc mang tay | 0 (mục ≥ 7°) | 1e-13° (cả mục 0°) |
  | Gối (thu_bien_do): ống chân rời mặt phẳng dọc qua đùi | 6,35° (bản gốc 1,63°) | **1,42°**; bàn chân lệch bản gốc 11,9 mm |
- Độ lệch so với vòng 1:
  - `di_bo`: lệch quaternion 0,0, trùng bit, vì `_dong_di` không thuộc phạm vi được sửa vòng này.
  - Nhân vật mặc định, `thu_bien_do`, khuỷu:
    - Cẳng tay rời mặt phẳng dọc 46,2° → 23,8°, đúng bằng góc mang tay λ0 của model.
    - Ở 140°: ra trước 0,40 → 0,46.
    - Cổ tay lệch bản vòng 1 tối đa 94 mm.
  - Vai và các đoạn khác: không đổi.
- Test thêm:
  - `test_dong_gap.py` (mới): 6 hướng × 7 mức gập sẵn. Kiểm góc đúng; ở 60° và 90° phải có ra trước ≥ cos45 khi gập sẵn ≤ 25°; liên tục quanh phương ngang; về đúng tư thế nghỉ.
  - `test_that_goi_gap_trong_mat_phang_doc`: gối lệch < 2°.
  - Test vai đo cả bên PHẢI với ngưỡng riêng có chú thích. do_da phải 0,954 / 0,940 / 0,930 / 0,926 so với không chia 0,932 / 0,893 / 0,855 / 0,831. Thấp hơn bên trái 0,03–0,06 ở MỌI góc, kể cả không chia, do trọng số nguồn lệch. Ngưỡng: ≥ 0,92 và tốt hơn không chia ≥ 0,02.
- **Chưa đạt / giới hạn:**
  1. Đi bộ vẫn dùng `truc_ban_le` + `q_xoan_ve` của vòng 1, vì `_dong_di` nằm ngoài phạm vi. Vị trí khớp ở đi bộ đúng bằng `q_gap(lech=0)`, nhưng bộ xương gập sẵn ngang thì cánh tay vẫn phải xoắn tới ~90°. Sửa bằng một dòng: đổi `_dong_di` sang `q_gap(..., lech=0)` (khi được phép).
  2. Gập sẵn NGƯỢC hoặc chéo sau (φ0 < 0): ở α = g0, đoạn dưới nằm ở ảnh gương phía trước, không trùng tư thế nghỉ. Khung đầu `thu_bien_do` nhảy 31–211 mm. Bản gốc cũng vậy; cần đổi cách `thu_bien_do` nội suy góc.
  3. Gập sẵn > 25° ngang thì ở 90° phần ra trước giảm theo cosλ0. Ví dụ 40° ngang thì ra trước còn 0,77.
- Pytest (lần chạy cuối): `210 passed in 39.29s`. md5 `_phu_khop.py` lúc chạy: 887c485775c71266705f62e1f200eb44.
- File đổi ở vòng 2 và md5 mới:
  - `_dong_khop.py` 2b52741167adb7d38e455c76cc51aec5
  - `_dong_thu.py` 2162846fc34b60f65f913200e19a6181
  - `tests/test_dong_khuyu.py` 634c95ea46e12b4570b96166f4f33515
  - `tests/test_dong_vai.py` d60a16cf360ea963e4ffe73ad0f38a8c
  - `tests/test_dong_gap.py` (mới) 3a79746b08d0aaabdbe8211a8be2acca
  - Không đổi so với vòng 1: `_dong_di.py` 665e3baa…, `dong_tac.py` d7667529…
