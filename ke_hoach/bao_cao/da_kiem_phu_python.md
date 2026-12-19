# Kiểm độc lập: xương phụ Python "vòng × múi" (bo_xuong) — 2026-12-10

Người kiểm không phải tác giả, không sửa file nào trong `bo_xuong/`. Thước đo tự viết: `xuong/vang_py/kiem_da_phu/`
(`thuoc.py` thể tích có nắp, lật, tự xuyên, nếp, giãn; `vung.py` chọn vùng; `tu_the.py` tư thế tự dựng; `do.py`, `chay.py`,
`luat.py`, `di_bo.py`, `guong*.py`, `vai.py`, `anh.py`). Bản "cũ" = bản sao `bo_xuong_cu` của tác giả chép sang thư mục tạm
của người kiểm (bản thật không bị đụng). Nhân vật: nguồn mặc định `ghep.nap_nguon` (Antonia E), hạ tay 50°, da k=8.

## 1. Kết luận
**GIỮ (có ghi chú)** — đủ để miền LÕI chốt md5 bản dưới đây và sinh đáp án. Mọi lời khai số của tác giả đo lại khớp
(sai khác chỉ do định nghĩa lật hơi khác). Code tất định (băm trùng bit), đối xứng gương ĐÚNG BIT (soi gương cả nhân vật →
lệch 0,0 mm), không ghi cứng theo model. Các vấn đề còn lại (mục 6) là chất lượng, không phải lỗi luật.

## 2. pytest (nguyên văn)
`python -m pytest -q -p no:cacheprovider bo_xuong/tests` → `153 passed in 27.69s`

## 3. Luật (đọc code + đo trên khung thật — luat.json)
| Lời khai | Đo | Kết luận |
|---|---|---|
| 3 vòng × 4 múi = 12 xương/khớp, 8 khớp | 8 luật × 12; lớp: chinh 54, xoan 24, sua 96 → **174** | ĐÚNG |
| vòng k xoay k/4 góc gập | `phan` = 0,25/0,5/0,75 (`_phu_vong.phan_vong`) | ĐÚNG |
| dải ±2r | `rong/ban_kinh` = 2,000 mọi khớp (`RONG`) | ĐÚNG |
| K đo trên da lúc thêm xương, kẹp ±0,15·r | `_phu_can.can_bang`; max\|K\| = 0,150 ở CẢ 8 khớp (chạm trần) | ĐÚNG (ghi chú: trần luôn chạm) |
| khớp cầu cùng luật | `_phu_khop.them_khop_cau` dùng `trong_so_vong`/`o_vong` chung | ĐÚNG |
| `them_sua_khop` ~2,1 s | 1,65 / 1,74 / 1,65 s (3 lần) | ĐÚNG |
| tất định | md5(da, khung, meta) 2 lần: `3cd0eb38…` = `3cd0eb38…` | ĐÚNG |
| không ghi cứng model | chỉ tra `ten_vrm`, không chỉ số đỉnh/tên riêng; hằng số là luật hình học | ĐÚNG |
| File ≤ 300 dòng, hàm ≤ 100 | dài nhất `_phu_nuong.py` 158 dòng; hàm dài nhất `them_khop_cau` 41 | ĐÚNG |
| tổng trọng số = 1 | lệch ≤ 4,9e-8 (float32) | ĐÚNG |
| nghỉ trùng lưới ≤ 1e-9 | mới 6,3e-8 m; LBS thuần không phụ cũng 6,6e-8 (trọng số float32) | ĐẠT so với LBS; ngưỡng 1e-9 không đạt được với float32 ở bất kỳ phương án nào |

## 4. Số đo lại (k=4; k=0 trùng tới ±0,01 % — bảng đủ trong `_thu/da/kiem_phu/so_do.json`)
Định nghĩa: V = thể tích đoạn −0,4…0,4 L xương dưới (có nắp) / nghỉ; lật = pháp tuyến ngược pháp tuyến nghỉ xoay theo xương
trội của da GỐC; xuyên = cặp tam giác không chung đỉnh cắt nhau, trừ số lúc nghỉ; nếp = cạnh nhị diện >60° mà nghỉ <30°;
giãn2/bẹp = diện tích tam giác >2× / <0,5×; lồi/lõm = đổi khoảng cách tới tâm khớp (bán kính đo như tác giả: khuỷu 7, gối 10,
háng 16, vai 12 cm); đẩy = lệch xa nhất so với LBS thuần. Mỗi ô: LBS · CŨ · MỚI.

| Tư thế (góc đo lại) | V | lật | xuyên | nếp | giãn2 | bẹp | cạnh max | lồi/lõm mm | đẩy mm | V thân % |
|---|---|---|---|---|---|---|---|---|---|---|
| khuỷu 45° | .988·.990·**1.001** | 0·0·0 | 0·0·0 | 0·0·0 | 0 | 0 | 1.10·1.10·1.09 | +0.2/−0.1 → **+1.1/0** | 3.5 | 0 |
| khuỷu 90° | .926·.948·**.986** | 17·14·**0** | 24·16·**0** | 16·12·0 | 0 | 49·63·**0** | 1.41·1.52·1.45 | +4.1/−1.6 → **+4.9/−0.2** | 18.6 | −0.04 |
| khuỷu 120° | .884·.923·**.928** | 40·48·**0** | 73·79·**0** | 18·24·0 | 0·4·1 | 35·61·22 | 1.51·1.86·1.66 | +9.6/−3.6 → **+5.2/−0.6** | 28.6 | −0.19 |
| khuỷu 140° | .863·**.909**·.885 | 42·56·**0** | 97·88·**27** | 15·29·5 | 0·17·6 | 31·45·50 | 1.53·2.12·1.81 | +14.3/−5.5 → **+5.2/−1.0** | 35.4 | −0.30 |
| gối 60° | .913·.959·**1.013** | 0 | 0 | 0 | 1·2·1 | 18·1·0 | 1.92·1.96·1.76 | +4.1/−2.7 → +5.0/−0.4 | 14.5 | −0.06 |
| gối 120° (thêm; thật 123,8°) | .789·.912·**.966** | 27·8·**0** | 59·69·**0** | 23·28·6 | 12·53·36 | 166·145·87 | 2.84·3.60·2.80 | +18.9/−12.3 → **+8.4/−2.4** | 48.5 | −0.74 |
| gối 140° | .770·.898·.939 | 38·27·**2** | 56·75·**62** | 29·40·12 | 13·64·44 | 182·155·113 | 2.97·4.04·3.04 | +24.2/−15.6 → +8.4/−3.2 | 59.4 | −1.07 |
| háng 45° | .976·1.038·1.004 | 6·0·**2** | 21·0·**1** | 8·4·9 | 31·39·17 | 69·53·35 | 2.99·3.09·2.93 | +3.2/−2.3 → 0/−2.5 | 12.9 | +0.02 |
| háng 90° | .830·1.054·1.004 | 113·87·**51** | 130·122·**89** | 22·48·43 | 98·124·95 | 179·130·96 | 4.64·5.18·5.51 | +12.6/−9.5 → 0/−5.3 | 53.1→**40.1** | +1.34→**+0.01** |
| vai 90° | .862·.898·**.954** | 0 | 0 | 0 | 15·16·10 | 0 | 3.46·3.82·2.60 | +1.8/−1.7 → +3.0/−0.4 | 10.2 | 0.00 |
| vai 150° | .698·.771·**.870** | 15·5·**0** | 40·0·0 | 15·10·0 | 31·55·**60** | 126·144·112 | 5.74·7.88·**4.79** | +8.2/−7.5 → +6.2/−2.0 | 31.5 | −0.04 |
| nghỉ | lệch lưới 6,3e-8 m (LBS 6,6e-8) | | | | | | | | | |
Bán kính 7 cm quanh tâm háng không có đỉnh nào (tâm háng nằm sâu) → lồi/lõm háng chỉ có ở bán kính 16 cm.

## 5. Bảng lời khai số
| Lời khai | Tác giả | Người kiểm | Kết luận |
|---|---|---|---|
| khuỷu 120 gồ | 9,6 → 5,2 mm | 9,6 → 5,2 | ĐÚNG |
| khuỷu 120 V | 0,923 → 0,928 (chưa đạt 0,94) | 0,923 → 0,928 | ĐÚNG (chưa đạt, đúng như khai) |
| khuỷu 120 lật/xuyên | 52/79 → 0/0 | 48/79 → 0/0 | ĐÚNG (lật cũ 48 vì thước lật khác) |
| gối 120 V | 0,912 → 0,966 | 0,912 → 0,966 | ĐÚNG |
| gối 120 gồ | 18,9 → 8,4 | 18,9 → 8,4 | ĐÚNG |
| háng 90 V thân | +1,34 → +0,01 % | +1,34 → +0,01 % | ĐÚNG |
| háng 90 đẩy | 53 → 40 (chưa đạt 25) | 53,1 → 40,1 | ĐÚNG |
| háng 90 lật/xuyên | 95/122 → 47/89 | 87/122 → 51/89 | ĐÚNG (±thước lật) |
| vai 150 V | 0,771 → 0,870 | 0,771 → 0,870 | ĐÚNG |
| vai 150 cạnh giãn | 7,88 → 4,79× | 7,88 → 4,79× | ĐÚNG |
| 174 xương / 153 passed / ~2,1 s | | 174 / 153 passed / 1,65–1,80 s | ĐÚNG |

## 6. Vấn đề còn lại (không chặn chốt; ghi cho DA-2.x)
1. **Vai khuếch đại lệch trái/phải của DỮ LIỆU** (vừa): tư thế đối xứng, lệch gương lớn nhất: LBS 0,05 mm, cũ 0,05/0,17,
   mới **2,56 mm (vai 90°) / 4,30 mm (vai 150°)** — vượt cổng "lệch T/P ≤ 0,05 mm". Khuỷu/háng mới ≤ 0,045 mm. Xem mục 7.
2. **Khuỷu 140°**: V mới 0,885 < cũ 0,909 (hồi quy V); xuyên 27 (LBS 97, cũ 88). K chạm trần 0,15 nên không bù đủ.
3. **Gối 140°**: xuyên 62 > LBS 56 (cũ 75); lật 2.
4. **Háng 45°**: lật 2, xuyên 1 (cũ 0/0). **Háng 90°**: lật 51, xuyên 89 vẫn cao (ảnh: nằm trong nếp bẹn, mặt trong đùi).
5. Vai 150 giãn>2 = 60 (LBS 31). K chạm trần ±0,15 ở cả 8 khớp → thể tích khuỷu/vai lớn vẫn hụt.

## 7. Mục bổ sung (1): 3–4 tam giác lật sau nách TRÁI khi đi bộ
- **Tái hiện ĐƯỢC** (`di_bo.py`, thước riêng, cả toàn thân chia bên x>2 cm / x<−2 cm), số lật mỗi khung (32 khung):
  mới: TRÁI 3–4 mọi khung, PHẢI 0 mọi khung (k0 = k4). Cũ: trái 4–7, phải 0–2. **LBS thuần: trái 20–24, phải 13–19.**
  Tam giác lật mới ở (0,152; 0,09–0,105; 1,38) = sau nách trái, xương trội `upper_arm.L_khop5/6/9`. So trái(f) với phải(f+F/2): vẫn lệch 3–4.
- **Code KHÔNG lệch**: soi gương cả nhân vật (x→−x, đổi tên .L/.R, đảo chiều tam giác; `guong3.py`) rồi chạy lại
  `them_xoan`+`them_sua_khop`+`nuong`: ban_kinh vai gương đổi chỗ đúng (L 48,3756 ↔ R 50,4652), biến dạng ở vai 90/150, khuỷu 120,
  háng 90 khớp gương **0,000000 mm**. Tức thứ tự múi/vòng, dấu trục, chia khi tranh nhau, argsort… đều đối xứng.
- **Nguồn lệch = DỮ LIỆU nguồn quanh vai**: 368 đỉnh mỗi bên (đều ở z 1,0–1,5 m) không có cặp gương trong 1e-5 m, lệch tới
  6,34 mm; trọng số gốc lệch gương tới 0,32 (62 đỉnh lệch > 0,01 quanh vai trái, xương `shoulder.L`/`spine.003` lệch 0,113);
  đầu `upper_arm.L` lệch gương 0,022 mm. Hông/đùi đối xứng hoàn toàn (lệch 0).
- **Vì sao xương phụ khuếch đại**: bán kính chi `ban_kinh` (trung bình r theo `nhuong` trên ~495 đỉnh vùng trộn, 83 % trọng lượng
  thuộc đỉnh không có cặp gương) ra L 48,4 / R 50,5 mm → `h = 2·ban_kinh` khác → trọng số từng đỉnh khác (múi vòng 3 lệch tới
  0,05) và bảng K khác (lệch tới 0,25). Đối xứng hoá da (chép trái→phải) chỉ kéo R về 49,2, đối xứng hoá cả lưới (cặp ≤ 3 mm) về 49,1.
- **Kết luận**: lỗi do **dữ liệu nguồn** (lưới + da vai lệch), xương phụ đúng luật nhưng NHẠY với nó; đi bộ không phải nguyên nhân
  (LBS thuần cũng lệch). Dòng nhạy: `bo_xuong/_phu_khop.py:94` (và `phu.py:94` cho bản lề)
  `ban_kinh = float((r * nhuong).sum() / nhuong.sum())`. **Đề xuất (không tự sửa)**: đo bán kính chi bền hơn theo luật chung —
  trung vị r của đỉnh thuần chi (w_dưới ≥ 0,5) trong lát |t| < 0,1·L, hoặc khi cả hai bên có luật thì dùng chung trung bình
  bán kính hai bên (chi đối xứng → một bán kính); sau sửa phải đo lại lệch gương vai ≤ 0,05 mm và lật đi bộ trái = phải.

## 8. Mục bổ sung (2): vai — tách phần do xương phụ (`vai.py`, k=4; LBS · CŨ · MỚI)
| Tư thế | V | lật | xuyên | giãn2 | bẹp | cạnh max | lệch gương mm |
|---|---|---|---|---|---|---|---|
| vai 90 không chia đòn | .862·.898·.954 | 0·0·0 | 0·0·0 | 15·16·10 | 0·0·0 | 3.46·3.82·2.60 | 0.05·0.05·2.56 |
| vai 90 chia 1/3 đòn | .988·.994·.996 | 0·0·0 | 0·0·0 | 19·25·28 | 5·6·7 | 3.27·2.74·2.69 | 3.59·3.59·3.59 |
| vai 150 không chia | .698·.771·.870 | 15·5·0 | 40·0·0 | 31·55·60 | 126·144·112 | 5.74·7.88·4.79 | 0.04·0.17·4.30 |
| vai 150 chia 1/3 | .939·.990·1.006 | 10·12·12 | 10·13·18 | 141·164·138 | 131·89·63 | 6.26·5.27·4.77 | 7.53·7.53·7.53 |
Đọc: khi chia đòn, phần lớn giãn (141) và lật (10) đã có ở LBS thuần → do **nhịp xương đòn** (động tác + da gốc đòn lệch
trái/phải: LBS đã lệch gương 7,5 mm). Phần do xương phụ ở vai 150 chia đòn: V 0,939→1,006, lật +2, xuyên +8, giãn2 −3, bẹp −68.
Không chia đòn: xương phụ chỉ có lợi (lật 15→0, xuyên 40→0) trừ giãn2 31→60 và lệch gương 4,3 mm (mục 7). Số của người kiểm khác
(V 1,098, lật 22, giãn 242) không tái hiện y hệt vì vùng đo khác; xu hướng khớp. Ghi chú: ở chế độ chia đòn tâm khớp đã dời
nên số "lồi" (35–71 mm) không có nghĩa và không đưa vào bảng.

## 9. Ảnh (`xuong/_thu/da/kiem_phu/`, mỗi ảnh 3 khung LBS | CŨ | MỚI, cắt 4; đỏ lật, tím xuyên, cam nếp)
- `khuyu_120_trong.png`/`_ngoai.png`: LBS/CŨ có mảng tím lớn ở nếp khuỷu (da cẳng tay chui vào bắp tay); MỚI: không màu,
  nếp gập tròn, có một chỗ thắt nhẹ ở mặt trong nhưng không gấp ngược; mỏm khuỷu hơi phồng đều.
- `goi_120_ben.png`/`_sau.png`: LBS/CŨ có dải tím dọc khoeo, CŨ thêm nếp cam; MỚI: khoeo lõm sâu dạng xoáy, 1–2 nếp cam nhỏ,
  không tím.
- `hang_90_ben.png`/`_truoc.png`: nhìn bên, MỚI mượt, bẹn cuộn tròn; nhìn trước thấy dải đỏ (lật) + tím mảnh ở mép trong bẹn
  của MỚI — chính là 51 lật/89 xuyên còn lại, nhỏ hơn hẳn mảng tím của LBS.
- `vai_150_truoc.png`/`_sau.png`: LBS có nếp tím ở nách, CŨ có vài điểm đỏ/cam ở nách; MỚI sạch, vai tròn hơn, nách hơi phồng.
- Ảnh tác giả `…\da_khop\anh\khuyu_120_trong_sau.png`: nếp khuỷu trơn, có dải tối (mặt trong lộ ra qua mép cắt), khớp mô tả.

## 10. md5 bản đã kiểm
```
ec498b7e73743b4ec653d9948f3e82a2 phu.py
90cf6b223d712542a46e431b83c7b6b7 _phu_can.py
ed0201565bd1d559c99c1145bf4f335f _phu_da.py
05539a5e53df4293a3366cf92c85d71c _phu_do.py
887c485775c71266705f62e1f200eb44 _phu_khop.py
80fff2a754537eb94560511c05f61f1f _phu_khop_do.py
164a6e8f5a96d79e0f3b3822dd38578b _phu_khop_gia.py
b2973f93cc87833d9b44f150e6eb120e _phu_luat.py
fa636478452e70f7f41b5c15b9b02ea0 _phu_nuong.py
ce8bb81ffb746affff37ec2b3daed83a _phu_ong.py
a2b4d295159031c7344ecd98bfe73450 _phu_tim_he_so.py
3d394e2257c24768e522e3196db84f81 _phu_tu_the.py
b080ec6979132c49dbdfb454b3a26a8b _phu_ve.py
a91d308d57a73d1591690c3281bf420d _phu_vong.py
16d2f6acac7aea1d72658c1f6459c78d tests/test_phu_that.py
56b827f3171e78d259c46eaf64115290 tests/test_phu.py
fab820d402ef0e08140965b0068b773b tests/test_phu_khop.py
```
Băm kết quả `them_sua_khop(them_xoan(nv))` (da+khung+meta): `3cd0eb385a8804e3aa7effe49eff5c7e`.

## 11. Số nền MỚI cho bảng A của `02_da.md` (có xương phụ mới, cắt 4; V · lật · xuyên · nếp · giãn>2 · bẹp<0,5 · lồi/lõm mm)
| Tư thế | Nền mới |
|---|---|
| khuỷu 45° | 1,001 · 0 · 0 · 0 · 0 · 0 · +1,1/0,0 |
| khuỷu 90° | 0,986 · 0 · 0 · 0 · 0 · 0 · +4,9/−0,2 |
| khuỷu 120° | 0,928 · 0 · 0 · 0 · 1 · 22 · +5,2/−0,6 |
| khuỷu 140° | 0,885 · 0 · 27 · 5 · 6 · 50 · +5,2/−1,0 |
| gối 60° | 1,013 · 0 · 0 · 0 · 1 · 0 · +5,0/−0,1 (7 cm) |
| gối 120° (thêm) | 0,966 · 0 · 0 · 6 · 36 · 87 · +8,4/−2,0 (7 cm) |
| gối 140° | 0,939 · 2 · 62 · 12 · 44 · 113 · +8,4/−2,8 (7 cm) |
| háng 45° | 1,004 · 2 · 1 · 9 · 17 · 35 · 0,0/−2,5 (16 cm) |
| háng 90° | 1,004 · 51 · 89 · 43 · 95 · 96 · 0,0/−5,3 (16 cm); V thân +0,01 % |
| vai 90° (không chia đòn) | 0,954 · 0 · 0 · 0 · 10 · 0 · +3,0/0,0 |
| vai 150° (không chia đòn) | 0,870 · 0 · 0 · 0 · 60 · 112 · +6,2/−0,9; cạnh max 4,79 |
| vai 150° (chia 1/3 đòn) | 1,006 · 12 · 18 · – · 138 · 63; cạnh max 4,77 |
| đi bộ | lật trái 3–4 / phải 0 mỗi khung (LBS 20–24 / 13–19) |
| nghỉ | lệch lưới 6,3e-8 m (giới hạn float32, như LBS) |
| lệch T/P (tư thế đối xứng) | khuỷu/gối/háng ≤ 0,045 mm; vai 2,56 (90°) / 4,30 mm (150°) |
Lưu ý: vùng đo của người kiểm có thể khác vùng SOI_DA cũ (nền cũ ở bảng A) — khi đưa vào bảng A cần ghi nguồn thước.

---

# Vòng 2 — chung bán kính + chung bảng K cho cặp gương (2026-12-10)

**Kết luận: ĐƯỢC CHÉP 6 file vào `bo_xuong`** — kèm một điều kiện: miền ĐỘNG phải sửa ngưỡng
`test_dong_vai.py::test_that_vai_gio_tay[90.0]` (xem dưới), nếu không pytest bản thật sẽ thêm một test hỏng.

Bản kiểm: `xuong/_thu/da/kiem_phu_v2/goi/bo_xuong` = `bo_xuong` thật lúc kiểm (đã đồng bộ lại `tests/test_dong_gap.py`) +
6 file của tác giả (md5 trùng lời khai). "Trước" = `bo_xuong` thật (phần phụ vẫn đúng md5 vòng 1). Cùng thước vòng 1, đo
thêm cả bên PHẢI. Số liệu: `xuong/_thu/da/kiem_phu_v2/{truoc,sau}/*.json`, bảng đủ `kiem_phu_v2/so_sanh.md`.

## pytest
- Bản kiểm: `2 failed, 215 passed in 30.83s`
- Bản thật cùng lúc: `1 failed, 210 passed in 31.27s`
- Hỏng ở cả hai bản: `test_dong_khuyu.py::test_that_da_khuyu_va_khoang_ho_tay_hong` (miền ĐỘNG, có sẵn).
- Chỉ hỏng ở bản kiểm: `test_dong_vai.py::test_that_vai_gio_tay[90.0]`: V phải 0,9951 phải ≥ V bản không chia 0,9763 + 0,02,
  hụt 0,0012 vì bản không chia cũng tốt lên nhờ xương phụ đối xứng. V phải vẫn trong [0,92; 1,05]: ngưỡng test cũ, không phải hỏng da.

## Đọc code
Luật chung: tra `ten_vrm` (left/right), chỉ ghép khi xương nghỉ là ảnh gương (đầu ≤ 5 % độ dài, hướng ≤ 0,05). Không có
tên riêng, không chỉ số đỉnh. Ca biên (`bien_guong.py`) chạy đúng, không lỗi:
- chỉ một bên: đo riêng (vai trái 48,376 mm như vòng 1);
- dời cả tay phải 5 cm: không ghép, hai bên đo riêng;
- không có `ten_vrm`: không thêm xương sửa nào.

`_phu_vong.py` có kết thúc dòng CRLF (chỉ khác kiểu).

## Lời khai
| Lời khai | Tác giả | Người kiểm | Kết luận |
|---|---|---|---|
| md5 6 file | như đề | trùng | ĐÚNG |
| pytest bản sao | 170 passed | bản kiểm (= thật + 6 file): 2 failed, 215 passed | ĐÚNG phần xương phụ; thêm 1 test ĐỘNG hỏng (trên) |
| lệch gương vai 90° | 2,56 → 0,048 | 2,557 → 0,048 | ĐÚNG |
| lệch gương vai 150° | 4,30 → 0,089 (k4) / 0,039 (k0) | 4,299 → 0,090 / 0,039 | ĐÚNG (k4 vẫn > 0,05) |
| lật đi bộ T/P | vẫn 3–4 / 0; LBS lật đúng 4 tam giác đó | 3–4 / 0; tập lật trái bản mới ⊆ tập lật trái LBS ở mọi khung | ĐÚNG |
| vai V T/P 90° | 0,954/0,888 → 0,954/0,936 | y hệt | ĐÚNG |
| vai V T/P 150° | 0,870/0,751 → 0,872/0,819 | y hệt | ĐÚNG |
| thể tích toàn thân | +0,08–0,09 % | vai 90 +0,076, vai 150 +0,091 | ĐÚNG |
| hồi quy không đổi | khuỷu140 0,885/27; gối140 62; háng45 2/1; háng90 51/89; vai150 giãn 59 | y hệt | ĐÚNG |
| số đã đạt không xấu | khuỷu120 0,928/5,2/0/0; gối120 0,966/8,4; háng90 +0,01 % | y hệt (hai bên, k0 và k4) | ĐÚNG |
| nghỉ | 5,7e-8 | 5,72e-8 (k4), 6,13e-8 (k0) | ĐÚNG |
| tất định / 174 xương | | trùng bit / 174 | ĐÚNG |
| thời gian ~1,75 s | | 2,03–2,15 s (máy chạy song song bản trước 1,97–2,12 s) | chưa kết luận (máy bận); không chậm hơn bản trước |
| file ≤ 133 dòng | | `_phu_can.py` 133 | ĐÚNG |

## Ô XẤU ĐI (trước → sau)
Mọi tư thế khuỷu, gối, háng ở cả hai bên, k0 và k4: KHÔNG đổi. Chỉ vai bên PHẢI đổi, do "K lấy max hai bên":
- vai 90° phải: gồ 0,5 → 2,9 mm. Bằng bên trái (3,0), nghĩa là hai bên giờ phồng như nhau.
- vai 150° phải: gồ 2,0 → 6,3 mm (trái 6,3); lật 8 → 12 (LBS thuần 27, bản cũ 17); giãn>2 22 → 37 (trái 59).
- vai 150° chia đòn, phải: giãn>2 121 → 127, bẹp 60 → 62 (vòng 1 xếp vào phần do nhịp xương đòn).

"K max" không đẩy bên nào quá bên kia: gồ phải lên ngang trái, không vượt.

Chia 1/3 xương đòn: lệch gương 3,59 / 7,53 mm không đổi. Lệch này có sẵn ở LBS thuần, do da nguồn ở xương đòn lệch.

## Ảnh vòng 2
`xuong/_thu/da/kiem_phu_v2/sau/*.png`, bên trái. Đã xem lại ảnh: giống vòng 1.
- khuỷu 120°: nếp sạch, không lật/xuyên.
- gối 120°: khoeo xoáy, có 1 nếp cam nhỏ.
- háng 90° nhìn trước: dải đỏ mảnh ở mép trong bẹn (51 lật).
- vai 150°: sạch.

## Số nền mới cho bảng A `02_da.md` (bản vòng 2, cắt 4; trái / phải)
| Tư thế | V | lật | xuyên | giãn>2 | bẹp | gồ mm | lệch gương mm |
|---|---|---|---|---|---|---|---|
| khuỷu 45° | 1,001 / 1,001 | 0/0 | 0/0 | 0/0 | 0/0 | 1,1 / 1,1 | 0,02 |
| khuỷu 90° | 0,986 / 0,986 | 0/0 | 0/0 | 0/0 | 0/0 | 4,9 / 4,9 | 0,04 |
| khuỷu 120° | 0,928 / 0,927 | 0/0 | 0/0 | 1/2 | 22/19 | 5,2 / 5,2 | 0,04 |
| khuỷu 140° | 0,885 / 0,885 | 0/0 | 27/26 | 6/4 | 50/53 | 5,2 / 5,2 | 0,04 |
| gối 60° | 1,013 / 1,012 | 0/0 | 0/0 | 1/1 | 0/0 | 5,1 / 5,1 | 0,01 |
| gối 120° (thêm) | 0,966 / 0,965 | 0/0 | 0/0 | 36/36 | 87/88 | 8,4 / 8,4 | 0,01 |
| gối 140° | 0,939 / 0,937 | 2/2 | 62/56 | 44/46 | 113/115 | 8,4 / 8,4 | 0,01 |
| háng 45° | 1,004 / 1,004 | 2/2 | 1/0 | 17/16 | 35/34 | 0,0 / 0,0 | 0,01 |
| háng 90° | 1,004 / 1,003 | 51/54 | 89/80 | 95/98 | 96/100 | 0,0 / 0,0 | 0,01 |
| vai 90° (không chia) | 0,954 / 0,936 | 0/0 | 0/0 | 10/2 | 0/0 | 3,0 / 2,9 | 0,048 |
| vai 150° (không chia) | 0,872 / 0,819 | 0/12 | 0/0 | 59/37 | 107/100 | 6,3 / 6,3 | 0,090 (k0 0,039) |
| vai 90° (chia 1/3) | 0,996 / 0,958 | 0/0 | 0/0 | 28/27 | 7/7 | – | 3,59 (do LBS) |
| vai 150° (chia 1/3) | 1,006 / 0,917 | 12/13 | 18/19 | 138/127 | 61/62 | – | 7,53 (do LBS) |
| đi bộ | lật trái 3–4 / phải 0 mỗi khung (⊆ lật LBS thuần, do dữ liệu) | | | | | | |
| nghỉ | lệch lưới 5,7e-8 m | | | | | | |
