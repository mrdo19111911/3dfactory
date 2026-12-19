## Lượt --tang day-du toàn dự án sau refactor (2026-12-14, hai nửa) — người kiểm độc lập tự gộp

Người kiểm (không phải tác giả lượt) tự đọc json thô, tự gộp bằng script riêng (`C:\Users\Ryzen\AppData\Local\Temp\claude\s\607002077361\scratchpad\refactor_xk_1214\kiem_toan_du_an\gop_doc_lap.py`, `phu_doc_lap.py`, `quet_rs.py` + `*.out`). Không gõ cargo, không chạy cổng.

**Lượt = 5 thư mục, 2 nửa** (không phải một lần chạy liền): nửa 1 `kiem\ra_tong\20261214_day_du_sau_refactor\` (7 miền da/dong/gd/kiem/loi/mat/nguon = 218 cổng, json 20:03:58 → 20:29:10, bị app ngắt, **không có `tong.json`** → không biết giờ tường, dựng sẵn, mã thoát nửa 1); nửa 2 `…_xuat` (22:52:47, 130,27 s, 81 cổng, dựng 4,55 s; XUAT-2.11 không dựng được, 3 lệnh xuong-vrm bị loại), `…_vai` (599,78 s, 25, dựng 0,91 s), `…_toc` (240,02 s, 24, dựng 1,58 s), `…_xem` (→ 23:15:29, 371,25 s, 32, dựng 3,73 s); `dung_san_loi` rỗng cả 4. Không có json lỗi 183 byte / 0xC0000142.

**Gộp:** 380 khoá (id, ten) = đúng 380 khoá lượt 11:05 = 380 cổng trong `kiem\cong\*.toml` (0 thiếu, 0 thừa, 0 trùng). **373 đạt, 7 trượt**, 0 lỗi chạy. `tang` trong json = `tang` toml ở cả 380 cổng. Khớp lời tác giả.

| miền | cổng | đạt | trượt | giây nay | 17:03 (gộp chạy lại) | 11:05 |
|---|---|---|---|---|---|---|
| da | 44 | 40 | 4 | 358,5 | 369,0 | 411,8 |
| dong | 40 | 40 | 0 | 779,1 | 785,1 | 785,7 |
| gd | 27 | 27 | 0 | 193,9 | 173,7 | 196,6 |
| kiem | 19 | 19 | 0 | 49,7 | 49,2 | 60,5 |
| loi | 22 | 22 | 0 | 16,7 | 15,8 | 17,8 |
| mat | 44 | 44 | 0 | 427,9 | 418,9 | 3763,0 |
| nguon | 22 | 22 | 0 | 43,0 | 42,1 | 45,8 |
| toc | 24 | 24 | 0 | 238,1 | 238,2 | 239,5 |
| vai | 25 | 22 | 3 | 598,6 | 609,5 | 642,6 |
| xem | 32 | 32 | 0 | 367,1 | 360,3 | 387,2 |
| xuat | 81 | 81 | 0 | 125,1 | 136,5 | 129,6 |
| **tổng** | **380** | **373** | **7** | **3197,6** | **3198,4** | **6679,9** |

Không miền nào bất thường so 17:03 (lệch lớn nhất gd +20,2 s, rải 2–3 s nhiều cổng; cổng lệch nhất DONG-8.2 13,0 → 16,6 s).

**7 đỏ** (cùng 7 khoá của 11:05 và 17:03): DA-2.9 mã 101 (69,2 s); DA-2.10 `nam_tay_o_p_thieu` = 11 (ngưỡng ≤ 0); **DA-4.2 mã 101 sau 0,2 s — lệnh `--test sinh` nhưng `crates\xuong-hinh-sua\tests` không có `sinh.rs`** (stderr lượt 20261213_221444: "no test target named `sinh`"): cổng không hề đo 28/67, đỏ vì lệnh hỏng từ 13-12; DA-5.2 `ty_le_o_p` = 47,76 (ngưỡng ≥ 90); VAI-2.6 / VAI-3.5 / VAI-3.6 mã 101 (59,8 / 66,7 / 66,0 s).

**Lỗi tầng (4, theo `TANG_CONG.md`):** KIEM-1.4 nhanh 10,24 s; MAT-8.4 nhanh 10,40; MAT-9.2 nhanh 10,13; XEM-6.1 chậm 9,94. Khớp tác giả.

**Cổng sát ranh 8–12 s (lượt | trung vị tong_hop_2026-12-14g):** DONG-3.1 9,54 | 9,21 · GD-2.2 8,56 | 8,39 · GD-2.3 (chậm) 10,79 | 22,4 (số 12-13) · GD-3.2 8,36 | 6,64 · GD-3.3 9,67 | 7,65 · GD-9.1 8,98 | 8,5 · KIEM-1.4 **10,24** | 9,90 · KIEM-2.2 8,44 | 9,32 · KIEM-3.2 8,85 | 8,8 · MAT-7.1 9,25 | 8,37 · MAT-8.3 (chậm) 11,64 | 10,67 · MAT-8.4 **10,40** | 9,49 · MAT-9.2 **10,13** | 9,29 · NGUON-6.1 8,04 | 7,3 · NGUON-6.2 9,82 | 8,6 · TOC-2.4 (chậm) 11,24 | 11,19 · XEM-2.1 9,76 | 8,24 · XEM-2.3 8,88 | 7,54 · XEM-6.1 (chậm) **9,94** | 12,7 (số 12-13) · XUAT-3.8/thu_vrm_so_loi (chậm) 11,73 | 11,86 · XUAT-8.1/hong_json 8,54 | 8,2. Nên đo lại sạch (`do_cong.py`, máy rảnh, 3 lần trung vị — luật TANG_CONG: tầng CHỈ theo đo sạch do_lai mới nhất, lượt thật không dùng để xếp): **XEM-6.1, GD-2.3** (tầng chậm chỉ có số sạch 2026-12-13, trước opt-level 3 + dựng sẵn, CPU nền 99/86 %), **KIEM-1.4, MAT-8.4, MAT-9.2** (lỗi tầng lượt này), rồi DONG-3.1, NGUON-6.2, XEM-2.1, GD-3.3. Người kiểm KHÔNG đổi tầng/toml.

**KIEM-1.8:** ca đạt 3,28 s; giay đạt 1,28 s, `quet_giay` 0,296. Người kiểm quét lại theo đúng luật `co_file.rs`/`co_tach.rs`: **2103 tệp `.rs`, 248.156 dòng, 42 crate, 0 tệp > 300, 2 hàm > 100** — `ham_that` 106 dòng ở `crates\xuong-mat-vung\tests\ham_that.rs:122` và `_kiem20_tam.rs:125` (miền **Mặt**; sửa 12-12 / 12-13, trước refactor; `_kiem20_tam.rs` là bản chép tắt bằng `#![cfg(any())]`). Khớp tác giả. Lưu ý: test KIEM-1.8 **không** khẳng định cây thật 0 vi phạm (chỉ ≤ 2 s + nhất quán), nên "KIEM-1.8 đạt" ≠ "dự án tuân 300/100".

**DA-4.1 / DA-99.1 / DONG-99.1:** DA-4.1 chỉ trượt một lần ở lượt `20261212_112152` (1,12 s, mã 101, stderr "package ID specification `xuong-hinh-sua` did not match any packages" — crate chưa có lúc đó); từ `20261213_221444` trở đi đạt mọi lượt (nay 3,93 s); biên bản DA-4.1 vòng 1 (2026-12-12) `dat`. DA-99.1 (`cargo run -q -p xuong-kiem -- cong --mien da --muc DA-3.7`): 15,9 s (12-12, máy bận) → 0,82–1,20 s các lượt 12-14, nay 1,03 (tong_hop 0,87). DONG-99.1 (`… --mien dong --muc DONG-7.4`): 13,05 s (12-12) → 0,53–0,70, nay 0,55 (tong_hop 0,7). Không tìm thấy số "0,67 s" cho hai cổng này trong `ke_hoach\bao_cao\*`, biên bản hay nháp.

**Hai file xuong-vai** (`tests\chan_doan_proxy_rong.rs`, `chan_doan_vua.rs`, sửa 19:10:32): không có trong `refactor_sao_luu_2026-12-14\` (kể cả `toc_vai\`), nhưng có bản chép lúc **07:34** sáng nay ở `…\scratchpad\kiem_dung_san_1214\ban\xuong\crates\xuong-vai\tests\` — **trùng từng byte** với tệp hiện tại (sha256 `038d354b…` / `cb85de2c…`). Chỉ đổi giờ sửa, nội dung không đổi → rủi ro không đáng kể.

**Tổng dòng `.rs`:** 2103 tệp / 248.156 dòng; trước refactor `pham_vi_refactor_2026-12-14.md` ghi "khoảng 2.060 file, khoảng 248.000 dòng" (ước lượng regex), test KIEM-1.8 ghi 2061 tệp lúc 18:16 → +42 tệp, số dòng gần như không đổi (refactor tách tệp, không thêm mã đáng kể).

**`--khung` mã 0** (tong_khung_loi=0, 332 nhanh / 48 chậm, 0 chưa có số). **pytest 6 tệp: 127 passed** (114,90 s, mã 0).

**Biên bản:** `kiem\bien_ban\KIEM-4.2.toml` vòng 13 `truot` (giữ `bo_theo_loi_nguoi_dung`; vòng 12 → `[vong12]` + `[vong12.so_do]`); `kiem\bien_ban\KIEM-1.8.toml` thêm `[bo_sung_2026_12_14_f]` (vòng 4 `dat` giữ). `xuong-kiem.exe bien-ban` mã 0 (346 đọc được, 0 hỏng); tomllib 347/0. Bản trước: `…\scratchpad\refactor_xk_1214\kiem_toan_du_an\truoc\`.

**Cần quyết:** (1) DA-4.2 lệnh `--test sinh` hỏng (miền Da; sửa lệnh cần phép); (2) đo lại sạch XEM-6.1, GD-2.3, KIEM-1.4, MAT-8.4, MAT-9.2 lúc máy rảnh; (3) nếu muốn KIEM-1.8 chặn thật 300/100 thì phải thêm khẳng định (đổi test, cần phép) — hiện 2 hàm `ham_that` 106 dòng của miền Mặt lọt; (4) vẫn chưa có lượt tầng nhanh sạch mã 0.

## Thu hẹp phép duyệt tệp của test KIEM-1.8 (2026-12-14 18:40)

**Lời người dùng** (điều phối chuyển): hỏi "Cho sửa test KIEM-1.8 để chỉ quét code dự án, bỏ qua môi trường Python?" → "Đồng ý sửa". Phạm vi: chỉ chỗ duyệt tệp `gom_ham` trong `crates\xuong-kiem\tests\co_file.rs`; không đổi ngưỡng 2 s, luật đếm, `src\`.

**Diff** (bản trước: `kiem\_truoc_sua\co_file.rs.truoc_thu_hep_quet_2026-12-14`; bản "làm ấm" cũ `…truoc_2026-12-14` giữ nguyên): `gom_ham` dùng cùng luật với `duyet` ở `src\co_file.rs` (thư mục có `Cargo.toml` chỉ vào `src|tests|examples|benches`).
```
138a139,141
> /// 2026-12-14 (theo lời người dùng, "chỉ quét code dự án"): cùng luật với `duyet` trong `src/co_file.rs` —
> /// thư mục crate (có `Cargo.toml`) chỉ vào `src|tests|examples|benches`, nên không còn duyệt venv Python
> /// (`xuong-dong-nhap/cong_cu`, ~27 nghìn tệp). Tập `.rs` xử lý không đổi (2061 tệp, sha256 danh sách đã đối chiếu).
139a143
>     let la_crate = dir.join("Cargo.toml").is_file();
142c146,147
<         if p.is_dir() && !ten.starts_with('.') && !ten.starts_with("target") {
---
>         let vao = !la_crate || matches!(ten.as_str(), "src" | "tests" | "examples" | "benches");
>         if p.is_dir() && vao && !ten.starts_with('.') && !ten.starts_with("target") {
```

**Tập `.rs` trùng hệt** (script `C:/Users/Ryzen/AppData/Local/Temp/claude/s/607002077361/scratchpad/sua_quet_1214/ds.py`, mô phỏng luật duyệt cũ/mới): trước = sau = **2061 tệp**, `cmp` rỗng, sha256 danh sách `c6c8b6ca34c186c22621bfb5baa0e25b0d25b4b9be18e84b3f73530105f7291a`. Số mục duyệt **35372 → 2715** (bỏ venv `xuong-dong-nhap\cong_cu`). Đối chiếu thật bằng test: `DO so_tep_rs=2061`, 3 hàm dài nhất, "219 tệp vi phạm, 7 lỗi, 218 cảnh báo" giống hệt trước/sau.

**Số đo** (máy sạch: 0 cargo, CPU 13–23 %):
| | trước | sau |
|---|---|---|
| test chạy thẳng (debug, `quet_that --nocapture`) | 4,3 và 5,9 s (làm ấm 1,21/0,86; quét 0,89/0,86) | 2,64 / 2,59 / 2,63 s (làm ấm ~0,89; quét 0,87–0,90) |
| cổng `ca` (`do_lai_2026-12-14h.json`, 3 lần sạch) | trung vị 4,76 s (lượt g) | 3,01 / 2,88 / 2,85 s, trung vị 2,88 s |
| cổng `giay` | ~3,1 s | 1,30 / 1,23 / 1,30 s (do_duoc quet_giay ~0,38 s ở lượt dựng lại) |
| ngay sau lượt nhanh (3.d) | — | **HOÃN** theo lệnh điều phối (không chạy thêm đo) |

**Lượt `--tang nhanh`** (18:18:09 → 18:33:11, `kiem\ra_tong\20261214_181810`): đồng hồ tường **900 s = TRƯỢT TRẦN** (900 giây), dựng sẵn 32,6 s (68 lệnh, 1 lỗi `xuong-hinh-sua --test sinh`, 3 lệnh `xuong-vrm` bị loại). Miền **xuat QUÁ GIỜ** (dừng ở XUAT-6.2 sau 283 s, 65/79 cổng; tổng 253/332 cổng có kết quả), các miền khác xong. 3 cổng đỏ: DA-2.10, DA-4.2, DA-5.2. **10 LỖI TẦNG** (cổng nhanh chạy 10,0–11,4 s: GD-9.1, KIEM-2.2, KIEM-1.4, DONG-3.1, KIEM-3.2, MAT-8.4, MAT-9.2, NGUON-6.2, GD-3.3, XEM-2.1) — đều là cổng khác, sát ranh; KIEM-1.8 không dính: `ca` **3,13 s**, `giay` 1,49 s, cả hai đạt. (Lượt không kết thúc 900 s sạch; nghi tải máy/miền xuat chậm, chưa điều tra — ngoài phạm vi sửa test.)

**Quyết định tầng**: KIEM-1.8 giữ nhanh, không sửa toml (trung vị sạch 2,88 s < 10 s). `--khung` mã 0 không cần tong_hop mới; không tạo tong_hop mới. `--khung` mã 0 (332 nhanh/48 chậm). Pytest (không `-I`): 5 tệp test_cong_tong*.py + test_do_cong.py = 88 passed; thêm test_vai_tro + test_duyet_cung = 48 passed (không xác định được chính xác danh sách 6 tệp/127 trong handoff).

### Kiểm độc lập (2026-12-14 ~18:42–19:00, người kiểm không phải tác giả; nháp `C:\Users\Ryzen\AppData\Local\Temp\claude\s\607002077361\scratchpad\kiem_thu_hep_1214\`)
Không gõ cargo, không chạy cổng/`do_cong.py`/`--tang`, không chạy exe test, không đo tốc độ (lệnh điều phối: 6 miền refactor).
- **Diff `co_file.rs`** với `…truoc_thu_hep_quet_2026-12-14`: đúng 3 dòng chú thích + `la_crate` + `vao` + điều kiện `&& vao`, tất cả trong `gom_ham`. Phần `quet()` bấm giờ, ngưỡng 2 s, thông báo, `DO quet_giay`/`quet_lam_am_giay`, các khẳng định, 13 test khác: nguyên văn. `gom_ham` chỉ phục vụ dòng `DO so_tep_rs` + 3 hàm dài nhất (không khẳng định nào ngoài lát `[..3]`).
- **Tập `.rs` (script riêng `so_tap_rs.py`, cây lúc ~18:50):** luật cũ 2087 = luật mới 2087, sha256 `e84b445b…776b0d` cả hai, cũ−mới = mới−cũ = rỗng; mục duyệt 35424 → 2767. Thư mục trong crate bị bỏ qua: chỉ `xuong-dong-nhap\cong_cu` (venv) và `xuong-vai\du_lieu`, cả hai 0 tệp `.rs`; `build.rs` ở gốc crate vẫn được xử lý (`vao` chỉ chặn thư mục). 2087 ≠ 2061 vì 26 tệp `.rs` mới do refactor các miền tạo 18:33:36–18:39:09 (so `sau_ds.txt` của tác giả: 0 mất, 26 thêm).
- **Đột biến trong đầu:** hàm > 100 dòng ở `src\`/`tests\` vẫn bị `quet()` bắt (src không đổi). Tệp ở thư mục lạ trong crate (vd `crates\xuong-x\duong_la\a.rs`): `gom_ham` cũ có liệt kê, mới thì không — nhưng `quet()` (phần có khẳng định) đã bỏ qua thư mục đó từ trước, nên phạm vi khẳng định KHÔNG đổi; trên cây hiện tại không có tệp như vậy.
- **Số tác giả:** `do_lai_2026-12-14h` 3 bản ghi sạch: `ca` 3,006/2,881/2,848, `giay` 1,296/1,229/1,298 — khớp. Lượt 18:18: `ca` 3,13 s, `giay` 1,49 s (quet_giay release 0,351) — khớp.
- **Lượt `--tang nhanh` 18:18** (tự đếm json thô): 253 cổng = da 38, dong 33, gd 22, kiem 19, loi 22, mat 37, nguon 22, toc 18, vai 18, xem 24; xuat chỉ có tóm tắt quá giờ (283 s, đang XUAT-6.2, 65 cổng xong). 250 đạt, 3 đỏ Da; 10 lỗi tầng đúng như tác giả; trần ép đúng luật. **Nguyên nhân chính (bằng chứng gián tiếp):** 65 cổng xuat đầu mất 65,8 s (16:32) và 71,6 s (18:04) nhưng ở lượt này > 283 s; tệp tạm của xuat dừng sau 18:29:34; `xuong\target\cong_xuat_6_2_blender.log` vẫn mang giờ 18:05:44 ⇒ XUAT-6.2 (`chay_an_toan.py --gb 4 --min-free 0.7 --max-proc 3`) KHÔNG mở được Blender, đứng chờ RAM/khoá/suất Blender ~3,5 phút (thư mục khoá TAM sửa 18:33:04). Điều kiện cụ thể không còn số. Ứng viên: ComfyUI (ngoài dự án) khởi động 18:10:38, ~3 GB lúc 18:46. 10 miền còn lại chậm đều ~5–25 % (tải nền). Không có biên dịch hay sửa nguồn xen vào trong lượt (tệp nguồn refactor đầu tiên 18:33:36, sau lượt).
- **10 lỗi tầng:** không đủ cơ sở xếp lại (trung vị sạch 7,65–9,90 s; lượt không sạch). Đo lại sạch sau refactor: cả 10, ưu tiên KIEM-1.4 (9,90), MAT-8.4, KIEM-2.2, MAT-9.2, DONG-3.1, GD-9.1.
- **Lượt day-du 17:03 + chạy lại xem/xuat:** gộp đủ 380 cổng, 373 đạt, 7 đỏ kỳ vọng, 3 lỗi tầng (KIEM-1.4 9,76; XEM-2.1 8,07; XEM-2.3 7,28) — khớp; do_lai_g/tong_hop_g khớp trung vị ⇒ 332/48.
- `--khung` mã 0 (332/48, 0 lỗi khung). `bien-ban` mã 0 (345/0); tomllib 346/0. **pytest 6 tệp** (`test_cong_tong`, `_loi`, `_lot`, `_sua`, `test_do_cong`, `test_vai_tro` = 22+29+18+16+3+39): **127 passed** (211 s, máy bận). Lệch "88 + 48": 88 = 4 `test_cong_tong*` + `test_do_cong` (tác giả viết nhầm "5 tệp"); 48 = `test_vai_tro` 39 + `test_duyet_cung` 9 ⇒ tác giả đã chạy đủ 127 cộng 9 của `test_duyet_cung`.
- **Biên bản:** KIEM-1.8 vòng 4 **`dat`**; KIEM-4.2 vòng 12 **`truot`** (giữ `bo_theo_loi_nguoi_dung`; trần/ranh không đổi).

## Lượt `--tang day-du` sau opt-level 3 + xếp tầng (2026-12-14 17:03–18:13)

**Việc**: một lượt `--tang day-du` xác nhận sau khi release đổi `opt-level "s" → 3` và xếp lại tầng (329 nhanh / 51 chậm). Tác giả: tiếp nối sau khi agent tác giả trước bị ngắt khi app khởi động lại ~17:54. Không sửa mã/test/crate/ngưỡng; chỉ dòng `tang` + chú thích của 2 toml (xem dưới).

**Lượt 17:03:39 → 17:54:43** (`kiem\ra_tong\20261214_170339\`): đồng hồ tường **3064 s** (so 6927 s lượt 11:05), cổng 3039 s + dựng sẵn 21,7 s. Dựng sẵn: 71 lệnh, 1 lỗi (`xuong-hinh-sua --test sinh --test ngoai_mau_cong`, mã 101, test `va_cham_chan`/`va_cham_cong` = cùng nguồn với DA-4.2), 2 cổng không dựng sẵn được (LOI-3.5, XUAT-2.11), 3 lệnh `xuong-vrm` bị loại (chờ phép người dùng). Chỉ 267/380 cổng có kết quả: 9 miền xong; **xem** "lỗi sau 337 s" và **xuat** "lỗi sau 0 s", mã thoát tiến trình con **3221225794 = 0xC0000142 (STATUS_DLL_INIT_FAILED)**; `mien_xem.json`/`mien_xuat.json` chỉ 183 byte (JSON rỗng). Mã thoát cả lượt 1 (`tong_khung_loi=1` + cổng đỏ + thiếu 113 cổng).

**0xC0000142 — nguyên nhân và chạy lại**: lỗi này xảy ra đúng lúc phiên app tắt/khởi động lại (~17:54:43, xem đang ở XEM-7.3, xuat vừa bắt đầu XUAT-1.1 nên "0 s"): tiến trình con không khởi tạo được DLL vì phiên desktop đã đóng. Không có sự kiện `Application Error` nào trong Event Viewer 17:45–18:00 (chỉ 2 sự kiện SPP vô can), không phải lỗi cổng/exe. Xác nhận bằng chạy lại: **không tái diễn**. Xem 17:57:35–18:03:38 (`kiem\ra_tong\20261214_1800_xem\`): 32/32 đạt, 360,3 s cổng, tường 363 s, dựng sẵn 4 lệnh 2,0 s, 0 lỗi. Xuat 18:03:47–18:06:11 (`kiem\ra_tong\20261214_1804_xuat\`): 81/81 đạt, 136,5 s cổng, tường 140,4 s, dựng sẵn 6 lệnh 3,1 s, 0 lỗi. Mã thoát 1 của hai lệnh `--mien` là theo thiết kế (`dat_het` đòi không có `--mien`); xem còn 2 LỖI TẦNG (dưới). Không phải chạy riêng từng cổng 3 lần vì không có lỗi lạ.

**Gộp ba nguồn** (170339 + xem + xuat; `v2\tong_ket.py`): đủ **380 cổng**, 0 thiếu, 0 trùng, đối chiếu từng (id, tên) với lượt 11:05: khớp 100 %. **373 đạt, 7 trượt** (đúng như 11:05). Cổng đỏ (đều đã có từ trước, kỳ vọng): DA-2.9 (mã 101, test `tim_he_so`), DA-2.10 (`nam_tay_o_p_thieu` ≤ 0 không đạt), DA-4.2 (mã 101, `va_cham_cong`), DA-5.2 (`ty_le_o_p` đo 47,76 < ngưỡng 90), VAI-2.6 (mã 101, `mat_na_that`), VAI-3.5 và VAI-3.6 (mã 101, `ba_bo`). Không có cổng đỏ nào khác kỳ vọng.

| miền | cổng | đạt/trượt | giây lượt này | giây 11:05 |
|---|---|---|---|---|
| da | 44 | 40/4 | 369,0 | 411,8 |
| dong | 40 | 40/0 | 785,1 | 785,7 |
| gd | 27 | 27/0 | 173,7 | 196,6 |
| kiem | 19 | 19/0 | 49,2 | 60,5 |
| loi | 22 | 22/0 | 15,8 | 17,8 |
| mat | 44 | 44/0 | 418,9 | 3763,0 |
| nguon | 22 | 22/0 | 42,1 | 45,8 |
| toc | 24 | 24/0 | 238,2 | 239,5 |
| vai | 25 | 22/3 | 609,5 | 642,6 |
| xem | 32 | 32/0 | 360,3 | 387,2 |
| xuat | 81 | 81/0 | 136,5 | 129,6 |
| **tổng** | **380** | **373/7** | **3198,4** | **6679,9** |

Giảm nhiều nhất (giây nay/11:05): MAT-6.3 44,3/892,4; MAT-10.1 198,4/896,8; MAT-5.7 35,9/376,2; MAT-5.2 15,0/307,9; MAT-8.3 10,8/200,8; MAT-8.4 9,6/189,7; MAT-5.3 7,3/187,1; MAT-5.6 18,7/182,3; MAT-6.2 6,1/95,0; MAT-4.4 4,4/62,8 (miền mat lượt 11:05 tốn 3763 s theo dữ liệu lưu; chưa điều tra nguyên nhân). Tăng nhiều nhất (chênh nhỏ, 1,2–5,8 s): XEM-7.3 +1,2; DA-0.3 +1,2; XEM-7.1 +1,6; DA-0.3b +1,6; DONG-7.2 +1,9; XUAT-6.2 +3,7; DA-0.2 +5,4; DONG-4.4 +5,7; VAI-2.3 +5,8; XEM-7.2 +6,3.

**LỖI TẦNG (3 cổng, đều chậm chạy < 10 s)**: KIEM-1.4 9,76 s trong lượt 17:03 (tầng xếp 14,2 s, số đo sạch 2026-12-13); XEM-2.1 8,07 s (xếp 13,8 s); XEM-2.3 7,28 s (xếp 13,6 s) — hai cổng xem đo ở lượt chạy lại. Cả ba chỉ có số đo cũ 2026-12-13 (không đo lại ở lượt xếp tầng 14f). Không có cổng nhanh nào ≥ 10 s ở lượt này (KIEM-2.2 8,58 s, KIEM-1.8 `ca` 3,44 s/`giay` 1,89 s).

**Đo lại sạch ngay sau** (18:06:34–18:10:15, `kiem\so_do_tang\do_lai_2026-12-14g.json`, `do_cong.py --lan 3`, 15/15 `sach`, máy 0 cargo, CPU ~19 %): trung vị (3 lần) — KIEM-1.8 `ca` 4,74 s (25,28; 4,74; 4,76: lần đầu cao) và `giay` 3,09 s; KIEM-1.4 **9,90 s** (12,23; 9,87; 9,90); KIEM-2.2 9,32 s (10,54; 9,32; 9,25); XEM-2.1 8,24 s (10,43; 8,24; 8,12); XEM-2.3 7,54 s (8,97; 7,54; 7,42); tất cả đạt. Theo luật (trung vị sạch ≥ 10 s mới chậm) quyết định: **KIEM-1.4, XEM-2.1, XEM-2.3 chuyển cham → nhanh; KIEM-1.8, KIEM-2.2 giữ nhanh**. Tầng mới **332 nhanh / 48 chậm**. Ghi chú: KIEM-1.4 trung vị 9,90 s sát ranh (lần đầu 12,2 s); không thêm vùng đệm.

**Sửa file**: `kiem\so_do_tang\tong_hop_2026-12-14g.json` (mới, bản 14f + 6 cổng đo g, giây = trung vị, trạng thái xấu nhất); `kiem\cong\kiem.toml`, `kiem\cong\xem.toml` (CHỈ dòng `tang` + chú thích số đo của KIEM-1.4, KIEM-1.8, KIEM-2.2, XEM-2.1, XEM-2.3); `kiem\TANG_CONG.md` sinh lại. Sao lưu: `kiem\_truoc_sua\{kiem,xem}.toml.truoc_day_du2_2026-12-14`, và `scratchpad\day_du2_1214\v2\truoc\`. Kiểm: `--khung` mã 0 (332/48, 0 lỗi khung); pytest 6 tệp cổng tổng **127 passed** (125 s).


## Xếp lại tầng theo cách A sau opt-level 3 (2026-12-14 15:03–16:44)

**Việc**: đo lại sạch các cổng có thể đổi tầng, xếp lại theo luật hiện hành (ranh 10 s, trần 900 s, không vùng đệm), đo VAI-1.9/VAI-2.7 5 lần, chạy MỘT lượt tầng nhanh. Không sửa mã trình đo/cổng tổng, không đổi luật. Tác giả: đợt xếp tầng (người kiểm độc lập ghi biên bản riêng).

**Tập cổng đo** (67 mục = 79 cổng; mỗi mục 3 lần = 201 lệnh `do_cong.py`, mỗi lúc một lệnh; bản ghi `kiem\so_do_tang\do_lai_2026-12-14f.json`, 201/201 `sach: true`, 0 quá giờ, mọi `rc`/trạng thái đạt): (a) 26 cổng lệch tầng lượt 11:05; (b) 36 mục miền Mặt đã đổi lệnh sang `--release` (so `mat.toml` với `mat.toml.truoc_release_2026-12-14.bak`) cộng MAT-6.3 và MAT-10.1 (đã `--release` từ trước, giây đổi nhiều sau opt 3); (c) cổng mà giây sau opt 3 (`opt3_1214\*.json`) nằm phía khác ranh: DONG-3.1 (9,2), KIEM-2.2 (9,3), MAT-7.1 (8,5), MAT-9.2 (9,6) và các cổng đã có ở (a)/(b); XUAT-3.8 đưa vào vì số `opt3_1214` của 3 cổng nhanh (ghi_ms 28,2; nguoi_ghi_ms 36,0; thu_vrm_so_loi 12,4) là số có BIÊN DỊCH `xuong-vrm` lúc chạy (lệnh `xuong-vrm` bị loại khỏi dựng sẵn), không phải số ấm. Danh sách + lý do từng mục: nháp `scratchpad\xep_tang_1214\v2\chon.json`. Ước trước ~45–50 phút; thực tế **82 phút** (15:03:21 → 16:25:33; lượt 1 ~28 phút vì chạy nguội; ~20 s kiểm sạch mỗi lệnh).

**Kiểm sạch** trước MỖI lệnh: cargo/rustc ≤ 2 (thực tế luôn 0), không có exe test lạ, CPU nền ≤ 25 %. Chờ 2 phút tối đa 10 lần: có 5 lần chờ (4 lệnh), không lệnh nào phải đo khi CPU > 25 %. **Cảnh báo cách đo CPU**: `LoadPercentage` của WMI (cũng là thứ `do_cong.py` ghi vào `cpu_truoc/cpu_sau`) nhiễu — nhảy 35/71/96 % trong khi `Get-Counter \Processor(_Total)` chỉ 6–9 %, vì chính lần khởi động PowerShell làm nó vọt. 14 lệnh đầu (gd) dùng WMI ≤ 25 % (nghiêm hơn thực tế), từ lệnh thứ 15 (15:17) dùng bộ đếm hiệu năng 3 mẫu/3 s (tối đa 23 % trong 187 lệnh). Vì thế chú thích trong toml/tong_hop ghi "CPU nền ≤ 25 % theo bộ đếm hiệu năng; WMI do_cong ghi a–b %, nhiễu". Tiến trình nền trong lúc đo: `strata`/`serve.server` (python, phiên khác) hầu như rảnh; MacTray 3 % CPU-giây/2 s.

**Kết quả**: 40/79 cổng ĐỔI tầng, tất cả chậm → nhanh (không có nhanh → chậm). **Tầng: 289 nhanh / 91 chậm → 329 nhanh / 51 chậm** (380 cổng). Tổng giờ tầng chậm 6899 → 2793 s. Mọi cổng đo đều đạt (không có trượt) nên chuyện "trượt mà < 10 s" không xảy ra ở tập này.

| cổng | 3 số đo (s) | trung vị | trạng thái | tầng cũ → mới |
|---|---|---|---|---|
| DA-2.8 | 3.95, 3.77, 3.73 | 3.77 | đạt | chậm → nhanh **ĐỔI** |
| DA-99.1 | 0.88, 0.82, 0.87 | 0.87 | đạt | chậm → nhanh **ĐỔI** |
| DONG-3.1 | 9.17, 9.39, 9.21 | 9.21 | đạt | chậm → nhanh **ĐỔI** |
| GD-1.1 | 2.88, 2.55, 2.52 | 2.55 | đạt | chậm → nhanh **ĐỔI** |
| GD-1.2 | 1.94, 1.77, 1.72 | 1.77 | đạt | chậm → nhanh **ĐỔI** |
| GD-2.2 | 8.59, 8.38, 8.39 | 8.39 | đạt | chậm → nhanh **ĐỔI** |
| GD-3.2 | 8.45, 6.64, 6.64 | 6.64 | đạt | chậm → nhanh **ĐỔI** |
| GD-3.3 | 9.37, 7.58, 7.65 | 7.65 | đạt | chậm → nhanh **ĐỔI** |
| GD-4.2 | 1.58, 1.20, 1.26 | 1.26 | đạt | chậm → nhanh **ĐỔI** |
| GD-5.1 | 8.02, 5.09, 5.00 | 5.09 | đạt | chậm → nhanh **ĐỔI** |
| GD-6.1 | 1.41, 1.23, 1.22 | 1.23 | đạt | chậm → nhanh **ĐỔI** |
| GD-7.1 | 2.26, 1.36, 1.34 | 1.36 | đạt | chậm → nhanh **ĐỔI** |
| GD-7.3 | 3.63, 2.77, 2.79 | 2.79 | đạt | chậm → nhanh **ĐỔI** |
| GD-7.4 | 2.68, 1.91, 1.79 | 1.91 | đạt | chậm → nhanh **ĐỔI** |
| GD-7.5 | 1.78, 0.91, 0.88 | 0.91 | đạt | chậm → nhanh **ĐỔI** |
| GD-8.1 | 6.98, 4.81, 4.66 | 4.81 | đạt | chậm → nhanh **ĐỔI** |
| GD-9.2 | 4.76, 3.76, 3.69 | 3.76 | đạt | chậm → nhanh **ĐỔI** |
| KIEM-1.8/ca | 5.39, 4.37, 4.32 | 4.37 | đạt | nhanh → nhanh |
| KIEM-1.8/giay | 2.79, 2.82, 2.75 | 2.79 | đạt | nhanh → nhanh |
| KIEM-2.2 | 8.78, 8.57, 8.35 | 8.57 | đạt | chậm → nhanh **ĐỔI** |
| MAT-0.1 | 0.28, 0.28, 0.28 | 0.28 | đạt | nhanh → nhanh |
| MAT-0.2 | 4.15, 4.04, 3.87 | 4.04 | đạt | chậm → nhanh **ĐỔI** |
| MAT-0.3 | 0.57, 0.51, 2.67 | 0.57 | đạt | nhanh → nhanh |
| MAT-1.1 | 0.24, 0.26, 0.30 | 0.26 | đạt | nhanh → nhanh |
| MAT-1.2 | 1.17, 0.74, 0.70 | 0.74 | đạt | nhanh → nhanh |
| MAT-1.3 | 0.79, 0.65, 0.70 | 0.70 | đạt | nhanh → nhanh |
| MAT-1.4 | 0.59, 0.59, 0.64 | 0.59 | đạt | nhanh → nhanh |
| MAT-1.5 | 0.24, 0.24, 0.24 | 0.24 | đạt | nhanh → nhanh |
| MAT-10.1 | 197.64, 195.81, 191.73 | 195.81 | đạt | chậm → chậm |
| MAT-2.1 | 1.25, 1.28, 1.29 | 1.28 | đạt | chậm → nhanh **ĐỔI** |
| MAT-2.2 | 0.22, 0.22, 0.22 | 0.22 | đạt | nhanh → nhanh |
| MAT-2.3 | 0.22, 0.24, 0.22 | 0.22 | đạt | nhanh → nhanh |
| MAT-2.4 | 0.24, 0.24, 0.22 | 0.24 | đạt | nhanh → nhanh |
| MAT-2.5 | 0.24, 0.24, 0.22 | 0.24 | đạt | nhanh → nhanh |
| MAT-3.1 | 0.63, 0.55, 0.72 | 0.63 | đạt | nhanh → nhanh |
| MAT-3.2 | 0.67, 0.65, 0.75 | 0.67 | đạt | nhanh → nhanh |
| MAT-3.3 | 0.50, 0.52, 0.64 | 0.52 | đạt | nhanh → nhanh |
| MAT-4.1 | 0.61, 0.49, 0.60 | 0.60 | đạt | nhanh → nhanh |
| MAT-4.2 | 3.14, 3.06, 2.94 | 3.06 | đạt | chậm → nhanh **ĐỔI** |
| MAT-4.3 | 2.75, 2.74, 2.76 | 2.75 | đạt | chậm → nhanh **ĐỔI** |
| MAT-4.4 | 4.26, 4.25, 4.29 | 4.26 | đạt | chậm → nhanh **ĐỔI** |
| MAT-5.1 | 0.94, 0.92, 1.16 | 0.94 | đạt | chậm → nhanh **ĐỔI** |
| MAT-5.2 | 14.69, 15.20, 16.04 | 15.20 | đạt | chậm → chậm |
| MAT-5.3 | 7.21, 7.25, 6.96 | 7.21 | đạt | chậm → nhanh **ĐỔI** |
| MAT-5.4 | 0.92, 0.91, 0.89 | 0.91 | đạt | chậm → nhanh **ĐỔI** |
| MAT-5.5 | 0.92, 0.94, 0.91 | 0.92 | đạt | chậm → nhanh **ĐỔI** |
| MAT-5.6 | 18.34, 18.52, 18.44 | 18.44 | đạt | chậm → chậm |
| MAT-5.7 | 35.64, 35.52, 35.30 | 35.52 | đạt | chậm → chậm |
| MAT-5.8 | 1.50, 1.51, 1.52 | 1.51 | đạt | chậm → nhanh **ĐỔI** |
| MAT-6.2 | 5.79, 5.76, 6.26 | 5.79 | đạt | chậm → nhanh **ĐỔI** |
| MAT-6.3 | 43.11, 42.34, 41.36 | 42.34 | đạt | chậm → chậm |
| MAT-7.1 | 8.48, 8.37, 8.15 | 8.37 | đạt | chậm → nhanh **ĐỔI** |
| MAT-7.2 | 14.38, 14.07, 13.87 | 14.07 | đạt | chậm → chậm |
| MAT-7.3 | 2.22, 2.19, 2.17 | 2.19 | đạt | chậm → nhanh **ĐỔI** |
| MAT-7.4 | 0.47, 0.46, 0.49 | 0.47 | đạt | nhanh → nhanh |
| MAT-8.1 | 2.54, 2.47, 2.57 | 2.54 | đạt | chậm → nhanh **ĐỔI** |
| MAT-8.2 | 0.26, 0.25, 0.24 | 0.25 | đạt | nhanh → nhanh |
| MAT-8.3 | 10.76, 10.67, 10.60 | 10.67 | đạt | chậm → chậm |
| MAT-8.4 | 9.70, 9.46, 9.49 | 9.49 | đạt | chậm → nhanh **ĐỔI** |
| MAT-9.1 | 0.26, 0.26, 0.30 | 0.26 | đạt | nhanh → nhanh |
| MAT-9.2 | 9.76, 9.25, 9.29 | 9.29 | đạt | chậm → nhanh **ĐỔI** |
| TOC-2.7 | 5.65, 5.24, 5.67 | 5.65 | đạt | chậm → nhanh **ĐỔI** |
| VAI-1.9 | 0.72, 0.68, 0.72 | 0.72 | đạt | chậm → nhanh **ĐỔI** |
| VAI-2.2 | 4.84, 4.80, 5.09 | 4.84 | đạt | chậm → nhanh **ĐỔI** |
| VAI-2.5 | 0.67, 0.65, 0.70 | 0.67 | đạt | chậm → nhanh **ĐỔI** |
| XEM-1.4 | 6.98, 5.12, 10.30 | 6.98 | đạt | chậm → nhanh **ĐỔI** |
| XUAT-3.8 | 0.30, 0.30, 0.63 | 0.30 | đạt | nhanh → nhanh |
| XUAT-3.8/ghi_ms | 0.31, 0.32, 0.42 | 0.32 | đạt | nhanh → nhanh |
| XUAT-3.8/nguoi_4_xuong | 3.67, 3.64, 3.82 | 3.67 | đạt | nhanh → nhanh |
| XUAT-3.8/nguoi_doc_lai | 5.68, 5.82, 5.84 | 5.82 | đạt | nhanh → nhanh |
| XUAT-3.8/nguoi_ghi_ms | 0.70, 0.68, 0.75 | 0.70 | đạt | nhanh → nhanh |
| XUAT-3.8/nguoi_kiem_vrm | 5.13, 5.19, 4.81 | 5.13 | đạt | nhanh → nhanh |
| XUAT-3.8/thu_vrm_so_loi | 11.31, 11.93, 11.86 | 11.86 | đạt | chậm → chậm |
| XUAT-3.8/tu_the_t_phu | 5.46, 5.60, 5.45 | 5.46 | đạt | nhanh → nhanh |
| XUAT-5.5 | 0.28, 0.27, 0.49 | 0.28 | đạt | nhanh → nhanh |
| XUAT-5.5/cat_k8 | 0.25, 0.25, 0.25 | 0.25 | đạt | nhanh → nhanh |
| XUAT-5.5/ms | 0.31, 0.31, 0.38 | 0.31 | đạt | chậm → nhanh **ĐỔI** |
| XUAT-5.5/nguoi_mb | 0.34, 0.34, 0.32 | 0.34 | đạt | nhanh → nhanh |
| XUAT-5.5/nguoi_ms | 0.36, 0.34, 0.42 | 0.36 | đạt | nhanh → nhanh |

**Cổng sát ranh** (trung vị 8–12 s, 3 số đo ở bảng trên): DONG-3.1 9,2 (9,2/9,4/9,2); GD-2.2 8,4 (8,6/8,4/8,4); KIEM-2.2 8,6 (8,8/8,6/8,3); MAT-7.1 8,4 (8,5/8,4/8,1); MAT-8.3 10,7 (10,8/10,7/10,6, chậm); MAT-8.4 9,5 (9,7/9,5/9,5); MAT-9.2 9,3 (9,8/9,2/9,3); XUAT-3.8/thu_vrm_so_loi 11,9 (11,3/11,9/11,9, chậm). Cổng chưa đo lại, số cũ trong 8–12 s: xem TANG_CONG.md (vd DONG-8.2 12,1; TOC-2.4 11,2). Chỉ liệt kê, không đệm.

**Sửa file**: 9 tệp `kiem\cong\{da,dong,gd,kiem,mat,toc,vai,xem,xuat}.toml`, CHỈ dòng `tang` + chú thích số đo (40 cổng đổi tầng + vài chú thích số mới của cổng ở lại chậm/nhanh: 2+1+14+2+23+1+3+1+2 = 49 dòng); sao lưu trước ở `kiem\_truoc_sua\<miền>.toml.truoc_xep_tang_2026-12-14` và `scratchpad\xep_tang_1214\v2\truoc\`. `tong_hop_2026-12-14f.json` = bản sao `14d` + 79 số mới (giây = trung vị, trạng thái = xấu nhất). `TANG_CONG.md` sinh lại (329/51, ghi chú "giây đo sau opt-level 3 và dựng sẵn"; sao lưu bản trước trong `truoc\`). `python -I kiem\cong_tong.py --khung`: **mã 0** (khung_loi 0, 329 nhanh, 51 chậm, chưa có số 0, thiếu 99.1 = 0). pytest `kiem\test_cong_tong*.py` + `test_do_cong.py` + `thu_cong_tong.py`: 88 qua (116 s); `test_vai_tro.py`: 39 qua; tổng **127 qua**.

**VAI-1.9 và VAI-2.7, mỗi cổng 5 lần** (`xuong-kiem cong --mien vai --muc <ID> --json`, kiểm sạch trước mỗi lần, cargo/rustc 0, CPU ≤ 15 %; toàn bộ đầu ra từng lần ở `scratchpad\xep_tang_1214\v2\vai5\`): VAI-1.9 **5/5 đạt**, mã 0, 0,658 / 0,681 / 0,680 / 0,660 / 0,660 s; VAI-2.7 **5/5 đạt**, mã 0, 3,13 / 3,11 / 3,07 / 3,09 / 3,05 s. stderr rỗng. Đầu ra JSON của cổng chỉ có `nguong = "mã thoát 0"` và `do_duoc = null`: KHÔNG có số ms/khung, p95 hay % dư so ngưỡng 8 ms (cổng đọc mã thoát; số ms nằm trong stdout của test, không qua JSON). Muốn thấy ms/khung phải chạy test với `--nocapture` (cần cargo, đợt này không tự gõ). Không còn thấy kiểu "2 đạt / 1 trượt" của 14b.

**Một lượt tầng nhanh** (`python -I kiem\cong_tong.py --tang nhanh`, 16:32:17 → 16:43:12, thư mục `kiem\ra_tong\20261214_163217`, cargo 0 / CPU 13 % trước khi chạy): dựng sẵn **28,7 s** (68 lệnh, 1 lỗi cũ = `xuong-hinh-sua --test sinh` mã 101, 2 cổng không dựng sẵn được LOI-3.5/XUAT-2.11, 3 lệnh xuong-vrm bị loại); đồng hồ tường **654,9 s** (trần 900 s: không vượt); **329 cổng nhanh**; 326 đạt, 3 trượt; **LỖI TẦNG 2**; mã thoát **1**. Đỏ (nguyên văn): `DA-2.10: truot ... nam_tay_o_p_thieu ≤ 0 (đo 11,0)`; `DA-4.2: truot, mã thoát 101 (mã thoát 0 yêu cầu)`; `DA-5.2: truot ... 90 ≤ ty_le_o_p (đo 47,76)` — ba cổng này trượt từ trước (lượt 10:33 cũng đỏ; VAI-2.7 đỏ ở 10:33 nay đạt). LỖI TẦNG: `cổng tầng nhanh KIEM-1.8 (miền kiem): lượt này chạy 22.9612 s >= ngưỡng 10 s → phải là tang = "cham"` (đây là cổng con `ca` = `cargo test -p xuong-kiem --test co_file`) và `cổng tầng nhanh KIEM-2.2 (miền kiem): lượt này chạy 10.4361 s >= ngưỡng 10 s`. Theo lệnh, KHÔNG xếp lại lần nữa, không chạy lượt hai. Đối chiếu: KIEM-1.8/ca: 3,8 s (10:33), 10,3 s (11:05), 4,3–5,4 s (đo riêng 3 lần, 14f), 23,0 s (lượt này) — dao động lớn, nghi tải/biên dịch xen kẽ trong lượt (chưa xác định nguyên nhân); KIEM-2.2: 9,2 s (11:05), 8,3–8,8 s (đo riêng), 10,4 s (lượt).

**So với lượt 10:33** (417,8 s tường, 289 cổng, dựng sẵn 16,7 s, 4 trượt, 0 lỗi tầng): nay 654,9 s, 329 cổng, dựng sẵn 28,7 s, 3 trượt, 2 lỗi tầng. +237 s tường đến từ: 40 cổng mới vào tầng nhanh (+171,0 s) và 289 cổng chung chậm hơn (397,6 → 451,4 s, +54 s; trong đó KIEM-1.8/ca +19,2 s, kiem +21,7, gd +11,3, dong +10,6, xem +10,5, xuat +6,2; chỉ miền Mặt nhanh hơn: 27,6 → 15,0 s nhờ `--release`). Phần chậm đi ở miền không phải Mặt không do opt-level (chỉ chạm `[profile.release]`; các cổng ấy chủ yếu là test debug): nghi tải nền khác nhau giữa hai lượt, KHÔNG đo được trong đợt này. Cổng nhanh ≥ 8 s trong lượt: DONG-3.1 9,6; GD-2.2 8,6; GD-3.2 8,6; GD-3.3 9,7; GD-5.1 8,8; GD-9.1 9,5; KIEM-1.8/ca 23,0; KIEM-2.2 10,4; KIEM-3.2 8,9; MAT-7.1 8,5; MAT-8.4 9,8; MAT-9.2 9,5; NGUON-6.2 9,2; XUAT-8.1/hong_json 8,6.

**Chưa làm / đáng ngờ**: (1) 2 LỖI TẦNG ở KIEM-1.8/ca và KIEM-2.2 còn mở (không xếp lại theo lệnh; nếu đo lại nhiều lần KIEM-1.8/ca thấy hay ≥ 10 s thì phải lên chậm). (2) Mốc "ước 851 s" trong TANG_CONG.md là tổng số đo từng cổng (một phần số cũ), không phải đồng hồ tường. (3) Cổng tầng chậm chưa đo lại ở đợt này vẫn mang số trước opt 3 (vd DONG-7.2, VAI-3.3, TOC-1.5…); chúng chỉ có thể nhanh hơn. (4) Không đo MAT-6.1 (8,2 s, đã nhanh).



### Kiểm độc lập (người kiểm vòng 11 KIEM-4.2, 2026-12-14 16:45–17:05)

Tự đọc dữ liệu thô, không tin số tác giả. Nháp: `scratchpad\kiem_xep_tang_1214\` (soat.py, diff_toml.py, luot.py, thu5.py + `thu5\`, `truoc\`).

- **Xếp tầng KHỚP luật và dữ liệu.** `do_lai_2026-12-14f.json`: 201 bản ghi = 67 mục × 3 lần, 79 cổng; mọi bản ghi `sach: true`, tiến trình 0–0, rc 0, 0 quá giờ, đủ trường. `tong_hop_14f` = `14d` + đúng 79 số (trung vị = phần tử `len//2`, trạng thái xấu nhất), 0 lệch. Tầng trong toml khớp ranh 10 s ở cả 380 cổng; tự đếm **329 nhanh / 51 chậm**. 9 toml chỉ khác bản sao lưu ở dòng `tang` + chú thích (49 dòng; tomllib: 40 cổng chậm → nhanh, không khoá nào khác đổi). Bản sao lưu `mat.toml` đã gồm sửa `--release` của miền Mặt (lệnh = `mat.toml.truoc_ghi_tang…bak`, khác `truoc_release…bak` 37 lệnh).
- `--khung` mã 0 (329/51, chưa có số 0); pytest **127 passed** (113 s); `bien-ban` mã 0 (345/0), tomllib 346/0.
- **CPU:** WMI `cpu_truoc/cpu_sau` trong do_lai lên 99/100 % (30/201 bản ghi > 25) nhưng luật mã (`_sach`) chỉ xét `sach` + số tiến trình ≤ 2 → không bản ghi nào "không sạch". Nhật ký `do_vong.log`: 201 lần kiểm, cpu% tối đa 25, cargo 0, 5 lần chờ.
- **Tầng chậm 51:** mọi cổng có bản ghi gốc sạch khớp (`loi_do_goc` rỗng) và đều ≥ 10 s ở lượt day-du 11:05 (ngắn nhất XEM-2.3 10,2; KIEM-1.4 10,7; GD-2.3 11,0). 6 cổng chậm trượt (DA-2.9, VAI-1.8, VAI-2.6, VAI-3.5, VAI-3.6, XEM-7.3) đều ≥ 10 s thật → không có cổng trượt bị giấu. 43/51 chưa đo lại sau opt 3 (vd DONG-7.2 399,1; VAI-3.3 274,0; TOC-1.5 98,8): hợp lệ theo luật.
- **Lượt 16:32 KHỚP json thô:** 329 cổng, 326 đạt, 3 trượt Da, 654,93 s, dựng sẵn 28,66 s, 2 lỗi tầng, mã 1 (`nhanh_ma.txt`). So 10:33: chỉ VAI-2.7 truot → dat.
- **2 lỗi tầng — không do biên dịch:** tệp test debug `co_file-65ec2bcd33e68843.exe` dựng 10:33:11, không đổi; không artefact nào trong `target\{debug,release}\build` sửa sau ~14:2x. Đo sạch 16:54–16:56 (0 cargo, CPU ≤ 12 %): KIEM-1.8 5/5 đạt, ca 3,40–3,50 s; KIEM-2.2 5/5 đạt 8,43–8,77 s. Chạy thẳng test: làm ấm 0,87 + quét 0,85 + `gom_ham` (duyệt cả venv `xuong-dong-nhap\cong_cu` 27.506 tệp) ≈ 3,2 s. 22,96 s trong lượt = 6,7× mức rảnh; nghi IO lạnh/tải lạ lúc đó, chưa chứng minh.
- **+54 s ở 289 cổng chung:** lượt 10:33 là lượt nhanh bất thường. Bỏ mat + KIEM-1.8 (266 cổng): 08:41 399,7; 09:56 400,3; **10:33 364,2**; 11:05 429,2; 16:32 410,5 s. 11:05 đã chậm TRƯỚC khi đổi `Cargo.toml` (14:13) → loại giả thuyết fingerprint sau đổi opt-level. Không đủ bằng chứng để quy cho nguyên nhân cụ thể.
- **Biên bản:** KIEM-4.2 vòng 11 `truot` (giữ `bo_theo_loi_nguoi_dung`); KIEM-1.8 giữ `dat`, nối `[bo_sung_2026_12_14_e]`.

## Đổi release opt-level s → 3 (2026-12-14 14:13–15:01)

**Lời người dùng** (điều phối chuyển): hỏi "Đổi cấu hình release chung sang tối ưu tốc độ (opt-level 3) trong xuong\Cargo.toml?" — người dùng: "Có, đổi sang 3".

**Diff** (`xuong\Cargo.toml` dòng 30; sao lưu `xuong\Cargo.toml.truoc_opt3_2026-12-14.bak`, đề xuất GIỮ): `30c30  < opt-level = "s"  --- > opt-level = 3`. `lto = true`, `strip = true` giữ nguyên, không đụng gì khác.

**Dựng lại** (`kiem\cong_tong_dung.dung_san(day-du)` qua nháp `opt3_1214\dung.py`, 14:13:24 → ~14:22:40): **563,5 s tường**, 71 lệnh, 1 lỗi, 2 cổng không dựng sẵn được (LOI-3.5, XUAT-2.11), 3 lệnh xuong-vrm bị loại (biên dịch lúc cổng chạy). Lỗi duy nhất = `cargo test -p xuong-hinh-sua --release --no-run --test sinh --test ngoai_mau_cong` mã 101: crate không có test target `sinh` (chỉ có sinh_gia.rs) — Y HỆT lỗi lượt 11:05, không liên quan opt-level; không phải lỗi biên dịch. Tải trước: cargo/rustc 0, CPU 0-29 %.

**So số trước/sau** (đường `target\debug\xuong-kiem.exe cong --mien <m> [--muc ID] --json`, XUONG_VANG_BAT_BUOC=1, tuần tự, cargo/rustc 0 trước mỗi lệnh; mốc = lượt 11:05 `ra_tong\20261214_110520`, riêng Mặt thêm 13:46). So theo (id, ten) vì nhiều cổng trùng ID:

| Cổng | Số trước | Số sau | Kết luận |
|---|---|---|---|
| a. MAT-6.3 | 52,2 s (13:46); đạt, mã 0 | 42,6 s; đạt, mã 0 | giống; chỉ giờ đổi (-18 %) |
| b. miền xuất 81 cổng | 81/81 đạt | 81/81 đạt, mã thoát từng cổng giống | giống; 6 số đo thời gian lệch nhỏ: XUAT-2.11 ghi_ms 5,7→4,0; 3.8 ghi_ms 1,1→1,3; 3.8 nguoi_ghi_ms 11,3→12,2; 4.6 giay 0,057→0,061; 5.5 ms 0,36→0,5; 5.5 nguoi_ms 11,1→8,9 (đều ≪ ngưỡng 300/400/0,5/1500) |
| b'. KIEM-2.2 (golden-xuat) | đạt, giay_sinh 8,4 | đạt, 8,6 | giống (mã 0 = byte/bit trùng đáp án) |
| c. DA-0.3 (trùng bit) / DA-0.3b | đạt mã 0 (48,8 s / 44,3 s) | đạt mã 0 (49,7 s / 44,9 s) | giống |
| d. DONG-3.1 | đạt 9,5 s | đạt 9,5 s | giống |
| e. miền dong 40 | 40/40 đạt, 785,7 s | 40/40 đạt, 806,0 s | giống (không số đo kết quả đổi) |
| e. miền vai 25 | 22 đạt + VAI-2.6, 3.5, 3.6 trượt (cũ) | y hệt: 22 đạt, cùng 3 trượt | giống; 642,6 → 614,1 s |
| e. miền mat 44 | 44/44 đạt | 44/44 đạt; không `do_duoc`/trạng thái/mã nào khác 13:46 | giống; tổng 495,4 s (13:46) → 421,9 s; MAT-10.1 241,3 → 198,2 s; MAT-5.7 37,7 → 36,2 s |

Số kết quả (băm, độ lệch, đếm, đạt/trượt) giống hệt; chỉ số THỜI GIAN đổi. Không phải khôi phục `Cargo.toml`. Lệnh cargo cuối ~15:00; sau đó cargo/rustc 0, CPU ~3 %. Nháp: `C:\Users\Ryzen\AppData\Local\Temp\claude\s\607002077361\scratchpad\opt3_1214\` (dung.out, *.json từng cổng, so.py, log).

## Lượt --tang day-du đầu tiên (2026-12-14 11:05–13:00)

**Lượt:** `python -I kiem\cong_tong.py --tang day-du`, bắt đầu 11:05:19, xong 13:00:47, tường 6927 s (115,5 phút); mã thoát **1**. Ra: `kiem\ra_tong\20261214_110520\` (tong.json + 11 mien_*.json). Nháp: `...\scratchpad\day_du_1214\` (day_du.out, chay_lai.txt). Trước lượt: cargo/rustc 0, CPU ~7-10 %; `--khung` mã 0.

**Dựng sẵn:** 74 lệnh, 242,6 s, 1 lỗi (xuong-hinh-sua `--test sinh`: không có test target `sinh`, mã 101), 2 cổng không dựng sẵn được (LOI-3.5, XUAT-2.11), 3 lệnh xuong-vrm bị loại. exe dùng: target\release\xuong-kiem.exe (sửa 2026-12-12 21:30).

**Cổng:** 380 chạy (289 nhanh + 91 chậm); đạt 373, trượt 7, quá giờ 0, lỗi chạy 0. Theo miền (đạt/trượt): da 40/4, dong 40/0, gd 27/0, kiem 19/0, loi 22/0, mat 44/0 (3763 s), nguon 22/0, toc 24/0, vai 22/3, xem 32/0, xuat 81/0. Lỗi khung/tầng: 26 (`tong_khung_loi=26`): KIEM-1.8 (tầng nhanh nhưng đo 10,35 s ≥ 10) và 25 cổng tầng chậm đo < 10 s (DA-2.8, DA-99.1, DONG-3.1, GD x15, KIEM-2.2, MAT-2.1, TOC-2.7, VAI-1.9, VAI-2.2, VAI-2.5, XEM-1.4, XUAT-5.5). Không có 99.1 thiếu.

**Cổng trượt (cả 7 đúng kỳ vọng, không cổng đỏ ngoài kỳ vọng):**

| Miền | ID | Tầng | Giây | Dòng lỗi / số đo |
|---|---|---|---|---|
| da | DA-2.9 | chậm | 79,7 | `mặc định #14 trên Antonia phải đạt N 67/67 (nền v5)`: left 57, right 67 (do_antonia_ba_dang) |
| da | DA-2.10 | nhanh | 3,1 | nam_tay_o_p_thieu = 11, ngưỡng ≤ 0 |
| da | DA-4.2 | nhanh | 0,19 | `no test target named sinh in xuong-hinh-sua` (lệnh cổng) |
| da | DA-5.2 | nhanh | 2,7 | ty_le_o_p = 47,76, ngưỡng ≥ 90 |
| vai | VAI-2.6 | chậm | 71,0 | da lộ 0,1553 % / 0,0944 % / 0,1435 % ≥ 0,05 % (mai__ao_thun_kinh, realistic_1__ao_quan_tam, women_in_jeans__jean_ao_len) |
| vai | VAI-3.5 | chậm | 68,7 | bộ trượt: vay_xanh_mu giãn 109,11 %, do_chien 48,72 %, bo_cong_so 1 đỉnh xuyên + 3409,32 % (> 5) |
| vai | VAI-3.6 | chậm | 67,3 | cùng test ba_bo như VAI-3.5 |

**Chạy lại riêng (máy sạch lúc đầu; 3 lần mỗi cổng, target\debug\xuong-kiem.exe):** VAI-1.8 đạt 3/3 (68,4 / 45,5 / 45,9 s); XEM-7.3 đạt 3/3 (42,0 / 40,7 / 33,0 s); KIEM-1.8 đạt 3/3 (7,35 / 4,42 / 5,52 s: nhanh/chậm quanh ngưỡng 10 s, thất thường vì biên dịch); VAI-1.9 TRƯỢT 3/3 (0,97 / 0,94 / 0,92 s) rồi lần thứ 4 (kiểm lý do) ĐẠT 0,74 s; VAI-2.7 TRƯỢT 3/3 (6,97 / 4,02 / 3,92 s) rồi lần thứ 4 ĐẠT 3,03 s. VAI-1.9/2.7 trong lượt đầy đủ đều đạt: là cổng đo tốc độ, kết quả đổi theo lúc chạy (không ghi được nguyên văn dòng lỗi 3 lần đầu, chỉ có trạng thái). Không kết luận nguyên nhân. Chưa có biên bản kiểm độc lập cho lượt này.

### Kiểm độc lập (2026-12-14 13:08–13:30, nháp `…\scratchpad\kiem_day_du_1214\`)
Người kiểm không phải tác giả; tự đọc json thô; không gõ cargo, không chạy cổng (điều phối cấm gọi cargo từ ~13:10 vì miền Mặt đang đo tốc độ), không chạy lại lượt.
- **Soát số: KHỚP.** 380 cổng = đúng 380 khoá (miền, id, ten) trong `kiem\cong\*.toml` (0 thiếu, 0 thừa, 0 lệch tầng); 289 nhanh + 91 chậm; 373 đạt / 7 trượt (3 nhanh: DA-2.10, DA-4.2, DA-5.2; 4 chậm: DA-2.9, VAI-2.6, VAI-3.5, VAI-3.6) / 0 quá giờ / 0 lỗi chạy. Tổng giây cổng 6679,92 (nhanh 473,03 + chậm 6206,89) + dựng sẵn 242,55 = 6922,5 ≤ 6927,4 s tường. Nguyên văn 7 cổng đỏ khớp bảng trên. `mat.toml` sửa 12:58:25 (miền Mặt, sang `--release`) SAU khi miền mat của lượt chạy xong (11:33–12:36) → lượt dùng lệnh mat cũ; ID không đổi.
- **Mã thoát 1:** chỉ `day_du.out` ghi (`MA_THOAT=1`); `tong.json` không có trường mã. Theo `cong_tong.py` có BA nguồn độc lập, mỗi nguồn một mình đã đủ: 7 cổng đỏ; 26 LỖI TẦNG; 1 LỖI DỰNG SẴN. Miễn 7 cổng đỏ thì vẫn mã 1.
- **Dựng sẵn so 10:33:** lỗi dựng cùng gốc DA-4.2 (`--test sinh` không tồn tại; lượt này gộp thêm `--test ngoai_mau_cong`), không có lỗi mới; 2 không dựng được (LOI-3.5, XUAT-2.11) và 3 lệnh `xuong-vrm` bị loại: y hệt 10:33.
- **26 lỗi tầng:** 25 cổng chậm chạy 0,40–9,55 s, nhưng số dùng để xếp tầng là 10,4–45,2 s. 22/25 số này lấy từ `do_lai_2026-12-13`/`-14`: đo khi chưa có dựng sẵn, CPU nền 55–100 % ở 12-13, và 8 bản ghi có 2 tiến trình cargo/rustc. Riêng VAI-1.9 (38,7 s, đo lúc 14b) dùng lệnh cũ chạy 2 test, trước khi `vai.toml` đổi lệnh lúc 09:43. Suy luận: số cũ gồm cả thời gian biên dịch và/hoặc đo lúc máy bận; không chứng minh được vì bản ghi cổng đạt không lưu đầu ra. KIEM-1.8/ca mất 10,35 s nhưng vẫn ĐẠT: lượt bấm giờ ≤ 2 s; cổng giay quét 0,3 s. Không xác định được vì sao lâu (không có stdout). Giả thuyết là đọc lạnh ở lượt làm ấm. Câu "vì biên dịch" trong khối tác giả chưa được kiểm chứng.
- **MAT-10.1 896,8 s / MAT-6.3 892,4 s:** sát 900 chỉ là trùng hợp. Hạn `qua_gio_giay` là 7200 / 3600 s; tầng day-du không có trần.
- **VAI-1.9 / VAI-2.7:** tác giả chạy lại khoảng 13:01–13:06:52, đúng lúc phiên miền Mặt chạy bài đo `phoi_that` (13:01:13–13:12:36, ~6 lõi). Cả hai là bài đo giờ (ms/khung ≤ 8 ms; p95 < 1 ms); các cổng không đo giờ chạy cùng lúc đều đạt. Lúc đó chỉ có 2 tiến trình cargo/rustc, nên theo luật "≤ 2" vẫn tính là "sạch" dù máy bận. Người kiểm chạy lại 5 lần: **0 lần, hoãn vì miền Mặt đang đo**. Kết luận: nhiều khả năng thất thường do tải; chưa có số sạch.
- `xuong-kiem bien-ban` mã 0 (345 đọc được, 0 hỏng; tomllib 346/0).
- **Biên bản:** KIEM-4.2 vòng 10 **`truot`** (giữ `bo_theo_loi_nguoi_dung`; trần/ranh không đổi). KIEM-1.8 nối `[bo_sung_2026_12_14_d]` (ket_luan `dat` giữ nguyên).

## Sửa test KIEM-1.8 (quét làm ấm) + tầng nhanh (2026-12-14 10:33–10:41)

**Lời đồng ý:** người dùng "Đồng ý sửa test" (điều phối chuyển nguyên văn) cho đúng một sửa: quét làm ấm một lần rồi mới bấm giờ; ngưỡng 2 s giữ nguyên.

**Diff** (`crates\xuong-kiem\tests\co_file.rs`, test `quet_that_xuong_crates_duoi_2_giay`, +7 dòng, 143 → 150): thêm trước lượt bấm giờ một `quet(goc)` làm ấm (`am`) kèm chú thích, in `DO quet_lam_am_giay=…` (chỉ để biết); thêm `assert!(am… không chứa "target")` và `assert_eq!((am.len(), số lỗi của am), (ds.len(), loi))` để lượt làm ấm không bị bỏ phủ. Giữ nguyên ngưỡng 2 s, thông báo lỗi, `DO quet_giay=` (số lượt bấm giờ), phạm vi quét, mọi khẳng định/test khác. Cổng `giay` đọc `DO quet_giay` khớp chính xác tên (lay_do.py) nên dòng mới không ảnh hưởng.

**Sao lưu:** `kiem\_truoc_sua\co_file.rs.truoc_2026-12-14` (bền) và `…\scratchpad\sua_kiem18_1214\truoc\co_file.rs`.

**Số:** (a) `xuong-kiem cong --mien kiem --muc KIEM-1.8 --json` 3 lần: đều đạt (ca 7,22 s gồm biên dịch lại / 3,38 / 3,36; giay đo 0,31 / 0,299 / 0,298 theo cổng, ≤2; trong lượt 0,294). (b) `cong_tong.py --khung` mã 0. (c) Lượt `--tang nhanh` 10:33:42 → 10:40:42, mã 1, ra `kiem\ra_tong\20261214_103344`: dựng sẵn 16,7 s, 1 lỗi dựng (xuong-hinh-sua `--test sinh`), tường ~420 s < 900 s, 4 cổng trượt (DA-2.10, DA-4.2, DA-5.2, VAI-2.7), KIEM-1.8 `ca` ĐẠT 3,82 s; KIEM-1.8 `giay` đạt. Không có lỗi tầng.

### Kiểm độc lập (2026-12-14 10:41–10:50, nháp `…\scratchpad\kiem_sua_kiem18_1214\`)
Người kiểm không phải tác giả; không gõ cargo, không sửa test, không chạy lại `--tang nhanh`.
- **Soát sửa: ĐÚNG PHẠM VI.** Diff với `kiem\_truoc_sua\co_file.rs.truoc_2026-12-14`: chỉ 2 khối thêm (5 dòng làm ấm trước `t0`, 2 assert giữ phủ), 0 dòng xoá/sửa. Ngưỡng 2 s, thông báo, `DO quet_giay` (lượt bấm giờ), phạm vi `crates\`, assert `target`, `gom_ham`, 13 test khác nguyên vẹn. Lượt làm ấm phải khớp lượt đo về số mục và số lỗi, và không chứa `target`. Đột biến trong đầu: nếu `quet` chậm đều 3 s thì test vẫn đỏ; chỉ phần chậm của lần đọc đầu bị loại (đúng ý được duyệt). Tác dụng phụ không chặn: cổng `giay` (release, cùng test) nay cũng đo lượt quét thứ hai; số không đổi đáng kể (0,294–0,392 s).
- **Soát số lượt 10:33: KHỚP.** 289 cổng nhanh, 285 đạt / 4 trượt; da 33/36, vai 14/15, 9 miền còn lại đạt hết (kiem 17/17). Tổng giây cổng 397,64 + dựng sẵn 16,66 = 414,3 ≤ 417,79 s tường (< 900). 0 LỖI TẦNG (chậm nhất NGUON-6.2 9,48 s). Mã 1 (`c_gio.txt` "MA=1"; `tong.json` không ghi mã). So lượt 09:56: đổi đúng 2 cổng — **KIEM-1.8/ca trượt → đạt**, **VAI-2.7 đạt → trượt**.
- **VAI-2.7: thất thường, không phải hồi quy.** Nguyên văn: `toc_do_20k_release` "p95 (trung vị 5 lần) 1.181 ms ≥ 1 ms" (`day_ao.rs:294`); 5 lần p95 1,181/1,212/1,077/2,078/1,104 ms. Không tệp `.rs`/`.toml` nào trong `crates\` sửa sau 09:56 ngoài `co_file.rs`; tệp mới nhất của xuong-vai 09:43:47, `vai.toml` 09:43:47 (trước lượt 09:56 đạt); exe test lượt dùng dựng 07:59:48; băm `d521721c8bd05711` khớp khi chạy lại. Chạy lại: cổng 3/3 đạt (3,09/3,07/3,09 s); exe chạy thẳng p95 trung vị 0,934/0,884/0,949 ms. Bài đo sát ranh (dư 5–12 %). Chỉ báo, không sửa miền vải.
- **KIEM-1.8 đo bổ sung (ấm, ngoài lượt):** cổng 3/3 đạt (ca 4,07/3,69/3,42 s; giay 0,379/0,307/0,392); exe test debug mới (dựng 10:33:11) chạy thẳng: làm ấm 0,862/0,929/0,877 s, bấm giờ 0,847/0,926/0,872 s. Trong lượt không có số quét (trình cổng không lưu stdout cổng đạt).
- `--khung` mã 0; `xuong-kiem bien-ban` mã 0 (345 đọc được, 0 hỏng; tomllib 346/0).
- **Biên bản:** KIEM-1.8 vòng 3 **`dat`** (sửa đúng phạm vi + đạt trong lượt chính thức; ghi rõ mới MỘT lượt, nguyên nhân đọc lạnh vẫn là suy luận). KIEM-4.2 vòng 9 **`truot`** (mã 1: DA-2.10, DA-4.2, DA-5.2, VAI-2.7; chưa có `--tang day-du`; giữ `bo_theo_loi_nguoi_dung`).

## Tầng nhanh sau đổi góc tay 9° (2026-12-14 09:56–10:06)

**`--khung`** (trước, 09:56): mã 0, 289 nhanh / 91 chậm, 0 lỗi khung, 0 cổng chưa có số đo (VAI-1.8/1.9 không đổi tên/tầng) → bỏ bước đo lại và xếp tầng.

**Lượt `--tang nhanh`** (09:56:14 → 10:04:36, một lần duy nhất; ra `kiem\ra_tong\20261214_095615`; đầu ra `…\scratchpad\tang_nhanh_1214e\tang_nhanh_dau_ra.txt`): máy sạch (0 tiến trình cargo/rustc, CPU 2–12 %).
- Dựng sẵn: 65 lệnh, 60,8 s; 1 lỗi dựng; 2 cổng không dựng sẵn được (LOI-3.5, XUAT-2.11); 3 lệnh `xuong-vrm` bị loại (giữ nguyên).
- Đồng hồ tường 501 s (cổng 437 s) so trần 900 s: trong trần. Mã thoát 1.
- 289 cổng nhanh: 285 đạt, 4 trượt, 0 lỗi tầng, 0 lỗi chạy; `tong_cong_khong_dat=4`, `tong_xong_khong_dat=1`.
- Trượt: DA-2.10 (11 > 0 ô nắm tay P thiếu; 3,0 s), DA-5.2 (ty_le_o_p 47,76 < 90; 2,7 s), DA-4.2 (0,17 s; `no test target named sinh in xuong-hinh-sua` — lệnh cổng trỏ test `sinh` không còn; đây cũng là lỗi dựng sẵn duy nhất), **KIEM-1.8 ca** (4,6 s; `quet_that_xuong_crates_duoi_2_giay`: quét 4,250 s > 2 s, bản debug; mới so với kỳ vọng).

**KIEM-3.2** (máy rảnh, 0 cargo, CPU 3–13 %): cổng 3 lần đều đạt (8,93 / 8,98 / 8,92 s, < ranh 10 s → ở tầng nhanh đúng). `xuong-kiem do kiem/do/xuat.toml` 3 lần, đều đạt: glb trung vị 5,6/5,7/5,7 ms (p90 5,9/5,8/5,9; mốc 13,9); vrm 10,9/11,1/10,9 ms (p90 12,0/13,3/11,8; mốc 16,6, ngưỡng ×1,2 = 19,9); web 11,4/11,3/11,5 ms (p90 11,7/11,6/11,7; mốc 19,1). Lần trước (CPU 82 %) vrm 28,1 ms trượt là do máy bận.

Chưa sửa gì; không chạy lại lượt hai.

### Kiểm độc lập (2026-12-14 10:07–10:35, nháp `…\scratchpad\kiem_tang_nhanh_1214e\`)
Người kiểm không phải tác giả; tự đọc json thô, không gõ cargo, không chạy lại `--tang nhanh`.
- **Soát số: KHỚP.** Đếm lại từ 11 `mien_*.json` + `tong.json`: 289 cổng (đều tầng nhanh), 285 đạt / 4 trượt; da 33/36, kiem 16/17, 9 miền còn lại đạt hết. Tổng giây cổng 436,66 + dựng sẵn 60,81 = 497,5 ≤ 500,88 s tường (< 900). 0 cổng ≥ 10 s (0 LỖI TẦNG); chậm nhất KIEM-3.2 9,30 s. Mã thoát 1. Dựng sẵn: 1 lỗi (DA-4.2 `--test sinh`), 2 không dựng được (LOI-3.5, XUAT-2.11), 3 lệnh `xuong-vrm` bị loại.
- **So lượt 08:41:** cùng 289 khoá cổng; đúng một cổng đổi trạng thái: **DONG-0.1 trượt → đạt**. Không có cổng VAI/DA mới. DA-2.10, DA-4.2, DA-5.2, KIEM-1.8/ca đỏ cả hai lượt.
- `--khung` (10:13): mã 0, 289 nhanh / 91 chậm, 0 lỗi khung. pytest cổng tổng (6 tệp): **127 passed** (111,7 s).
- **KIEM-3.2:** 6 tệp `k32_*` khớp lời tác giả (cổng 8,93/8,98/8,92 s; vrm 10,9/11,1/10,9 ms; glb 5,6/5,7/5,7; web 11,4/11,3/11,5). Lần 28,1 ms (09:30:57, `kiem_sinh_lai_1214\do_k32.txt`) là lúc máy bận. Biên bản nối `[bo_sung_2026_12_14]`, `ket_luan` giữ `dat`.
- **KIEM-1.8/ca — nguyên nhân:**
  - (a) chạy song song: **loại**. `cong_tong_chay.py` chạy tuần tự từng miền, từng mã cổng; `xuong-kiem cong` chạy từng cổng một. Các cổng kiem khác trong lượt có giây gần như lúc người kiểm chạy riêng (KIEM-1.5 7,0 so 6,5 s; KIEM-1.7/tep 2,40 so 2,3), tức lúc đó không có tranh CPU chung.
  - (c) 14 test trong `co_file` tranh nhau: **loại**. Chỉ một test quét cây thật (13 test kia là chuỗi nhỏ); chạy cả 14 test song song: quét 0,826–0,828 s, bằng chạy riêng.
  - Exe: lượt dùng `target\release\xuong-kiem.exe` (12-12 21:30), cổng `ca` gọi `cargo test` bản debug; tệp test `co_file-65ec2bcd33e68843.exe` dựng 12-12 11:18, không đổi trong mọi lượt (“Finished … in 0.18s”, không biên dịch).
  - Thí nghiệm (0 cargo, CPU 1–11 %): quét debug chạy thẳng 0,826–0,846 s (8 lần); đúng lệnh cổng `--muc KIEM-1.8` 3 lần đạt 2,50–2,55 s; cả miền kiem theo thứ tự lượt 2 lần đạt 2,49/2,50 s. Không tái hiện được trượt khi cây `.rs` đã ấm.
  - (b) đọc lạnh: chờ 15 phút máy nghỉ rồi chạy lại (E4, 10:28): quét 0,847 / 0,843 / 0,840 s — vẫn ấm, nên chỉ để máy nghỉ KHÔNG làm chậm. (d) dao động thuần: **loại** (16 lần ấm chỉ dao động 0,820–0,852 s, trong khi lượt cho 3,9–4,3 s). Giả thuyết còn lại, khớp mọi số nhưng CHƯA tái hiện được bằng thí nghiệm chỉ đọc: trước KIEM-1.8 trong lượt có dựng sẵn 60 s (65 lệnh cargo) + ~3,5 phút cổng da/dong/gd đọc ghi nhiều tệp lớn, đẩy các tệp `.rs` của `crates\` ra khỏi bộ nhớ đệm (hoặc làm Defender quét lại khi mở; Defender bật quét lúc truy cập, chiều quét 0 = cả hai chiều); khi đó quét debug là lần đọc lạnh đầu tiên. Muốn chứng minh phải chạy lại chuỗi da→dong→gd→kiem (ngoài phép của người kiểm).
  - Lịch sử cổng `ca` trong lượt: đạt 3,24 / 3,32 (04:46, 06:29) rồi trượt 4,20 / 4,63 (08:41, 09:56), so với 2,5 s khi ấm; trong lượt, KIEM-1.8/ca là chương trình ĐẦU TIÊN đọc cả 2061 tệp `.rs`. Đo 09:09 cũng giảm dần 4,03 → 3,15 → 3,13 → 2,52 → 2,54 s (ấm dần).
  - **Kết luận:** cổng `ca` (bài đo giờ ở bản debug, assert 2 s) không đạt ổn định trong điều kiện chạy chính thức; đỏ 2/2 lượt gần nhất. Biên bản KIEM-1.8 đổi `ket_luan` thành **`truot`** (vòng 2). Thuật toán quét vẫn nhanh (release 0,31–0,32 s, cổng `giay` đạt mọi lượt).
  - Lựa chọn cho điều phối (người kiểm không tự làm): (1) người dùng duyệt đổi phép đo `ca` sang chỉ kiểm đúng/sai, để giờ cho cổng `giay` (release) như chữ gốc “≤2 s (release)”; (2) thêm bước làm ấm cây `.rs` trước khi bấm giờ trong test (sửa test, cần phép); (3) giữ nguyên và chấp nhận `ca` đỏ khi tệp lạnh — tầng nhanh sẽ còn mã 1.
- **b.bmp / ra.bmp:** nguồn đã rõ: cổng KIEM-1.6 (`cargo test -p xuong-kiem --lib -- chup::`) ghi lại hai tệp này mỗi lần chạy (lượt 09:59:39; người kiểm chạy miền kiem 10:12:00). Exe giả ở `src\chup_thu.rs:23` dùng `copy /b "%XUONG_XEM_CHUP%"+,,` — lệnh copy không có đích ghi bản sao vào thư mục hiện tại (cwd của cargo test = thư mục crate). Không ảnh hưởng quét; không xoá, không sửa.
- **KIEM-4.2 vòng 8: `truot`** (mã 1: 4 cổng đỏ; chưa có `--tang day-du`). Dòng `bo_theo_loi_nguoi_dung` giữ nguyên.
## Sinh lại đáp án nguoi_k8/nguoi_phu (TAY_NGOAI 8°→9°, 2026-12-14)

**Lý do.** Miền Chuyển động đổi góc dang tay khi đi bộ, `TAY_NGOAI`, từ 8° lên 9°. Lý do: ở 8° da tay và hông bị hở âm, tức là chạm vào nhau; ở 9° khoảng hở khoảng 0,78 cm. Chỗ sửa nằm ở `bo_xuong\_dong_di.py:32` và `crates\xuong-dong-tac\src\di_bo\tay.rs:14`, hai chỗ này đã khớp nhau, cùng là 9°. Người dùng đồng ý đổi góc và sinh lại đáp án; lời đồng ý do điều phối chuyển. Sau khi đổi góc, hai ca người thật không còn tái lập được. 9 ca còn lại không đổi.

**Lệnh sinh** (chạy từ `D:\single-person-v4`): `OPENBLAS_NUM_THREADS=1 PYTHONIOENCODING=utf-8 PYTHONPATH=D:/single-person-v4 SP4_GOC='D:\single-person-v4' python xuong/vang_py/sinh_xuat.py --ca nguoi_k8 --ca nguoi_phu`. Lệnh chạy 7,3 s và in `OK`. Generator đã viết lại cả `KHOA.md` và làm mất mục "GLB vàng ngoài thư mục này". Tác giả khôi phục tệp từ bản sao lưu rồi nối tay mục "Sinh lại 2026-12-14".

**Sao lưu bản cũ:** `vang\xuat\_truoc_tay9_2026-12-14\` (`nguoi_k8.glb/.npz`, `nguoi_phu.glb/.npz`, `KHOA.md`). Đề xuất GIỮ thư mục này.

| tệp | sha256 cũ (= bản sao lưu) | sha256 mới |
|---|---|---|
| `nguoi_k8.glb` | `0ea877f8978c0b81…ca315` | `23d2d8ae09f41749511dc64cd9b09ced6687a33e51a1f7e5dd3d5dd4085dc7be` |
| `nguoi_k8.npz` | `5a9f3ce9…7c6c` | `23007595a644cbd91ee7d55fe509f4e849c8af2c2c5e4f0eba72387cc07e0394` |
| `nguoi_phu.glb` | `4867535c7b3cb5d1…daebc` | `7e37a768fa593228ea930e71675e3ab136fba073a24a337700e5d2bf6de2b460` |
| `nguoi_phu.npz` | `9ab4d476…8c23` | `988801dad96d20f30fa07b749c4d6302811eb3ddb4cfc54bc2dcb6b56196f0b6` |

**Người kiểm độc lập** tự so lại toàn bộ (nháp `…\scratchpad\kiem_sinh_lai_1214\`):
- **Sha256:** bản sao lưu khớp sha ghi trong `KHOA.md` cũ (mục 12-11). Bốn tệp hiện tại khớp bảng mới.
- **`KHOA.md`:** bản mới bằng bản cũ cộng đúng 7 dòng nối ở cuối (diff `126a127,133`). Không mất mục nào, mục "GLB vàng ngoài thư mục này" vẫn còn.
- **npz, cả 70 khoá:** tập khoá, shape và dtype giữ nguyên. Chỉ 3 mảng hoạt ảnh khác (5 mảng với `nguoi_phu`) cùng `_mo_ta`. Lưới nghỉ, da, IBM, nút, pháp tuyến và `vao.dinh` trùng bit.
  - `nguoi_k8`: CHỈ 2 xương đổi xoay, `upper_arm.L` và `upper_arm.R`. Ở cả 16 khung, mỗi xương lệch đúng **1,0000°**, quanh cùng một trục cố định. Không có tịnh tiến nào đổi. Max|Δ|: `vao.cd0.xoay` 7,764e-3, `ra.ha0.xoay.gia_tri` 6,144e-3, `ra.luoi.ha0` 11,31 mm.
  - `nguoi_phu`: thêm 30 xương phụ của cánh tay trên đổi theo. Đó là `upper_arm.*_xoan1..3` (0,19°, 0,12°, 0,06°) và `upper_arm.*_khop1..12` (0,26–0,77°). Riêng các `_khop` lệch tịnh tiến ≤ 4,9e-5 m. Mọi xương chân, thân và đầu trùng bit.
  - **Đỉnh lệch:** 8686/36030 đỉnh lệch hơn 0,1 mm, toàn bộ thuộc tay. Bàn tay và ngón lệch 9,9–11,3 mm, cẳng tay 6,6–8,9 mm, cánh tay trên ≤ 4,7 mm, vai ≤ 0,45 mm. Đỉnh `spine.003` lệch ≤ 0,32 mm và `spine.002` ≤ 0,02 mm, chỉ vì da nách chịu trọng số của cánh tay; xương thân không đổi. Đầu, cổ, chân và hông lệch 0.
  - **Đối chiếu:** lệch lớn nhất 11,34 mm (đầu ngón giữa trái). Ước lượng 1° × 0,6525 m (từ đầu `upper_arm.L` tới đỉnh đó) = 11,39 mm, khớp.
  - **`_mo_ta`:** chỉ khác ngày, `sai_so_vong_kin_mm_py` (1,46e-4 → 1,51e-4 mm), băm `_dong_di.py`, băm GLB và băm `_sinh_xuat_khoa.py`. Tệp `_sinh_xuat_khoa.py` sửa lúc 2026-12-11 19:27, tức sau lần sinh 12-11, nên không phải do lượt này.
- **GLB:** khối JSON trùng byte, gồm cả min/max của mọi accessor. BIN dài bằng nhau. Byte khác chỉ nằm trong bufferView output của hoạt ảnh: 2 accessor với `nguoi_k8` (376 byte), 56 accessor với `nguoi_phu` (8364 byte). Lưới, pháp tuyến, JOINTS/WEIGHTS, chỉ số và IBM trùng byte. GLB không có UV.
- **Sinh độc lập lần hai** vào thư mục tạm (`XUONG_VANG=…\kiem_sinh_lai_1214\vang`): GLB trùng byte với bản tác giả. Mọi mảng npz trùng bit; chỉ `_mo_ta` khác, vì đường dẫn và ngày.

**Cổng** chạy bằng `target\debug\xuong-kiem.exe cong …`, mỗi lúc một lệnh:
- Miền Xuất chạy 09:27:15–09:29:50. Trước lúc chạy có 6 tiến trình cargo và 0 rustc, CPU 27–46 %. Sau lúc chạy có 4–8 cargo, CPU 56–82 %.
- So với lượt `kiem\ra_tong\20261214_084122`.

| cổng | kết quả | số đo / ngưỡng | lượt trước |
|---|---|---|---|
| miền `xuat` (`--mien xuat`, 81 cổng gồm cả cổng chậm) | **81/81 đạt**, mã 0, tổng 155 s | — | 78/78 đạt (lượt nhanh) |
| XUAT-2.8 | đạt | mã thoát 0 | đạt |
| XUAT-2.11 / ghi_ms / python_doc | đạt | mã 0; 6,0 ms ≤ 300; 0,00048 mm ≤ 0,05 | đạt; 5,6; 0,00048 |
| XUAT-3.7 hoat_anh / luoi_t / tay_ngang / mat_z | đạt | 0,000179 mm ≤ 0,05; 0 ≤ 0,05; 0 ≤ 3; 0 ≤ 2 | giống |
| XUAT-3.7 nguoi_hoat_anh / nguoi_doan_tay | đạt | **0,000520 mm** ≤ 0,05 (số đổi, tức đã đọc dữ liệu mới); 8,5e-7° ≤ 3 | 0,000510; 8,5e-7 |
| XUAT-3.8 nguoi_doc_lai / nguoi_kiem_vrm / nguoi_ghi_ms / thu_vrm_so_loi | đạt | **0,000654 mm** ≤ 0,05; 0 lỗi; 13,3 ms ≤ 400; 0 ≤ 0 | 0,000728; 0; 11,2; (cổng chậm, lượt trước không chạy) |
| XUAT-4.6 / giay | đạt | mã 0; 0,059 s ≤ 0,5 | 0,057 |
| XUAT-5.4 quat_do / vec3_mm / nguoi_k8 / nguoi_phu / nguoi_121_khung | đạt | 0,1° ≤ 0,1; 0,0996 ≤ 0,1; 0,2721; 0,2721; 0,3656 mm ≤ 0,5 | giống |
| XUAT-5.5 cat_k8 / nguoi_ms / nguoi_mb / ms | đạt | 0; 13,2 ms ≤ 1500; 2,649 MB ≤ 6; 0,59 ≤ 1500 | 0; 10,9; 2,649; (chậm) |
| XUAT-8.1 doc / hong / vang / fuzz / hong_json | đạt | mã 0 | đạt |
| KIEM-2.2 (golden-xuat: sinh lại cả 11 ca vào %TEMP% và so byte GLB + bit npz với `vang\xuat`) | **đạt** | giay_sinh 8,9 ≤ 300 | 8,57 (12-11) |
| KIEM-3.2 (mốc hiệu năng, 3 phép đo nguoi_k8) | **đạt**, mã 0 (09:30:22–32) | trượt khi trung vị > 1,2 × mốc | đạt |
| KIEM-3.1 (ảnh chuẩn, đếm PNG khớp sha) | đạt | 12 ≥ 12 | đạt |

- **KIEM-3.2 chạy thẳng lần nữa** (`xuong-kiem.exe do kiem/do/xuat.toml`, 09:30:3x, máy bận 4 cargo, CPU 82 %) để lấy số. glb 5,6 ms (mốc 13,9) và web 13,3 ms (mốc 19,1) đạt. vrm trung vị 28,1 ms (p90 155,8) vượt 1,2 × 16,6 ms nên trượt. Đây là bài đo thời gian lúc máy bận, KHÔNG kết luận hồi quy; cổng chính thức chạy một phút trước đó vẫn đạt. Nên đo lại lúc máy rảnh.

**Ảnh chuẩn KIEM-3.1 và ca `di_bo_0_5s`:**
- **Không cổng nào chụp lại ảnh để so.** KIEM-3.1 chỉ đếm PNG khớp sha trong `DUYET.toml`. GD-8.1 dùng ảnh `gd_8_1_kich_ban_gia.bmp` của kịch bản giả. Ảnh `xem_nguoi_*` của XEM-1.1 chụp từ `luong\ra\nguoi_khung\nguoi_khung.glb` (12-10, không đổi), và cổng XEM-1.1 không chụp.
- **Người kiểm tự chụp vào nháp** (`…\kiem_sinh_lai_1214\anh\`, cùng biến môi trường với `chup_anh_chuan.chup_mot`, xuong-xem debug 512×512). Nguồn dữ liệu là `vang\xuat\nguoi_k8.glb` mới và bản sao lưu cũ, KHÔNG phải đầu ra của app.
  - GLB cũ: cả 6 ảnh trùng điểm ảnh với ảnh chuẩn (0 lệch), tức phép chụp tất định.
  - GLB mới, `dung_nghi_{truoc,ben,sau}`: 0 lệch, không bị ảnh hưởng.
  - GLB mới, `di_bo_0_5s_truoc`: lệch 16,81 % điểm ảnh, kênh lệch tối đa 156.
  - GLB mới, `di_bo_0_5s_ben`: lệch 15,27 %, tối đa 130.
  - GLB mới, `di_bo_0_5s_sau`: lệch 16,88 %, tối đa 156.
- **Ảnh chuẩn lỗi thời** (cổng vẫn đạt vì chỉ so sha): `D:\single-person-v4\xuong\kiem\anh_chuan\kiem\di_bo_0_5s_truoc.png`, `…\di_bo_0_5s_ben.png`, `…\di_bo_0_5s_sau.png`. Cần NGƯỜI DÙNG duyệt lại 3 ảnh này. Không ai đã chụp đè, sửa `DUYET.toml` hay duyệt ảnh.
- **`vang\mat\nguoi_k8_cuoi.glb`** (miền Mặt sinh từ nguoi_k8.glb cũ) giữ nguyên: miền Mặt xác nhận không cổng nào của Mặt bị ảnh hưởng. Các ảnh `mat_cuoi_*` chụp ở tư thế nghỉ, đã bỏ hoạt ảnh.

**Việc còn dở:**
- Người dùng duyệt lại 3 ảnh chuẩn `di_bo_0_5s_*` theo quy trình `kiem\chup_anh_chuan.py --chup` → xem → `--duyet`. Việc này chưa làm.
- Lỗ hổng generator: `vang_py\_sinh_xuat_khoa.py:137-144` viết lại cả `KHOA.md` bằng nội dung cứng. Mục tay (vd. "GLB vàng ngoài thư mục này") và mục sinh lại mới sẽ mất mỗi lần chạy `sinh_xuat.py`, kể cả khi chỉ có `--ca`, vì điều kiện ghi chỉ là "đủ 11 npz". Đề xuất chưa sửa:
  - chỉ ghi `KHOA.md` khi chạy không có `--ca`; hoặc
  - ghi phần tự sinh vào tệp riêng hay giữa hai dấu mốc, giữ nguyên phần ngoài dấu; hoặc
  - từ chối ghi nếu `KHOA.md` đang có tiêu đề `##` mà bản sinh không có.
- KIEM-3.2/vrm: đo lại lúc máy rảnh.
- Lượt tầng nhanh: chạy lại khi điều phối nhắn.

## Máy rảnh 3 (2026-12-14 08:28–08:49)

Tác giả đo lại 4 cổng và chạy một lượt tầng nhanh thật có dựng sẵn. Người kiểm độc lập vòng 7 tự đọc dữ liệu và đối chiếu (nháp `…\scratchpad\kiem_mr3_1214\`). Người kiểm không dùng cargo, không chạy lại lượt nào vì máy đã trả cho miền khác. **KIEM-4.2 vẫn `truot`.**

**Đo lại bằng `kiem\do_cong.py`** (ghi vào `kiem\so_do_tang\do_lai_2026-12-14d.json`; cả 10 bản ghi đều sạch, 0 tiến trình cargo/rustc trước và sau):

| cổng | số đo (s) | trung vị | trạng thái | tầng |
|---|---|---|---|---|
| MAT-6.3 | 614,3 (1 lần, trần 3600) | 614,3 | đạt | vẫn chậm |
| DA-2.10 | 3,0 / 2,8 / 2,9 | 2,86 | trượt (`nam_tay_o_p_thieu=11`, ngưỡng ≤ 0) | chuyển về nhanh, cổng đỏ thật |
| VAI-2.7 | 2,95 / 2,94 / 2,92 | 2,94 | đạt | chuyển về nhanh |
| VAI-3.2 | 7,54 / 7,50 / 7,50 | 7,50 | đạt | chuyển về nhanh |

Kết quả: `tong_hop_2026-12-14d.json` chỉ khác bản 14c đúng 4 cổng này. Ba tệp `da.toml`, `vai.toml`, `mat.toml` cũng chỉ khác bản "truoc" đúng 4 dòng `tang` và chú thích; lệnh cổng giữ nguyên và cả 11 tệp toml đều đọc được. Nay có **289 cổng nhanh / 91 cổng chậm** (tổng giờ chậm 6899 s). Tầng ghi trong toml khớp luật 10 s cho cả 380 cổng. `TANG_CONG.md` khớp tong_hop. Lúc sinh lại, dòng MAT-6.3 mất ghi chú về số cũ 1800 s; người kiểm đã thêm lại. `--khung` cho mã 0. pytest cổng tổng (6 tệp) 127 qua.

**Lượt tầng nhanh có dựng sẵn** (08:41:22–08:49:23, `kiem\ra_tong\20261214_084122`):
- Đồng hồ tường 481 s, dưới trần 900 s. Con số này đã gồm 42,8 s dựng sẵn: 435 s chạy các miền + 42,8 s = 477,8 s.
- Dựng sẵn chạy 65 lệnh. 1 lệnh lỗi (DA-4.2 gọi `--test sinh`, test này không có). 2 cổng không dựng sẵn được (LOI-3.5, XUAT-2.11). 3 lệnh `-p xuong-vrm` bị loại để chờ phép người dùng và không chạy; trong 65 lệnh đã chạy không có lệnh `xuong-vrm` nào.
- Không có LỖI TẦNG. Cổng nhanh chậm nhất là NGUON-6.2, 9,8 s.
- Mã thoát 1; đạt 284/289.

| cổng đỏ | lý do (nguyên văn đầu ra) | miền chủ |
|---|---|---|
| DA-2.10 | `DO nam_tay_o_p_thieu=11`, ngưỡng `≤ 0` (nắm tay P: 2/30 ngón tắt, 19/30 ngón bật) | Da |
| DA-4.2 | mã 101: `error: no test target named \`sinh\` in \`xuong-hinh-sua\` package` | Da |
| DA-5.2 | `DO ty_le_o_p=47.76`, ngưỡng `90 ≤`; P mặc định đạt 32/67 ô, toàn cục trượt `lech_trai_phai_mm` | Da |
| DONG-0.1 | mã 1: chỉ `12/27 npz MOI`, còn 15 npz CU vì mã băm của `dong_tac.py`, `_dong_di.py`, `_dong_khop.py`, `_dong_thu.py` khác bản ghi trong npz | Dong (chờ phép sửa `bo_xuong`) |
| KIEM-1.8/ca | mã 101: `quét 3.886 s > 2 s` (test `quet_that_xuong_crates_duoi_2_giay`, `co_file.rs:124`) | Xuất–kiểm |

**KIEM-1.8/ca:** đây là bài đo thời gian chạy ở bản debug, vốn sát ranh 2 s; 4 lượt trước trong ngày 12-14 đều đạt. Cổng đỏ không phải do tệp mới của miền này: test chỉ quét `xuong\crates`, không đọc `kiem\`. Từ lượt đạt lúc 06:29, cây crates không có thư mục mới. Cùng lượt, KIEM-1.8/giay (bản release, cùng phép quét) đo 0,315 s và đạt. Không sửa gì, không nới ngưỡng. Phần bổ sung đã ghi vào biên bản KIEM-1.8 (`ket_luan` giữ nguyên `dat`).

**KIEM-4.2 vòng 7: `truot`.** Lượt nhanh đã có dựng sẵn, chạy trong trần và không có lỗi tầng, nhưng 5 cổng đỏ làm mã thoát là 1. Chưa có lượt `--tang day-du`. Dòng `bo_theo_loi_nguoi_dung` giữ nguyên.

### KIEM-1.8 đo lại (09:09–09:11, `kiem\so_do_tang\do_lai_2026-12-14e.json`)
- 5 lần qua `do_cong.py`, cả 5 sạch (0 cargo/rustc, CPU 10–14 %) và cả 5 đạt. Giây cổng `ca` (debug, cả tệp test): 4,03 / 3,15 / 3,13 / 2,52 / 2,54; cổng `giay` (release): 2,42 / 2,18 / 1,74 / 1,58 / 1,58 (số quét release 0,325 s).
- Trình đo không lưu đầu ra lần đạt, nên số quét debug lấy bằng chạy thẳng tệp test debug cũ (không qua cargo) 5 lần: 0,852 / 0,830 / 0,827 / 0,824 / 0,820 s trên 2061 tệp `.rs`. Lượt đỏ 08:41 đo 3,886 s = ~4,7 lần mức rảnh, nên do tải máy; không phải thuật toán.
- Quét chỉ đi 2390 mục: crate có `Cargo.toml` chỉ vào `src/tests/examples/benches`, nên 27,5 nghìn mục của `xuong-dong-nhap/cong_cu` (venv Python) không bị quét.
- Ngưỡng gốc "≤2 s" đo bản dev/release; cổng `ca` chạy debug nhưng vẫn assert 2 s: thất thường khi máy bận. Chưa sửa gì; lựa chọn đã đưa cho điều phối. Bổ sung ở `KIEM-1.8.toml` bảng `[bo_sung_2026_12_14_b]`.
- Hai tệp `crates\xuong-kiem\b.bmp`, `ra.bmp` (08:44:29) không đổi giờ sau lượt đo: không do cổng này. `--khung`: `tong_khung_loi=0`, không cần `tong_hop_…14e`.

**Việc còn dở:**
- Chạy lượt `--tang day-du` (91 cổng chậm, khoảng 6899 s; theo số gần nhất có 7 cổng chậm trượt).
- Xin phép người dùng cho 3 lệnh dựng `xuong-vrm`.
- Miền Da xử lý DA-4.2 (test `sinh`), DA-5.2 và DA-2.10.
- DONG-0.1 chờ phép sửa `bo_xuong`.
- KIEM-1.8/ca: chạy lại riêng lúc máy rảnh. Nếu vẫn trên 2 s ở bản debug thì đưa người dùng quyết; không tự nới ngưỡng.

## Dựng sẵn + bịt 5 đường lọt (2026-12-14 sáng)

Theo người kiểm độc lập (bổ sung `[bo_sung_2026_12_14_b]` trong `kiem\bien_ban\KIEM-4.2.toml`). KIEM-4.2 vẫn `truot`.

**Dựng sẵn** (`kiem\cong_tong_dung.py`, do điều phối quyết): trước các cổng của lượt `--tang nhanh` và `--tang day-du`, cổng tổng biên dịch trước bằng lệnh suy từ `lenh` của cổng (`cargo test … --no-run`, `cargo run` → `cargo build`, tách `cmd /C "a && b"`, `lay_do.py` → `cargo test --offline --release -p <crate> --test <test> --no-run`). Mỗi lúc một lệnh, không `--workspace`, không `cargo clean`. Giờ dựng được đo, in `DO tong_dung_san_giay`, ghi `tong.json`, và nằm trong đồng hồ tường: ăn vào trần 900 s. Dựng lỗi thì lượt vẫn chạy nhưng mã cuối ≠ 0. Ranh 10 s, trần 900 s không đổi. Kế hoạch (không chạy): `python -I -X utf8 kiem\cong_tong_dung.py nhanh` → 68 lệnh, 13 cổng "không dựng sẵn được".
- Người kiểm sửa 3 dòng: lệnh `cargo test` không có `--test/--lib` (dựng mọi đích) bị gộp vào lệnh có `--test` nên bị thu hẹp (DA-4.1 chỉ còn `--test sinh`); `cargo test --doc --no-run` bị cargo từ chối → nay ghi "không dựng sẵn được".
- Còn lại: DA-4.2 có `--test sinh` không tồn tại → mỗi lượt 1 `LỖI DỰNG SẴN` tới khi miền Da sửa; `cargo doc` (LOI-3.5), XUAT-8.2 (`doc_quan_ao`) và ví dụ `do_mat --chay-test` (MAT-10.1, chậm) vẫn biên dịch trong cổng; 10/13 cổng "không dựng sẵn được" là báo nhầm (cả `phu_cong.py` bị coi là gọi cargo). Kế hoạch có 3 lệnh `-p xuong-vrm` (lệnh dạng này từng bị hệ thống quyền từ chối khi gọi trực tiếp). Chưa từng chạy với cargo thật.

**5 đường lọt K1a đã bịt** (`kiem\cong_tong_do.py`): (a) từ `do_lai_2026-12-14b` bản ghi phải đủ trường (`gio_do`, `tran_giay`…); cổng chậm chạy < 10 s ở lượt thật = LỖI TẦNG; (b) tên `do_lai_YYYY-MM-DD[a-z]?.json`; (c) `sach` đúng `true` VÀ tiến trình ≤ 2; (d) trạng thái tong_hop = trạng thái xấu nhất trong tệp do_lai mới nhất; (e) quá giờ chỉ khớp cùng trần = hạn toml. Ca phá người kiểm: 17 ca đáng bắt → mã mới bắt 17, mã cũ bắt 0. **Còn lọt:** do_lai giả đủ trường; tệp lùi ngày (< 14b) định dạng cũ (cổng chưa có bản ghi mới hơn); một lần đo 5 s trong cùng tệp vẫn qua (khớp "bất kỳ"); thiếu `sach`, tiến trình âm, tên ngày vô lý (`2099-13-45`) vẫn nhận. Đột biến: 12/14 bị test bắt; lọt: bỏ `dung['loi']` khỏi mã thoát, và giờ dựng không tính vào đồng hồ tường.

**Trình đo chính thức** `kiem\do_cong.py`: đúng lệnh cổng, lưu đầu ra lần trượt, quá giờ ghi `qua_gio: true`, chạy lại không mất bản ghi. Lỗi: `tran_giay` = TỔNG hạn của mục nên quá giờ của mục nhiều cổng (XUAT-3.8, XUAT-5.5) không khớp được luật (e).

**`--khung` nay mã 1**: MAT-6.3 không có bản ghi sạch (`do_lai_2026-12-14c.json` ghi `sach: true` nhưng `tien_trinh_sau = 4`). Đây là dữ liệu bẩn, không phải mã quá tay: mã cũ và mới chỉ khác nhau ở MAT-6.3. pytest cổng tổng 111 qua.

**Việc còn dở (chờ máy rảnh):** đo sạch MAT-6.3, DA-2.10, VAI-2.7, VAI-3.2 bằng `kiem\do_cong.py`; rồi một lượt tầng nhanh thật có dựng sẵn; `--tang day-du` để sau. Giao người sửa: tran_giay theo từng cổng trong do_cong; test cho mã thoát khi dựng lỗi và cho đồng hồ tường gồm dựng sẵn.

### Sửa gom + kiểm lại (2026-12-14 trưa)

Tác giả sửa 7 mục (bản trước: `…\scratchpad\sua_gom_1214b\truoc\`); người kiểm độc lập đọc diff, chạy ca phá và đột biến (nháp `…\scratchpad\kiem_sua_gom_1214b\`). Không nới trần 900 s, ranh 10 s, `loi_nguoc`, `--tu-json`, mã thoát. Không test nào bị mất.
1. Quá giờ của mục nhiều cổng: `cong_tong_do.han_muc` = tổng hạn các cổng của mục, dùng chung cho `loi_do_goc` và `do_cong.py`.
2. 4 tệp `do_lai` lịch sử khoá bằng tên + sha256 (`LICH_SU`). Tệp khác phải theo định dạng mới: có `sach`, tiến trình trong 0..2, ngày trong tên có thật. Người kiểm thêm: định dạng mới phải có đủ hai số tiến trình (trước đó bản ghi không có số tiến trình mà `sach: true` vẫn được nhận).
3. `loi_do_goc` dùng trung vị các lần đo sạch của tệp mới nhất (như `gop5.py`): ≥ 10 s và lệch ≤ 0,1 s so với tong_hop.
4. Test: dựng lỗi thì mã cuối ≠ 0; đồng hồ tường gồm giờ dựng. Người kiểm thêm test bắt đột biến `trong_tran = True` (mọi cổng đạt nhưng tường vượt trần → mã 1, in TRƯỢT TRẦN).
5. `cong_tong_dung.py`: bảng `SACH_PY`/`PY_CARGO` (chỉ `phu_cong.py quan-ao` chạy cargo); `cargo doc` vào danh sách "không dựng sẵn được"; stdout utf-8; `communicate(timeout=30)`.
6. `do_cong.py` kiểm tên `--ra` (sai mẫu hoặc ngày không có thật → mã 1, không đo).
7. **Lệnh dựng `xuong-vrm` bị LOẠI, chờ phép người dùng** (`CHO_PHEP`, `chia_loai`): in "BỊ LOẠI (không chạy)", `DO tong_dung_san_bi_loai`, ghi `tong.json`. Bản của tác giả chỉ bắt `-p xuong-vrm`/`--package xuong-vrm`. Người kiểm thấy lọt các dạng `-p=`, `--package=`, `-pxuong-vrm`, `xuong-vrm@ver`, `url#…`, glob `xuong-v*`, `--manifest-path crates/xuong-vrm/…`, nên đã sửa (`_dac_ta`/`_ly_loai`) và thêm test. `xuong-kiem-vrm` là crate khác, KHÔNG bị loại.

Kế hoạch dựng sẵn: tầng nhanh 65 lệnh dựng, 3 bị loại, 2 cổng không dựng sẵn được (LOI-3.5, XUAT-2.11); tầng day-du 74 + 3 + 2. Danh sách lệnh sẽ chạy không còn chữ `xuong-vrm`.

Kết quả: `--khung` mã 1, chỉ còn 1 lỗi là MAT-6.3 (dữ liệu bẩn, chờ đo lại). pytest cổng tổng (6 tệp) 127 qua. 21 ca phá; 13/13 đột biến bị bắt. Cổng `KIEM-4.2`: phần `san-pham` đạt, `khung_tong` đỏ (`tong_khung_loi` = 1, MAT-6.3).

**Giới hạn còn lại:**
- `cargo test -p xuong-app` (có trong kế hoạch) biên dịch `xuong-vrm` vì xuong-app phụ thuộc nó. Lệnh này chỉ biên dịch, không chạy test của xuong-vrm. Cần điều phối hoặc người dùng quyết có tính là "gọi cargo cho xuong-vrm" không.
- Bản thân 20 cổng XUAT dùng `xuong-vrm` (18 gọi `cargo … -p xuong-vrm` trực tiếp, 2 qua `lay_do.py xuong-vrm`) vẫn gọi cargo khi lượt `--tang nhanh/day-du` chạy cổng. Việc loại mới chỉ áp cho bước dựng sẵn.
- Số lần đo chẵn thì trung vị lấy phần tử trên: 2 lần [5 s, 677 s] vẫn được nhận (đúng quy ước `gop5.py`).
- Tệp `do_lai` giả mà đủ trường vẫn lọt (không có chữ ký). `--ra` chỉ kiểm tên tệp, không kiểm thư mục.
- `cargo +toolchain …` hay `cargo --offline test …` (cờ đứng trước lệnh con) bị coi là "không cần dựng", không báo gì; hiện chưa cổng nào viết lệnh như vậy.

## Máy rảnh 2 (2026-12-14 rạng sáng)

Tác giả đo và xếp tầng 02:57–04:53; người kiểm độc lập soát lại 04:56–07:10 (biên bản `kiem\bien_ban\KIEM-4.2.toml` vòng 6). Khối này đè các câu cũ bên dưới khi trái nhau.

**5 cổng về tầng nhanh** (đo sạch 0 cargo/rustc, 3 lần, trung vị; người kiểm đo lại 1 lần lúc máy bận + có biên dịch):

| Cổng | Tác giả (trung vị) | Người kiểm | Trạng thái |
|---|---|---|---|
| DA-3.12 | 0,4 s | 9,9 s | đạt |
| DA-3.13 | 0,5 s | 10,5 s | đạt |
| DA-5.1 | 6,8 s | 23,3 s | đạt |
| MAT-6.1 | 8,2 s | 8,4 s | đạt |
| DA-1.9 | 7,6 s | 8,0 s | đạt |

Ghi chú "đang trượt" cũ của DA-3.12/3.13/5.1 đã được thay bằng số mới (cả 3 nay đạt).

**Xếp tầng:** 17 cổng chậm → nhanh (DA-1.3, DA-1.7, DA-1.9, DA-3.4…3.11, DA-3.14, DA-3.15, DA-5.2, GD-1.0, KIEM-1.8/giay, MAT-6.1). Cuối: **286 nhanh / 94 chậm** (giây chậm 7047 s sau cập nhật MAT-6.3). Người kiểm soát: `do_lai_2026-12-14b.json` trùng 120 bản ghi thô, trung vị đúng 49/49, mọi cổng chậm >= 10 s hoặc quá giờ, toml chỉ đổi dòng `tang`/chú thích, `TANG_CONG.md` khớp `tong_hop`. Nhiều cổng lần đầu >= 10 s vì biên dịch (DA-3.14 24,6 → 8,3; GD-1.0 28,2 → 4,1; DA-3.8 11,0 → 1,6), lấy trung vị → nhanh. Rủi ro đã xảy ra thật: xem lượt người kiểm.

**Cập nhật của người kiểm (`do_lai_2026-12-14c.json`, `tong_hop_2026-12-14c.json`):**
- MAT-6.3: lệnh cổng nay có `--release` (miền Mặt sửa 05:41). Đo lại bằng đúng lệnh cổng, trần = hạn toml 3600 s: **677,1 s ĐẠT**. Số cũ 1800,1 s "quá giờ" là của lệnh cũ, và trần 1800 s do trình đo nháp tự đặt (`scratchpad\may_ranh2_1214\do3.py` dòng 20: `t = max(t, min(c["qua_gio_giay"], 1800))`). Quá giờ do trần của trình đo **không phải cổng trượt**.
- DA-0.2: đo lại **46,1 s ĐẠT** (miền Da đã cập nhật mã băm nguồn; trước đó 47,9 s trượt).
- DA-2.9: giữ **trượt** — trượt thật 57/67 ô (biên bản miền Da ghi `truot`).

**Cổng chậm đang trượt** (theo `tong_hop_2026-12-14c.json`): DA-2.9 (57/67 ô), DA-2.10 (nắm tay 17/30 ô P, tồn theo quyết định người dùng; số 12-13 không đo lại), VAI-2.6 (da lộ 0,094-0,155 % ≥ 0,05 % ở 3 bộ), VAI-3.5 / VAI-3.6 (`ba_bo.rs:73`: 3 bộ giãn/vượt 48-3409 % > 5, bo_cong_so 1 đỉnh xuyên), VAI-2.7 và VAI-3.2 (số 12-13, không đo lại), cùng 3 cổng thất thường dưới đây. Không còn cổng chậm nào "quá giờ".

### Cổng thất thường

Mỗi lần trượt, nguyên văn dòng lỗi (lấy từ `dau_ra_cuoi` trong `do_lai_2026-12-14b.json` của tác giả, và tệp đầu ra đầy đủ của người kiểm trong `scratchpad\kiem_mr2_1214\do_mau_dau_ra\`):

| Cổng | Giờ | Người đo | Dòng lỗi | Chạy song song lúc đó |
|---|---|---|---|---|
| VAI-1.8 | 03:25:13 | tác giả | `luoi_5k (5041 dinh, 14840 keo, 14560 uon): 8.682 ms/khung` → `panicked at crates\xuong-pbd\tests\buoc.rs:207:5` | 0 cargo/rustc trước và sau, CPU 8 → 8 % |
| VAI-1.9 | 04:39:32 | tác giả | `luoi_5k (...): 9.517 ms/khung` → `panicked at crates\xuong-pbd\tests\buoc.rs:207:5` | 0 / 0 cargo/rustc, CPU 10 → 4 % (sau lúc `cargo test -p xuong-mat-khop` của phiên khác bắt đầu 04:09, nhưng lúc đo đếm được 0 tiến trình) |
| XEM-7.3 | 04:42:30 | tác giả | `panicked at crates\xuong-ve\tests\quay.rs:88:5: assertion failed: !thu_muc.exists()` | 0 / 0 cargo/rustc, CPU 8 → 1 % |
| VAI-1.8 | 05:46:49 | người kiểm | `luoi_5k (...): 12.906 ms/khung` → `panicked at ...buoc.rs:207:5` | 2 cargo (phiên khác: `cargo test --release -p xuong-vai --test mat_na_that`), CPU 100 % |
| VAI-1.8 | 05:47:49 | người kiểm | `8.266 ms/khung` → `panicked at ...buoc.rs:207:5` | 2 cargo (`-p xuong-vai --test vua_goc`), CPU 10 → 3 % |
| VAI-1.9 | 06:09:47 | người kiểm | `11.927 ms/khung` → `panicked at ...buoc.rs:207:5` | 2 cargo (`-p xuong-vai --test vua_goc`), CPU 60 → 15 % |
| VAI-1.9 | 06:10:35 | người kiểm | `10.996 ms/khung` → `panicked at ...buoc.rs:207:5` | 2 cargo (`-p xuong-vai --test chan_doan_bam`), CPU 20 → 9 % |
| VAI-1.9 | 06:11:35 | người kiểm | `9.176 ms/khung` → `panicked at ...buoc.rs:207:5` | 2 cargo (`-p xuong-vai --test ba_bo`), CPU 15 → 12 % |

Lần đạt: VAI-1.8 tác giả 2/3, người kiểm 1/3 (05:48:40, 0 cargo); VAI-1.9 tác giả 2/3, người kiểm 0/3; XEM-7.3 tác giả 2/3, người kiểm 3/3 (38,3 / 57,1 / 44,7 s).
- **VAI-1.8 / VAI-1.9:** cùng một test tốc độ `toc_do_luoi_5k` (ngưỡng `ms < 8.0`, `buoc.rs:207`). Trượt cả khi máy rảnh (8,68 / 9,52 ms, 0 cargo) và trượt nặng hơn khi phiên khác chạy test vải release song song (lên 12,9 ms). Đây là test tốc độ nhạy tải, sát ngưỡng; miền Vải sẽ đo lại. Không nới ngưỡng.
- **XEM-7.3:** miền Xem chạy 10/10 đạt, người kiểm 3/3 đạt — không tái hiện. Nghi vấn có căn cứ: thư mục tạm của test đặt tên theo số tiến trình (`%TEMP%\xuong_ve_quay_<pid>_du\chua_co\quay`), và hiện còn 14 thư mục như vậy sót lại từ 12-11/12-12. Khi số tiến trình trùng một thư mục sót, `assert!(!thu_muc.exists())` trượt. Người kiểm không xoá (cấm); đề nghị miền Xem xử lý.
- Từ nay trình đo nháp `scratchpad\kiem_mr2_1214\do4.py` lưu TOÀN BỘ stdout+stderr và dòng lệnh cargo/rustc đang chạy của mỗi lần trượt / lỗi / quá giờ vào `<tên>_dau_ra\<ID>_lan<N>.txt`. Trình đo cũ chỉ giữ 700 + 500 ký tự cuối, nhưng 3 lần trượt của tác giả vẫn đủ thấy dòng lỗi.

**Lượt tầng nhanh thật (trần 900 s, không nới):**
- Tác giả 04:46–04:53: 286 cổng, **415,95 s**, mã 1; đỏ DA-4.2 (mã 101), DA-5.2 (trượt số đo), DONG-0.1 (mã 1); 0 LỖI TẦNG (`kiem\ra_tong\20261214_044613`).
- Người kiểm 06:29–06:40 (0 cargo/rustc trước và sau): 286 cổng, **637,8 s**, mã 1; đỏ vẫn DA-4.2, DA-5.2, DONG-0.1 và thêm **9 LỖI TẦNG**: DA-3.1 11,8 s; DA-3.3 10,4; DA-3.4 10,0; DA-3.5 10,2; DA-4.1 35,0; DA-5.2 19,0; GD-1.0 14,3; KIEM-3.2 31,3; TOC-3.8 28,8 (`kiem\ra_tong\20261214_062944`). Nguyên nhân là biên dịch lại sau khi miền khác sửa mã (stderr DA-5.2 có "Finished release ... in 16.25s").
- Ý kiến người kiểm về luật "trung vị thời gian sạch": xếp tầng như vậy đúng chữ của luật, nhưng luật không tính lần chạy đầu có biên dịch. Vì vậy lượt nhanh đầu tiên sau mỗi lần đổi mã sẽ gặp LỖI TẦNG ở các cổng cargo sát ranh. Người kiểm KHÔNG nới ranh. Cần người dùng/điều phối quyết một trong hai: dựng sẵn trước khi chạy lượt nhanh (bước build không tính vào cổng), hoặc chấm theo lần chạy có biên dịch.
- Chưa có lượt `--tang day-du` nào (ước > 2 giờ, máy không rảnh).

**Bịt K1a (tệp số đo giả):** `cong_tong_do.py` thêm `_sach`, `doc_do_lai`, `loi_do_goc`: cổng chậm phải khớp một bản ghi sạch trong `do_lai_*.json` (cùng mục + ten, lệch <= 0,1 s, hoặc cùng quá giờ). Không nới kiểm tra cũ. Tệp <= 300 dòng, hàm <= 100 dòng. Có 5 test mới; cả 5 đỏ với mã cũ. Ca phá trên bản sao: bắt 11/17. Còn lọt (đều phải tự viết dữ liệu): (1) giấu cổng nhanh trượt bằng `tang = "cham"` + do_lai giả; (2) do_lai tên sai mẫu (`do_lai_zzz.json`) vẫn được đọc; (3) `sach = true` thắng cả khi số tiến trình là 9; (4) không đối chiếu trạng thái (đổi truot → dat cùng giây vẫn qua); (5) bản ghi quá giờ cũ khớp mọi số quá giờ. "Sạch" chỉ xét số tiến trình cargo/rustc, không xét CPU.

**KIEM-4.2: `truot`, GIỮ dòng bỏ** (biên bản vòng 6). Lý do: cả hai lượt nhanh mã 1, lượt người kiểm có 9 LỖI TẦNG, và chưa có lượt day-du nào.

**Việc còn dở:** DA-4.2, DA-5.2, DONG-0.1 chờ miền chủ sửa. Cần quyết cách xử lý biên dịch trong lượt nhanh (LỖI TẦNG). Đo sạch lại VAI-2.7, VAI-3.2, DA-2.10 khi máy thật rảnh. Miền Vải đo lại VAI-1.8/1.9; miền Xem dọn thư mục tạm của `quay.rs`. Sửa các chỗ lọt K1a (giao cho người viết mã, rồi kiểm lại). Sau đó chạy MỘT lượt `--tang day-du`.

## Máy rảnh 2026-12-14: KIEM-3.2 đạt, KIEM-4.2 đạt thời gian nhưng chưa xanh

Đêm 12-14 máy rảnh từ 00:27 (0 cargo/rustc, CPU nền 2-10 %; LDPlayer và python nền vẫn chạy). Khối này đè các câu "vẫn trượt / chờ máy rảnh" ở khối "Mở lại miền" bên dưới.

**KIEM-3.2: ĐẠT.** Biên bản vòng 4 `dat` do người kiểm độc lập ghi; đã gỡ dòng `bo_theo_loi_nguoi_dung` (bảng `[vong_bo]` thành `[lich_su_bo]`). Tác giả 5/5 lượt cổng (00:29-00:30), người kiểm 5/5 (8,78-8,88 s mỗi lượt cổng). `do`: glb 5,4-5,6 ms (ngưỡng 16,68), vrm 10,8-11,1 (19,92), web 11,2-11,4 (22,92). Trước tối ưu: glb 15,7-17,1; vrm 25,5-29,3; web 20,5-25,9. Giới hạn: lúc CPU nền ~96 % từng có lượt vrm 23,1 ms. Kết quả ghi trùng byte 201/203 tệp (2 tệp chỉ khác câu chữ lỗi da hỏng).

**KIEM-4.2: VẪN `truot`, GIỮ dòng bỏ** (biên bản vòng 5 do người kiểm ghi).
- Thời gian ĐẠT: tầng nhanh 261 cổng chạy 301 s (người kiểm, 01:09-01:14, `kiem\ra_tong\20261214_010928`) và 351 s (tác giả, 00:53, 262 cổng, `...\20261214_005307`); trần 900 s không nới; `--khung` 0 lỗi; cổng KIEM-4.2 đạt.
- CHƯA đạt vì: (1) lượt tầng nhanh mã thoát 1 do 2 cổng trượt của miền khác: DA-4.2 (mã 101) và DONG-0.1 (golden cũ, chờ phép người dùng sửa test trong `bo_xuong`); (2) chưa có lượt `--tang day-du` nào đạt (11 cổng chậm trượt/quá giờ đã biết, gồm DA-3.10, MAT-10.1, MAT-6.1, MAT-6.3, VAI-2.7, VAI-3.2...; ghi chú người kiểm 12-14 rạng sáng: MAT-6.3 và MAT-10.1 khi đó là QUÁ GIỜ do trần của trình đo, không phải trượt; nay cả hai đạt, xem khối 'Máy rảnh 2').
- Đo sạch 50 cổng: 0 trượt; 7 cổng >= 10 s sang chậm (DA-4.2b 88,8; XEM-1.1 69,9; GD-7.6 39,0; XEM-5.1 16,4; GD-5.1 13,5; TOC-2.7 13,2; VAI-2.5 11,8); DONG-8.2 (12,1 s, 3 lần đo) sang chậm; KIEM-3.2 (8,8 s) về nhanh.
- Mã cổng tổng: bịt C1 (cổng chậm phải có số đo thật >= 10 s), C2 (kết luận trần chỉ từ lượt chạy thật có đồng hồ tường, ghi `tong.json`), T2, T3, 1b, L1-L4. Kiểm độc lập giai đoạn 2: không còn lỗ chặn; còn lọt mức trung bình K1a (tự viết tong_hop giả) và K2b.
- Sửa cuối đợt (PHẦN 1, CHƯA kiểm độc lập lại): (a) 5 cổng về tầng nhanh vì số SẠCH < 10 s (tong_hop lấy nhầm số bẩn): NGUON-1.2 (2,0 s), XEM-8.3 (5,3), DONG-0.2 (8,7), KIEM-1.5 (9,3), GD-2.1 (9,8); nay 266 nhanh / 114 chậm, tầng nhanh ước 647 s theo số đo (đo thật 301-351 s). (b) `TANG_CONG.md` sinh lại: bỏ câu cũ "cảnh báo nếu không có lý do" (nay là lỗi), cột ghi chú không còn lặp 3 lần. (c) K2b: `--tu-json` không bao giờ mã 0 như lượt chạy thật; chỉ `--tang day-du` + thư mục có `tong.json` hợp lệ (đúng tầng, khớp số cổng) mới mã 0, ngược lại in "KẾT QUẢ ĐỌC LẠI, KHÔNG PHẢI LƯỢT CHẠY"; test trần nhỏ hạ 1,5 s xuống 0,8 s; 46 test qua. (d) K1a KHÔNG làm: 39/114 cổng chậm có số trong tong_hop không khớp bản ghi nào trong `do_lai_*.json` (số 12-12 lấy từ `mien_*.json` cũ, bẩn); bắt buộc khớp sẽ làm đỏ 39 cổng cũ hợp lệ. DA-3.12 và DA-5.1 chỉ có số sạch của lượt trượt nhanh (0,9-1,0 s, mã 101) nên giữ chậm theo số bẩn.
- Ngoài phạm vi: `xuong-kiem bien-ban` báo `LOI-NGUON-giayto.toml` có `ket_luan` lạ (miền Lõi-nguồn). CHECKLIST còn ghi KIEM-3.2 "bỏ" (điều phối đồng bộ).

**Việc còn lại:** KIEM-4.2 chờ DA-4.2 và DONG-0.1 xanh rồi một lượt `--tang day-du`; kiểm độc lập lại PHẦN 1 và sửa gom XUAT-7.1; 14 câu meta VRM; hỏi người dùng trực tiếp trước khi xoá 3 zip cũ.

### Cổng tầng chậm đang trượt + đề xuất bịt K1a (đọc, 2026-12-14)

Nguồn: `kiem\so_do_tang\tong_hop_2026-12-14.json` (380 dòng: 362 đạt, 16 trượt, 2 quá giờ), đối chiếu `tang = "cham"` trong `kiem\cong\*.toml` (114 cổng chậm), `do_lai_*.json`, `kiem\bien_ban\<ID>.toml`, báo cáo miền. Chỉ đọc; không chạy gì.

**11 cổng chậm trượt** (cột "đo" = số lấy vào tong_hop; "sạch" = 0-2 tiến trình cargo/rustc trước và sau):

| ID | Miền | Mô tả | Đo (trạng thái, mã, giây, ngày, sạch?) | Biên bản | Lý do trượt / căn cứ | Loại |
|---|---|---|---|---|---|---|
| DA-1.9 | da | đa luồng + pháp tuyến: trùng bit; 500k đỉnh/8 luồng ≤ 4 ms | trượt, 101, 191,0 s, 12-12b, BẨN (19-20 cargo). Lần mới nhất 12-13b: trượt 101, 11,6 s, BẨN (8 cargo) | vòng 3 `khong_dat` 12-13; có `bo_theo_loi_nguoi_dung` 12-12 | p90 3,41-3,97 ms ở 7 lượt nền sạch, rớt khi nền > 20 % (sát mép 4 ms) | (a) |
| DA-2.10 | da | nắm tay đạt cổng P khi bật xương ngón (0 ô trượt) | trượt, 0, 36,6 s, 12-13, SẠCH | vòng 5 `khong_dat` | nắm tay 17/30 ô P, thiếu 13; TỒN theo quyết định người dùng 12-10 (không phải dòng "bỏ" 12-12) | (a) tồn |
| DA-3.10 | da | nếp gắt mới trùng golden | trượt, 101, 18,8 s, 12-12b, BẨN (0-8 cargo). Mới hơn: 12-13 đạt 16,6 s (3 cargo), 12-13b đạt 0,7 s | `dat` 12-10 | số trượt là lượt cũ; hai lần đo sau đều mã 0 | (b) |
| DA-5.2 | da | cấu hình da mặc định đạt cổng P ≥ 90 % ô | trượt (loi_chay, mã -1073740940), 16,9 s, 12-12 cũ, BẨN | vòng 3 `khong_dat` (48/67 = 71,6 %, thiếu 13 ô) | tiêu chí P chưa đạt; TỒN theo quyết định người dùng 12-10 | (a) tồn |
| MAT-6.1 | mat | khớp bảng lái L3, 24 núm (`khop_l3_that`) | trượt, 101, 225,1 s, 12-13, SẠCH (0 cargo, CPU 80-63 %) | vòng 4 `dat` 12-12 (24/24) | đo sạch trượt sau ngày đạt 1 ngày; chưa thấy ai ghi lý do (mã đổi hình sửa hàm đợt 19-20 có thể ảnh hưởng, KHÔNG có căn cứ) | (b), nghi hồi quy |
| MAT-6.3 | mat | hình sửa phối hợp combo 20 (`phoi_that`) | quá giờ, 601,3 s, 12-13, SẠCH | vòng 7 `dat` 12-12 | trần đo 600 s của script đo < thời gian thật (~1057-1179 s; hạn toml 3600 s); không có số, không phải trượt | (b) |
| MAT-10.1 | mat | tổng kiểm `do_mat --chay-test` (52 núm...) | quá giờ, 600,3 s, 12-13, SẠCH (2 cargo) | vòng 6 `dat` 12-13 22:08 (do_mat 1153 s, mã 0) | cùng lý do trần 600 s (hạn toml 7200 s) | (b) |
| VAI-2.6 | vai | mặt nạ ẩn thân: thủng + da lộ < 0,05 % | trượt, 101, 162,6 s, 12-13b, BẨN (6 cargo); 12-13: 158,9 BẨN | vòng 6 `truot` 12-13; có `bo_theo_loi_nguoi_dung` | da lộ 0,155 / 0,094 / 0,144 % (ngưỡng 0,05) | (a) |
| VAI-2.7 | vai | đẩy áo ra (+ 20k đỉnh < 1 ms/khung) | trượt, 101, 19,8 s, 12-13, SẠCH (0 cargo, CPU 68-86 %) | `dat` 12-11 | đo sạch trượt sau ngày đạt 2 ngày; báo cáo toc_vai ghi "test tốc độ nhạy tải máy" (chưa chứng minh) | (b) |
| VAI-3.2 | vai | lưới proxy (bộ 531k tam giác, release) | trượt, 101, 28,7 s, 12-13, SẠCH (0 cargo, CPU 83 %) | `dat` 12-11 | như VAI-2.7; không có thông báo lỗi trong tệp để biết nguyên nhân | (b) |
| VAI-3.6 | vai | 3 bộ cố định x 6 tư thế (`ba_bo`) | trượt, 415,4 s, 12-12 cũ, BẨN | vòng 4 `truot` 12-14 00:16 (0/3 bộ); có `bo_theo_loi_nguoi_dung` | thật sự 0/3 bộ | (a) |

Phân loại: (a) bỏ/tồn theo lời người dùng 5 cổng (DA-1.9, VAI-2.6, VAI-3.6 đúng "bỏ" 12-12; DA-2.10, DA-5.2 là "tồn" 12-10 — người dùng sau đó bảo "tập trung làm da" nên hai cổng này không nằm trong dòng "bỏ"); (b) có thể số cũ/bẩn, cần đo lại 6 cổng (DA-3.10, MAT-6.1, MAT-6.3, MAT-10.1, VAI-2.7, VAI-3.2); (c) 0 trong 11 cổng chậm; (d) 0 (MAT-6.1, VAI-2.7, VAI-3.2 gần (d): biên bản đạt, đo sạch trượt, không lời giải thích — chỉ đo lại mới biết).

**2 cổng tầng nhanh trượt** (cả hai: lượt nhanh thật 12-12 11:21 BẨN; cũng là 2 cổng chặn KIEM-4.2):

| ID | Miền | Mô tả | Đo | Biên bản | Lý do | Loại |
|---|---|---|---|---|---|---|
| DA-4.2 | da | hình sửa theo tư thế: tư thế mẫu đạt cổng P | trượt, 101, 0,6 s, 12-12, BẨN | vòng 3 `truot` 12-12 | P 24 → 28/67 ô; hình sửa chưa đạt; miền Da đang làm | (c) |
| DONG-0.1 | dong | `sinh_dong.py --kiem` (npz mới) | trượt, 1,8 s, 12-12, BẨN (tong_hop); bản gốc báo 0,55 s | `truot` (kiểm lại 12-13) | 15/27 npz băm cũ; `test_dong_khuyu` hở tay-hông −0,0025 (cần > 0,005); chờ phép người dùng sửa test trong `bo_xuong` | (c) |

Ngoài việc hỏi: tong_hop còn 5 cổng NHANH khác ghi `truot` từ lượt bẩn 12-12 11:21 (DA-4.1, DONG-8.1, KIEM-3.1, XEM-8.1, XUAT-7.4) — lượt nhanh sạch 12-14 (301-351 s) chỉ báo DA-4.2 và DONG-0.1 trượt, nên 5 dòng này là số cũ (chưa cập nhật vào tong_hop). DA-4.1 / KIEM-3.1 chưa kiểm lại từng cổng.

#### Đề xuất bịt K1a ("tệp số đo giả")

Hiện trạng: mã chỉ tin `tong_hop_*.json`; ai tự viết/sửa tệp này (số giả cho cổng chậm) vẫn qua. Bắt buộc mỗi cổng chậm khớp bản ghi gốc `do_lai_*.json` thì đỏ ngay.

**Đếm lại:** 39/114 cổng chậm không có bản ghi nào trong `do_lai_*.json` (cùng `muc` và `ten`, giây lệch ≤ 0,1 s). Tổng giây của 39 cổng theo tong_hop: **4303,0 s (≈ 71,7 phút)**. Trong đó 37 cổng là số BẨN lấy từ `mien_*.json` cũ ngày 12-12 (da 16, vai 6, gd 4, toc 4, xem 3, dong 2, kiem 1 (KIEM-1.8), xuat 1; tổng 3101,4 s) + MAT-6.3 và MAT-10.1 (quá giờ, bản ghi `do_lai` có `cong` rỗng nên không có số để khớp). Nếu đòi thêm `sach = true`: 47 cổng, 4969,7 s (thêm 8 cổng có bản ghi khớp nhưng bản ghi bẩn).

**Đề xuất:**
1. Đo sạch lại 39 cổng lúc máy rảnh (0 cargo/rustc, CPU nền thấp) bằng `scratchpad\may_ranh_1214\do_tung_cong2.py`, tuần tự từng cổng, ghi `do_lai_<ngày>.json`. Nâng `TRAN` của script từ 600 s lên ≥ 1300 s (hoặc theo `qua_gio_giay` của toml) cho MAT-6.3 và MAT-10.1, nếu không chúng lại ra "quá giờ" và không khớp được.
2. Sau đó thêm vào `loi_nguoc` (`kiem\cong_tong_do.py`): mỗi cổng `tang = "cham"` phải có ít nhất một bản ghi khớp trong `do_lai_*.json` (id + ten, giây lệch ≤ 0,1 s so với tong_hop, `sach = true` tức 0-2 tiến trình cargo/rustc trước và sau); thiếu = LỖI TẦNG. Khi tong_hop chứa cổng `qua_gio` thì cho phép bản ghi `qua_gio` cùng `muc`.
3. Giới hạn còn lại: ai tự viết cả `do_lai` giả (hoặc sửa cả hai tệp) vẫn lọt; chỉ chặn được bằng lượt `--tang day-du` chạy thật (có đồng hồ tường và `tong.json`, đã có từ C2/K2b).

**Ước lượng:** đo 37 cổng bẩn ≈ 3100 s (số bẩn thường lớn hơn số sạch, nên thật có thể ít hơn) + MAT-6.3 ~1060-1180 s + MAT-10.1 ~1150 s ≈ 5300-5500 s ≈ 90-95 phút liên tục, máy 0 cargo. Điều kiện: Da và Tóc-vải đang chạy cargo nên CHƯA đo được; chỉ bắt đầu khi 0 tiến trình cargo/rustc; không để Da/Tóc-vải build trong lúc đo (sai số, và số bẩn lại sinh dòng "BẨN"). Làm trước mục 1 rồi mới sửa mã mục 2 (nếu sửa mã trước thì cổng đỏ 39 cổng, và KIEM-4.2 không xanh được).

### Kiểm độc lập lượt cuối (2026-12-14)

Người kiểm độc lập lượt cuối (không phải tác giả tự chấm). Bản cũ các tệp sửa: `…\scratchpad\cuoi3_1214\truoc\`.
- **Bước 1 (3 cổng DA về tầng nhanh).** DA-3.12, DA-5.1, DA-3.13 đang `tang = "cham"` chỉ nhờ số bẩn (12,2 / 24,4 / 12,3 s, 12-12 máy bận); số sạch `do_lai_2026-12-12b.json` (0 cargo trước/sau) là 0,98 s trượt mã 101 / 0,87 s trượt mã 101 / 1,8 s văng 0xC0000374. Theo luật đầu `TANG_CONG.md` đã gỡ `tang = "cham"` (da.toml), sửa 3 mục tong_hop sang số sạch (trượt/lỗi giữ thật), sinh lại `TANG_CONG.md` (khôi phục ghi chú XEM-7.3 "chạy lại 42/58 s, vẫn trượt, thiếu ffmpeg"; cột trạng thái XEM-7.3 vẫn "đạt" theo tong_hop, lượt đo mã 0). Quét cổng chậm khác chỉ có số bẩn mà có số sạch < 10 s: không còn. Tầng mới 269 nhanh / 111 chậm (trước 266 / 114).
- **Bước 2.** `--khung`: tong_khung_loi=0, nhanh 269, chậm 111, chậm chưa chạy 0, chậm trượt biết 0, chưa có số đo 0, thiếu 99.1 = 0, mã thoát 0. pytest `test_cong_tong.py` + `test_cong_tong_loi.py`: 46 qua.
- **Bước 3 (nhận xét, ghi `[bo_sung_2026_12_14]` trong `KIEM-4.2.toml`, `ket_luan` vẫn "truot").** K2b mới bịt một phần (tệp lẻ, thư mục thiếu `tong.json`, sai tầng, giây/số cổng sai đều mã 1; còn lọt `tong.json` tự viết hoặc ghép với `mien_*.json` sửa tay; Infinity và số thực 380.0 lọt). Test trần hạ 0,8 s phân biệt được bản cũ (0,33–0,35 s so với ≥ 1 s). 5 cổng NGUON-1.2 / XEM-8.3 / DONG-0.2 / KIEM-1.5 / GD-2.1 về nhanh dựa trên MỘT mẫu sạch mỗi cổng (2,02 / 5,29 / 8,68 / 9,31 / 9,85 s; CPU nền 63–96 %): GD-2.1 dư 0,15 s, KIEM-1.5 dư 0,7 s dưới ranh 10 s, có rủi ro LỖI TẦNG khi chạy thật, không nới ranh. Tầng nhanh nay có thêm cổng đang trượt (3 cổng DA); tầng nhanh với cấu hình mới CHƯA chạy thật lại. K1a (tong_hop giả) chưa bịt; đề xuất đo sạch lại 39 cổng (~90–95 phút, 0 cargo) rồi mới bắt khớp `do_lai`.
- **XUAT-7.1 vòng 5: ĐẠT** (49 ca). Còn lọt cố ý: raw C-string `cr#"…"#`; impl trong macro không gọi / `#[cfg(test)]`; đăng ký chết; rác + impl một fn; tên `abc`; XAC_NHAN trong `<!-- -->` / `~~~`. 4 dạng impl hiếm bị oan. Mốc ngày 2026-12-01 tự chọn.

---

## Mở lại miền (2026-12-12 → 13)

Từ ~23:15 ngày 2026-12-12, theo lời người dùng qua điều phối ("làm thôi"), miền được mở lại; khối này đè khối "BỎ" bên dưới ở KIEM-3.2 và KIEM-4.2.

**A. KIEM-3.2 (tốc độ ghi) — vẫn TRƯỢT, cải thiện thật, cổng 5/6 (→ xem khối 2026-12-14: nay ĐẠT).** Ngưỡng không đổi (glb ≤ 16,68, vrm ≤ 19,92, web ≤ 22,92 ms); `kiem/do/xuat.toml`, `moc.json`, `lay_do.py` còn nguyên.

| Mốc | glb (ms) | vrm (ms) | web (ms) | Cổng |
|---|---|---|---|---|
| Trước (6 lượt hợp lệ 12-12) | 15,7–17,1 (đạt 3/6) | 25,5–29,3 (trượt 6/6) | 20,5–25,9 (đạt 4/6) | trượt 6/6 |
| Đợt 1 (tối ưu VRM; 6 lượt 12-13 06:35, 0 cargo) | trượt: 15,8 / 17,7 / 19,5 | trượt: 20,0 / 19,2 / 18,9 | trượt: 22,8 / 24,6 / 22,8 | đạt 3/6 |
| Đợt 2 (tối ưu ghi GLB dùng chung; CPU nền 51–96 %) | lượt 5 trượt: 8,9 | lượt 5: 23,1 | lượt 5: 18,7 | đạt 5/6 |
| Đo riêng đợt 2 (`xuong-kiem do`) | 9,0 / 9,1 | 18,2 / 18,4 (p90 tới 24,5) | 15,1 / 15,8 | — |

- Đợt 1: cắt da chạy luồng riêng song song ghi GLB, vá JOINTS_0/WEIGHTS_0 (`xuong-vrm`: `bo_vrm`, `bo_vrm_gan`, `tu_the_t`, `tu_the_t_luoi`). Đợt 2: ghi thẳng vào BIN, đặt trước dung lượng, `dong_goi_lai`, gộp cắt da + đóng bảng, đóng gói da luồng riêng khi ≥ 32 768 ô (13 tệp trong `xuong-glb`, `xuong-xuat`, `xuong-xuat-web`, `xuong-vrm`). Số từng lượt: scratchpad `vrm_toi_uu\sau_1213\`, `glb_toi_uu\sau\` (cột "ma=" trong `tien_trinh.txt` sai do lỗi script; mã thoát thật ở `ma_thoat` trong JSON).
- Kiểm độc lập (12-13, sau 22:50): mã đúng, không lỗi chặn. 203 tệp đầu ra, 201 trùng byte (theo mã cũ dựng lại và exe phát hành cũ); 2 tệp khác là ca lỗi `vrm_*_xuongsai` chỉ khác câu chữ lỗi (vẫn `DauVaoSai`). Test `xuong-vrm` 56 qua, `xuong-kiem-vrm` 77 qua. Người kiểm không đo lại tốc độ (máy bận).
- Nhận xét: đa luồng chỉ lợi khi còn lõi trống; vrm trung vị 18,2–18,4 chỉ dư ~8 % dưới ngưỡng, số "đạt" phụ thuộc máy rảnh.
- Điều kiện đo lại: ≥ 5 lượt cổng liên tiếp đều đạt lúc 0 tiến trình cargo/rustc và CPU nền thấp (ghi tải nền từng lượt); không nới ngưỡng. Biên bản `kiem\bien_ban\KIEM-3.2.toml` đã thêm vòng mở lại (`ket_luan` giữ `truot`, giữ `bo_theo_loi_nguoi_dung` và `[vong_bo]`).
- Tồn: câu chữ lỗi da hỏng đổi (mức thấp); muốn dư thêm cần tối ưu dựng chữ T/sao nhân vật trong `xuong-vrm` hoặc `cat_k` (miền Da).

**B. KIEM-4.2 (xếp tầng) — CHƯA có biên bản cuối (→ xem khối 2026-12-14: đã đo sạch, biên bản vòng 5 trượt)** (chờ tin "máy rảnh" để đo sạch 50 cổng và chạy lại tầng nhanh một lần; không sửa `KIEM-4.2.toml`).
- Mã cổng tổng mới: `kiem\cong_tong.py`, `cong_tong_chay.py`, `cong_tong_do.py`, `cong_tong_in.py` (`--khung` hai chiều, ép trần 900 s lúc chạy, in cổng chậm chưa chạy, chạy tuần tự; sửa `cong_tong.py:153` đếm oan "< 300 cổng"; 9 test).
- Đo 114 cổng (`kiem\so_do_tang\do_lai_2026-12-13.json`: 97 sạch, 17 bẩn; đo lại 17 ở `…13b.json` vẫn bẩn 6–23 tiến trình); tổng hợp `tong_hop_2026-12-13.json` 380/380 có số.
- Đã chuyển 37 cổng đo sạch ≥ 10 s sang tầng chậm (da 3, gd 7, xem 3, mat 24): chậm 75 → 112, nhanh 268 (bảng ở `kiem\TANG_CONG.md`). 50 cổng nhanh chỉ có số bẩn ≥ 10 s chưa chuyển → `--khung` còn `tong_khung_loi=50`.
- Chạy thật tầng nhanh 12-13 22:14 (`kiem\ra_tong\20261213_221444`): TRƯỢT TRẦN 900 s, dừng ở XUAT-2.11, 190/268 cổng; mười miền xong ~878 s (da 296, xem 146, gd 102, nguon 95, dong 71, toc 51, vai 39, loi 29, kiem 28, mat 22); tải 6–9 tiến trình cargo/rustc, CPU nền 31–74 %. Cổng trượt: DA-4.2, DONG-0.1 (đã biết), KIEM-4.2 (chính nó), KIEM-1.8 (test `co_file`; chạy lại riêng qua 14/14, trượt do tải máy, không phải lỗi mã; đã ghi `[bo_sung_2026_12_13]` vào biên bản KIEM-1.8).
- Người kiểm độc lập mã cổng tổng: chạy đúng mô tả; điểm yếu: `tong_hop` sai dạng văng AttributeError; lượt nhanh không kiểm bảng tầng nên có thể giấu cổng trượt bằng `tang="cham"`; `--tu-json` làm mất kết quả trượt của cổng chậm; "chưa có số đo" chỉ là báo. Đang được sửa bởi agent khác.

**C. Làm cứng cổng.** KIEM-3.1 vòng 7 ĐẠT (kiểm độc lập, biên bản đã ghi). XUAT-7.1 vòng 4 ĐẠT kiểm làm cứng (biên bản đã ghi) + sửa gom sau kiểm (tách `kiem\phu_vai_tro.py` 159 dòng, `phu_san_pham.py` 156 dòng; 128 test; cổng thật đạt; mốc ngày xác nhận ≥ 2026-12-01 là mốc tự chọn); phần sửa gom CHƯA kiểm độc lập lại. Còn lọt ngoài phạm vi: luồng một bước, luồng còn `khung.nguoi`, dòng 2099 cạnh dòng hợp lệ.

**D. Giấy tờ.** `ke_hoach\bao_cao\cau_hoi_meta_vrm.md`: 14 câu hỏi cho người dùng, chưa trả lời (`authors` đang "CHO_NGUOI_DUNG: tác giả", `licenseUrl` tạm). `vang\xuat\KHOA.md` thêm dòng `vang/mat/nguoi_k8_cuoi.glb` (sha256 c664653b…3f16d19, theo lời điều phối). `kiem_7_5.rs` thuộc miền Dòng (tồn đã sửa từ trước); câu lỗi thời ở cổng DONG-7.5 điều phối chuyển miền Chuyển động. `KHOA_VAT_LIEU.md` thuộc miền Mặt, không sửa. Danh sách đề xuất xoá `kiem\de_xuat_xoa_xuat_kiem_2026-12-12.md` (≈ 515 MB + ≈ 9 GB scratchpad): CHƯA xoá gì; 3 zip cũ vẫn cần hỏi người dùng trực tiếp.

**E. Vướng.** Hết hạn mức 2 lần (đêm 12→13 và sáng 13) làm ngắt agent; lệnh `cargo test --offline --release -p xuong-vrm …` kèm test tạm vẫn KHÔNG dùng (bị từ chối quyền).

**Trạng thái (→ xem khối 2026-12-14):** KIEM-3.2 chưa đạt (trượt, cải thiện, chờ đo lại sạch) · KIEM-4.2 chưa đạt/chờ máy rảnh · KIEM-3.1 vòng 7 đạt · XUAT-7.1 vòng 4 đạt (sửa gom chờ kiểm lại) · 14 câu meta VRM chờ người dùng · xoá file chờ người dùng.

**Việc còn lại (→ xem khối 2026-12-14):** chờ "máy rảnh" → đo sạch 50 cổng → chuyển tầng → `--khung` → chạy lại tầng nhanh một lần (ghi tải nền) → kiểm độc lập → biên bản KIEM-4.2; đo lại KIEM-3.2 theo điều kiện ở A; kiểm độc lập lại sửa gom XUAT-7.1 và mã cổng tổng sau sửa; hỏi người dùng trước khi xoá 3 zip cũ; chuyển 14 câu meta VRM.

---

## BỎ theo lời người dùng (2026-12-12): KIEM-3.2, KIEM-4.2, DA-1.9, TOC-3.8, VAI-2.6/3.4/3.5/3.6 (8 mục; TOC-2.7 KHÔNG bỏ)

Lời người dùng (nguyên văn, đến qua phiên điều phối khi trả lời danh sách 4 nhóm mục còn trượt): "vậy tập trung làm da thôi, mấy cái kia bỏ qua".

- TOC-2.7 KHÔNG nằm trong danh sách bỏ: ĐẠT vòng 4 (kiểm độc lập 2026-12-12 ~18:02, `ket_luan = "dat"`). Người kiểm chạy lại đúng lệnh cổng 3 lượt hợp lệ (0–4 tiến trình cargo/rustc), mã thoát 0; số ms lấy từ lệnh bên trong (`--nocapture`): min 5 lượt 0,1524–0,1555 ms/khung so ngưỡng 0,2 (dư ~22 %). Ca nặng không chấm: 0,235–0,237 ms. Rủi ro trượt oan lúc máy bận (vòng 3: 0,19–0,22 ms lúc 9–14 tiến trình). Log: `…\scratchpad\toc27_kiem\`. (Dòng "chờ kiểm độc lập" ở mục 3 bên dưới là trạng thái trước khi kiểm.)
- 8 biên bản `kiem\bien_ban\<ID>.toml` đã thêm `bo_theo_loi_nguoi_dung` (cấp cao nhất) và bảng `[vong_bo]` ở cuối. `ket_luan` giữ nguyên (cả 9 là `truot`, KHÔNG phải đạt), cổng và ngưỡng không đổi, đỏ thì để đỏ. Bản cũ sao ở `…\scratchpad\bo_theo_loi\<ID>.toml.truoc`.
- Miền dừng đo; chưa bắt đầu xếp lại tầng KIEM-4.2.

TỒN KỸ THUẬT để sau làm lại (khối "TẠM DỪNG" bên dưới giữ nguyên, khối này thay thông tin của nó):

1. KIEM-3.2 — 6/10 lượt hợp lệ (tiến trình ≤ 4 trước và sau): 2, 4, 5, 6, 7, 8; cả 10 lượt mã thoát 1. Trung vị ms (mốc glb 13,9 / vrm 16,6 / web 19,1; ngưỡng 1,2× = 16,68 / 19,92 / 22,92):

| Lượt | Giờ | Tiến trình trước → sau | glb | vrm | web |
|---|---|---|---|---|---|
| 2 | 17:01 | 4 → 4 | 15,7 đạt | 25,5 trượt | 21,5 đạt |
| 4 | 17:41 | 0 → 4 | 16,9 trượt | 26,5 trượt | 24,5 trượt |
| 5 | 17:42 | 4 → 4 | 16,5 đạt | 27,3 trượt | 25,9 trượt |
| 6 | 17:42 | 4 → 4 | 15,8 đạt | 29,3 trượt | 21,1 đạt |
| 7 | 17:42 | 4 → 4 | 16,7 trượt (sát) | 28,3 trượt | 20,5 đạt |
| 8 | 17:43 | 4 → 4 | 17,1 trượt | 27,9 trượt | 22,6 đạt |

   Cổng trượt ở cả 6/6 lượt hợp lệ. Phép ghi VRM trượt 6/6 lượt (min 25,5, khoảng 25,5–29,3 ms; +28 % trên ngưỡng, +54 % trên mốc 16,6); glb (đạt 3/6, min 15,7) và web (đạt 4/6, min 20,5) dao động sát ngưỡng. Lượt 0, 1, 3, 9 loại (6–11 tiến trình). Lệnh cổng: `target\debug\xuong-kiem.exe cong --mien kiem --muc KIEM-3.2 --json` (chạy `xuong-kiem do kiem/do/xuat.toml`, mỗi phép tự chạy `cargo test --release`). JSON: `…\scratchpad\do_lai2\kiem32\luot0..9.json`, `log.txt`, `KET_QUA.md`. `cat_k` trùng bit 4/4 test qua (`…\scratchpad\do_lai\cat_k.log`). Nguyên nhân VRM chậm (nghi `xuong_da::cat_k` thêm sau mốc 12-11 18:53) CHƯA xác nhận bằng đo: việc đo release từng bước `xuong-vrm` bị hệ thống quyền từ chối, cần người dùng gõ phép trực tiếp.
2. DA-1.9 — chưa có lượt hợp lệ: 8 lượt 17:45–17:53 đều 6–9 tiến trình, mã thoát 1 (p90 500k/8 luồng 4,18–5,49 ms so ngưỡng 4 ms, không dùng để kết luận). JSON `…\scratchpad\do_lai2\da19\`.
3. TOC-2.7 (KHÔNG bỏ; chờ kiểm độc lập) — 7 lượt 17:54–17:56, 5 lượt hợp lệ (2–6, 4 → 4 tiến trình), mã thoát 0, cổng ĐẠT 5/5 (JSON chỉ ghi mã thoát và giây 7,9–8,2 s, không ghi ms). Số của tác giả, chờ người kiểm độc lập ghi vòng mới; `ket_luan` cũ (`truot`, vòng 3) giữ nguyên. JSON `…\scratchpad\do_lai2\toc27\`. TOC-3.8: chưa đo lại hôm nay; số mới nhất trong biên bản: white min 0,40–0,69 ms so ngưỡng 0,3 ms (đo lúc 9–21 tiến trình), ponytail chưa đo.
4. KIEM-4.2 — tầng nhanh chạy thật 4446 s (11–12 tiến trình) so trần 900 s; 10 miền không mat tổng 2635 s ≈ 2,9× trần; 47 cổng tầng nhanh chạy ≥ 10 s cần chuyển sang tầng chậm (danh sách ở biên bản vòng 4, `so_do.cong_tang_nhanh_chay_ge_10s`); miền mat (44 cổng) quá giờ 1800 s, chưa có số từng cổng; `--khung` thiếu chiều kiểm ngược (`kiem\cong_tong_tang.py:44-51`); trần 900 s chỉ so sau khi chạy xong.
5. VAI-2.6 / 3.4 / 3.5 / 3.6: số mới nhất và lý do trượt nằm trong chính 4 biên bản `kiem\bien_ban\VAI-*.toml` (mục `[vong_bo.so_do_moi_nhat]` tóm tắt); không đo thêm.

---

## TẠM DỪNG miền Xuất + Kiểm thử (2026-12-12 ~17:05, người dùng: "tạm dừng nhé")

Agent đo đã dừng; không còn tiến trình nào của miền này. Các lượt đã đo (không cần đo lại phần này):

- `cat_k` trùng bit: 4/4 test `kiem_cat_k_bit` của `xuong-da` qua (454 s, debug). Log: `…\scratchpad\do_lai\cat_k.log`.
- KIEM-3.2 (lệnh cổng `xuong-kiem cong --mien kiem --muc KIEM-3.2 --json`; trung vị ms / mốc: glb 13,9; vrm 16,6; web 19,1). JSON ở `…\scratchpad\do_lai2\kiem32\`:

| Lượt | Giờ | Tiến trình cargo/rustc trước → sau | Hợp lệ | glb | vrm | web | Cổng |
|---|---|---|---|---|---|---|---|
| 0 (làm nóng) | 16:58–16:59 | 11 → 8 | không | 16,7 | 26,2 | 23,9 | trượt |
| 1 | 17:00 | 4 → 7 | không (chưa kết luận) | 15,1 đạt | 25,2 | 21,8 đạt | trượt |
| 2 | 17:01 | 4 → 4 | CÓ | 15,7 đạt | 25,5 trượt | 21,5 đạt | trượt |
| 3 | 17:01–17:02 | 4 → 6 | không (chưa kết luận) | 16,0 đạt | 29,1 | 23,7 | trượt |

  Mới có 1/5 lượt hợp lệ → KIEM-3.2 CHƯA KẾT LUẬN. Ở lượt hợp lệ duy nhất, chỉ phép ghi VRM trượt (25,5 ms so mốc 16,6). Các lượt cũ hơn (12:48: 4–14 tiến trình; 16:28: không ghi số tiến trình) đều "chưa kết luận", số ở `…\scratchpad\kiem32_lai\`, `…\scratchpad\do_lai\kiem32\`.
- DA-1.9, TOC-2.7, TOC-3.8: chưa có lượt nào.
- Chưa ghi vòng mới nào vào biên bản KIEM-3.2/DA-1.9/TOC-2.7/TOC-3.8. KIEM-4.2 (xếp lại tầng) chưa bắt đầu.

(`…\scratchpad` = `C:\Users\Ryzen\AppData\Local\Temp\claude\s\607002077361\scratchpad`)

## KIEM-3.1 — ĐẠT vòng 6 (2026-12-12)

- 12 ảnh chuẩn (gia, dung_nghi, di_bo_0_5s, mat_cuoi × 3 góc). Lời duyệt: "okie, accepted, please keep going" (điều phối diễn giải); lời xác nhận trực tiếp sau đó, trả lời câu "Bạn xác nhận chọn phương án B (mặt cười ở dáng đứng nghỉ) cho bộ ảnh chuẩn chứ?": "Đúng, chọn B" (đến qua phiên điều phối). Tồn "lời thứ ba là diễn giải" đã đóng; còn tồn chung: mọi lời duyệt đến qua điều phối.
- Lỗ neo mặt cười đã vá (`NEO_MAT`), 71 test đạt. Cổng KIEM-3.1 đạt 12.
- `DUYET.toml` mới sha256 `a973af65e2ad2332bcf6cffd8fa20feff4443c83e598298f9de9f24dc712a5c6` (cũ `db81bebaae9f2e1608305f63fbadfb7440766dc437e1240d44ea86c19fdb4a80`, sao lưu `DUYET.toml.truoc_20261212_141404`); chỉ thêm 4 trường `xac_nhan_*` vào `[[duyet_them]]` mặt cười. Ghi bổ sung ở `kiem/bien_ban/KIEM-3.1.toml` mục `bo_sung_2026_12_12` (chưa qua kiểm độc lập riêng).
- Giới hạn còn lại: thay CẢ bộ 12 ảnh vẫn lọt cổng; 9 ảnh giả + 3 mặt thật lọt; mặt chỉ ~28 px, góc sau không chứa nụ cười, cần máy quay cận mặt.

## KIEM-3.1 — thay ca nguoi_nghi → dung_nghi, thêm mat_cuoi (2026-12-12): bộ chuẩn ĐỦ 12 ảnh, cổng ĐẠT

XUAT-7.2 bản 0.1.4: vòng 7 đạt, zip 11.752.744 B, sha256 ffb20c7f91893c8970a5850844163f962cc4c2e641d63042bd916a59caa6ca3c.

- **Thay ca.** Cũ: `nguoi_nghi` (thực ra khung đang bước của đi bộ). Mới: `dung_nghi` = `nguoi_k8.glb` bỏ hoạt ảnh (tư thế nghỉ gốc chữ A, người nhỏ hơn 373 px). Lời duyệt nguyên văn: "duyệt 3 ảnh đứng nghỉ, cho đổi cả hai cách chấm" (lời người dùng 2026-12-12, đến qua phiên điều phối).
  Lệnh: `python kiem/chup_anh_chuan.py --duyet-thay "<lời>" --nguon-loi "<nguồn>" --bo nguoi_nghi --tu <thư mục 3 BMP>` (file `kiem/duyet_thay.py`): kiểm BMP 512x512 + điều kiện PNG của cổng + không trùng ảnh có sẵn, sao lưu DUYET.toml, CHUYỂN 3 PNG cũ, ghi 3 PNG mới, ghi bảng `[[duyet_thay]]`, hỏng giữa chừng thì hoàn nguyên (test 7 điểm hỏng).
  3 PNG cũ nằm ở `kiem/anh_chuan/kiem/_thay_the/nguoi_nghi_2026-12-12/` (kèm GHI_CHU.md, DUYET.toml.cu). sha256 cũ: truoc 1ee70821...05a2c7, ben 03c7de8c...57becc, sau 07b77b6b...e724d.
  sha256 PNG mới: dung_nghi truoc 2facd5de...22911, ben bd4377ff...042d6, sau 06ab2258...68b7 (BMP nguồn 2ef41f40.., 09ec6cde.., f33b2bf4..).
- **Thêm mat_cuoi (phương án B).** Lời duyệt: "okie, accepted, please keep going" (người dùng chọn bộ ảnh mặt cười; điều phối diễn giải = duyệt phương án B). Định nghĩa ca cũ: `mat_cuoi`, GLB chờ miền MAT, truyền `--glb-mat-cuoi`. Mới: GLB `vang/mat/nguoi_k8_cuoi.glb` (sha256 c664653b...3f16d19), bỏ hoạt ảnh, đứng nghỉ chữ A. `--chup` tái lập 6/6 ảnh (dung_nghi + mat_cuoi) trùng byte với BMP đã duyệt.
  sha256 PNG: mat_cuoi truoc 9b7b2794...58dbf5, ben 0d76b833...3c45, sau 7acdcc2c...250e.
- **Kết quả.** Thư mục chuẩn: 12 PNG + DUYET.toml (sha256 db81bebaae9f2e1608305f63fbadfb7440766dc437e1240d44ea86c19fdb4a80) + 2 bản sao lưu `.truoc_*` + `_thay_the/`. Cổng `KIEM-3.1`: đạt, so_anh_chuan = 12. Test duyệt: 61 qua.
- **Neo.** Neo đợt 1 (9 cặp) giữ nguyên làm dữ liệu; thêm `NEO_THAY` (3 cặp dung_nghi) và `DA_THAY` (3 cặp nguoi_nghi, cấm xuất hiện lại khi có `[[duyet_thay]]`). Bộ neo hợp lệ khi có thay = 6 cặp cũ + 3 cặp dung_nghi. KHÔNG đưa mat_cuoi vào neo (neo 12 cặp sẽ làm trạng thái 9 ảnh bị coi là "dùng một phần bộ neo"; mat_cuoi do `[[duyet_them]]` và luật bản sao lưu giữ).
- **Giới hạn.** Ai giả luôn bảng `[[duyet_them]]`/`[[duyet_thay]]` có lời + ngày và bỏ bản sao lưu thì không cổng nào chặn được (đã khai ở test). Mô tả `mo_ta` của cổng trong `cong/kiem.toml` còn nhắc "CHỜ MIỀN MAT / CHỜ NGƯỜI DÙNG" (đã lỗi thời; file cổng không sửa).

# Báo cáo miền XUẤT + KIỂM THỬ (cập nhật 2026-12-12 rạng sáng, đợt qua đêm)

## KIEM-4.2 — tách hai tầng (2026-12-12 trưa, người dùng chọn "Tách hai tầng")

**Lời tiêu chuẩn đề nghị (điều phối sửa `CHECKLIST.md`; miền Xuất KHÔNG sửa).**
- Cũ: "11 miền ≤ 15 phút; mục xong 100 % đạt".
- Mới: "Cổng NHANH: `python kiem/cong_tong.py` chạy đủ 11 miền các cổng không đánh dấu `tang = \"cham\"`, thời gian tường ≤ 15 phút (900 s) và mọi cổng đó đạt; chạy mỗi lần sửa. Cổng ĐẦY ĐỦ: `python kiem/cong_tong.py --tang day-du` chạy mọi cổng cả hai tầng, không trần thời gian, mục 'xong' 100 % đạt; phải có một lần chạy đạt ngay trước khi phát hành (M11). Một cổng chỉ vào tầng chậm khi thời gian đo >= 10 s và có dòng trong `kiem/TANG_CONG.md` (`cong_tong.py --khung` kiểm); cổng chưa có số đo ở lại tầng nhanh."

**Luật xếp tầng (không dùng tầng chậm để giấu cổng trượt).** Ngưỡng **10 s**, lấy từ số đo 2026-12-12 (`kiem/so_do_tang/mien_<m>.json`, máy bận, số là cận trên): ngưỡng 30 s làm tầng nhanh còn 1163 s (19 phút, quá trần); 15 s còn 812 s; **10 s còn 514 s (8,6 phút), dự phòng 386 s**; 8 s còn 389 s. Ngưỡng 10 s là mức lớn nhất giữ tổng tầng nhanh gần mục tiêu ~8 phút. Cổng trượt mà nhanh (< 10 s) ở lại tầng nhanh. Miền `mat` không có số từng cổng (quá giờ 1800 s): 44 cổng ở lại tầng nhanh, ghi "chưa có số, phải đo".

| | số cổng | tổng giây (theo số đo cũ) |
|---|---|---|
| Tầng nhanh | 304 (260 có số + 44 mat chưa có số) | 514 (chưa kể mat) |
| Tầng chậm | 75 | 4310 |
| Cả hai (335 có số) | 379 | 4824 |

Tầng chậm: 75 cổng (7 trượt lúc đo, đánh dấu `*`; bảng đầy đủ kèm trạng thái: `kiem/TANG_CONG.md`):
- **da** (22 cổng, 793 s): DA-2.9 215, DA-0.2 75, DA-3.14 62, DA-0.3 54, DA-0.3b 48, DA-3.5 42, DA-3.15 38, DA-3.11 31, DA-1.8 31, DA-5.1 24, DA-3.8 22, DA-1.9 18*, DA-1.7 18, DA-5.2 17*, DA-3.6 14, DA-3.13 12, DA-3.7 12, DA-3.9 12, DA-3.12 12, DA-3.4 12, DA-3.10 12, DA-1.3 11
- **dong** (8 cổng, 718 s): DONG-7.2 531, DONG-4.4 94, DONG-3.1 19, DONG-4.1 18, DONG-4.5 16, DONG-4.3 16, DONG-4.2 15, DONG-0.2 10
- **gd** (12 cổng, 256 s): GD-3.5 44, GD-4.1 35, GD-1.0 33, GD-3.6 31, GD-2.3 24*, GD-3.3 14, GD-2.2 14, GD-2.1 13, GD-1.2 13, GD-3.2 12, GD-1.1 11, GD-4.2 11
- **kiem** (5 cổng, 631 s): KIEM-3.2 556*, KIEM-1.8/giay 35, KIEM-2.2 14, KIEM-1.5 13, KIEM-1.4 13
- **loi** (1 cổng, 25 s): NGUON-1.2 25
- **toc** (6 cổng, 457 s): TOC-2.4 205, TOC-1.5 120, TOC-3.7 58, TOC-3.6 33, TOC-3.1 22, TOC-1.4 20
- **vai** (11 cổng, 1144 s): VAI-3.6 415*, VAI-3.3 272, VAI-3.5 145, VAI-2.6 87*, VAI-2.3 72, VAI-1.8 44, VAI-1.9 36, VAI-2.2 22, VAI-3.4 19, VAI-3.2 17, VAI-2.7 12
- **xem** (7 cổng, 213 s): XEM-7.1 79, XEM-4.2 34, XEM-7.2 30, XEM-7.3 30*, XEM-0.4 16, XEM-8.3 13, XEM-1.4 10
- **xuat** (3 cổng, 73 s): XUAT-2.4 43, XUAT-5.5/ms 19, XUAT-3.8/thu_vrm_so_loi 12

**Cách dùng.** `kiem/cong/*.toml`: trường `tang = "cham"` (không ghi = nhanh) + chú thích số đo ngay cạnh. `xuong-kiem cong --tang nhanh|cham|tat-ca` (mặc định tat-ca; JSON có `"tang"`). `cong_tong.py --tang nhanh` (mặc định, trần 900 s) | `--tang day-du` (không trần); in dòng `TẦNG:`, `DO tong_cong_nhanh/cham`; `--khung` kiểm bảng tầng (`LỖI TẦNG:`).

**Chạy thật tầng nhanh (một lần, nền, tuần tự; `kiem/ra_tong/20261212_112152/`).** KHÔNG ĐẠT, thoát 1: giờ tường **4446 s (74 phút)** (11:21:51 → 12:35:57), không phải 514 s. Nguyên nhân: máy bận — 12 tiến trình cargo/rustc lúc bắt đầu, 11 lúc kết thúc (miền khác build/test suốt lúc đó); cổng cargo chờ khoá `target` (tổng giây các cổng nhanh có số 4436 s, gấp 8,6 lần số đo cũ: ví dụ NGUON-2.2 163 s, TOC-3.5 134 s, trước đó < 10 s). Miền `mat` quá giờ 1801 s (không có số, không đoán): chỉ riêng nó đã vượt trần 900 s gấp đôi, nên cổng nhanh KHÔNG đạt ≤ 15 phút khi có mat (kết quả trượt thật, báo điều phối). 10 cổng nhanh trượt trên 260 cổng có kết quả (250 đạt): DA-2.10 (`nam_tay_o_p_thieu` = 13, ngưỡng ≤ 0), DA-4.1/DA-4.2 (crate `xuong-hinh-sua` chưa có), DONG-0.1 (3 bvh "CŨ" băm khác bản ghi; 8/27 npz mới), DONG-8.1 (`cargo` không thấy example `do_dong`), DONG-8.2 ("The system cannot find the file specified"), KIEM-3.1 (`so_anh_chuan` = 0, chờ người dùng duyệt), TOC-3.8 (`dau_cuoi::that_dau_cuoi` 1 fail), XEM-8.1 (`hai_lan_chay_that_lech_toi_da_10_phan_tram` fail), XUAT-7.4 (dòng 30 `de_xuat_xoa.tsv` ghi 2 đường dẫn trong một ô → đã tách thành 2 dòng, chạy lại XUAT-7.4 ĐẠT). 4 mục 'xong' có cổng nhanh không đạt (DONG-0.1, DONG-8.2, TOC-3.8, XUAT-7.4; cổng tổng in `DO tong_xong_khong_dat=3`, lệch 1 do XUAT-7.4 đã trượt vì dòng tsv hỏng khi đối chiếu bảng mục). Kết luận: tách tầng đúng thiết kế nhưng chưa chứng minh được ≤ 15 phút; cần (1) đo mat từng cổng, (2) đo lại toàn bộ số từng cổng LÚC MÁY RẢNH rồi chạy lại `xep_tang` (ngưỡng/bảng) và (3) cổng cargo không tranh khoá `target` với miền khác.

**Việc B — gói 0.1.4.** `HUONG_DAN_GOI.md` mục 5 viết lại theo exe dựng mới (bỏ "bản cũ ngày 10/12", mô tả các biến `XUONG_XEM_*`; ví dụ chụp ảnh ẩn cửa sổ đã chạy thử ở máy dựng: thoát 0, ra PNG 320x240; chưa thử máy sạch). Zip `phat_hanh/xuong-0.1.4-win64.zip` 11.752.744 B, sha256 `ffb20c7f91893c8970a5850844163f962cc4c2e641d63042bd916a59caa6ca3c`, gói `phat_hanh/ra/zip_0.1.4_113000/` (đã ghi `kiem/de_xuat_xoa.tsv`); `--tu-kiem` 0 lỗi; XUAT-7.2 ĐẠT. Cảnh báo: `xuong-kiem.exe` trong gói là bản trước thêm `--tang` (cũ hơn mã nguồn), `xuong.exe`/`xuong-app.exe` cũ hơn mã nguồn `xuong-mat` do miền khác sửa; gói chép nguyên bản có sẵn, không dựng lại.

**File tạo/sửa.** Mới: `kiem/cong_tong_tang.py` (68), `kiem/cong_tong_in.py` (47), `kiem/TANG_CONG.md` (85), `kiem/so_do_tang/mien_*.json` (10 bản chép số đo). Sửa: `kiem/cong_tong.py` (160), `kiem/cong_tong_chay.py` (139), `kiem/cong/*.toml` (+75 dòng `tang = "cham"` chú thích số đo; không đổi lệnh/ngưỡng/mô tả), `crates/xuong-kiem` (`kieu_phu.rs` kiểu `Tang`, `kieu.rs`, `doc_toml.rs`, `cong_phu.rs` `loc_tang`, `lenh.rs`, `cong.rs`, `gia.rs`, `bang.rs`, `tests/cong.rs` thêm test `tang_doc_toml_loc_va_json`, `tests/env_ten.rs`; `cargo test --offline -p xuong-kiem` mọi `test result: ok`, `build --offline -p xuong-kiem` xong), `phat_hanh/HUONG_DAN_GOI.md`, `kiem/de_xuat_xoa.tsv`.

## KIEM-3.1 — 9 ảnh chuẩn đã duyệt (2026-12-12)

- Lời duyệt nguyên văn: "Duyệt cả 13" (đến qua phiên điều phối, KHÔNG phải người dùng gõ trực tiếp ở phiên miền Xuất). Phạm vi miền Xuất: 9 ảnh = 3 ca (gia, nguoi_nghi, di_bo_0_5s) × 3 góc. 3 ảnh `mat_cuoi` CHƯA có (chờ miền Mặt, MAT-7.4). Ghi chú: ca nguoi_nghi gần trùng khung đầu ca di_bo_0_5s.
- `chup_anh_chuan.py --duyet` đòi đủ 12 ảnh ở `kiem_cho_duyet`, nên không dùng được cho 9; dùng cùng hàm `anh_png.bmp_sang_png` (script ở scratchpad `duyet9.py`), BMP 24-bit → PNG, khứ hồi điểm ảnh kiểm khớp bằng PIL. Ghi 9 PNG + `DUYET.toml` vào `kiem\anh_chuan\kiem\` (thư mục mới, không ghi đè). BMP gốc giữ nguyên ở `kiem\anh_moi\cho_duyet_062152\`; DUYET.toml có thêm bảng `sha256_bmp_nguon`.
- So ảnh: chụp lại 9 ảnh bằng `target\debug\xuong-xem.exe` (07:02) và `target-phat-hanh\release\xuong-xem.exe`: cả 18 ảnh trùng từng byte với BMP ứng viên (0 điểm lệch).
- Cổng KIEM-3.1: TRƯỢT, `so_anh_chuan=9` (< 12), lý do cổng: DUYET.toml thiếu 3 tên mat_cuoi. Đúng mong đợi.
- Thư mục chụp lại: `kiem\anh_moi\chup_lai_duyet_9_debug\`, `kiem\anh_moi\chup_lai_duyet_9_phathanh\` (đã ghi vào `de_xuat_xoa.tsv`).

## TRƯA 2026-12-12 — dựng lại exe

Người dùng cho phép dựng lại 5 exe release với tuỳ chọn xoá đường dẫn máy (điều phối chuyển). `target\release\*.exe` GIỮ NGUYÊN; dựng vào `target-phat-hanh\` (ngoại lệ có lý do: không làm bẩn bộ đệm chung của ba miền khác).

### Trước khi dựng (exe hiện có trong `target\release\`, đo 10:54)
| exe | sha256 | giờ sửa | cỡ (B) | `Users\` (đếm cũ) |
|---|---|---|---|---|
| xuong.exe | `1e9e481a08dc20dfb8ee9201cc180ce8f3663e8c8897c933ee9c445ae724ec41` | 2026-12-12 07:35:56 | 3.650.048 | 71 |
| xuong-app.exe | `c8ab76ad78d31e3ebd025f05e6273738410e2ccd8f55e4d0413a5c53097e7bb0` | 2026-12-12 07:37:59 | 11.350.016 | 434 |
| xuong-xem.exe | `d316f751f15eaeaf20bcc08597f9cbeebf327eb32646d46980c79100f4314703` | 2026-12-10 14:03:39 | 9.488.896 | 437 |
| xuong-kiem.exe | `03d5c0a5ec5bc0fa29410ba02dbdd045ef13e239321c3fd847835a876fe14117` | 2026-12-11 18:22:56 | 1.198.592 | 52 |
| kiem-vrm.exe | `9bfd73bf539747b11883dbd7d85d7e957f9545a1b7a2213fd17ed3e4e4e49155` | 2026-12-12 01:54:01 | 338.944 | 2 |

Sao lưu nguyên bản (để hoàn tác): `phat_hanh\exe_truoc_dung_lai_105427\` (5 exe, `cp -p`, sha 16 ký tự đầu khớp). Đã thêm vào `kiem\de_xuat_xoa.tsv`.

### Việc đã làm trước dựng
- `kiem-vrm --help`: sửa `<tep.vrm|tep.glb>` thành `<tep.vrm>` kèm ghi chú chỉ kiểm `.vrm` (`crates\xuong-kiem-vrm\src\chay.rs:7`); `cargo test --offline -p xuong-kiem-vrm` qua hàng đợi: 0 lỗi.
- `HUONG_DAN.md` dòng 73 (nhắc `vang\xuat\gia.glb` và `nguoi_k8` không có trong gói) viết lại: nói rõ các tệp ở `vang\xuat\` thuộc cây nguồn, gói chỉ có `mau\gia.glb`; dòng 102 "file người thật" đổi thành "file nhân vật thật (dữ liệu riêng, không kèm gói)".
- Cổng/tự kiểm: `kiem\phu_zip_exe.py` (mới) đếm `Users\`, `Users/`, `single-person-v4`, tên người dùng, tên máy (ASCII + UTF-16LE) trong exe của zip; `kiem\phu_zip.py` chặn zip có exe còn dấu vết. `phat_hanh\goi_dau_vet.py` (mới) + `dong_goi.py` (cờ `--thu-muc-exe`, giữ `--bin`) ghi vào `GOI.json`: `thu_muc_exe`, `thong_tin_dung`, `dau_vet_trong_exe`, `tong_dau_vet`. Thêm 8 ca tự kiểm.

### Lệnh dựng
```
CARGO_ENCODED_RUSTFLAGS (ngăn bằng \x1f) = --remap-path-prefix=C:\Users\<tên>=/home/nguoi  --remap-path-prefix=D:\single-person-v4=/duan
  --remap-path-prefix=C:\Users\<tên>\.cargo=/cargo  --remap-path-prefix=C:\Users\<tên>\.rustup=/rustup
  --remap-path-prefix=D:\single-person-v4\xuong=/xuong  -Clink-arg=/PDBALTPATH:%_PDB%
CARGO_TARGET_DIR=D:\single-person-v4\xuong\target-phat-hanh
bash scratchpad\dung_phat_hanh.sh xuong-cli xuong-app xuong-xem xuong-kiem xuong-kiem-vrm
  = với từng crate, qua hàng đợi cargo_xh.sh:  cargo build --release --offline -p <crate>   (tuần tự, không --workspace, không clean)
```
`~/.cargo/config.toml` chỉ có `rustc-wrapper = "sccache"` (không có `rustflags`) nên không mất cờ nào; không sửa file nào của cargo. Dùng `CARGO_ENCODED_RUSTFLAGS` (chỉ tiến trình này) để đường dẫn Windows có dấu `\` không vỡ.
Thời gian dựng 10:55:30 → 11:08:29 = 12 phút 59 giây (cli 2m56, app 4m, xem 4m52, kiem 54s, kiem-vrm 19s; máy chung với miền khác). Cả 5 `rc=0`. `target-phat-hanh\` = 1630 MB (chưa gồm gì ngoài lần dựng này). `target\release\*.exe` không bị chạm.

### Sau khi dựng (quét ASCII + UTF-16LE, không phân biệt hoa thường)
| exe | sha256 mới | cỡ mới (B) | giờ dựng | `Users\` / `Users/` / `single-person-v4` / tên người dùng / tên máy: trước → sau |
|---|---|---|---|---|
| xuong.exe | `b9c7dfe32dffce54305862dfbc13aec30668090f0318c75becdf36ab90c56942` | 3.649.024 | 10:58:25 | 71 → **0** |
| xuong-app.exe | `977cb8f24cadea379b1401a789e4e21c46879e8d990b25f340b51b8ee3f16e43` | 11.342.848 | 11:02:23 | 434 → **0** |
| xuong-xem.exe | `376bca75f4e78f75f31ab9699c4cc67635c921bd9384012e0d7af0f9a071fc1a` | 9.541.120 | 11:07:16 | 437 → **0** |
| xuong-kiem.exe | `fdff6a8975b7dd9bd2724933560b775cf2a84f0d5e388cf5127e5b413fc733b3` | 1.201.664 | 11:08:09 | 52 → **0** |
| kiem-vrm.exe | `a8dcf8a6668ba3caad73743aa3c396775a08d501db8d460fbcb5125e58bab586` | 338.944 | 11:08:29 | 2 → **0** |

Cả 5 đều 0 ở cả năm mẫu; không còn nguồn sót nên không cần dựng lại phần nào. `/PDBALTPATH:%_PDB%` bỏ đường dẫn `.pdb` do bộ liên kết nhúng. Mã nguồn `xuong-mat*` mà exe dựng theo: tệp `src` + `Cargo.toml` mới nhất 2026-12-12 09:32:54 (`xuong-mat-vung\src\mi_tiep_ho.rs`); tính cả `tests\` thì 11:06:06 (`ham_that.rs`, miền Mặt sửa trong lúc dựng; tệp test không vào exe). Ghi trong `target-phat-hanh\release\THONG_TIN_DUNG.json` và `GOI.json`. Cả `xuong-mat*` biên dịch ngay lần đầu (không cần thử lại).

### Zip 0.1.3
`phat_hanh\xuong-0.1.3-win64.zip` 11.751.922 B (11,8 MB), 388 tệp, sha256 `072d021d6d8e0f1bd7501fb4a481a17cb4cc45f9dafdc47e6d4fbff6da449130`; gói `phat_hanh\ra\zip_0.1.3_remap2\`. Lệnh: `python phat_hanh\dong_goi.py --zip --gd-ban-cuoi --thu-sach --ver 0.1.3 --thu-muc-exe target-phat-hanh\release --ra phat_hanh\ra\zip_0.1.3_remap2`. Zip 0.1.1, 0.1.2 nguyên vẹn.
Lần đóng đầu (`ra\zip_0.1.3_remap`) bị cổng chặn đúng: `GOI.json` ghi tên remap `/home/nguoi` → khớp mẫu `/home/`. Sửa: `THONG_TIN_DUNG.json` ghi cờ dưới dạng `<tên trung tính 'nguoi'>`; zip lần 1 đổi tên thành `xuong-0.1.3-win64.zip.lan1_loi_home` (không xoá) và đóng lại. Cổng `XUAT-7.2` (`xuong-kiem cong --mien xuat --muc XUAT-7.2`) và `XUAT-7.3`: `dat`. `--tu-kiem`: `DO goi_tu_kiem_loi=0` (46 ca, thêm 8 ca về dấu vết trong exe).
Thư mục sạch (giải nén vào scratchpad, PATH chỉ System32): `--help` 5 exe rc 0 (71–466 ms); luồng `--kiem`/`--ra`/`--bien` rc 0; `plugin` rc 0; `xuat` glb/glb k8/vrm/web rc 0, xuất lại ra rc 2 (đúng); `kiem-vrm .vrm` 0 lỗi, `.glb` rc 1 `META_THIEU_VRM`, thiếu tệp rc 2. `kiem-vrm --help` nay ghi `<tep.vrm>`. Không mở cửa sổ GUI.

## SÁNG 2026-12-12

### Trạng thái từng mục
| Mục | Trạng thái | Ghi chú |
|---|---|---|
| XUAT-3.8 (vòng 6) | đạt | Thiếu `ghi_chu['xuong_phu']` khi có xương phụ = lỗi chặn có kiểu `LoiXuat::ThieuGhiXuongPhu` / `GhiXuongPhuHong`. **LƯU Ý MIỀN GD:** `xuong-app\src\ghep\xuat.rs:24-45` chưa truyền `ghi_chu`, nên người 174 xương xuất VRM sẽ báo lỗi tới khi GD sửa |
| Giấy phép bên thứ ba | 191/191 | bổ sung 10 crate ở `ngoai\giay_phep_bo_sung\` |
| XUAT-7.1 | đạt | |
| XUAT-7.3 | đạt | sửa `HUONG_DAN.md`: `kiem-vrm` chỉ dùng cho `.vrm`; GLB/web kiểm bằng glTF-Validator (`kiem\thu_gltf\chay.py`) |
| XUAT-7.2 | **đạt (kiểm độc lập vòng 4, 12-12), KÈM TỒN**: tiêu chuẩn nguyên văn "zip ≤ 60 MB; chạy ở máy sạch" đúng (11,7 MB; máy sạch tự chạy lại 5/5 exe, xuat glb/vrm/web, luồng `--ra` mới, kiem-vrm 0 lỗi, glTF-Validator 0 lỗi). **Tồn:** gói CHƯA có `xuong-xem` bản mới (chờ người dùng cho phép dựng lại); `xuong-kiem` nên dựng lại (bản cũ thiếu `stderr_cuoi`/`stdout_cuoi`); ~~`HUONG_DAN.md` trong gói viết cho cây nguồn~~ ĐÃ SỬA ở bản 0.1.2 (gốc gói có `HUONG_DAN_GOI.md` cho người dùng gói, bản nguồn đổi tên `HUONG_DAN_NGUON.md`); ~~đường dẫn máy lộ trong plugin~~ ĐÃ SỬA (bản sao trong gói dùng chỗ giữ chỗ `<...>`, nguồn không đổi; cổng quét mọi văn bản); ~~cảnh báo exe cũ chưa tính crate phụ thuộc~~ ĐÃ SỬA (`goi_ghi_chu_exe.py` đệ quy path-dependency). Chi tiết: `kiem\bien_ban\XUAT-7.2.toml` | 07:xx 12-12 (tác giả báo): ZIP THẬT `phat_hanh\xuong-0.1.1-win64.zip` 11,7 MB (11.716.698 B), 387 tệp, sha256 `6FB7F597…51DCAB`; thư mục gói `phat_hanh\ra\zip_082449\`. sha256 `xuong.exe` (`1e9e481a…24ec41`) và `xuong-app.exe` (`c8ab76ad…7e7bb0`) khớp `xem_gd.md`. Thử thư mục sạch (PATH chỉ System32): 5 exe `--help` rc 0 (43–256 ms); `xuat` glb/vrm/web rc 0 (~100 ms); `luong nguoi_khung --ra` rc 0; `kiem-vrm a.vrm` 0 lỗi 0 cảnh báo; bảng sha 385/385 khớp; giấy phép 191/191; không có `nguoi_k8`/`vang`. **`xuong-xem.exe` là bản CŨ (2026-12-10 14:03, cũ hơn mã nguồn crate 12-12 07:01) và `xuong-kiem.exe` (12-11 18:22) cũng cũ hơn mã nguồn**: gói ghi cảnh báo này trong `GOI.json` (`exe_chi_tiet`, `canh_bao_exe`, mới ở `goi_ghi_chu_exe.py`); CHƯA có `xuong-xem` bản mới. `--tu-kiem` `goi_tu_kiem_loi=0` |
| XUAT-7.2 bản 0.1.2 (12-12 10:47) | **đạt (kiểm độc lập vòng 5, 12-12, trên zip 0.1.2), KÈM TỒN**: zip 11,7 MB; máy sạch 21 lệnh của `HUONG_DAN_GOI.md` chạy thật đúng mã thoát; 0 đường dẫn máy/tên máy/`nguoi_k8` trong tệp không phải exe; cổng ĐẠT, `--tu-kiem` 38 ca. Tồn: exe nhúng đường dẫn build (`Users\` 71/437/434/52/2 lần), 4 exe cũ chờ dựng lại, GUI chưa thử ở máy sạch, cổng chọn zip theo giờ sửa; chi tiết `kiem\bien_ban\XUAT-7.2.toml` | ZIP MỚI `phat_hanh\xuong-0.1.2-win64.zip` 11.721.196 B (11,7 MB), 388 tệp, sha256 `94894aa8…b3575a`, gói `ra\zip_104700`; zip 0.1.1 giữ nguyên. sha256 5 exe TRÙNG bản 0.1.1 (không build lại). Sửa hai tồn: đường dẫn máy thay giữ chỗ trong bản sao (`goi_duong_dan.py`, nguồn plugin không đổi), quét 37 tệp văn bản của gói 0 trúng `[A-Za-z]:\Users`, `/home/`, `D:\single-person-v4`, 0 `nguoi_k8`; cổng `phu_zip.py` quét mọi toml/md/json/txt/html + sửa regex khớp nhầm `https:/`; `HUONG_DAN_GOI.md` 120 dòng, từng lệnh đã chạy thật ở bản giải nén (PATH chỉ System32); `cu_hon_ma_nguon` tính crate nội bộ: nay `xuong.exe` và `xuong-app.exe` đều ghi CŨ hơn `xuong-mat` (4 cảnh báo exe). `--tu-kiem` 38 ca, `goi_tu_kiem_loi=0`; cổng `san_pham_XUAT-7.2` DO 0. Còn: xuong-xem/xuong-kiem/xuong-cli/xuong-app đều cũ hơn mã nguồn, chờ người dùng cho phép dựng lại |
| XUAT-7.2 bản 0.1.3 (12-12 11:09) | **đạt (kiểm độc lập vòng 6, 12-12, trên zip 0.1.3), KÈM TỒN**: zip 11,75 MB (11.751.922 B, 388 tệp, sha256 `072d021d…da449130`); máy sạch (PATH chỉ System32) mọi lệnh không GUI đúng mã thoát, kiem-vrm 0 lỗi, glTF-Validator 0 lỗi trên 4 GLB; xuất bằng exe mới TRÙNG byte với exe cũ; riêng tư: tên người dùng/tên máy/`Users\`/`single-person-v4`/`/home/nguoi` = 0 trong cả 5 exe và mọi tệp (đếm ASCII + UTF-16LE), 0 đường dẫn ổ:\ trong exe, chỉ còn chuỗi trung tính `/cargo/registry/…`; `target\release\*.exe` không đổi (5/5 trùng bản sao lưu); cổng ĐẠT, `--tu-kiem` 46 ca; phá thử (exe cũ thay vào, tên UTF-16, tên máy) đều bị bắt; `.lan1_loi_home` không bị chọn nhầm. Tồn: GUI chưa thử ở máy sạch; phụ thuộc GD-8.1 (biên bản vòng 4 ghi đạt, 2026-12-12); exe mới chỉ ở `target-phat-hanh\release`; `HUONG_DAN_GOI.md:84,86` còn nói xuong-xem là bản cũ 10/12 (sai với exe mới, nên sửa rồi đóng 0.1.4); cổng lấy tên người/máy từ máy chạy cổng; chi tiết `kiem\bien_ban\XUAT-7.2.toml` | Không có lỗi chặn. Bản sao vòng 5 giữ trong biên bản (bảng `[vong5]`) |
| KIEM-3.1 | trượt / chờ | 9 ảnh ở `kiem\anh_moi\cho_duyet_062152\`; 3 ảnh mặt cười chờ MAT; chờ người dùng duyệt. Lưu ý ca `nguoi_nghi` thực ra gần trùng khung đầu đi bộ |
| KIEM-4.2 (vòng 3) | trượt | số theo miền: 335 cổng, 303 đạt, 32 trượt; 110 phút tường / 80 phút tổng cổng so với trần 15 phút; miền Mặt quá giờ 1800 s. `cong_tong.py` đã siết: `bo_qua` và trạng thái lạ luôn là không đạt; so tập ID cổng trong JSON với `kiem\cong\<miền>.toml` (thiếu/thừa/trùng thêm = không đạt); `giay` null không văng; trần 900 s tính theo thời gian TƯỜNG của cả lượt (vẫn in tổng giây cổng) |

### CỔNG TRƯỢT THẬT CẦN CHUYỂN MIỀN CHỦ
| Mục | Miền | Dòng lỗi |
|---|---|---|
| XEM-7.3 | XEM / máy | thiếu ffmpeg/ffprobe (`crates\xuong-ve\tests\quay.rs:122`) |
| TOC-2.7 | TOC | trượt 2 lần ở lượt trước; chạy lại một lần bằng exe mới thì ĐẠT (4,4 s) → trước đó là nhiễu tốc độ/máy bận hoặc đã được TOC sửa |
| TOC-3.8 | TOC | `crates\xuong-toc\tests\dau_cuoi.rs:57:9` panic: `White hair arraged to one side (with bones): 0.30641908333333356 ms/khung` — ngưỡng `ms < 0.3` (chỉ bản release), đo 0,3064 (5 lượt 0,3037–0,3151); trượt sát ngưỡng 2 %, máy đang bận; ca `gia_dau_cuoi` đạt |
| KIEM-3.2 | KIEM / XUAT-VRM (miền này) | TRƯỢT THẬT, lặp lại 4 lần: bài `vrm_ghi_nguoi_k8` trung vị 0,045 s (p90 0,0554) so mốc 0,0166 s × 1,2 = 0,0199 s (gấp 2,7); hai bài `glb` (0,0155 s) và `web` (0,0201 s) vẫn đạt trong cùng lượt nên không phải nhiễu máy. Chạy riêng `lay_do.py … nguoi_k8_vrm_ghi_ms` 3 lần: 45,8 / 45,8 / 48,9 ms. Không phải lỗi `cargo run` (không có tranh exe). Nghi: `BoXuatVrm::xuat` thêm việc từ ngày 12-12 (`kiem_xuong_phu`, `dat_xuong_phu` trong `ve_chu_t`) hoặc `xuong_da::cat_k::cat_k` (miền DA) chậm; CHƯA khoanh được vì bị chặn chạy `cargo test --release` để đo từng bước. Không nới ngưỡng. Việc tiếp: đo từng bước (cat_da_vrm / ve_chu_t / tach_glb+gan) ở bản release |
| LOI-3.3 | LOI | `sinh_*.py` rồi `fc /b` với bản vàng, thoát 1 |
| NGUON-6.1, NGUON-6.2 | NGUON | như trên |
| DONG-0.1 | DONG | như trên |

11 cổng còn lại trong 15 cổng nghi tranh máy chạy riêng đều đạt (KIEM-1.10, XEM-4.1, GD-2.3, 5.1, 6.1, 7.1–7.6). Lệnh cổng TOC thiếu `--offline` (`kiem\cong\toc.toml:109,165`). Đề xuất tách cổng nặng: `kiem\DE_XUAT_TACH_CONG.md`.

### KIEM-3.2 — phân tích tĩnh (chưa đo xác nhận)
Biên bản vòng 3: `kiem\bien_ban\KIEM-3.2.toml` (`ket_luan = "truot"`; vòng 2 giữ dạng chú thích; bản cũ sao ở scratchpad `kiem_v11\KIEM-3.2.toml.cu`). Chỉ ĐỌC code; không chạy cargo/đo/sửa; không đổi mốc, không nới ngưỡng. Nguyên nhân dưới đây là SUY LUẬN từ code + biên bản cũ, chưa được phép đo release từng bước.

**Phạm vi bài đo `vrm_ghi_nguoi_k8` (nay so với lúc ghi mốc)**
- Đo: `tests\tu_the_t_nguoi.rs:63-95` (`nguoi_that_ghi_vrm_doc_lai`), dòng `DO nguoi_k8_vrm_ghi_ms` = một lần `BoXuatVrm::xuat` (`bo_vrm.rs:44-75`) trên nguoi_k8 thật (36 030 đỉnh, 54 xương, 77 đỉnh có > 4 xương), tính trong tiến trình, không gồm khởi động cargo; mỗi lượt là một tiến trình mới (nguội: luồng, trang nhớ). Test chạy cả `nguoi_phu` nhưng chỉ lấy dòng của k8.
- Mốc 0,0166 s: `moc.json` / `xuat.toml` mtime 2026-12-11 18:53, lệnh `lay_do.py … nguoi_k8_vrm_ghi_ms` (cargo test --release, 5 lượt + 1 khởi động). Lúc đó `xuat` gồm: `ve_chu_t` (chữ T chỉ dời cứng, O(xương)) → `BoXuatGlb` với k người gọi (cắt `Da::cat_k` đơn giản của lõi) → `tach_glb` → `mo_rong_vrm` → `gan_mo_rong`. Hiệu mốc vrm − glb chỉ ~2,5 ms.
- Thêm SAU mốc (so mtime): `lib.rs` 12-11 19:34 (`pub mod cat_xuong`), `tests\tu_the_t_nguoi.rs` 19:38 dùng `cat_da_vrm`; `bo_vrm.rs` + `tu_the_t.rs` 12-12 02:19, `cat_xuong.rs` 02:21, `tu_the_t_phu.rs` 01:08. Bước thêm: (1) LUÔN cắt da còn 4 xương/đỉnh bằng `xuong_da::cat_k::cat_k` (`bo_vrm.rs:50-56`, `cat_xuong.rs:22-26`, XUAT-3.8 vòng 3) + `thong_ke_giua` (`cat_xuong.rs:29-58`) + clone `NhanVat` (`bo_vrm.rs:53`); (2) glb ghi k = 4 (`bo_vrm.rs:59`); (3) `kiem_xuong_phu` (`bo_vrm.rs:47`, `cat_xuong.rs:90-104`) và `dat_xuong_phu` (`tu_the_t.rs:160`, `tu_the_t_phu.rs:41-82`) — hai bước này (12-12) với nguoi_k8 là O(54 xương), `GhiPhu::doc_tu` trả rỗng, thoát ngay (`tu_the_t_phu.rs:44-51`) → ≈ 0, KHÔNG phải thủ phạm.
- Bằng chứng gián tiếp: biên bản XUAT-3.8 vòng 3 (12-11) đã tự đo "bước cắt làm ghi nguoi_phu từ ~16 ms lên ~300 ms; nguoi_k8 trung vị 38,6 ms" — khớp 45 ms hôm nay (+ máy bận). Mốc 16,6 ms có trước thay đổi đó. Vòng 2 ĐẠT là đúng lúc ấy; thay đổi sau làm mốc cũ.

**Giả thuyết xếp hạng**
1. **`xuong_da::cat_k` cho từng hàng > 4 xương (≈ 25–30 ms, chiếm gần hết phần chênh).** Gọi ở `cat_xuong.rs:23` → `cat_k.rs:97-145`; mỗi hàng chạy `mot_hang` (`cat_k.rs:148-171`): `q_mau` (`mau.rs:122-148`) = 256 mẫu × 7 điểm dò × m xương × `diem` (`mau.rs:99-119`) đi dọc chuỗi cha ~6–10 bậc, mỗi bậc gọi `hoat` băm splitmix (`mau.rs:78-80`) và `xoay` (4 lần băm + sin/cos + sqrt + quat, `mau.rs:83-94`) — TÍNH LẠI mọi lần dù kết quả chỉ phụ thuộc (mẫu, xương), không phụ thuộc điểm; ≈ 10,7k `diem`/hàng (m = 6) ≈ 86k `hoat` + 43k `xoay` ≈ 4–5 ms; rồi `qp::minimax` (`qp.rs:36-60`) 40 vòng, mỗi vòng gộp Q 256×m² + `giai_hang` duyệt Σ C(m, ≤4) = 56 tập (m = 6; 162 tập khi m = 8) mà MỖI tập cấp phát 6–8 `Vec` (`qp.rs:109-130`) + `sai` 256 lần (`qp.rs:20-24`) ≈ 1,5–2 ms; thêm ~1,8k `Vec` nhỏ/hàng ở `q_mau` (`mau.rs:127`). Tổng ≈ 6–7 ms CPU/hàng × 77 hàng ≈ 500 ms CPU; `chia_chay` (`song_song.rs`) chia khối liền nhau ~5 hàng/luồng (≤ 16 luồng) → tường ≈ 5 × 6 = ~30 ms. Cùng mô hình cho nguoi_phu: 827 × 6,5 / 16 ≈ 335 ms (đo 300) → mô hình khớp cả hai số đã đo.
   Đề xuất (miền DA, `xuong-da`, nếu giữ trùng bit với `nen_cat`): (a) bảng hoá `hoat`/`xoay`/`qf` theo (mẫu, xương) một lần mỗi lần gọi `cat_k` (256 × 54 mục), `diem` chỉ còn nhân quat → `q_mau` ÷4–6, kết quả bit-giống vì cùng phép tính; (b) `qp.rs`: danh sách tập con + chỉ số dựng một lần theo (m, k) dùng chung mọi hàng, KKT bằng mảng cố định ≤ 5×5 không cấp phát, Q gộp một vòng phẳng (giữ thứ tự cộng) → ÷3; (c) hàng trùng (cùng `xs`, `ws`) dùng chung kết quả (HashMap) — bit-giống; (d) cắt sớm vòng lặp khi `tot` không cải thiện N vòng — ĐỔI kết quả, chỉ khi DA chấp thuận và đo lại `nen_cat`/DA-1.7. Lưu ý: nếu `cat_k` giảm từ ~30 xuống ~8 ms thì tổng ≈ 23 ms, vẫn > 19,9 ms; muốn qua ngưỡng cần `cat_k` ≲ 4 ms (≈ ÷7) hoặc cộng thêm giả thuyết 2–3.
2. **Sao chép cả `NhanVat`/chuyển động trong chuỗi VRM (≈ 1–4 ms).** `bo_vrm.rs:53` clone TOÀN BỘ nhân vật (cả `da` cũ rồi vứt) chỉ để đổi `da`; `tu_the_t_luoi.rs:15` `nv.clone()` lần hai; `tu_the_t_cd.rs:31` `cd.clone()` mỗi chuyển động kể cả khi không xương nào đổi; `tu_the_t.rs:162` trả bản sao khi đã là chữ T; `tu_the_t.rs:155` `nhan_vat.kiem()` O(đỉnh). Ước 3–4 MB/lần (đỉnh 0,43 MB, pháp tuyến 0,43 MB, tam giác ~0,9 MB, da ~1,4 MB) → memcpy + trang nhớ mới ở tiến trình nguội. Đề xuất (xuong-vrm, file `bo_vrm.rs`, `tu_the_t.rs`, `tu_the_t_luoi.rs`, `tu_the_t_cd.rs`): `ve_chu_t` nhận thêm `da_moi: Option<Da>` hoặc trả `Cow`, dựng nhân vật ra đúng MỘT lần và bỏ clone da cũ; `doi_nghi` trả `Cow`/bỏ clone khi `doi_b` rỗng.
3. **Lặp các lượt quét `Da` 36 030 hàng (≈ 2–5 ms).** `cat_k_voi_dinh` mở đầu bằng `da.cat_k(0)` (`cat_k.rs:98`, sao chép + sắp từng hàng), rồi `cat_da::dong_goi` lại `kiem_da` + `da.cat_k(4)` + `phan_cat` (`cat_da.rs:52-60,63-79`) trên da ĐÃ ≤ 4 xương/hàng, cộng `thong_ke_giua` (`cat_xuong.rs:29`). Đề xuất: ở `dong_goi` bỏ qua `cat_k` khi mọi hàng ≤ k (kiểm O(hàng), không sao chép) — file `xuong-xuat\src\cat_da.rs` thuộc miền này; `cat_k.rs:98` thuộc DA.
4. **Lập lịch luồng + máy bận (độ nhiễu, p90 0,0554 > trung vị 0,045).** `chia_chay` chia khối liền nhau theo SỐ HÀNG, không theo chi phí (hàng m = 8 tốn gấp ~3 hàng m = 5; hàng > 4 xương dồn ở vai/nách); bể luồng khởi tạo lần đầu trong tiến trình (≤ 16 luồng) và tranh với cargo của miền khác. Đề xuất (DA): lấy việc động (bộ đếm nguyên tử, từng hàng) hoặc sắp hàng theo m giảm dần; bit-giống vì hàng độc lập. Giả thuyết này làm bài ổn định hơn chứ không giải thích được 30 ms.
5. (Loại trừ, ghi để khỏi đo lại) `kiem_xuong_phu`, `dat_xuong_phu`, parse JSON/TOML: không có xương phụ → bỏ qua ngay; không có so chuỗi tên trong vòng theo đỉnh; không có ma trận nghịch đảo theo xương ở đường k8 (`tu_the_t_phu.rs` chỉ chạy khi có xương phụ).

**Phép đo cần làm khi được phép** (chưa được phép — KHÔNG chạy): một test release riêng của `xuong-vrm` (thêm file test mới, không đổi mốc), nguoi_k8, máy rảnh, 1 khởi động + 5 lượt, in `DO` từng bước theo `Instant`: (i) `cat_da_vrm` (kèm số hàng > 4, Σ m, và chạy `cat_k` trên 1 luồng bằng cách ghim ái lực CPU để tách CPU-giây khỏi tường); (ii) clone nhân vật; (iii) `ve_chu_t`; (iv) `BoXuatGlb` k = 4; (v) `tach_glb` + `mo_rong_vrm` + `gan_mo_rong`; (vi) tổng. Kỳ vọng nếu suy luận đúng: (i) ≈ 28–32 ms, (ii)+(iii) ≈ 1–4 ms, (iv) ≈ 12–14 ms, (v) ≈ 1–2 ms. Sau khi sửa: chạy lại `xuong-kiem do kiem/do/xuat.toml` và `nen_cat` (DA-1.7) nếu đụng `cat_k`. Nếu điều phối chấp nhận chi phí của tính năng "VRM luôn 4 xương", lối khác là ghi mốc mới có lý do (cần cho phép; không làm ở đây).
**Trạng thái:** CHƯA sửa `xuong-vrm` (cũng chưa sửa `xuong-da`/`xuong-xuat`), không đổi mốc `moc.json`/`xuat.toml`, không nới ngưỡng. `cat_k` là code miền DA: nếu số đo xác nhận giả thuyết 1 thì báo DA kèm đề xuất (a)–(c).

### Câu chờ người dùng
- Đổi trần 15 phút của KIEM-4.2 (số đo thật 80 phút tổng cổng).
- Duyệt ảnh chuẩn (`kiem\anh_moi\cho_duyet_062152\`) và `kiem\de_xuat_xoa.tsv`.
- Meta/giấy phép VRM; giấy phép dữ liệu `nguoi_k8`.
- Cho phép build `xuong-xem` release.

### Việc còn lại
- Đóng zip thật khi điều phối báo (chưa đóng).
- DA-1.9 chờ điều phối gọi, không tự đo.

---

## ĐỢT QUA ĐÊM 2026-12-12 — ĐÃ GỌN (mỗi lúc 1 agent; code → kiểm độc lập → sửa gom → kiểm lại)

### Trạng thái
- Không agent nào đang chạy. Mục nào làm cũng đã có biên bản vòng mới.
- **XUAT-3.8 (v5) đạt** — thử bằng three-vrm 3.6.1 thật (Edge headless, cổng 8031). **XUAT-6.2 (v2) đạt** — glTF-Validator 2.0.0-dev.3.10.
- **XUAT-7.4 đạt.** XUAT-7.1, 7.2, 7.3, KIEM-3.1, KIEM-4.2 vẫn **truot** theo tiêu chí checklist vì chờ miền khác; phần khung của miền này đã kiểm đạt (2 vòng + vòng siết 2b).
- DA-1.9: CHƯA đo, chờ điều phối báo máy rảnh.

### CẦN MIỀN KHÁC / NGƯỜI DÙNG (để đóng 5 mục trượt)
| Mục | Chờ ai | Chờ cái gì |
|---|---|---|
| XUAT-7.1 | GD | `crates/xuong-cli/src/khung_rs.rs`, luồng `khung_rs.nguoi` (GD-9.2), rồi ghi `XAC_NHAN_GD: <ngày>` vào `xuong/VAI_TRO_CLI_CU.md` |
| XUAT-7.2 | GD | (đã có zip 0.1.2, xem dòng đầu mục SÁNG) exe giao diện bản cuối (GD-8.1), lệnh `xuong xuat` (GD-9.1/9.2); xong thì chạy `python phat_hanh\dong_goi.py --zip --gd-ban-cuoi …` (đường đạt đã thử: zip 10,3 MB, 5/5 exe chạy ở thư mục sạch ≤ 0,5 s) |
| XUAT-7.3 | GD ×4, TOC ×1, XEM ×1 | 6 chỗ `[CHỜ MIỀN …]` trong `xuong/HUONG_DAN.md` (dòng 9, 33, 54, 71, 91, 120) |
| KIEM-3.1 | XEM, MAT, người dùng | `xuong-xem.exe` release thiếu biến chụp tất định (`XUONG_XEM_GOC`, `_AN_BANG`, `_DT`, `_GIAY`); GLB mặt cười (MAT-7.4); người dùng duyệt 12 ảnh (`python kiem\chup_anh_chuan.py --duyet`) |
| KIEM-4.2 | TOC | cổng `TOC-99.1`; sau đó chạy `python kiem\cong_tong.py` đầy đủ lúc máy rảnh (chưa chạy; mới chạy `--khung`: 377 cổng, 334 biên bản, 11 miền, 0 lỗi) |
| Biểu cảm VRM người thật | MAT | file Antonia chưa có nút gạt biểu cảm → three-vrm ghi "khong_co" (`DO thu_vrm_khong_bieu_cam=2`), chưa kiểm được |
| VRM có xương phụ | DA / GD | **khi xuất thật phải truyền `ghi_chu["xuong_phu"]` vào gói xuất**; thiếu thì bộ ghi dời cứng xương phụ (có cảnh báo) và vai/khuỷu gãy bậc ~52 mm |

### Câu hỏi cần quyết (kèm đề nghị)
1. Gói phát hành có kèm nhân vật thật `nguoi_k8` không? Đề nghị: KHÔNG (mặc định chỉ kèm người giả 27 KB) cho tới khi rõ giấy phép dữ liệu; muốn kèm thì thêm cờ `--kem-mau`.
2. 8 crate (egui*, accesskit, profiling…) chỉ có khai báo giấy phép, không có văn bản trong mã nguồn tải về. Đề nghị: cho phép tải văn bản MIT/Apache-2.0 chuẩn từ kho chính thức của từng crate trước khi phát hành.
3. `kiem\de_xuat_xoa.tsv` (danh sách đề xuất dọn, kèm rủi ro từng dòng) chờ người dùng duyệt từng dòng. Chưa xoá gì; thư mục chạy khô còn nằm ở `phat_hanh\ra\` (5 thư mục, ~23 MB mỗi cái).

### Việc đã làm
- **Thử VRM trên trình duyệt** (`xuong/kiem/thu_vrm/`, chạy `python kiem\thu_vrm\chay.py`, ~18 s): nạp, meta, humanoid 15/15 (52 xương), tay ngang 2,7e-6° (ngưỡng 3°), chân 7,04°, cao 1,7468 m, kiểm lưới so xương (tỉ lệ cạnh, cạnh gập), biểu cảm, hoạt ảnh 0 NaN, ảnh PNG trong `ra\`. 0 lỗi/cảnh báo console. Người kiểm phá thử 15 file hỏng: đều bị bắt.
- **Lỗi thật do three-vrm lộ ra, ĐÃ SỬA:** `nguoi_phu` (174 xương) gãy bậc ở vai/khuỷu khi nghỉ chữ T — lệch 51,8 mm, vì xương phụ bị dời cứng theo tổ tiên. Sửa: `crates/xuong-vrm/src/tu_the_t_phu.rs` (mới, 82 dòng) đặt xương phụ theo đúng luật dẫn động của app (`xuong_phu::tinh_ghi`). Sau sửa: so với đáp án Python `bo_xuong` da đầy đủ lệch tối đa **1,06 mm** (cắt 4 xương: 2,25 mm); tỉ lệ cạnh nhỏ nhất 0,043 → 0,61; cạnh gập > 20°: 209 → 21. Test khoá `tests/tu_the_t_phu.rs`. XUAT-3.7 giữ nguyên (hoạt ảnh lệch 0,00051 mm).
- **glTF-Validator** (`xuong/ngoai/gltf-validator/`, NGUON.md có sha256; nhà phát hành không công bố checksum): 5 file (2 GLB, 3 VRM) 0 lỗi, 0 cảnh báo; chỉ `UNSUPPORTED_EXTENSION` cho `VRMC_*` (validator không kiểm phần VRM). Chạy `python kiem\thu_gltf\chay.py`.
- **Khung phát hành** `xuong/phat_hanh/` (không xoá, không ghi đè, không build): gom exe + tài liệu + giấy phép (cần 191 crate theo `cargo tree`, có file 181, chỉ khai báo 10, thiếu 0) + bảng sha256 + thử thư mục sạch. Đã build `target\release\kiem-vrm.exe`.
- **Hướng dẫn** `xuong/HUONG_DAN.md` (141 dòng, 5 việc, lệnh PowerShell); `VAI_TRO_CLI_CU.md`; `kiem/cong_tong.py`; `kiem/chup_anh_chuan.py`; `kiem/phu_zip.py`, `phu_san_pham.py`, `anh_png.py`.
- Cổng mới trong `kiem/cong/xuat.toml`: XUAT-3.8 `tu_the_t_phu`, `thu_vrm_so_loi`; XUAT-6.2 `gltf_validator`. Trong `kiem.toml`: KIEM-4.2 `khung_tong`.

### Tồn không chặn (thêm đợt này)
- `kiem/phu_zip.py:12` regex đường dẫn tuyệt đối khớp nhầm URL `https:/…`, chưa bắt `/home/…`.
- `kiem/thu_gltf/chay.py`: danh sách file cố định; chỉ đếm lỗi, cảnh báo không chặn; bản web nhẹ chưa kiểm (không có file trên đĩa).
- `tests/tu_the_t_phu.rs` thước (c) tự so cùng một hàm; nên thêm đáp án Python nhỏ (dung sai ~2 mm). Ngưỡng (a) 15/8 mm do tác giả đặt (số đo × 1,5) — cần điều phối duyệt.
- Đáp án `vang/xuat/nguoi_phu.npz` không mang ghi luật xương phụ (test tự dựng lại từ k8).
- Cảnh báo xương phụ nhận diện theo tên (`_xoan`, `_sua`, `_khop`).
- Chưa kiểm: vrm-validator, UniVRM, Unity, Unreal; thời gian ghi `nguoi_phu` sau khi thêm bước xương phụ.

---

# (Bản 2026-12-11, giữ làm lịch sử)

## Trạng thái ngắn
- Đợt này ĐÃ GỌN: code → test → kiểm → sửa gom → test lại → kiểm lại đều xong. Không agent nào đang chạy, không mục nào "viết xong chưa kiểm".
- Mọi mục đã làm của miền đều có biên bản **đạt**, trừ **DA-1.9** (giữ "truot", chờ giờ máy rảnh để đo — điều phối sẽ báo).
- Test 7 crate của miền: 0 đỏ. Cổng `xuat`: 78 cổng, 74 đạt, 4 trượt đúng ý đồ (XUAT-7.1–7.4 chưa làm). Cổng `kiem`: 18 cổng, 16 đạt; đỏ còn KIEM-4.2 (thiếu cổng `TOC-99.1` của miền Tóc) và KIEM-3.1 (chưa có ảnh chuẩn).
- Chưa làm (đợt sau, chờ miền khác / người dùng): XUAT-7.1–7.4, KIEM-4.2, KIEM-3.1.

## CÂU HỎI CÒN MỞ (không chặn)
1. Meta/giấy phép VRM mặc định (đang để `CHO_NGUOI_DUNG`). Đề nghị: người dùng điền tên tác giả + chọn giấy phép một lần, lưu vào cấu hình.
2. Có Unity/Unreal để thử bảng tên xương và hướng dẫn không? Đề nghị: nếu không có thì giữ ghi chú "chưa kiểm trên động cơ".
3. Có được tải glTF-Validator / three-vrm để kiểm VRM bằng công cụ ngoài không? Đề nghị: cho phép three-vrm (chạy trong viewer sẵn có), vì file VRM lưu lưới ở tư thế A còn nút nghỉ ở chữ T — hợp lệ theo glTF nhưng chưa thử trên trình đọc thật; Blender hiển thị bind ở A.
4. KIEM-3.1 cần người dùng duyệt 12 ảnh chuẩn lần đầu (khi `xuong-xem` release được build lại).
5. Dọn nháp/bản cũ (chưa xoá gì): `xuong/vang/xuat/_cu_2026-12-10/`, `xuong/vang/da/do_soi_da_goc*.json` bản cũ, thư mục nháp scratchpad.
6. DA-1.9: chờ điều phối báo khung giờ máy rảnh (đo 5 lần, p90 ≤ 4 ms; số gần nhất dưới tải: 4,015 / 3,965 / 3,940 ms).

## Quyết định đã thực hiện (2026-12-11)
- **VRM 4 xương/đỉnh:** `BoXuatVrm` luôn cắt còn 4 bằng `xuong_da::cat_k` (khớp lại trọng số, Σw = 1), một bộ JOINTS_0/WEIGHTS_0, in cảnh báo số đỉnh cắt + phần trọng số bỏ. Số lệch thật với cách cắt này: 17 tư thế tĩnh k=4 tới **2,59 mm** (không phải 6,67 mm — số đó là cắt thường không khớp lại); đi bộ 0,63 mm (54 xương) / 1,39 mm (174 xương). GLB thường k=6 là mặc định.
- **DA-0.3b:** bảng gốc mới `xuong/vang/da/do_da_goc_2026-12-11.json` (1101 ô), cổng đạt; so bảng cũ = "khong_dat có chủ ý" (mã 12), bảng cũ giữ ở `do_soi_da_goc.json` + bản chép `_cu_2026-12-11`.
- **KIEM-2.2:** sinh lại `nguoi_k8`, `nguoi_phu` (bản cũ ở `xuong/vang/xuat/_cu_2026-12-10/`, sha256 khớp); 11/11 ca nay tái lập trùng bit với Python hiện tại; XUAT-2.8/2.10/2.11 chấm lại đạt.
- **Tư thế T:** bộ ghi duỗi từng đoạn tay (đo 0,0000°), bộ kiểm chấm 5°/15°. Cách làm: không nướng lại lưới, giữ IBM cũ, chỉ đổi tư thế nghỉ của nút → lưới hoạt ảnh trùng (0,0005 mm).

## Bảng kết quả kiểm độc lập (biên bản ở `xuong/kiem/bien_ban/<ID>.toml`)
| ID | Kết luận | Số đo chính |
|---|---|---|
| XUAT-1.5 (v2) | đạt | count khổng lồ → Err ngay, 0 MB |
| XUAT-2.2, 2.4, 2.6, 2.7, 2.9 | đạt | TRS ≤ 1,3e-7; chỉ số da sai 0/288 240; pháp tuyến 6,3e-16; nút gạt thưa lệch 0; ảnh sai 0 byte |
| XUAT-2.8, 2.10, 2.11 (v2) | đạt | xoay 6,4e-8; khứ hồi ≤ 0,0022 mm (ngưỡng 0,01/0,05); ghi 13,9 ms (ngưỡng 300); Python đọc bản Dac lệch 0,00048 mm |
| XUAT-3.2 – 3.6 | đạt | humanBones lệch 0; meta 54 tổ hợp, 18 preset + 52 ARKit, lò xo, lookAt: bộ kiểm 0 lỗi |
| XUAT-3.7 (v2) | đạt | tay 43,3° → 0,0000°; lưới hoạt ảnh lệch 0,0005 mm (v1: 13,1 mm) |
| XUAT-3.8 (v3) | đạt | người thật: bộ kiểm 0 lỗi; không có JOINTS_1; Σw lệch 4,5e-8; ghi 38,6 ms (ca phụ ~305 ms) |
| XUAT-4.6 | đạt | 7/7 mẫu; người thật 15–21 ms |
| XUAT-5.2, 5.3, 5.5 | đạt | nướng 1,19e-7 m; K=8 cắt 0; 2,65 MB; 19,9 ms; viewer 0 lỗi console |
| XUAT-5.4 (v2) | đạt | lệch lưới sau rút khoá 0,27–0,41 mm trên 8 ca (ngưỡng 0,5; v1: 2,30 mm) |
| XUAT-6.1, 6.2 | đạt | 84 dòng; Blender 5.3: cao lệch 4,7e-5 mm, 54 xương |
| XUAT-8.1, 8.2 (v2) | đạt | 848 000 lượt đọc file hỏng: 0 panic (v1: 407); accessor không view đọc được |
| KIEM-1.4, 1.6, 1.10, 5.1 | đạt | 157 ca / 88 ca cũ; chụp 2 lần lệch 0; 274 biên bản đọc được |
| KIEM-2.2 (v2) | đạt | 11/11 ca trùng bit với Python hiện tại; 8,6 s |
| KIEM-3.2 (v2) | đạt | mốc trên người thật: glb 13,9 ms, vrm 16,6 ms, web 19,1 ms |
| KIEM-4.1 (v2) | đạt | 59/59 ID có cổng; cổng xuất chạy 137 s (ngưỡng 10 phút); phá thử đều báo trượt |
| DA-0.3 (v2), DA-0.3b (v2) | đạt | tái lập 19 npz trùng bit; bảng mới 1101/1101 ô; phá thử ra đúng mã 2/4/8/16 |
| **DA-1.9 (v2)** | **trượt** | p90 4,015 / 3,965 / 3,940 ms dưới tải; chờ đo lúc máy rảnh |

Đạt từ 12-10 (không đổi): KIEM-1.2, 1.5, 1.7, 1.8, 1.9; XUAT-1.1–1.4, 2.1, 2.3, 2.5, 2.12, 2.13, 3.1, 4.1–4.5, 5.1.

## Chưa kiểm được (không phải lỗi code)
- glTF-Validator, vrm-validator, three-vrm, UniVRM, Unity, Unreal, ffmpeg: chưa được phép tải / không có.
- Bảng biểu cảm thật (MAT-7.4), người có xương mặt thật, ảnh da 2048 thật: chưa có dữ liệu.

## Thông báo cho miền khác
- **XEM + VẢI:** `xuong_glb::doc_bo(byte) -> BoDoc { manh: Vec<ManhDoc>, vat_lieu, anh, khung, canh_bao }`, `doc_manh`, `doc_bo_tep`. Tên mảnh = tên nút nếu đã có `|`, ngược lại `"<nút>|<vật liệu>"`. `doc()` đổi hành vi: primitive không material → vật liệu `mac_dinh`; UV sai → Err; chỉ số/đường dẫn hoạt ảnh hỏng → Err (không panic); có ngân sách tổng đỉnh 2^26 và trần 2e7 ô hoạt ảnh cả file. Hai file tóc đã đọc được. Trait `DocGlb` cho VẢI: chưa làm.
- **LÕI:** cổng có `ten` (khoá (id, ten)) và `env = { K = "v" }` (`{goc}` = `xuong/`); lệnh `xuong-kiem bien-ban [--gon]`, `doi-chieu [--chi-cong]`. Cổng `DO` chỉ nhận dòng `DO ten=<số>` sạch; lệnh thoát ≠ 0 tính LỖI CHẠY.
- **DA:** `02_da.md` mục 7 còn ghi k=8; `da.md` chưa ghi DA-0.3b và bảng gốc mới. `cat_k` chậm ở ca nhiều hàng > 4 xương (ghi VRM ca phụ 16 → ~300 ms).
- **TÓC:** `kiem/bien_ban/TOC-3.2.toml` dòng 26 có tên khoá chứa dấu → TOML hỏng; thiếu cổng `TOC-99.1`. **ĐỘNG:** `DONG-3.1.toml` khoá `vong_2` khai 2 lần.
- **XEM:** `target/release/xuong-xem.exe` (12-10) thiếu biến chụp tất định; cần build lại. `06_xem_giao_dien.md:97-98` còn kiểu `SoAnh` cũ.

## Tồn không chặn (gom đợt sau)
- `xuong-glb`: `cay_nut` O(nút × độ sâu) (chuỗi 60 000 nút đọc 9 s); số bộ JOINTS_k và morph target dùng chung accessor thưa chưa tính vào ngân sách; `kieu.rs` 202 dòng.
- `xuong-xuat`: mỗi kênh hoạt ảnh cần trục thời gian riêng (hiện rút khoá không giảm số khoá ghi ra: tỉ lệ 1,0); `tan_xa`/`loai` vật liệu chưa ghi; `tests/bo_glb.rs` 259, `kieu_vrm.rs` 223 dòng.
- `xuong-vrm`: cổng `luoi_t` của 3.7 gần như hiển nhiên với cách làm mới; nên đổi thành đo lưới hiển thị ở nghỉ.
- `xuong-xuat-web`: K=4 trên người thật và cỡ ≤ 15 MB có ảnh 2048 chưa có cổng; `tests/rut_khoa.rs` 239 dòng.
- `xuong-kiem-vrm`: `qt_gltf.rs` 275, `qt_humanoid.rs` 247 dòng.
- `xuong-kiem` / cổng: KIEM-2.2 chỉ đo thời gian sinh, nên so cả mảng với đáp án đang có; mốc hiệu năng 14–19 ms × 1,2 dễ nhiễu (nên đặt sàn tuyệt đối); cổng XUAT-7.x/KIEM-4.2 mới kiểm tồn tại/cỡ; `tep_nguon` thiếu `sha256=` bị bỏ qua im lặng.
- `xuong-da/be_luong.rs`: 23 luồng quay chờ 200 µs sau mỗi việc; `unsafe` đã đọc kỹ, chưa chạy miri/loom.
- Một agent test đã xoá 1 file cờ rỗng của chính nó trong thư mục nháp (trái luật cấm xoá; không phải file dự án).

## File do miền sửa ngoài 7 crate của mình (theo lệnh điều phối)
`xuong/vang_py/{sinh_da_do.py, so_da_goc.py, sinh_bang_goc_moi.py, _sinh_xuat_khoa.py, kiem_da_0_3/thu_thieu_tu_the.py}`; `xuong/kiem/cong/da.toml` (mục DA-0.3, DA-0.3b); `xuong-da/src/{song_song.rs, be_luong.rs, lib.rs}`, `xuong-da/tests/song_song.rs`; `xuong/vang/da/do_da_goc_2026-12-11.json` (mới); `xuong/vang/xuat/nguoi_k8.*`, `nguoi_phu.*`, `KHOA.md` (sinh lại).
File mới của miền ngoài crate: `xuong/kiem/cong/{xuat,kiem}.toml`, `xuong/kiem/do/{xuat.toml, moc.json, lay_do.py}`, `xuong/kiem/{phu_cong.py, doc_dac_py.py, QUY_TRINH.md, blender_nhap.py, bien_ban/_mau.toml}`, `xuong/HUONG_DAN_XUAT.md`, `xuong/vang_py/sinh_xuat_vrm.py`.
