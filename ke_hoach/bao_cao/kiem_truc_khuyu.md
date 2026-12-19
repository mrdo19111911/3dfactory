# Kiểm độc lập: sửa khuỷu / vai lúc đi bộ (`_dong_khop.py`, `_dong_di.py`, `_dong_thu.py`)

Ngày 2026-12-10. Người kiểm không phải tác giả và không sửa code nào.
Nhân vật: CHỈ nguồn mặc định `ghep.nap_nguon()` (36 030 đỉnh, 54 xương chính). Đo trên **bản xương phụ MỚI**: `phu.py`/`_phu_*` vừa viết lại theo luật "vòng × múi", 12 xương phụ mỗi khớp, tổng 174 xương. Trọng số cắt còn 4 xương/đỉnh như file xuất.
"Trước" = logic tay CŨ, dựng lại từ `__pycache__/_dong_di.cpython-313.pyc` lúc 11:49 (TAY_NGOAI 17°, khuỷu tương đối 13±8°, trục `truc_gap(d_nghỉ, TRUOC)`) và `_dong_thu` cũ (chỉ xoay UpperArm). Hai bản trước/sau dùng CÙNG bộ xương phụ mới.
Script và ảnh nằm ở `C:\Users\Ryzen\AppData\Local\Temp\claude\s\778102701058\scratchpad\kiem_truc\` (`do_di.py`, `do_gio.py`, `do_truc.py`, `lat.py`, `ve.py`).

## Pytest
- Lần 1, khi `phu` đang được sửa dở: `1 error in 1.29s`. Lỗi thu thập test: `test_phu_khop.py` import `DEN` từ `_phu_khop_do`, tên này không có.
- Lần 2, bỏ `test_phu_khop`: `127 passed in 12.93s`.
- **Lần cuối, đủ bộ, sau khi phu mới xong: `153 passed in 28.09s`**. Khớp với con số tác giả khai.

## Lời khai × kết luận
| Lời khai | Kết luận | Số tôi đo |
|---|---|---|
| Cẳng tay lệch ra ngoài 37,1° → 7,9° | ĐÚNG | 37,9° → 7,89° (cả hai bên) |
| Góc khuỷu tuyệt đối 8–24° | ĐÚNG | 8,01–23,99° (cũ 37,1–49,1°) |
| Khoảng hở tay–hông nhỏ nhất 17,7 mm | ĐÚNG | 17,5 mm có dấu; 19,5 mm không dấu; 0 đỉnh cẳng tay nằm trong thân/đùi |
| 0 tam giác lật ở khuỷu | ĐÚNG | 0 ở cẳng tay và cánh tay trong 32 khung |
| Trái/phải lệch 0,15 mm | ĐÚNG | 0,02 mm, tính trên xương chính, đã lệch pha nửa chu kỳ |
| Giơ 150°: V/V0 0,781 → 1,022 | SAI về số (đo trên phu mới) | Theo `do_da`: 0,903 → **1,098**, sát trần 1,1 của test. Theo bao lồi của tôi: 1,035 → 1,113. Vai không còn xẹp mà phồng ~10 % |
| Cạnh giãn tối đa 7,9× → 5,2× | SAI | 4,81× → **4,96×**: bản mới hơi tệ hơn, không tốt hơn |
| Số tam giác giãn > 2× tăng 55 → 159 | ĐÚNG về chiều, số còn tệ hơn | Có cạnh > 2×: 44 → **242**; diện tích > 2×: 82 → 260; diện tích > 4×: 8 → 17 |
| Vai "nhún" gần tai | ĐÚNG | Khớp vai nâng 78 mm. Mỏm vai–tai: lúc nghỉ 161 mm, bản cũ 168 mm, bản mới **122 mm** (−39 mm) |
| Phần chân và đáp gót không đổi | ĐÚNG | Xương chân + hông so với bản tay cũ lệch 0,0 mm ở mọi khung. Gót trượt 0,0 mm, mũi trượt 0,0 mm, điểm thấp nhất −0,0 mm (không chìm). `test_dong_di_chan` qua |
| Vệt tối trên đùi/sườn là bóng | ĐÚNG (đã kiểm) | Xem mục Vệt tối |

## Kiểm thêm
**(a) Luật có chung không**
- `_dong_khop` không ghi cứng số riêng của model. Trục bản lề suy từ mặt phẳng hai đoạn xương.
- `TRUOC` chỉ dùng làm "phía gập giải phẫu" theo quy ước thân nhìn −y. Chấp nhận được.
- Riêng `TAY_NGOAI = 8°` được chỉnh theo khoảng hở da của chính model này (chú thích "~2 cm"). Đây là tinh chỉnh riêng cho model, nhẹ.
- Model thật lúc nghỉ gập khuỷu 33,9°, mặt phẳng gập chéo (ra trước + ra ngoài). Trục lấy theo mặt phẳng này; cánh tay xoắn 45,4° để mặt phẳng gập quay ra trước.

Thử trên khung giả (`do_truc.py`):
- Gập sẵn 0/2/5/20° ra trước, chéo 45°, và gập ngược ra sau: đều đạt đúng 8/16/24°.
- Quét liên tục từ −25° tới 25°: trục không nhảy bậc. Nhưng trục đổi nhanh trong dải 3–10°: tối đa 1,02° trục cho mỗi 0,1° gập sẵn, tức trục xoay ~45° qua khoảng 7°.
- **LỖI tổng quát: khi khuỷu gập sẵn NGANG** (gập ra ngoài, giống góc mang tay; `cung_phia≈0`), code chuyển sang trục dự phòng. Trục này không vuông góc với cánh tay, nên không gập về được góc nhỏ hơn góc nghỉ.
  - Ví dụ gập sẵn 20° ra ngoài, yêu cầu 8° và 16°: vẫn ở 20°, cẳng tay lệch ngoài 20° và không ra trước chút nào.
  - Quét trên trục ngang: góc khuỷu sai tối đa **9°**. Gập sẵn 20° chéo sau–ngoài: yêu cầu 8° chỉ đạt 14,4°.
  - Model mặc định không bị vì khuỷu gập chéo ra trước.

**(b) Xoắn cánh tay ~45° lúc đi bộ**
- Không làm da xấu đi. Bản mới và bản cũ cho cùng số: 0 tam giác lật ở tay, cạnh giãn tối đa ở tay 1,877×.
- Thể tích vùng vai (bao lồi) 1,000–1,010; theo `do_da` 1,011–1,034.
- Có **3–4 tam giác lật mỗi khung, chỉ ở sau nách TRÁI** (xương trội `upper_arm.L_khop5`, quanh (0,152; 0,097; 1,38)). Bên phải không có, nên đây là bất đối xứng của phu mới. Không có xương phụ thì có 29–42 tam giác lật mỗi khung. Lúc nghỉ: 0.

**(c) Vai lúc giơ 150°**
- Nhún mạnh, mỏm vai–tai còn 122 mm so với 161 mm lúc nghỉ.
- Có **22 tam giác lật** (bản cũ: 0).
- Da đầu/cổ lọt vào da vai: 22 đỉnh, sâu tối đa 8,3 mm. Bản cũ cũng bị, 18 đỉnh, sâu 10,9 mm. Cách đo là dấu theo pháp tuyến đỉnh gần nhất, khá thô.
- Khoảng cách nhỏ nhất vai–đầu/cổ 2,6 mm (cũ 5,1 mm).
- Nhìn ảnh: cổ ngắn lại nhưng vẫn còn thấy, không có vết rách.

**(f) Test mới có tự qua kiểu vòng tròn không**
- `test_that_tu_the_tay_di_bo` lấy cận góc khuỷu từ chính `KHUYU_NEN/VUNG`. Test chỉ xác nhận code khớp hằng số, không xác nhận hằng số hợp lý. Ngưỡng lệch ngoài < 10° thì độc lập.
- `test_goc_tuyet_doi` đo góc bằng hình học riêng, tốt, nhưng thiếu ca gập sẵn ngang, đúng ca hỏng ở (a).
- `test_that_vai_gio_150` chỉ đo thể tích. Số đo được là 1,098, sát trần 1,1. Test không kiểm số tam giác giãn hay lật, cũng không kiểm khoảng vai–tai.

## Vệt tối: là BÓNG, không phải lỗi lưới
- Tam giác lật ở đùi/sườn: 0. Tam giác lật toàn thân chỉ nằm ở sau nách trái, đã nêu ở (b).
- Cẳng tay và bàn tay cách thân/đùi ≥ 17,5 mm, không xuyên.
- Vệt nằm đúng sau cánh tay và đổi theo góc nhìn: ở az 40 gần như mất. Với tay cũ dang 37° thì không có vệt.
- Vết có dạng sọc/lốm đốm, mép cứng. Đây là răng cưa của shadow map trong `--mode fast`: bóng tay đổ lên đùi.

## Ảnh (thư mục scratchpad ở trên)
- `di_truoc.png`: đi bộ khung 13, nhìn trước. Tay gọn sát thân, khuỷu hơi gập ra trước. Đùi trái có vệt sọc tối (bóng tay); sườn phải có bóng tay.
- `di_sau.png`: nhìn sau. Sạch, tay đối xứng, không vệt rõ.
- `di_khuyu_can.png`: cận tay vung ra trước (az 300). Khuỷu trơn, không gấp nếp. Trên sườn/bụng có mảng bóng mép cứng.
- `gio_sau.png` và `gio_vai_can.png`: giơ tay 150° bản mới, nhìn sau. Vai nhún cao, cơ thang chạm gần tai, cổ ngắn, nách liền mạch.
- `gio_cu_sau.png`: bản cũ để so. Cổ dài hơn, có lõm nhỏ ở nách.
- `nghi_truoc.png`, `di13_cu_truoc.png`: lúc nghỉ và bản tay cũ, dùng để đối chứng vệt bóng.

## Kết luận: GIỮ phần đi bộ, phải SỬA tiếp phần giơ tay
1. (Nặng vừa) Giơ 150° có 22 tam giác lật, 242 tam giác giãn > 2× và thể tích vai 1,098 sát trần. Lời khai "cạnh tối đa 7,9 → 5,2" không còn đúng trên phu mới. `PHAN_DON = 0,4` cộng ngưỡng 45° làm vai nhún quá: mỏm vai–tai −39 mm. Cần đo lại với phu mới, có thể giảm tỉ lệ, và thêm test cho số tam giác lật/giãn.
2. (Vừa, tính chung) Khi khuỷu gập sẵn ngang thì không gập về được góc tuyệt đối nhỏ: sai tới 9°. Cần trục dự phòng vuông góc với cả cánh tay, hoặc xoắn trước rồi mới giải. Cần thêm ca này vào test.
3. (Nhẹ, thuộc phu) 3–4 tam giác lật mỗi khung, chỉ ở sau nách trái (`upper_arm.L_khop5`): bất đối xứng. Báo cho agent làm phu.
4. (Nhẹ) Trục đổi nhanh trong dải gập sẵn 3–10°. `TAY_NGOAI` chỉnh theo model này. Test góc khuỷu đối chiếu với chính hằng số.
