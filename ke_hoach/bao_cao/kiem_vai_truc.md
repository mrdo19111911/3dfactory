# Kiểm độc lập: nhịp vai–xương đòn và trục bản lề (`_dong_khop.py`)

Ngày 2026-12-10. Người kiểm không phải tác giả và không sửa code.
- Nhân vật: chỉ nguồn mặc định `ghep.nap_nguon()`, có 174 xương phụ, cắt 4 xương/đỉnh.
- md5 lúc đo: `_dong_khop.py` a947f4a4…, `_phu_khop.py` 887c4857… (không đổi suốt lúc đo).
- Script và ảnh nằm ở `C:\Users\Ryzen\AppData\Local\Temp\claude\s\778102701058\scratchpad\kiem_vai2\`: `chung.py` (thước riêng), `do_vai.py`, `di_bo_ss.py`, `do_truc.py`, `plug/ep_luat.py`, `ve.py`.
- Biên bản: `xuong/kiem/bien_ban/PY-vai-truc.toml`.

## Pytest
- `164 passed in 36.70s`, khớp với số tác giả khai.

## Lời khai × kết luận
| Lời khai | KL | Số tôi đo |
|---|---|---|
| Dạng 90/120/150/170°: V 0,95–1,05 | ĐÚNG | do_da 0,986 / 0,989 / 0,985 / 0,972. Bao lồi 1,03–1,08 |
| …lật = 0 | ĐÚNG | 0 / 0 / 0 / 0 (không chia: 0 / 0 / 0 / 20) |
| …giãn ≤ 2× không chia | ĐÚNG | 8/8, 16/16, 63/44, 130/70 |
| …mỏm vai–tai giảm ≤ 25 mm | ĐÚNG | −4,9 / −10,0 / −12,9 / −13,2 mm (nghỉ 161,5) |
| …lọt không tệ hơn | ĐÚNG về độ sâu | 9,5 / 9,1 / 9,3 / 9,0 mm so với 10,9. Số đỉnh ở 170° là 20 so với 18 |
| Đi bộ không đổi | ĐÚNG | Vị trí mọi xương, mọi khung, bản gốc so với bản mới: lệch 5,4e-16 m |
| `thu_bien_do` chỉ hơi đổi ở gối (2,5e-3) | **SAI** | LowerLeg lệch tới 8,17°, xương lệch 57,8 mm. Ống chân rời mặt phẳng dọc qua đùi 6,35° (cũ 1,63°) |
| Trục ⟂ cánh tay | ĐÚNG | \|t·u\| = 0 |
| Gập sẵn 0/2/5/20° × 6 hướng đạt đúng góc | ĐÚNG | Sai 0,000°. Tôi thử thêm 10/31/45/90°, 7 hướng, độ dài 0,05/0,6 và 0,6/0,03, mục 7..120°: 168 ca đều sai 0,000° |
| Trục đổi ≤ 0,476° mỗi 0,1° | ĐÚNG | 0,476 (ngang), 0,325 (chéo), 0 (trước/ngược). Cổ tay đổi ≤ 2,45 mm mỗi 0,1° |
| Thử thêm: xoay khung tuỳ ý (cả `toi`) | ĐẠT | 200 phép xoay ngẫu nhiên, cổ tay lệch 8,9e-16 m: luật đồng biến |
| Thử thêm: trái/phải soi gương | ĐẠT | Lệch 0,0 m |
| Test bắt lỗi | ĐÚNG | Ép 0,4 (không trần, không xoay sau): 5 hỏng. Trục cũ: 5 hỏng. Bỏ xoay ra sau: 2 hỏng. GOC_DU_PHONG = 0: 4 hỏng |

## Hướng tác giả không thử (luật vai)
| Ca | V do_da | lật (mới/không chia) | giãn (mới/không chia) | mỏm–tai |
|---|---|---|---|---|
| dạng 100 / 135 / 160° | 0,986 / 0,991 / 0,979 | 0/0, 0/0, 0/11 | 8/8, 33/26, 93/54 | −7 / −12 / −13 |
| dạng 165 / 175 / 180° | 0,976 / 0,968 / 0,962 | 0/12, **6**/24, **11**/29 | **124/58**, **159/74**, **170/79** | −13 |
| gập TRƯỚC 90 / 120° | 1,016 / 0,971 | 10/10, 12/15 | 48/40, 110/104 | −4 / −9 |
| gập TRƯỚC 150 / 170 / 180° | **0,922 / 0,921 / 0,920** | 12/52, 17/39, 16/35 | 142/114, 170/89, **179/87** | −11 / −12 / −13 |
| duỗi ra sau 30 / 50° (luật không chạy) | 1,021 / 1,014 | 6/6, 8/8 | 0/0 | −2 |
| dang ngang 90° rồi ra trước 40 / ra sau 30 / ra sau 45° | 0,995 / 0,987 / 0,990 | 0 | 10/10, 2/4, 4/4 | −4 / −6 / −6 |

- Luật không vỡ ở hướng nào. Mọi chỉ số đều bằng hoặc tốt hơn bản không chia, trừ số tam giác giãn.
- Gập tay ra trước từ 150° trở lên chưa đạt các tiêu chí tác giả tự đặt: V < 0,95, có tam giác lật, và giãn vượt 2× ở 180°.
- Lật 10 ở gập 90° và lật 6 khi duỗi ra sau có cả khi không chia. Các tam giác này nằm ở phu trái (khop5/6/7/11), không do luật vai.
- do_da bên **phải** chỉ 0,923–0,954 ở dạng tay, trong khi da đối xứng gương (p99 0,47 mm). Nguyên nhân là trọng số nguồn lệch (DA-phu-python). Test chỉ đo bên trái.

## Lỗi tìm thấy (nặng → nhẹ)
1. **Vừa, luật chung.** Khuỷu gập sẵn NGANG (kiểu góc mang tay):
   - Trục bị lấy ≈ pháp tuyến của mặt phẳng ngang, nên trong `thu_bien_do` (không có xoắn) khuỷu gập SANG NGANG.
   - Ví dụ gập sẵn 20° ra ngoài, gập tới 90°: cẳng tay chỉ (0,99 ra ngoài; 0,12 ra trước). Bản cũ gập ra trước.
   - Khi hướng gập sẵn đi qua đúng phương ngang thì s đổi dấu. Hai bộ xương chỉ lệch nhau 0,2° mà cổ tay ở 90° cách nhau 199 / 492 / 500 mm (gập sẵn 5 / 20 / 40°): cẳng tay lật từ ra ngoài sang đâm vào thân.
   - Trong một hoạt ảnh thì KHÔNG nhảy, vì trục chỉ tính từ tư thế nghỉ.
   - Ở đi bộ, `q_xoan_ve` bù nên cổ tay không nhảy, nhưng cánh tay phải xoắn tới ±80°.
   - Nhân vật mặc định không bị: gập sẵn 33,9°, chéo ra trước. Test chỉ đòi cẳng tay "ra trước > 0" ở 120°, nên không bắt được lỗi này.
2. **Vừa nhẹ.** Lời khai về gối sai.
   - Gối gập sẵn 3,8°, nhỏ hơn 31°, nên trục bị trộn với n và mặt phẳng gối nghiêng thêm ~5°.
   - Đi bộ không bị, vì không dùng `truc_ban_le` cho chân.
3. **Nhẹ.** Gập trước ≥ 150° và dạng 175–180° chưa đạt các tiêu chí (xem bảng). Tác giả đã khai phần 165 và 175°.
4. **Nhẹ, nhận định hằng số.**
   - 12,5° và 31° suy từ ràng buộc trên khung giả: góc nhỏ nhất tới được < 7°. Quét lại cho 6,88°. Đây là một điểm trên đường biên (15/25 cho 6,93°), không dò trên model. Ngưỡng 31° nằm sát dưới 33,9° của model, có thể chỉ là trùng hợp.
   - 0,15 / 0,17 và ngưỡng 45° / 120° được dò trên da và phu của CHÍNH model này. Cửa sổ đạt hẹp: 0,10 hỏng ở 170° (V 0,937), 0,25 hỏng ở 120 / 150 / 170°. Vì vậy test sẽ giòn khi phu đổi.
   - 0,15 cũng thấp hơn mức giải phẫu (~1/3), điều này tác giả đã tự khai.
5. **Nhẹ.** Thước "lọt" giống hệt lúc nghỉ và lúc duỗi ra sau (18 đỉnh / 10,9 mm), nên chủ yếu đo chỗ lõm có sẵn ở gốc cổ.

## Ảnh (jolteon fast, 900², el 10°; file `*_can.png` là ảnh cắt cận)
- `gio150_truoc.png`:
  - Vai nâng vừa, không nhún sát tai; cổ thấy rõ.
  - Nách liền, không rách.
  - Gốc cổ bên phải nhân vật có mảng tối mép cứng lấm chấm.
- `gio150_sau.png`:
  - Lưng và cơ thang trơn, cổ rõ.
  - Có dải tối mép cứng dọc mép trái đầu và mép trong cánh tay phải. Đó là bóng đổ.
- `gio170_truoc.png`:
  - Tay gần thẳng đứng, vai nhích cao hơn 150° rất ít; nách liền.
  - Vẫn có mảng tối ở gốc cổ bên phải, và vệt chấm tối mặt trong cánh tay phải.
- Mảng tối ở gốc cổ là **BÓNG** (răng cưa shadow map), không phải lưới:
  - Lưới đối xứng gương nhưng vệt chỉ có ở một bên.
  - Vệt gần như mất ở el 35° và mờ ở az 20° (`soi150_ghep.png`).
  - Có 0 tam giác lật.

## Kết luận: GIỮ nhịp vai, SỬA trục bản lề
- GIỮ nhịp vai:
  - Bốn góc tác giả khai đều đúng số.
  - Đi bộ trùng bit.
  - Luật tốt hơn bản không chia ở mọi hướng đã thử.
- SỬA trục bản lề cho ca gập sẵn ngang. Gợi ý:
  - khi n gần ⟂ f thì nghiêng về f thay vì về ±n;
  - hoặc xoắn trước rồi giải, như ở đi bộ;
  - thêm test "cẳng tay ở 90° có thành phần ra trước ≥ cos 45°" cho mọi hướng gập sẵn.
- SỬA báo cáo phần gối, và cân nhắc giữ trục gối gần mặt phẳng dọc.
