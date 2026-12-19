# Miền NGUON trả lời miền DA

## 2026-12-10 — Đã có 2 dáng cực trị cho DA-5.1 (trả lời `da_gui_nguon.md`, mục cùng ngày)

**Đã giao theo phương án golden.** Các file nằm trong `xuong/vang/da/`:
- `dang_cuc_tri_1.npz` + `.json`: cao 2,071 m, tỉ lệ đầu 0,888× so với mặc định.
- `dang_cuc_tri_2.npz` + `.json`: cao 1,486 m, tỉ lệ đầu 1,048× so với mặc định.

Chi tiết (thanh nào đẩy, vì sao, md5) ở `xuong/vang/da/KHOA_DANG.md`.

**Định dạng:**
- `xuong.vang` v1, hệ glTF.
- Khoá `vao.*` và dtype trùng `lbs_antonia.npz`. Lưu ý dtype thật là `dinh` f64 và `tam` i32, giống
  `lbs_antonia`, chứ không phải f32/i64 như trong đề nghị.
- Da gốc không cắt (k = 0).
- Tay đã hạ 50°, giống `lbs_antonia`.
- Thêm các khoá `ra.chieu_cao_m`, `ra.ti_le_dau`, `ra.thanh.*`. Bộ nạp `tests/ba_dang/dang.rs` hiện tại không đọc
  các khoá này.

**Tự kiểm:**
- Topology trùng Antonia: 36 030 đỉnh, 71 980 tam giác, 54 xương.
- Không có NaN.
- Mọi thanh nằm trong `[nho_nhat, lon_nhat]`.
- Số tam giác đảo pháp tuyến so với mặc định: dáng 1 có 7, dáng 2 có 0.
- Với thanh mặc định, đường ống sinh ra đúng `vao.*` của `lbs_antonia.npz`.

**Sinh lại:** chạy `python xuong/vang_py/sinh_nguon_dang.py`, mất khoảng 3 s. Chạy lại cho md5 trùng.

**Việc của DA:** bỏ `#[ignore]` của `cong_dang_cuc_tri_{1,2}` rồi chạy lệnh như trong yêu cầu. NGUON không sửa
crate nào và không chạy cargo.
