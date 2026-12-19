# Báo cáo miền LÕI + NGUỒN — cuối đợt NGUỒN (2026-12-10)

## Tóm tắt
- Crate `xuong-nguon` đã xong phần chính: đọc newcharmorph (npz, tham số json, bo_xuong), máy hình (thanh → lưới),
  tư thế, khung VRM, da CSR, dựng người, đổi trục sang glTF, hình từ thanh, đọc dữ liệu mặt, 13 mốc thân.
- Golden Python mới: `sinh_nguon_{tham_so,hinh,khung,mat}.py` → `xuong/vang/nguon/*.npz` + `KHOA_*.md`; chạy lại
  ra trùng byte.
- Lõi: LOI-3.5 (dọn `xuong-kieu`, 3 doc-test, `cargo doc` 0 cảnh báo), LOI-3.1b (`NguongTuongDoi` trong `xuong-vang`),
  GHEP-0.3b (bảng chốt 102 file), LOI-99.1 (cổng `loi.toml` + `nguon.toml`).
- Trạng thái cuối: `XUONG_VANG_BAT_BUOC=1 cargo test -p xuong-nguon` → 87 passed / 0 failed / 4 ignored;
  `cargo clippy -p xuong-nguon --all-targets -- -D warnings` sạch; `xuong-kiem cong --mien loi` 22/22 ĐẠT,
  `--mien nguon` 20/20 ĐẠT (biên bản LOI-99.1). Nay thêm cổng NGUON-7.2 và NGUON-6.3: `nguon.toml` có 22 cổng,
  `--mien nguon`: `Tổng 22 cổng: 22 ĐẠT, 0 TRƯỢT, 0 BỎ QUA, 0 LỖI CHẠY`.
- Chưa làm: chuyển `xuong-xem` sang `xuong-kieu`, chốt băm 18 file "CHỐT SAU".

Đợt 0 (gọn): mốc M0 đạt — `xuong-kieu` 65 qua, 22 mục có biên bản đạt (LOI-0.1, 1.1–1.8, 2.1–2.5, 3.1–3.4,
NGUON-1.1, 1.2, GHEP-0.2, 0.3). Chi tiết đợt 0 xem các biên bản tương ứng và `LOI-DOT0.toml`.

Trạng thái trong bảng chỉ là ĐỀ NGHỊ; chỉ phiên điều phối sửa `CHECKLIST.md`. Số lấy từ `xuong/kiem/bien_ban/*.toml`
(vòng mới nhất).

## 1. Bảng mục đợt này

| ID | trạng thái | lệnh kiểm | kết quả | file biên bản kiểm độc lập |
|---|---|---|---|---|
| NGUON-2.1 | đạt | `cargo check/clippy -p xuong-nguon`; test | đủ 20 module; clippy sạch; không todo!; file dài nhất 155 dòng (lúc đó) | `kiem/bien_ban/NGUON-2.1.toml` |
| NGUON-2.2 | đạt (vòng 2) | golden bắt buộc; numpy đếm độc lập | antonia_d 385 thanh / 36 030 đỉnh / 71 980 tam / 54 xương; antonia_e 709 thanh; nạp antonia_e release 54,6 ms (≤ 300) | `NGUON-2.2.toml` |
| NGUON-2.3 | đạt (vòng 2) | sinh lại `sinh_nguon_tham_so.py` 2 lần; md5 | tham_so.npz trùng md5; 5 243 số trùng từng bit; `float_roundtrip` không đổi Cargo.lock | `NGUON-2.3.toml` |
| NGUON-2.4 | đạt | golden bx_* bắt buộc | 24/24 khoá; xoay lệch max 2,584e-8 | `NGUON-2.4.toml` |
| NGUON-2.5 | đạt (vòng 2) | `XUONG_VANG_BAT_BUOC=1 cargo test -p xuong-nguon -- --nocapture` | vòng 1 trượt (test in "BỎ QUA" rồi vẫn ok); vòng 2: `gia_chay_may_hinh`, `gia_chay_dung` chạy thật, 81 qua/0 hỏng | `NGUON-2.5.toml` (vong_2) + `NGUON-suagom.toml` (d5) |
| NGUON-3.1 | đạt | golden trong_so bắt buộc | 4/4 khoá lệch 0 | `NGUON-3.1.toml` |
| NGUON-3.2 | đạt | golden luoi_nghi; release `do_` | 10/10 khoá; dat_tham_so 3,06 ms (≤ 40); dat_thanh max 0,122 ms (≤ 1) | `NGUON-3.2.toml` |
| NGUON-3.3 | đạt | golden tu_the; release | 13/13 khoá; dat_tu_the 0,61 ms (≤ 25) | `NGUON-3.3.toml` |
| NGUON-3.4 | đạt | golden qua `dyn MayHinhNguoi` | lệch 5,96e-8; thanh dời khớp 358/385 = vét cạn | `NGUON-3.4.toml` |
| Gia cố 3.x | đạt | test + release `--test-threads=1` | golden vẫn khớp; dat_thanh p99 0,0647 ms; dat_tham_so 2,89 ms | `NGUON-3.x-giaco.toml` |
| NGUON-4.1 | đạt | golden ten_vrm | 38/38 khoá bằng tuyệt đối | `NGUON-4.1.toml` |
| NGUON-4.2 | đạt | golden khung (thu_tu, dau/duoi) | thu_tu 3/3, dau/duoi/tam 6/6 lệch 0 | `NGUON-4.2.toml` |
| NGUON-4.3 | đạt | golden khung trục | Antonia 10/10, suy biến 20/20 lệch 0 | `NGUON-4.3.toml` |
| NGUON-4.4 | đạt | golden da K 0/4/8 | 30/30 khoá; cat ≤ 1,11e-16 | `NGUON-4.4.toml` |
| NGUON-4.5 | đạt | golden dung; release | 158/158 khoá; lệch max 5,96e-8 m; release 20,3–21,1 ms (≤ 150) | `NGUON-4.5.toml` |
| NGUON-4.6 | đạt | golden tu_the_doi | 26/26 khoá; LBS ≤ 5,43e-7 m (≤ 2e-5) | `NGUON-4.6.toml` |
| NGUON-5.1 | đạt | golden bx_ky_vong | đỉnh 5,90e-8; FK 2,03e-7; LBS 3,67e-7 | `NGUON-5.1.toml` |
| NGUON-5.2 | đạt | test + numpy Σ delta | 385 Hinh, Σ delta lệch 0; 1 291 240 ô khác 0 | `NGUON-5.2.toml` |
| NGUON-6.1 | đạt | sinh lại `sinh_nguon_hinh.py` 2 lần; md5 | 4 npz + KHOA_HINH.md trùng; 9,9–12,9 s (≤ 90); lớn nhất 6,571 MB | `NGUON-6.1.toml` |
| NGUON-6.2 (+6.2b) | đạt | sinh lại `sinh_nguon_khung.py` 2 lần; md5 | 8 npz + KHOA_KHUNG.md trùng; 8,4 s; dung.npz 7,854 MB (≤ 8, sát trần); 0 đường dẫn tuyệt đối | `NGUON-6.2.toml`, `NGUON-6.2b.toml` |
| NGUON-7.1 | đạt (vòng 3) | sinh lại `sinh_nguon_mat.py`; golden mat_* | 33 hình / 93 nhóm / 48 mốc; mỗi tam giác đúng 1 nhóm; tep_nguon đủ | `NGUON-7.1-py.toml` (vòng 1 trượt), `NGUON-7.1.toml` |
| NGUON-7.2 | đạt (vòng 2) | test `moc_than::`; numpy lát 20 mm | 13 mốc; eo thiết diện 1,1529 m, hông 0,8699 m (lệch numpy 0,3 / 0,1 cm); eo−hông 0,162 H | `NGUON-7.2.toml` |
| Sửa gom | đạt | test 87/0/4; clippy; `kiem_chot.py` | 12/12 điểm đúng; 358/385 không đổi | `NGUON-suagom.toml` |
| LOI-3.5 | đạt | test `xuong-kieu`; `--features serde`; `cargo doc -D warnings` | 76 qua / 2 bỏ qua; 3 doc-test; doc 0 cảnh báo; bảng lệch golden trùng LOI-3.4 | `LOI-3.5.toml` |
| LOI-3.1b | đạt | `cargo test -p xuong-vang -p xuong-npz`; clippy | thu_tuong_doi 5 qua; API cũ giữ nguyên | `LOI-3.1b.toml` |
| GHEP-0.3b | đạt | `kiem_chot.py` + 7 bản sao thử âm | 102 file (chốt 84, CHỐT SAU 18); lỗi dữ liệu bắt buộc 0/16; md5 bảng không đổi | `GHEP-0.3b.toml` |
| LOI-99.1 | đạt | `xuong-kiem cong --mien loi/nguon` | 22/22 và 20/20 ĐẠT; mọi cổng test chạy ≥ 1 test | `LOI-99.1.toml` |
| NGUON-6.3 | đạt | `XUONG_VANG_BAT_BUOC=1 cargo test -p xuong-npz -p xuong-nguon`; `--release -- --ignored do_` (2 lần) | 14 dòng bảng ms đều ≤ trần, sát nhất 65,5/300 (nạp antonia_e); dat_tham_so 3,7 ms (≤ 40), dung 19–22 ms (≤ 150); cổng nguon 22/22 ĐẠT | `NGUON-6.3.toml` |
| Chuyển `xuong-xem` → `xuong-kieu` | CHƯA làm | — | chờ phối hợp miền XEM | — |
| Chốt băm 18 file "CHỐT SAU" | CHƯA làm | — | chờ phiên cha báo DA/ĐỘNG đạt | — |

(Đường dẫn biên bản: `xuong/kiem/bien_ban/`.)

## 2. File đã tạo/sửa
- Crate `xuong/crates/xuong-nguon/src/*` (63 file: đọc nguồn, máy hình, khung, da, dựng, đổi trục, mặt, mốc thân + test).
- Dọn `xuong/crates/xuong-kieu` (LOI-3.5); `NguongTuongDoi` trong `xuong-vang` (LOI-3.1b).
- Python: `xuong/vang_py/sinh_nguon_*.py` + `_sinh_nguon_*.py`; `kiem_chot.py` (kiểm ô trạng thái).
- Golden: `xuong/vang/nguon/*.npz` (18 file) + `KHOA_{HINH,KHUNG,MAT,THAM_SO}.md`.
- Cổng: `xuong/kiem/cong/loi.toml`, `nguon.toml` (nay thêm NGUON-7.2).
- Yêu cầu: `xuong/ke_hoach/yeu_cau/{loi_tra_loi.md, nguon_tra_loi_mat.md, loi_gui_kiem.md}`.

## 3. Lỗi đã gặp và cách sửa
- Số đọc từ JSON lệch 1 ULP so với Python → bật `float_roundtrip` của serde_json (NGUON-2.3 vòng 2).
- NGUON-7.1: `tep_nguon` thiếu file nguồn (CM/morphs/L1/Default.npy, 7 module) → sửa script, sinh lại (vòng 3 đạt).
- NGUON-2.5: test in "BỎ QUA" mà vẫn ok → nay chạy thật MayHinh + dung (sửa gom d5).
- NGUON-7.2: eo/hông bắt nhầm khe giữa hai vòng cạnh (lát 5 mm chỉ 12 đỉnh), hông bị cửa sổ tìm loại mất → đổi sang
  cắt lưới bằng mặt phẳng ngang, hạ vùng tìm hông tới nửa đùi; eo 1,153 m, hông 0,870 m trên Antonia (mức thiết diện;
  đỉnh mốc nằm ở y 1,1474 / 0,8796).

## 4. Nợ kỹ thuật
- `khung_luat::dau_duoi`: chỉ số khớp ngoài phạm vi bị coi là "không có khớp". Phiên điều phối quyết KHÔNG đổi
  interface; đã ghi tiền đề vào doc. Không thêm được `debug_assert!` vì `khung_luat_vang.rs:87` cố ý truyền chỉ số ngoài.
- `LoiNguon` thiếu biến thể "lỗi dữ liệu" (đang dùng `KhongHoTro`); `BaoCaoDung` chưa có trường đếm đỉnh không da —
  cả hai cần đổi interface.
- `tu_the_doi.npz` thiếu `ra.khung.dai` và da để test 4.6 độc lập với 4.5; `KHOA_THAM_SO.md` viết tay.
- Golden chưa có: mốc thân (7.2), `ten_nhom` cho đủ 385/709 thanh. Nhánh DUONG/AM của 5.2 và nhánh kẹp của 4.5 chỉ thử
  trên nhân vật giả. Luật mốc thân chưa được thử trên dáng người khác Antonia.
- Cổng chỉ chạy trên Windows (`cmd /C`); LOI-1.7 chỉ 1 test; cổng NGUON-1.2 không assert mốc 300 ms;
  `xuong-kiem/Cargo.toml` còn 2 dependency không dùng (`xuong-anh`, `xuong-vang`) — việc miền KIỂM.
- `truc_ban_le_toi` lấy đoạn dưới bằng cột Y (Python lấy đầu xương con) — ghi chú cho miền chuyển động.
- Không có git nên không chứng minh được "trùng bit trước/sau" cho các lượt dọn/gia cố (chỉ dựa vào test + golden).

## 5. Câu hỏi cần phiên điều phối / người dùng quyết
1. Mốc hông hiện là MỘT mốc giữa (đáy chậu), chỉ tin được độ cao. Miền Vải có cần cặp hông trái/phải ở chỗ rộng nhất không?
2. Tên mốc chưa thống nhất: Tóc dùng `tai_trai`/`tai_phai`, Vải dùng `vai_trai` và có mốc `co`; lõi đã chốt
   `tai.L`/`vai.L`, không có `co`. Chọn bên nào?
3. Mặt: vật liệu mặt thật cần bước Blender đọc `char.blend` (hiện là bản suy 8 mảnh); 13 xương mặt đầu chuỗi chưa có
   vị trí đầu; có đóng L3 + 93 nhóm trọng số vào npz newcharmorph không; cặp mốc `mi_duoi_giua` lệch 3,1 mm.
4. Có 3 bản `NhomTrongSo`/`KhopRigify` — miền Mặt nên `pub use` từ lõi.
5. 3 đề nghị gửi miền KIỂM trong `yeu_cau/loi_gui_kiem.md` (ô `env` cho `[[cong]]`; một ID nhiều cổng;
   `xuong-kiem bien-ban` còn "chưa làm").

Đã chốt (ghi lại, không hỏi): "Chờ kiểm chéo" — lõi chưa chép `q_gap`/`phan_ra`; người kiểm dùng Sonnet, tác giả
Opus; 3 quy tắc tiết kiệm token.

## Chẩn đoán 3 cổng so byte (2026-12-12)

**Hiện tượng.** LOI-3.3, NGUON-6.1, NGUON-6.2 (cổng "sinh lại vào %TEMP% rồi `fc /b` với `xuong/vang/{loi,nguon}`") đạt ngày 2026-12-10, trượt sáng 2026-12-12. Chạy riêng mỗi cổng 2 lần: cả 6 lần đều TRƯỢT ổn định (mã thoát 1, 3 đến 10 s); script sinh đều in `OK`.

**File/khoá khác.** Sinh lại cả 3 script vào thư mục nháp rồi so từng khoá bằng numpy: 14/16 file khác byte (loi: toan, da_cat, gia_fk, antonia_fk; nguon: npz_tom_tat, trong_so, luoi_nghi, tu_the, ten_vrm, khung, da, dung, bx_ky_vong, tu_the_doi). Chỉ `bx_nhan_vat.npz` và `bx_chuyen_dong.npz` trùng byte (không có `_mo_ta.ngay`). Với mọi file khác: mọi khoá dữ liệu bằng nhau từng phần tử (cùng dtype/shape/thứ tự khoá, lệch 0); chỉ khác khoá `_mo_ta`. Trong `_mo_ta` (JSON) chỉ khác đúng một trường `"ngay"`: "2026-12-10" (đĩa) so với "2026-12-12" (mới sinh); băm các file nguồn trong `tep_nguon` không khác.

**Gốc.** `_mo_ta.ngay = datetime.date.today().isoformat()` nên mỗi qua nửa đêm bản sinh lại lệch byte với bản vàng ghi ngày 12-10. Vị trí: `xuong/vang_py/sinh_loi.py:51`, `sinh_nguon_hinh.py:58`, `_sinh_nguon_khung_chung.py:52` (cùng kiểu ở `sinh_nguon_mat.py:81`). Docstring `sinh_loi.py:8` đã ghi rõ "cùng ngày + cùng mã nguồn thì trùng byte", tức cổng chỉ đạt đúng ngày sinh bản vàng. Cổng không tất định theo mã (2 lần sinh cùng ngày trùng), không phải lỗi dữ liệu.

**Loại trừ các giả thuyết khác.**
- Bản vàng không bị ghi đè: ngày sửa `vang/loi/*.npz` 2026-12-10 14:15, `vang/nguon/*.npz` 12-10 14:40 đến 15:25, đều trước lúc đạt.
- Mã Python không đổi: `python xuong/vang_py/kiem_chot.py` ra `OK`, lệch nhóm chốt 0, file mới 0, lỗi dữ liệu bắt buộc 0/16. Chỉ 4 file nhóm CHỐT SAU (`_dong_di`, `_dong_khop`, `_dong_thu`, `dong_tac`) đổi md5, không nằm trong `tep_nguon` của 3 cổng. `vang_py/chung.py`, `sinh_*.py` sửa lần cuối 12-10.
- Dữ liệu nguồn `newcharmorph/du_lieu/antonia_*.npz` không đổi (ngày sửa 12-09).
- Thư mục tạm: mỗi cổng dùng thư mục riêng (`loi_33`, `nguon_61`, `nguon_62`), không dùng chung, sinh đè lên bản cũ (thư mục cũ ngày 12-10 còn đó); chạy riêng và chạy tổng cho cùng kết quả.

**Miền chịu trách nhiệm.** Miền VANG/PY (gói `xuong/vang_py`), không phải cổng toml (định nghĩa cổng đúng, đã đúng 12-10). Chưa sửa gì.

**Đề nghị.** Chủ `vang_py` chọn một cách: (1) đặt `ngay` cố định (ví dụ ngày chốt 2026-12-10, hoặc đọc từ biến môi trường `XUONG_NGAY_VANG`, mặc định lấy ngày chốt) ở 4 chỗ trên, không sinh lại bản vàng; hoặc (2) bỏ `ngay` khỏi `_mo_ta`; hoặc (3) KIỂM đổi cổng so theo khoá dữ liệu, bỏ `_mo_ta`. Cách (1) giữ được `fc /b` nguyên. Cũng nên kiểm 4 cổng sinh-lại khác cùng kiểu (DONG-0.1 và các `sinh_*` khác có `ngay`).

**Đã sửa (2026-12-12).**
- Thêm `xuong/vang_py/so_vang.py` (131 dòng): so npz theo khoá/dtype/shape/từng byte, riêng `_mo_ta` bỏ đúng trường `ngay`; `--tu_thu` chứng minh 5 tình huống (chỉ khác ngày: đạt; lệch 1 bit, lệch trường `_mo_ta` khác, thiếu khoá, khác dtype: trượt).
- Ba cổng LOI-3.3, NGUON-6.1, NGUON-6.2 giữ bước sinh lại vào thư mục tạm, thay các `fc /b` bằng một lệnh `so_vang.py` với đúng danh sách file cũ (4/4/8). Cả ba ĐẠT; sửa 1 phần tử trong bản chép của `toan.npz` thì `so_vang.py` thoát 1. Không đụng script sinh, không ghi đè bản vàng.
- Ghi chú: cổng DONG-0.1 và các cổng sinh-lại khác của miền khác có thể cùng gốc (`ngay` trong `_mo_ta`); có thể dùng lại `so_vang.py` thay `fc /b`.

## Giấy tờ tồn (2026-12-12)
Chỉ sửa tài liệu, không đụng code/golden.
**Đã sửa** (`ke_hoach/01_loi_nguon.md`):
- Dòng 7 (§1 NGUỒN): `antonia_d.npz` → nguồn mặc định `antonia_e.npz` (709 thanh), `antonia_d` chỉ còn cho vài golden.
- Dòng 177-178 (§4 Vào): chỉ `antonia_d` (385 thanh) → thêm `antonia_e` mặc định, `antonia_d` ghi rõ dùng cho golden trong_so/luoi_nghi/tu_the + NGUON-1.2/2.2.
- Dòng 281 (§ golden): "phụ thuộc antonia_d" → antonia_e (dung/khung/mat) hoặc antonia_d (trong_so/luoi_nghi/tu_the).
- Dòng 221 (NGUON-4.3): "đối xứng ≤ 1e-6" → "≤ 1e-6 ở hạ tay 0°; hạ tay khác 0 bằng Python đáp án (45°: ~1,0e-4 m)", kèm lý do và trỏ `kiem/bien_ban/NGUON-4.3.toml`.
**Cố ý giữ nguyên**:
- 01_loi_nguon.md dòng 209, 211 (NGUON-1.2/2.2): test thật đọc antonia_d (41 khoá, 385 thanh).
- `vang/nguon/KHOA_HINH.md`, `vang/CHOT_PYTHON.md`: golden trong_so/luoi_nghi/tu_the và bảng băm file thật là antonia_d.
- `vang/nguon/KHOA_KHUNG.md:13-15`, `bao_cao/nguon_interface.md:59`: đã đúng (nêu rõ e mặc định).
- `bao_cao/loi_interface.md:85`, `thu_ky.md:35`, `loi_nguon.md:27`, `yeu_cau/nguon_tra_loi_mat.md:12`, mọi biên bản `kiem/**`: ghi lại lịch sử/đo đạc đúng tại thời điểm đó.
- `CHECKLIST.md`: không được sửa (còn ghi "đối xứng" và "antonia_d 43 khoá" cũ; điều phối tự xử lý).
- `crates/xuong-nguon|xuong-npz|xuong-kieu`: `antonia_d` có xuất hiện trong test và chú thích (`xuong-nguon/src/doc_ncm.rs`, `doc_ncm_thu.rs`, `xuong-nguon/tests/do_thoi_gian.rs`, `xuong-npz/tests/numpy_that.rs`); các test này thật sự đọc `antonia_d` nên giữ nguyên.
- `de_chan.rs` TI_LE_DE/TI_LE_MUI: chú thích đã đủ (giữ 0,12 ngày 2026-12-12, bảng nhạy 5/12/20 %, TI_LE_MUI là ước lượng khi thiếu toes), không sửa.
