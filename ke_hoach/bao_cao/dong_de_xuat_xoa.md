# Đề xuất xoá — miền DONG (2026-12-12). KHÔNG xoá gì; chờ người dùng duyệt.

## 1. Example chẩn đoán một lần (chắc) — 14 file, ~79 KB
Tất cả ở `crates/xuong-dong-tac/examples/`. Tham chiếu: chỉ tự nhắc trong dòng chú thích đầu file; không có cổng (`dong.toml`), biên bản, kế hoạch hay crate khác gọi tên.
| file | byte |
|---|---|
| cd_quay_nguoi_can_bang.rs | 9296 |
| cd_that_chan.rs | 13726 |
| cd_that_de_chan.rs | 3876 |
| cd_that_di_bo_chan.rs | 4827 |
| cd_that_do_ban_le.rs | 4627 |
| cd_that_doi_xung.rs | 7182 |
| cd_that_doi_xung2.rs | 6286 |
| cd_that_dung_nghi_bien.rs | 5177 |
| cd_that_khuyu.rs | 6990 |
| cd_that_khuyu2.rs | 5040 |
| cd_that_ngoi.rs | 3241 |
| cd_that_quay_nguoi_tam.rs | 6335 |
| cd_that_than_trong_tam.rs | 3065 |
| do_xuong_ban_chan.rs | 1160 |
Mức: chắc. Lưu ý: `cd_that_khuyu.rs` là nơi duy nhất còn in được "λ0 = −23,7°" (xem `dong_lam0.md`) — nên GIỮ nó (đổi thành "nên hỏi") nếu cần cho phép đo đó. Không xoá: `do_dong.rs`, `do_dong_that.rs` (cổng 7.5), `do_dong_mau.rs`.

## 2. Test tạm / bản cũ (nên hỏi) — ~86 KB
Đều được biên bản nhắc là bằng chứng kiểm độc lập, nên xoá chỉ khi chắc không cần dựng lại bằng chứng. Không nằm trong `dong.toml`.
- `xuong-dong-tac/tests/kiem_8_1_v2.rs` 11721, `_v2b` 8616, `_v2c` 7591, `_v3` 14955, `_v3b` 14629, `kiem_8_1b` 9060 — vòng cũ của 8.1, nhắc trong `DONG-8.1.toml`; v4 (12774) là vòng mới nhất. Kèm thư mục rỗng `kiem_8_1_chung`, `kiem_8_1_v2_chung` (0 byte, 8 KB đĩa).
- `xuong-dong-tac/tests/kiem_gai2.rs` 5593 (chỉ ĐO và in; `DONG-7.2.toml` nhắc).
- `xuong-dong-tac/tests/kiem_dau_dan.rs` 2979 (liệt kê, `DONG-4.4.toml` nhắc).
Giữ: mọi `kiem_N_M.rs` có trong biên bản/cổng, `gia.rs`, `khung.rs`.

## 3. Giữ theo lời người dùng (KHÔNG đề xuất xoá)
- `crates/xuong-dong-tron/tests/tam_c.rs` (153 B; chú thích đầu file nói điều phối cho phép xoá, nhưng người dùng bảo giữ).
- `tam_chan_doan.rs`: KHÔNG ở DONG; nằm ở `crates/xuong-pbd/tests/tam_chan_doan.rs` (miền khác).
- `crates/xuong-dong-tac/src/ngoi/tam.rs` là mã nguồn, không phải tệp tạm.

## 4. Công cụ video (xoá được khi không cần video nữa)
- `crates/xuong-dong-nhap/cong_cu/_moi_truong_yolo`: 4675 MB (môi trường Python). Mức: nên hỏi.
- `crates/xuong-dong-nhap/cong_cu/_trong_so`: 102 MB (trọng số). Mức: nên hỏi.
- Còn lại của `cong_cu` (script .py, `__pycache__`): ~0 MB, giữ. Tổng `cong_cu` 4776 MB.
Tham chiếu: `do_dang_video.py`, `nang_3d.py`, ... dùng chúng (việc video 6.x còn chạy).

## 5. Ảnh chờ duyệt (đã duyệt)
`kiem/anh_moi/cho_duyet/dong_8_2_*` (9 svg ~37 KB + `dong_8_2_ghi_chu.md` 5 KB + `dong_8_2_xem.html` 3 KB, tổng ~0,3 MB): ĐÃ DUYỆT thay 2026-12-12 (ghi chú dòng 3). Mức: nên hỏi (là bằng chứng duyệt; nhỏ, không đáng xoá).

## 6. Scratchpad `C:\Users\Ryzen\AppData\Local\Temp\claude\s\622584946987\scratchpad` (chắc, xoá được khi xong việc)
- `target_dong/` 3364 MB (cache build cargo; sinh lại được, chậm).
- `mb_tai/` 62, `dong_cu/` 20, `vang2/` 20, `vang_thu/` 17, `kiem_8_2/` 12, `kiem_dong01/` 6 (bằng chứng biên bản DONG-0.1: nên hỏi), `tai_kenney/` 4, `dong_8_2/` 3, `thu_nang/` 2, `yolo_thu/` 1, các thư mục 1 MB còn lại (fbx_that, k13, k81, kiem_8_2b, sau, truoc): ~153 MB.
- Tệp lẻ (log, txt, toml, rs): ~2 MB.
- `/tmp/_do1.txt` 2494 B, `/tmp/_do2.txt` 2855 B: còn, chắc.

## Tổng dung lượng thu hồi
- Chắc: scratchpad ~3,5 GB (3364 + 153 + 2 MB) + example 0,08 MB ≈ **3,5 GB**.
- Nên hỏi: môi trường yolo + trọng số 4777 MB, test cũ ~0,09 MB, ảnh ~0,3 MB.
- Tối đa ≈ **8,3 GB**.
5 mục lớn nhất: yolo 4675 MB; target_dong 3364 MB; _trong_so 102 MB; mb_tai 62 MB; dong_cu/vang2 20 MB mỗi cái.
