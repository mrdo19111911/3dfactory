# Miền Lõi + Nguồn: đề xuất xoá

**Chỉ là đề xuất — chưa xoá gì; cần người dùng duyệt từng dòng.** Dự án không có git: xoá là mất hẳn.

Phạm vi: `crates/xuong-kieu|npz|vang|nguon` (bỏ `target/`), `vang_py/`, `vang/loi`, `vang/nguon`, `kiem/cong/{loi,nguon}.toml`, biên bản LOI-*/NGUON-*/GHEP-0.3b/LOI-NGUON-sovang, `ke_hoach/bao_cao|yeu_cau/{loi,nguon}_*.md`, thư mục nháp ngoài dự án. Không chạy cargo; không sửa file nào.

## A. Ứng viên xoá

| đường dẫn | cỡ | loại | lý do + bằng chứng | mức chắc chắn | rủi ro nếu xoá |
|---|---|---|---|---|---|
| `vang_py\__pycache__\` (10 file .pyc: chung, kiem_chot, sinh_da_do, so_da_goc, _sinh_da_do_nen_{cat,luat,qp,thuoc,v6}, _sinh_dong_bvh_tep) | 144 KB | 4 tạm | Bộ nhớ đệm Python; mỗi .pyc đều có .py nguồn (đã kiểm từng cái, không có pyc mồ côi). Python tự sinh lại. | chắc | không (chỉ chậm lần chạy đầu) |
| `%TEMP%\xuong_cong_vang\` (da_02 62 MB, da_03 114 MB, da_03b 114 MB, doc_dac_py 6,5 MB, loi_33 7,3 MB, nguon_61 11,5 MB, nguon_62 15,7 MB, xuat_22 35,7 MB) | ~366 MB | 4 tạm | Golden sinh lại của cổng; `kiem/cong/loi.toml:119`, `nguon.toml:122,130` đặt `XUONG_VANG=%TEMP%\xuong_cong_vang\...` — cổng tự ghi lại mỗi lần chạy. | chắc (ngoài dự án) | cổng chạy lâu hơn lần sau; thư mục `da_*`, `xuat_*` là của miền khác dùng chung, nên chỉ xoá `loi_33`, `nguon_61`, `nguon_62` nếu muốn chắc ăn miền này |
| `...\claude\s\743756534728\scratchpad\` — thư mục: a 28 MB, b 28 MB, du_lieu, goc_rong, k32, k33 14,6 MB, k71 6,0, k71v2 6,8, k71v3 1,3, kiem_dot 93 KB, kiem_dot2 90 KB, kiem_dot3 94 KB, kiem_n21 32,6 MB, kiem_npz, loi33 7,3 MB, n62, n6x 26,0 MB, thu_cong, thu_kieu 54,5 MB, v2 22,0 MB; 49 file lẻ ở gốc 0,48 MB | ~229 MB | 4 nháp | Nháp phiên cũ ngoài dự án, không có file nào trong dự án trỏ tới (Grep `scratchpad` trong phạm vi: 0 kết quả có ý nghĩa). Chỉ liệt kê tên + cỡ, không mở từng file. | cần hỏi (có thể đang là đầu vào của session khác) | mất kết quả thử cũ |
| `...\claude\e30642458b71404c\7f97a4fc-...\scratchpad\` — cd3cong 34,5 MB, cd_khung 0,3 MB, kiem_de_chan 2 KB, kiem_sovang 0,9 MB, sovang 98 KB (= bản sao `toan.npz`) | ~36 MB | 4 nháp | Nháp của chính session này; kết quả đã ghi vào biên bản (NGUON-de-chan, LOI-NGUON-sovang). Chưa đối chiếu thủ công từng file. | cần hỏi | thấp |
| `vang_py\_sinh_dong_thu_moi.py` | 2,2 KB | 2 script | Không ai nhắc: tách token tên trong 10.395 file (.py/.toml/.md/.rs) của crates, vang_py, kiem/cong, kiem/bien_ban, ke_hoach → 0 kết quả (chỉ tự nhắc trong docstring). Tự mô tả "golden THỬ BIÊN ĐỘ... KHÔNG chính thức", thuộc miền DONG, không phải Lõi/Nguồn. | cần hỏi (miền DONG quyết) | mất cách sinh lại 2 golden `thu_bien_do_h0_*_moi.npz` |
| `vang_py\kiem_da_phu\guong2.py` | 2,7 KB | 2 script | 0 file nhắc tên `guong2`; chỉ tự ghi `guong2.json`. Thuộc miền DA-phu, không phải Lõi/Nguồn. | cần hỏi (miền DA quyết) | mất script chẩn đoán vai trái/phải (hồ sơ kiểm) |

Không tìm thấy: file .rs mồ côi trong `src/` của 4 crate (xem mục B), file .bak/.orig/.tmp/_cu/_old/.log, file 0 byte, `.pytest_cache`, golden .npz không ai nhắc, biên bản trùng nội dung hoàn toàn.

## B. KHÔNG đề xuất xoá dù trông thừa

- Mọi file `*_thu.rs`, `*_vang.rs`, `*_tep.rs`... (15 file ở xuong-kieu, 41 ở xuong-nguon): bộ kiểm tra tìm "không có `mod X`" báo nhầm vì chúng gắn qua `#[path = "..."]` (liệt kê đủ trong `lib.rs`/module cha). Đã đối chiếu: cả 56 tên đều xuất hiện trong thuộc tính `#[path]` → không có file .rs mồ côi.
- 4 golden `vang/loi/*` (4 file .npz) và 18 golden `vang/nguon/*` (18 file .npz): đều được test Rust hoặc `vang_py` nhắc tên (ví dụ `antonia_fk.npz` ← `xuong-kieu/tests/vang_fk.rs`; `bx_*`, `tu_the_doi` ← `xuong-nguon/src/*_vang.rs`; `npz_tom_tat`, `trong_so` ← `sinh_nguon_hinh.py`) và cổng `loi.toml`/`nguon.toml` so từng byte bằng `so_vang.py`. Kiểm chỉ ở mức tên file, không chứng minh test đang chạy (một số có thể `#[ignore]`).
- `vang/nguon/KHOA_THAM_SO.md` (1,6 KB): không file nào nhắc tên, nhưng là tài liệu khoá của `tham_so.npz` (được 83 file nhắc) → giữ làm hồ sơ.
- Các script `_sinh_*` trong `vang_py/` có đúng 1 nơi nhắc (`sinh_loi.py`, `sinh_nguon_*.py`, `sinh_dong.py`, `sinh_xuat.py`, `sinh_mat.py`, `sinh_da_do.py`): là module con được import → còn dùng.
- `vang_py/kiem_da_0_2/k2..k6`, `kiem_da_phu/lat_tap.py`: chỉ biên bản DA-0.2 / DA-phu-python nhắc, nhưng đó chính là hồ sơ kiểm → giữ.
- `vang_py/kiem_chot.py`: chỉ `GHEP-0.3(b).toml`, `NGUON-suagom.toml`, `loi_nguon.md` nhắc; công cụ của đợt ghép → giữ làm hồ sơ.
- `vang_py/sinh_mat_vat_lieu.py`: thuộc miền MẶT, đang nằm trong `mat_de_xuat_xoa.md` dòng 6 (miền khác quyết).
- `xuong-npz/tests/du_lieu/sinh_npz.py` và 2 file `numpy_*.npz`: fixture của `tests/numpy_that.rs`.
- Cặp biên bản "b": `LOI-3.1b`, `GHEP-0.3b`, `NGUON-6.2b`: bản bổ sung, không trùng nội dung → hồ sơ. Các báo cáo/yêu cầu `loi_*.md`, `nguon_*.md` (5 file): hồ sơ, không có bản thay thế hoàn toàn.

## C. Mã chết thấy được

Chưa quét (đòi hỏi phân tích dùng/không dùng của từng hàm/hằng qua 4 crate, cần cargo hoặc rust-analyzer). Không có mục nào để báo.

## D. Dung lượng có thể thu hồi

- Chắc chắn, trong dự án: 144 KB (`__pycache__`).
- Chắc chắn, ngoài dự án: ~366 MB (`xuong_cong_vang`; chỉ 3 thư mục `loi_33`+`nguon_61`+`nguon_62` ≈ 34 MB là của miền này).
- Cần hỏi: ~229 MB + ~36 MB nháp session + 2 script nhỏ (~5 KB).
- Tổng tối đa ≈ 631 MB, gần như hoàn toàn ngoài dự án.

## E. Điều chưa kiểm được

- Mã chết trong code (mục C).
- Golden có thực sự được test chạy (không `#[ignore]`) — chỉ kiểm theo tên.
- Nội dung nháp ngoài dự án có còn ai dùng.
- Tham chiếu từ các thư mục ngoài phạm vi (`luong/`, `ngoai/`, `phat_hanh/`, `plugins/`, `_thu/`) và từ `kiem/` ngoài `cong`, `bien_ban`.
