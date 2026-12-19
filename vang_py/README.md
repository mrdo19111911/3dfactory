# vang_py — sinh file đáp án (golden) từ Python cho bộ Rust đối chiếu

## Cách chạy (từ `D:\single-person-v4`)
```
set OPENBLAS_NUM_THREADS=1 & set PYTHONIOENCODING=utf-8 & set PYTHONPATH=D:/single-person-v4
python xuong/vang_py/chung.py --tu_thu      # tự thử hạ tầng; dòng cuối OK, mã thoát 0
python xuong/vang_py/sinh_<mien>.py          # mỗi miền một script, ghi vào xuong/vang/<mien>/
```
Trong `sinh_<mien>.py`: `import chung` (cùng thư mục, nằm trong sys.path khi chạy script).

## Định dạng file: `xuong/vang/<mien>/<ca>.npz`
- Ghi bằng `np.savez` KHÔNG nén, mở được bằng `np.load(allow_pickle=False)`.
- Gốc thư mục: biến môi trường `XUONG_VANG` nếu có, không thì `xuong/vang`.
- Khoá cố định: `_dinh_dang`="xuong.vang", `_phien_ban`=1 (int32), `_truc`="gltf"|"py",
  `_mo_ta` = chuỗi JSON (`lenh`, `ngay`, tuỳ chọn `tep_nguon` [{duong_dan, kich_thuoc, bam}], mục khác).
- Đầu vào `vao.<tên>`, đầu ra `ra.<tên>`; `<tên>` chỉ gồm `[A-Za-z0-9_]`, được ngăn đoạn bằng dấu chấm
  (vd `ra.khung.nghi`). Tên miền/ca chỉ `[a-z0-9_]`.
- Kiểu: chuỗi / danh sách chuỗi → `<U`; float32/float64 giữ nguyên; số nguyên ≤ 32 bit (và uint8/16) → int32,
  int64/uint32/uint64 → int64; bool giữ. Từ chối object, bytes, complex, float16, big-endian; Fortran → C-order.
- Số vô hướng (số/bool) trong `vao.*`/`ra.*` được lưu shape (1,), KHÔNG phải (); chuỗi vô hướng và khoá `_*`
  (kể cả `_phien_ban`) giữ shape (). Hành vi đã chốt, golden hiện có dựa vào nó.
- `mo_ta` đưa sẵn `lenh`/`ngay` (vd từ `mo_ta_chuan`) thì giữ nguyên; thiếu mới tự điền.

## Đổi trục (Python z lên, mặt −y → glTF y lên, mặt +z)
`C = [[1,0,0],[0,0,1],[0,-1,0]]`, det = 1.
- `doi_truc_diem(p)`, `doi_truc_huong(v)`: (x, y, z) → (x, z, −y). Ngược: `doi_truc_nguoc_diem`.
- `doi_truc_ma_tran(M)`: `C4 @ M` cho ma trận thế giới của xương; hệ cục bộ xương KHÔNG đổi.
- `doi_truc_quat(q)`: quaternion THẾ GIỚI (x, y, z, w) → (x, z, −y, w). Quaternion cục bộ
  (`ChuyenDong.xoay`) KHÔNG đổi; `tinh_tien` chỉ đổi ở xương gốc.
- Thứ tự quaternion mọi nơi: (x, y, z, w), trùng `bo_xuong`.

## Quy ước
- Ghi `truc="py"` nếu lưu dữ liệu ở hệ Python (so golden từng bước), `"gltf"` nếu đã đổi trục.
- Dùng `mo_ta_chuan(lenh, [file nguồn])` để ghi mã băm sha256/md5 của file nguồn vào `_mo_ta`.
- Đọc lại: `vao, ra, mo_ta, truc = chung.doc_vang(mien, ca)`.
