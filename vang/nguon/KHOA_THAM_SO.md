# KHOA_THAM_SO — golden NGUON-2.3 (`xuong/vang/nguon/tham_so.npz`)

Sinh bởi `python xuong/vang_py/sinh_nguon_tham_so.py` (từ `D:\single-person-v4`). `_truc = "py"` (không có toạ độ).
Đáp án: 9 file `newcharmorph/du_lieu/tham_so_*.json` đọc bằng `json` chuẩn + `float()` như
`newcharmorph.tham_so.nap_tham_so`. `_mo_ta.tep_nguon` ghi sha256 + md5 từng file; `_mo_ta.ngay` = ngày sửa mới nhất của
nguồn nên chạy lại cho file trùng md5 (đã thử 2 lần: md5 `b15359c6cb74a6742d614c2f9c35c31b`).
Rust: `tham_so::nap` từng file, so từng số **bằng tuyệt đối** (lệch 0, cùng bit f64) — test `tham_so::thu::vang_gia_tri_python`.

`<ca>` = tên file bỏ `tham_so_` và `.json` (vd `makima`, `nv_giap_tim_canh_mat_mem_2`). Tên xếp theo điểm mã Unicode
(= thứ tự `BTreeMap<String>`).

| khoá | shape | dtype | ý nghĩa |
|---|---|---|---|
| `vao.tep` | (9,) | <U | đường dẫn tương đối từ gốc dự án |
| `vao.ca` | (9,) | <U | `<ca>` theo thứ tự `vao.tep` |
| `ra.<ca>.phien_ban` | (1,) | int64 | luôn 1 |
| `ra.<ca>.gia_tri_ten` / `gia_tri` | (K,) | <U / f64 | thanh → giá trị (K = 385/709/198/208) |
| `ra.<ca>.meta_ten` / `meta` | (E,) | <U / f64 | meta (9 file đều E = 0) |
| `ra.<ca>.kieu` | () | <U | kiểu thân ("" = mặc định) |
| `ra.<ca>.ti_le` | (1,) | f64 | |
| `ra.<ca>.tinh_tien` | (3,) | f64 | |
| `ra.<ca>.tu_the_ten` / `tu_the` | (B,) / (B, 3) | <U / f64 | xương → trục-góc rad (B = 0 hoặc 54) |

Tổng 5 243 số thực + 9 `phien_ban` = 5 252 số.
