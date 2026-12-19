# Hai dáng cực trị thanh trượt (DA-5.1): dang_cuc_tri_1 / dang_cuc_tri_2

Do miền NGUON cấp theo `xuong/ke_hoach/yeu_cau/da_gui_nguon.md`. Nguồn duy nhất là Antonia E, tức nguồn mặc định
của `bo_xuong.ghep.nap_nguon` (`newcharmorph/du_lieu/antonia_e.npz`). Không dùng model khác hay MB-Lab.

## Sinh lại

```
cd D:\single-person-v4
OPENBLAS_NUM_THREADS=1 PYTHONIOENCODING=utf-8 PYTHONPATH=D:/single-person-v4 python xuong/vang_py/sinh_nguon_dang.py
```
Script phụ: `xuong/vang_py/_sinh_nguon_dang_chon.py`. Chạy mất khoảng 3 s, và hai lần chạy cho ra md5 trùng nhau
(`_mo_ta.ngay` và giờ ghi trong zip lấy theo ngày sửa của `antonia_e.npz`).

## Định dạng

- `dang_cuc_tri_{1,2}.npz` có định dạng `xuong.vang` v1 và `_truc = gltf`, với đổi trục (x,y,z)py → (x,z,−y).
- Khoá `vao.*` trùng `lbs_antonia.npz` cả về tên lẫn dtype: `dinh` f64, `tam` i32, `da.{con_tro,xuong,trong_so}`,
  `khung.{ten,cha,nghi,dai,lop,vrm_ten,vrm_xuong}`. Hai file không có khoá tư thế (`vao.xoay.*`, `ra.dinh.*`).
- Hai file dựng bằng đúng đường ống của `lbs_antonia`: `tu_newcharmorph(gia_tri, ha_tay_do=50,
  so_xuong_moi_dinh=0)`. Nghĩa là tay đã hạ 50° (chữ A) và da gốc không cắt (k = 0). Script tự kiểm rằng với
  thanh trượt mặc định, đường ống này cho ra đúng `vao.*` của `lbs_antonia.npz`, trùng tuyệt đối.
- Thêm các khoá `ra.chieu_cao_m`, `ra.cao_dau_m`, `ra.ti_le_dau`, `ra.thanh.ten`, `ra.thanh.gia_tri`. Đây là số
  đo ở hệ Python, đơn vị mét.
- `dang_cuc_tri_{1,2}.json` là tham số `newcharmorph.tham_so` v1, chỉ có `gia_tri`; thanh nào không ghi thì lấy
  mặc định 0. Muốn dựng lại lưới thì gọi `tu_newcharmorph(nv, P.gia_tri, ha_tay_do=50, so_xuong_moi_dinh=0)`. Bản
  JSON không ghi việc hạ tay.

## Cách đo

- **Chiều cao** = z lớn nhất − z nhỏ nhất của lưới nghỉ (sau khi hạ tay), đơn vị mét.
- **Cao đầu** = khoảng z của các đỉnh có xương trội (trọng số lớn nhất) là xương VRM `head`, tức từ đỉnh đầu
  xuống cằm.
- **Tỉ lệ đầu** = cao đầu / chiều cao.
- **Tam giác đảo** = số tam giác có pháp tuyến ngược chiều (tích vô hướng < 0) với tam giác cùng chỉ số của
  Antonia mặc định. Cả hai lưới đều ở tư thế nghỉ.

## Số liệu (từ lần chạy thật)

| dáng | chiều cao (m) | cao đầu (m) | tỉ lệ đầu | so với mặc định | số thanh | thanh kịch biên | tam giác đảo | md5 npz | md5 json |
|---|---|---|---|---|---|---|---|---|---|
| mặc định (`lbs_antonia`) | 1,7468 | 0,2372 | 0,1358 | 1,000 | 0 | 0 | — | — | — |
| `dang_cuc_tri_1` | 2,0710 | 0,2497 | 0,1206 | 0,888 | 96 | 96 | 7 / 71 980 | `95e2586642aac281ecbd410f93ba13a2` | `3b9dc5f999caea42c29b7d7a6cfa0222` |
| `dang_cuc_tri_2` | 1,4859 | 0,2115 | 0,1423 | 1,048 | 94 | 77 | 0 / 71 980 | `b125487d9d7c9c74d2d2d835eacd2feb` | `34f636409f46dcd87f65a52ba787c134` |

Cả hai dáng có cùng 36 030 đỉnh, cùng 71 980 tam giác (trùng từng chỉ số với Antonia), cùng 54 xương và không có
NaN. Mọi giá trị đều nằm trong `[nho_nhat, lon_nhat]`, nên `thanh_da_kep` không đổi giá trị nào.

## Thanh nào đẩy tới đâu, và vì sao

### Dáng 1: cao, to, đầy đặn (mọi thanh được đẩy đều kịch biên trên)

- **Độ dài**, đẩy tới `lon_nhat` để người cao nhất có thể:
  - `MR dai canh tay|cang tay|ban tay|cang chan|ban chan L/R` = +3,5;
  - `MR dai dui L/R` = +1,5;
  - `MR cao mat ca L/R` = +2;
  - `MR dai than duoi`, `MR dai than tren` = +1,5;
  - `MR dai co` = +2.
- **Bề rộng**: `MR rong vai`, `MR rong hong` = +1.
- **Vòng**, đẩy tới `lon_nhat` cho dáng to: 73 thanh `MR chu vi *` (tay, chân, cổ) = +3, `MR ngang than *` = +5,
  `MR day truoc|day sau than *` = +3.
- **Thanh CharMorph đầy đặn**, đều = +1, không thanh nào dính tới đầu hay tuổi: `Chubby body only`, `Breast big`,
  `Thigh full`, `Calf full`. Dùng `Chubby body only` thay cho `Chubby` vì `Chubby` làm đầu to thêm 6 %.
- Không đẩy `MR cao dau` (giữ 0) để không làm đổi tỉ lệ đầu.

Ghi chú: tỉ lệ chân của dáng này lệch khỏi tự nhiên, vì cẳng chân dài thêm khoảng 15 cm còn đùi chỉ thêm khoảng
7 cm. Đó là đúng "cực trị hợp lệ" của bộ thanh.

### Dáng 2: thấp, mảnh, người lớn

- **Vòng và bề rộng**, đẩy tới `nho_nhat`: 73 thanh vòng (−3 / −5 / −3), `MR rong vai`, `MR rong hong` = −1.
- `Thin` = +1 (chỉ dùng `Thin`; không cộng thêm `Thin body only` để khỏi tính chồng hai lần).
- `MR cao dau` = −1, nghĩa là đầu thấp hơn. Đây là phía người lớn, vì trẻ em có đầu to so với thân. Thanh này đổi
  0,934× tỉ lệ đầu khi đứng riêng.
- **Độ dài**, gồm 17 thanh như dáng 1 (L/R cộng thân và cổ), được đặt bằng **α · nho_nhat** với **α = 0,75**.
  - Đẩy hết (α = 1) thì người chỉ cao 1,405 m và tỉ lệ đầu bằng 1,096× mặc định, vượt ngưỡng 1,05×.
  - Vì vậy script **lùi thanh chiều cao lại**: tìm nhị phân trên lưới 0,01 để lấy α lớn nhất vẫn thoả cao ≥ 1,45 m
    và tỉ lệ đầu ≤ 1,05 × mặc định. Kết quả là α = 0,75, cao 1,486 m, tỉ lệ đầu 1,048×.
  - Ràng buộc chặn trước là tỉ lệ đầu, không phải chiều cao.
  - Giá trị cụ thể: dài tay, chân, bàn = −2,625; `MR dai dui` = −1,125; `MR cao mat ca` = −1,5; `MR dai than *` =
    −1,125; `MR dai co` = −1,5.

### Thanh cố ý KHÔNG đẩy (giữ mặc định 0) ở cả hai dáng

- **Tuổi và dáng trẻ**: `Young*`, `Face young`, `Old*`, `Face old`, `Petite*` (nghĩa "nhỏ nhắn" có thể kéo về
  dáng trẻ), `Head big` (phía + là đầu to, dáng trẻ), `Arms petite`, `Hands petite`, `Foot petite`.
- **Không chắc nghĩa**: `Distort 1/2`, `Neanderthal*`, `Athletic*`, `Pear`, `Hourglass`, `Hair for Fenrissas
  Anna`, các thanh `PBM-*`, `Skin relax`.
- **Chi tiết mặt** (`MR mat *`, các thanh CharMorph của mắt, mũi, môi…) và 324 thanh nét mặt `NM *`: không liên
  quan tới cao/thấp/to/mảnh.
- **Meta, kiểu thân, ti_le, tinh_tien**: không dùng, vì `tu_newcharmorph` chỉ nhận `gia_tri`.

## Tự cắt lúc nghỉ

Đo bằng một script nháp, không nằm trong script sinh. Cách đo:
- Đếm các cặp tam giác cắt nhau thật bằng Möller (hàm `giao_cap` của `models/E4/wrap/xoa_giao/giao_tam_giac.py`,
  chỉ import để dùng, không sửa), với eps = 1e-6.
- Lọc sơ bộ các cặp bằng lưới ô 1 cm.
- Ghi nhận vùng theo xương trội của tam giác.

| dáng | cặp cắt nhau | so với mặc định | phần tăng thêm |
|---|---|---|---|
| mặc định | 2 005 | — | gần hết nằm ở đầu (1 537, do mắt/răng/miệng ghép), ngón chân (398) và đầu ngón tay |
| `dang_cuc_tri_1` | 2 058 | +53 | nách: `shoulder.L`–`upper_arm.L` 32, `upper_arm.R` 12 (tay to + thân rộng, tay hạ 50°) |
| `dang_cuc_tri_2` | 2 015 | +10 | `goc`–`goc` 24 (vùng hông/háng khi thân hẹp hết mức) |

Không có hỏng hàng loạt. Phần cắt nhau tăng thêm nhỏ, khu trú ở nách (dáng 1) và hông (dáng 2). DA có thể thấy các
chỗ này trong cổng.

## Chưa chắc

- Ngưỡng "tam giác đảo ≤ 0,1 %" do NGUON tự đặt làm cổng tự kiểm.
- Cách đo "cao đầu" theo xương trội `head` là quy ước của NGUON, và chỉ dùng để so tương đối với mặc định.
