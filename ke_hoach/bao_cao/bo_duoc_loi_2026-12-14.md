# Danh sách "bỏ được" — miền Lõi–nguồn (2026-12-14)

Chỉ là danh sách — chưa xoá gì; cần người dùng duyệt từng dòng.

Phạm vi: crate `xuong-kieu`, `xuong-nguon`, `xuong-vang`, `xuong-npz`, `xuong-loi` + `vang_py/` (chung, kiem_chot, so_vang, sinh_loi*, sinh_nguon*). Không đụng `xuong-vang/src/goc.rs`, `lib.rs` và các file đang được agent khác sửa (không kết luận về chúng). Golden `.npz`, biên bản, và mọi thứ `kiem/cong/loi.toml`, `nguon.toml` gọi đều bị loại trừ.
Cách kiểm: script Python đếm token (`\w+`) trên toàn bộ `*.rs` của xuong/ (trừ target), tách riêng phần không-test (bỏ `#[cfg(test)]`, `*_thu.rs`, `*_vang.rs`, `tests/`, `examples/`); cộng Grep thủ công từng ứng viên trên `crates kiem ke_hoach`.

## 1. Hàm/struct/const không ai gọi

| đường dẫn:dòng | loại | số dòng | bằng chứng | rủi ro | mức chắc |
|---|---|---|---|---|---|
| crates/xuong-nguon/src/doi_truc.rs:37 `huong_nguoc_d` | hàm pub | 3 | `Grep -w huong_nguoc_d crates kiem` → chỉ chính dòng định nghĩa; không có test, không có crate khác | thấp (chỉ là bí danh của `diem_nguoc_d`) | chắc | **ĐÃ BỎ 2026-12-14**
| crates/xuong-nguon/src/doi_truc.rs:63 `huong_nguoc` | hàm pub | 3 | `Grep -w huong_nguoc crates kiem` → chỉ định nghĩa | thấp | chắc | **ĐÃ BỎ 2026-12-14**
| crates/xuong-nguon/src/doi_truc.rs:28,31 `ma_tran_d`, `quat_d` | hàm pub, chỉ test dùng | 6 | Grep: chỉ `doi_truc_thu.rs:46,59,60,73,77`; không dùng ở code thường hay crate khác | phải sửa `doi_truc_thu.rs` (đang dùng làm đối chứng f64) | cần hỏi |
| crates/xuong-nguon/src/doi_truc.rs:40,43,69,110,136 `ma_tran_nguoc_d`, `quat_nguoc_d`, `quat_nguoc`, `nhan_vat_nguoc`, `chuyen_dong_nguoc` | hàm pub, chỉ test dùng (cụm đổi trục ngược) | ~17 | Grep: chỉ `doi_truc_thu.rs:59-63,93-134` (test khứ hồi); crate khác không gọi. (`diem_nguoc`, `ma_tran_nguoc` còn dùng ở `tu_the_doi_thu.rs:44`, `dung_vang.rs:51` — giữ) | mất test khứ hồi `nghich_gan_doi_va_khu_hoi`; plan 01_loi_nguon.md §3 liệt kê interface | cần hỏi |

Không có const/struct nào khác không ai dùng. Các `pub fn` còn lại chỉ-test-dùng (`tham_so_gia`, `trong_so_tham_so`, `vang_mau`, `nua_ngang_got/mui`…) đều có nơi gọi thật (xuong-dong-tac examples, thanh_vang, tests…) hoặc là helper test công khai — giữ.

## 2. `#[allow(dead_code)]` / `#[allow(unused…)]`

Không có. `Grep "allow("` trên 5 crate (src, tests, examples) → 0 kết quả.

## 3. Bản lặp trong miền

| đường dẫn:dòng | loại | số dòng | bằng chứng | rủi ro | mức chắc |
|---|---|---|---|---|---|
| xuong-nguon/src/doc_mat_vang.rs:16, doc_ncm_thu.rs:106, tham_so_thu.rs:7, tests/do_thoi_gian.rs:24 | bản lặp: bọc `fn goc_du_an() { xuong_vang::goc_du_an() }` | ~16 (4×4) | Grep `fn goc_du_an` → 5 nơi, thân y hệt `xuong_vang::goc_du_an()` (thanh_vang.rs:29 là bản `pub(crate)` thứ 5, được dùng chung — giữ) | thay bằng `use xuong_vang::goc_du_an;`; cần soát các file đang bị sửa | chắc |
| xuong-nguon/src/tu_the_ncm_vang.rs:13-19 (`phang` ĐÃ BỎ 2026-12-14; `dvec3` GIỮ vì khác chữ ký) | bản lặp của `khung_luat_vang.rs:22-29` (pub(crate), thân giống hệt) | ~8 | đọc cả hai: `v.f64(k).chunks(3).map(DVec3::from_slice)` và `flat_map(to_array)` | dùng lại bản pub(crate) | chắc | **ĐÃ BỎ 2026-12-14**
| xuong-nguon/src/doc_mat_vang.rs:57, ten_vrm_vang.rs:11 `nap_vang` | bản lặp gần của `thanh_vang.rs:13` (pub(crate)); ten_vrm_vang cố định ca `ten_vrm` | ~10 | Grep `fn nap_vang` → 3 nơi, cùng ý nạp golden nguon + in BỎ QUA | chỉ khác chút thông điệp | cần hỏi |
| xuong-nguon/src/doc_mat_thu.rs:15,19, doc_ncm_kiem_thu.rs:18-27, doc_ncm_thu.rs:16-25 (`i32s`,`i64s`,`chuoi`,`mot`) | helper test lặp giữa 3 file `_thu.rs` | ~12 | Grep `fn i32s` → 3 nơi, cùng dựng `MangNd` | gộp phải thêm mod test chung (thêm code) — lợi ít | cần hỏi |
| xuong-kieu/tests/vang_da.rs:12 `u32s` | bản lặp của `tests/chung/mod.rs:22` | 4 | cùng thân `v.i64(k)…as u32`; vang_da không `mod chung` | phải thêm `mod chung` (có item không dùng → cảnh báo) | cần hỏi |

Không tìm thấy hàm trùng thân ≥ 4 dòng nào khác (băm thân hàm, bỏ tên, trong 5 crate). `Lcg`/`Ngau` (doi_truc_thu, do_thoi_gian, toan_thu) khác thân → không phải bản lặp.

## 4. Test trùng nhau

Không có mục nào chắc chắn (chưa thấy hai test cùng khẳng định trên cùng dữ liệu; không liệt kê mục chỉ nghi ngờ).

## 5. File/mod không được khai báo

Không có. Mọi `*.rs` trong `src/` đều khai báo qua `mod` hoặc `#[path]` (kể cả `*_thu.rs`, `*_vang.rs`, `*_tep/_doc/_goi…`); script quét `#[path]` + `mod x;` → 0 file mồ côi.

## 6. `vang_py/` (Lõi/Nguồn)

| đường dẫn | loại | số dòng | bằng chứng | rủi ro | mức chắc |
|---|---|---|---|---|---|
| vang_py/kiem_chot.py | file script | 145 | không `import`/gọi từ file .py nào; không có trong `kiem/cong/*.toml`; chỉ được nhắc ở `vang/CHOT_PYTHON.md:10,12` (hướng dẫn chạy tay) và biên bản cũ | mất công cụ kiểm bản Python đã chốt (tài liệu sẽ trỏ vào file không còn) | cần hỏi |

`Grep def/class/CONST` xuất hiện 1 lần trong 34 file Python của miền → 0 kết quả (không hàm/hằng chết). `so_vang.py` không ai `import` nhưng được `nguon.toml`/`loi.toml` chạy trực tiếp → giữ.

## Tổng kết

- Dòng bỏ được: **chắc ≈ 33** (huong_nguoc ×2 = 6; goc_du_an ×4 = 16; phang/dvec3 = 8; làm tròn), **cần hỏi ≈ 196** (doi_truc test-only ≈ 23; nap_vang ≈ 10; i32s… ≈ 12; u32s 4; kiem_chot.py 145; còn lại làm tròn).
- Tổng dòng hiện có của miền: **14.105 .rs + 3.358 .py = 17.463**. Cách đếm: `find crates/xuong-{kieu,nguon,vang,npz,loi} -name '*.rs' -not -path '*/target/*' | xargs cat | wc -l` (14.105) và `cat vang_py/{chung,kiem_chot,so_vang,sinh_loi}.py vang_py/_sinh_loi_*.py vang_py/{sinh,_sinh}_nguon_*.py | wc -l` (3.358).
- Không kiểm được: chưa chạy cargo nên chưa biết bỏ rồi có cảnh báo/biên dịch lỗi; chưa soát các file xuong-nguon đang bị agent khác sửa; "test trùng" chỉ soát bằng mắt trên tên/thân, không đo.
