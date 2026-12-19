# Tổng hợp "code bỏ được" — để người dùng duyệt (2026-12-14)

Nguyên tắc người dùng nêu: "code phức tạp thắng code bug. code đơn giản thắng code phức tạp. Không code thắng code đơn giản."

**Chỉ là danh sách. Chưa xoá, chưa sửa, chưa chạy cargo.** Gộp từ 7 báo cáo `bo_duoc_<miền>_2026-12-14.md` (da, dong, loi, mat, toc_vai, xem, xuat_kiem), có kiểm chéo lại bằng grep.

Cách đọc nhanh:
- "Dòng" là số dòng code. Dòng trong tệp sao lưu (không biên dịch) nằm ngoài tổng 248 nghìn dòng `.rs`, nên chỉ ghi để biết.
- Rủi ro **thấp** = code chết, không ai gọi, bản sao lưu lẫn trong crates. **Vừa** = test không cổng nào gọi, bản lặp, hàm chỉ test dùng, cờ tắt mặc định. **Cao** = cả crate, đổi giao diện công khai, cần người quyết.
- Mọi số "bỏ được" là các miền tự ước lượng bằng đếm tên, không phải kết quả trình biên dịch. Phải chạy cổng sau khi bỏ (xem mục 2).

## 1. Bảng tổng theo miền

Tổng dự án: 248 147 dòng `.rs` (đếm lại hôm nay, không tính `target`).

| Miền | Dòng hiện tại | Thấp | Vừa | Cao | Cộng | % của miền |
|---|---|---|---|---|---|---|
| Da (xuong-da, do-da, hinh-sua) | 39 178 | 1 060 (tệp không biên dịch, ngoài tổng) | 2 536 | 6 251 | 9 847 | 25,1% |
| Dong (6 crate dong) | 32 628 | 7 | 2 163 | 4 059 | 6 229 | 19,1% |
| Lõi–nguồn (kieu, nguon, vang, npz, loi + vang_py) | 17 463 | 33 | 196 | 0 | 229 | 1,3% |
| Mặt (8 crate mat) | 38 057 | 630 | 443 | 0 | 1 073 | 2,8% |
| Tóc–vải (vai, toc, pbd, va-cham, phu) | 46 097 (tôi đếm; báo cáo không nêu) | 219 | 2 799 | 6 081 | 9 099 | 19,7% |
| Xem–giao diện (ve, bang, app, anh, xem) | 48 762 | 6 | 300 | 7 784 | 8 090 | 16,6% |
| Xuất–kiểm (7 crate) | 23 531 | 91 | 1 442 | 0 | 1 533 | 6,5% |
| **Tổng** | 245 716 (miền) / 248 147 (toàn dự án) | **2 046** (0,8%) | **9 879** (4,0%) | **24 175** (9,7%) | **36 100** (14,5%) | |

Cách gộp, để người duyệt biết số đã chỉnh:
- Da "vừa" = nhóm 2 của báo cáo (2 536). Da "cao" = cả crate xuong-hinh-sua (6 251).
- Dong "vừa" = hàm chỉ test gọi ~200 + bản sao lưu dong01 302 + bản lặp ~140 + 14 example `cd_*` 1 521. Dong "cao" = cả crate xuong-dong-tron (4 059): báo cáo dong chỉ ghi số dòng, tôi đưa vào vì bạn hỏi về crate mồ côi (xem mục 3, crate này CÓ cổng gọi).
- Tóc–vải "vừa" = cờ tắt mặc định ~930 + hàm chỉ test gọi ~1 845 + `tam_chan_doan.rs` 24. "Cao" = phần còn lại của 6 105 dòng test không cổng (6 081): nhiều file là chẩn đoán có chủ ý, chỉ 24 dòng được ghi rõ là nháp.
- Xem "cao" = cả crate xuong-xem (7 784); đã gồm 619 dòng trùng `xuong-ve` và 608 dòng `bang/`, không cộng thêm. "Vừa" = 212 + 88 (`so_cu.rs`, có điều kiện).
- Xuất–kiểm "thấp" = 91 (A+B). "Vừa" = test không cổng (861) + test trong `src` không cổng (581).
- Lõi "thấp" = 33 (chắc). "Vừa" = 196 (cần hỏi, trong đó `kiem_chot.py` 145).

Nếu chỉ duyệt thấp + vừa: 11 925 dòng (4,8% dự án). Nếu duyệt cả cao: ~14,5%.

## 2. Các nhóm để duyệt (từ an toàn nhất)

Cổng = các lệnh trong `kiem/cong/*.toml`. "Xanh" = cổng đã xanh trước khi bỏ vẫn phải xanh.

### Nhóm A — tệp sao lưu `.truoc_*` không biên dịch (thấp)
- Nội dung: 6 tệp sao lưu trước đợt DA-1.9 / dọn test, cargo bỏ qua vì đuôi không phải `.rs`: `xuong-da/src/{be_luong,phap,song_song}.rs.truoc_da19_2026-12-12`, `xuong-da/tests/song_song.rs.truoc_da19_2026-12-12`, `xuong-do-da/tests/kiem_lat_mot_o.rs.truoc_don_2026-12-12.txt`, `kiem_nam_tay.rs.truoc_don_2026-12-12.txt`. Thêm tài liệu `SO_SANH_DA.md.truoc_da19_2026-12-12` (151 dòng).
- Số liệu: 1 060 dòng, 6 tệp (+1 tài liệu). Không làm đổi tổng `.rs`.
- Bằng chứng: miền Da (đọc, tên không có `mod`). Tôi kiểm lại: cả 6 tệp có tồn tại.
- Rủi ro: thấp nhất; chỉ mất bản cũ để tra. Nên chuyển sang `_cho_xoa` thay vì xoá hẳn.
- Kiểm sau: không cần biên dịch lại; chạy `cargo check -p xuong-da -p xuong-do-da` là đủ.
- Hoãn riêng (chưa tính vào A): 2 tệp `*.truoc_dong01_2026-12-14` của xuong-dong-tac (302 dòng). Mới tạo hôm nay, giữ đến khi bước `dong01` kiểm xong.

### Nhóm B — file mồ côi của xuong-mat-vung (thấp)
- Nội dung: 5 file không có `mod` nào, đã ghi "ngừng dùng 2026-12-11": `ham_luoi_lui.rs` 90, `moi_cai.rs` 202, `moi_cai_sua.rs` 125, `moi_ep.rs` 135, `moi_ep_cot.rs` 78. Bỏ theo cặp (cai + cai_sua; ep + ep_cot) vì chúng `use` nhau.
- Số liệu: 630 dòng, 5 file. (Cần hỏi thêm: `moi_tach.rs` 77 dòng, biên bản MAT-5.6 ghi "hỏi người dùng rồi mới xoá" — thuộc nhóm E.)
- Bằng chứng: miền Mặt quét `mod`/`#[path]`; tôi grep lại, chỉ còn chú thích (`lib.rs:9`, `moi.rs:5,122`, `go_cai_khep.rs:5,20`) và `use` giữa chính các file mồ côi. `ham_luoi_lui` không còn xuất hiện trong code nơi nào.
- Rủi ro: thấp. Bỏ không ảnh hưởng build. Chú thích nhắc tên các file này nên sửa nếu muốn sạch (tuỳ chọn).
- Kiểm sau: cổng `mat.toml` (các cổng `xuong-mat-vung`) xanh; `cargo check -p xuong-mat-vung`.

### Nhóm C — hàm/hằng không ai gọi (thấp)
- Nội dung và số dòng (ước lượng):
  - xuong-vai: `khau_vo.rs` cả file 62 (+ dòng `#[path]` ở `vai_rong.rs:13-14`), `them_cau_phong` 26, `bam_vo_than` 52, `nang_mat` 35, `theo_hinh` 3 = 178.
  - xuong-va-cham `tim_gan` 32; xuong-toc `va_cham_the_gioi` 3; xuong-pbd `neo_tu_kc` 6.
  - xuong-dong `lay_ten` 7; xuong-nguon `huong_nguoc_d`, `huong_nguoc` 6.
  - xuong-glb tests `xoay_z` 3; xuong-app `CO_ANH_NHO` 2.
- Số liệu: ~237 dòng, ~12 mục (1 file).
- Bằng chứng: các miền đếm tên toàn `crates/` (+ `kiem/cong`). Tôi grep lại từng tên (mục 3): đều chỉ còn dòng định nghĩa (khau_vo còn thêm khai báo mod và chú thích).
- Rủi ro: thấp, nhưng nhiều hàm là `pub` của thư viện nên bỏ là đổi giao diện công khai nhỏ. Chưa có xác nhận bằng trình biên dịch.
- Kiểm sau: `cargo check --all-targets` cho 7 crate trên, rồi cổng `vai.toml`, `toc.toml`, `dong.toml`, `loi.toml`, `xem.toml` (nhóm vai/ve) xanh.
- Không đưa vào C: `gizmo_keo::huy` (4 dòng) — doc ghi "Huỷ kéo (Esc)", có thể là chỗ cần nối chứ không nên bỏ.

### Nhóm D — bản lặp nhỏ (thấp đến vừa)
- Nội dung: hàm/mảng chép y hệt, gộp về một chỗ (không phải xoá thuần): `goc_du_an` ×4 và `phang`/`dvec3` của xuong-nguon (24); các hàm test lặp của xuong-dong (`doi_xung`, `yaw`, `ba_diem`... ~140); các khối lặp của xuong-xuat/kiem-vrm (88).
- Số liệu: ~250 dòng, ~15 mục.
- Bằng chứng: các miền so thân hàm chuẩn hoá; lõi và dong có diff tay. Chưa kiểm chéo lại bằng grep ở đây.
- Rủi ro: thấp với helper test; vừa với `q_tu_mt` (src của hai crate khác nhau) và khối `ThongKeXuat` giữa xuong-xuat-web và xuong-xuat (đụng giao diện giữa crate; đề xuất BỎ khỏi nhóm).
- Kiểm sau: cổng của crate bị sửa xanh. Nhóm này ít lợi (vài chục dòng), có thể để cuối hoặc bỏ qua.

### Nhóm E — test cũ đã được bản mới thay, file đã tắt (vừa)
- Nội dung: `xuong-mat-vung/tests/_kiem20_tam.rs` 289 (đã tắt bằng `#![cfg(any())]`, tự ghi "chờ người dùng cho phép xoá"; 2 hàm trùng `ham_that.rs`); `moi_tach.rs` 77; da: `kiem_da_1_7_v2.rs` 112, `kiem_da_3_15_v2.rs` 125 (đã có bản v3), hai hàm luật A `#[ignore]` trong `kiem_lat_mot_o.rs` ~107.
- Số liệu: ~710 dòng, 5 tệp + 2 hàm.
- Bằng chứng: miền Mặt/Da; tôi grep `kiem_da_1_7_v2`, `kiem_da_3_15_v2` trong `kiem/cong/*.toml` → không cổng nào gọi. `_kiem20_tam` không tệp nào nhắc.
- Rủi ro: vừa. Hai hàm luật A còn helper `lat_cu`, `dat_voi` có thể được hàm khác dùng; phải kiểm trước.
- Kiểm sau: `cargo test -p xuong-mat-vung`, `cargo check --tests -p xuong-da -p xuong-do-da`; cổng `da.toml` liên quan xanh.

### Nhóm F — hồ sơ chẩn đoán và bộ "oracle" so bit (vừa)
- Nội dung (xuong-da, xuong-do-da, mô tả: chạy chẩn đoán đã dừng): `ngoi_xom_cd` 266, `goc_ngon_cd` 264, `nguong_kha_thi` 150, nhóm `nguong_*` 293 (giữ `moc_tham_chieu.rs`), bộ oracle `cat_k_trung_bit` + `cu/` 817, `chung_lbs/cu.rs` + `da_cu.rs` 357; kèm 14 example `cd_*` của xuong-dong-tac 1 521. Hai tệp `kiem_da_2_9_nen`/`doc_lap` (45) KHÔNG có `#[ignore]` nên đang chạy thường.
- Số liệu: da 2 147 + dong 1 521 = ~3 670 dòng.
- Bằng chứng: miền Da/Dong. Tôi grep `kiem/cong/da.toml` với các tên `ngoi_xom_cd`, `goc_ngon_cd`, `cat_k_trung_bit`, `kiem_cat_k_bit`, `nguong_*` → không có; cổng chạy từng `--test` có tên nên các tệp này không nằm trong cổng nào (xem nhóm I).
- Rủi ro: vừa. Một số là hồ sơ bằng chứng (đề xuất bị loại, "DE_XUAT_20", "DE_XUAT_GOC") nằm ở xuong-phu. Bộ oracle còn cần khi gỡ `xuong-xem` (bản chép thuật toán xem cũ). `chung_lbs/cu.rs` còn được `kiem_da_1_9_v3.rs` dùng — giữ.
- Kiểm sau: `cargo test -p xuong-da -p xuong-do-da --no-run`; cổng `da.toml` xanh.

### Nhóm G — hàm chỉ test gọi (vừa)
- Nội dung: dong ~200 (29 mục), lõi ~51 (`ma_tran_d`, `quat_d`, cụm `*_nguoc`, `nap_vang`...), tóc–vải ~1 845 (vai 72 mục ~957, toc ~221, pbd ~135, va-cham ~50, phu ~482), mat B1–B6 77 (hàm/hằng pub như `dung_mac_dinh` 46).
- Số liệu: ~2 170 dòng (mất cả test đi kèm).
- Bằng chứng: đếm tên; "chỉ test gọi" nên bỏ phải bỏ cả test.
- Rủi ro: vừa. Nhiều hàm tên `thu_*` là công cụ thí nghiệm; `ra_nghi_gia` có 16 chỗ re-export. Tên chung (`so`, `u`, `moi`) bị dương tính giả.
- Kiểm sau: cổng toàn miền xanh, và số test của từng cổng giảm đúng như kỳ vọng.

### Nhóm H — cờ thử nghiệm tắt mặc định của xuong-vai (vừa)
- Nội dung: `om_gioi_han.rs` 186, `vua_dang_tt.rs` 206 (+~12 dòng ở `vua_dang.rs`), `bam_poisson.rs` 196, `khung_dinh_proxy.rs` 149 (+6), `day_dep_tron.rs` 73, phần hàm của `chon_om.rs` ~28, `day_tron` ~45.
- Số liệu: ~930 dòng.
- Bằng chứng: miền tóc–vải; cờ mặc định `false`, không test nào bật (trừ vài test ngoài cổng).
- Rủi ro: vừa. Các cờ đều ghi lý do đo đạc; bỏ là mất khả năng bật lại để đo. Phải đọc `doi_mac_dinh.md`/`SO_SANH_*` trước.
- Kiểm sau: cổng `vai.toml` xanh.

### Nhóm I — test không nằm trong cổng nào (vừa đến cao)
- Nội dung:
  - xuong-vai 29 file (4 171 dòng, 43 `#[ignore]`), xuong-phu 18 file (1 820), xuong-pbd 2 file (114). `mat_na_px.rs` không có `#[test]` nào.
  - xuất–kiểm: 9 file (861) gồm `doc_quan_ao`, `cat_da_do`, `cat_xuong`, `chan_xuong_phu`, `ghi_tep_vrm`, `rut_nguoi_that`, `tac_gia_khung_rs`, `tac_gia_xuat` + helper `tac_gia_chung`.
  - Giữ lại mà đưa vào cổng, đừng xoá: 47 test trong `src` của xuong-cli, xuong-kiem (581 dòng), cổng không chạy `--lib`.
- Số liệu: ~6 105 + 861 = 6 966 dòng (không tính 581 test `src`).
- Bằng chứng: miền toc_vai/xuat đối chiếu từng tệp với `--test <tên>` trong `kiem/cong/*.toml`. Tôi kiểm chéo: `kiem_da_1_7_v2`, `kiem_da_3_15_v2`, `doc_quan_ao`, `cat_da_do` đều không có trong cổng; `tam_chan_doan` chỉ có dòng ghi chú "không đưa vào cổng" ở `vai.toml:6`.
- Rủi ro: vừa đến cao. Chỉ `tam_chan_doan.rs` (24 dòng) được cổng ghi là nháp; nhiều tệp khác là chẩn đoán có chủ ý (không phải rác). Lựa chọn thay thế: đưa vào cổng thay vì xoá.
- Kiểm sau: cổng của crate xanh; kiểm số tệp test còn lại bằng `cargo test --no-run`.

### Nhóm J — các crate "không ai dùng" (cao, cần người quyết) — xem rõ mục 3

| Crate | Dòng | Ai phụ thuộc (Cargo.toml) | Cổng gọi |
|---|---|---|---|
| xuong-hinh-sua | 6 251 (gồm nhóm `ke` 494, cờ tắt) | Không crate nào; chỉ chính nó | **CÓ**: 3 cổng trong `da.toml` (dòng 296–310), một cổng đã TRƯỢT |
| xuong-dong-tron | 4 059 | Không crate nào | **CÓ**: 7 dòng cổng trong `dong.toml` (từ dòng 180) |
| xuong-xem (crate cũ) | 7 718–7 784 | `xuong-ve` dev-dep (`xuong-ve/Cargo.toml:26`) | **CÓ**: 7 cổng (`xem.toml`, `gd.toml`) |
| xuong-mat-nep | 987 | Không crate nào | **CÓ**: 3 cổng `mat.toml` |
| xuong-mat-song | 2 111 | Không crate nào | **CÓ**: 5 cổng `mat.toml` |
| xuong-mat-tach | 1 827 | Không crate nào | **CÓ**: 4 cổng `mat.toml` |

Lưu ý: miền Mặt KHÔNG nêu xuong-mat-nep/song/tach là mồ côi hay bỏ được; tôi liệt kê vì bạn hỏi, và thấy chúng đều có cổng. Chúng không bị crate nào phụ thuộc (lá của cây phụ thuộc) nhưng đang được kiểm thử nghiêm túc. Không đề xuất bỏ.
- Rủi ro: cao cho cả 6. Bỏ crate = bỏ cả cổng; phải sửa `kiem/cong/*.toml` và các mục trong `ke_hoach`.
- Với `xuong-hinh-sua`: `lib.rs` tự ghi "MẶC ĐỊNH TẮT: không crate nào khác gọi crate này"; là ứng viên rõ nhất nếu bạn bỏ chức năng hình sửa. Cổng "TRƯỢT vòng 2" cho thấy chưa đạt.
- Với `xuong-xem`: phải đồng thời quyết bỏ exe `target/release/xuong-xem.exe`, gói `phat_hanh/`, cổng XEM-0.1..0.5, và `xuong-ve/examples/so_cu.rs` (88 dòng, dev-dep duy nhất). 619 dòng `xem/src/ve/` gần trùng `xuong-ve` và 608 dòng `xem/src/bang/` đi cùng quyết định này.
- Kiểm sau (nếu quyết bỏ một crate): bỏ khỏi workspace, `cargo check --workspace --all-targets`, xoá cổng tương ứng và chạy toàn bộ `kiem/cong`.

Thứ tự đề xuất: A → B → C → (D tuỳ) → E → H/G (sau khi đọc hồ sơ) → F → I → J.

## 3. Kiểm chéo bằng Grep (trong `xuong\crates` và `xuong\kiem\cong\*.toml`, bỏ `target`)

### 3.1 Mục thấp lớn nhất

| Mục | Dòng | Kết quả |
|---|---|---|
| `xuong-vai/src/khau_vo.rs` / `khau_vo` | 62 | Xác nhận không ai gọi: chỉ có định nghĩa (`khau_vo.rs:25`), khai báo `#[path]`/`pub mod` ở `vai_rong.rs:13-14`, và chú thích `vai_rong.rs:61`. Khi bỏ phải xoá cả hai dòng khai báo. |
| `xuong-mat-vung/src/moi_cai.rs`, `moi_cai_sua.rs` | 202, 125 | Xác nhận không có `mod`; chỉ chú thích (`lib.rs:9`, `moi.rs:5,122`) và `use` giữa các file mồ côi (`moi_cai_sua.rs:19`, `moi_cai.rs:24`). |
| `moi_ep.rs`, `moi_ep_cot.rs` | 135, 78 | Xác nhận không ai gọi; chỉ `use` lẫn nhau và chú thích `go_cai_khep.rs:5,20`. |
| `ham_luoi_lui.rs` | 90 | Xác nhận không ai gọi: grep tên không ra dòng nào trong code. |
| `moi_tach.rs` | 77 | Không còn nơi nào nhắc tên trong `crates`; biên bản MAT-5.6 ghi "hỏi rồi mới xoá" (ngoài phạm vi grep). |
| `xuong-vai::bam_vo_than` | 52 | Xác nhận không ai gọi (chỉ định nghĩa, `vo_bam_than.rs:62`). |
| `xuong-vai::nang_mat` | 35 | Xác nhận không ai gọi (`vua_dang_mat.rs:119`). |
| `xuong-va-cham::tim_gan` | 32 | Xác nhận không ai gọi (`luoi_bam.rs:127`). |
| `xuong-vai::them_cau_phong` | 26 | Xác nhận không ai gọi (`cau_phong_dui.rs:28`). |
| `xuong-mat-vung::dung_mac_dinh` | 46 | Xác nhận không ai gọi (`chung.rs:51`); nhưng là API công khai dự kiến, thuộc mức vừa. |
| `xuong-mat-tach::GHI_CHU_LOI` | 14 | Xác nhận không ai gọi (`tach.rs:14`). |
| `lay_ten` (xuong-dong), `huong_nguoc`, `huong_nguoc_d` | 7, 6 | Xác nhận không ai gọi (mỗi tên chỉ một dòng). |
| `xoay_z` (xuong-glb tests), `neo_tu_kc`, `va_cham_the_gioi`, `lech_cap`, `TU_XUYEN_TOI_DA`, `SO_ANH_HUONG_TOI_DA`, `BoXuongMat`, `CO_ANH_NHO` | 2–7 | Xác nhận không ai gọi (mỗi tên chỉ một dòng). |
| `gizmo_keo::huy` | 4 | Chỉ định nghĩa (`gizmo_keo.rs:219`), `.huy()` không có nơi gọi; nhưng đây có thể là chỗ cần nối Esc, không nên bỏ. |

Không phát hiện mục nào có nơi gọi thật (không mục nào "CÓ nơi gọi"). Hạn chế: grep chỉ trong `crates` và `kiem/cong`; `kiem/` khác, `ke_hoach`, `vang_py`, script Python không quét. Với tên chung (`huy`) rất dễ sót.

### 3.2 Crate "mồ côi" và cổng

Đã grep tên crate trong mọi `Cargo.toml` của `crates` và trong `kiem/cong/*.toml` (xem bảng nhóm J):
- `xuong-hinh-sua`: không crate nào phụ thuộc, nhưng **CÓ cổng gọi** (`da.toml:297, 303, 310`, `-p xuong-hinh-sua`). Do đó KHÔNG mồ côi về mặt kiểm thử.
- `xuong-dong-tron`: không crate nào phụ thuộc, nhưng **CÓ cổng gọi** (`dong.toml:180,187,194,201,208...`, 5 cổng `--test` riêng + nhắc thêm).
- `xuong-xem` (cũ): `xuong-ve/Cargo.toml:26` dev-dep; `xuong-app/Cargo.toml` chỉ có chú thích, không phụ thuộc. **CÓ cổng gọi** (`xem.toml` 26/33/40/48/63, `gd.toml` 20/27).
- `xuong-mat-nep`, `xuong-mat-song`, `xuong-mat-tach`: không crate nào phụ thuộc, **CÓ cổng gọi** (`mat.toml`, các dòng 132–148 cho tach, 326–352 cho song, 360–369 cho nep).

## 4. Mâu thuẫn và chỗ không chắc

- **"Mồ côi" ≠ không có cổng.** Báo cáo Da nói `xuong-hinh-sua` "không ai dùng" và chỉ xét Cargo.toml; thực tế có 3 cổng trong `da.toml`. Tương tự dong-tron (7 cổng) và các crate mat-*.
- **Tổng dòng xuong-xem**: báo cáo xem ghi 7 718 (bảng) và 7 784 (src 3 723 + tests 3 984 + examples 77) — lệch 66 dòng; tôi đếm lại `.rs` được 7 718.
- **Da, nhóm 1 (1 060 dòng)** là tệp không biên dịch nên không nằm trong tổng 248 147; các số "% của miền" ở bảng mục 1 vì vậy chỉ mang tính tham khảo cho dòng da (1 060 cộng thêm).
- **Số `#[allow(dead_code)]`**: Da nói 38+5+2 (xuong-do-da/hinh-sua/da); Dong 6; Mặt 39 file; Xem 10 file; Tóc–vải 0 trong `src`. Các miền đều kết luận chúng chỉ che helper test, không che code chết. Da ghi lần đếm cũ (29, 0) thiếu do glob.
- **`xuong-xuat` mục B** có ghi "thấp đến trung" nhưng tổng "thấp" 91 dòng đã tính mục 4 (18 dòng, trung); mục 8 (15 dòng, đụng giao diện giữa crate) cũng đã được tính vào 91.
- **Tóc–vải**: báo cáo nói nhóm "chắc" = A+B ≈ 1 148, nhưng nhóm B (cờ tắt) ghi "rủi ro vừa"; tôi xếp B vào mức vừa nên bảng chỉ có 219 dòng ở mức thấp. Báo cáo cũng ghi "~12 `#[allow(dead_code)]`" trong đề bài, mã hiện tại có 0.
- **Dong**: báo cáo ghi "29 mục chỉ-test-gọi ~200 dòng" là ước lượng chưa đo từng thân; một số (`ra_nghi_gia`) có re-export nhiều chỗ nên có thể không "chỉ test". Hằng `GOC_NGOAI_MAC_DINH` được 2 file test dùng, báo cáo đã loại.
- **Cờ/nhánh tắt** (nhóm H): các tệp ghi lý do đo đạc trong code; quy ước dự án yêu cầu đọc `SO_SANH_*.md` trước khi bỏ. Chưa ai đọc các hồ sơ đó.
- **Ước lượng theo đếm tên**: không miền nào dùng trình biên dịch. Sai dương (tên chung) và sai âm (hàm trùng tên với hàm khác) đều có thể xảy ra. Bước chắc nhất là `cargo check --all-targets` với `allow(dead_code)` tạm gỡ, rồi đọc cảnh báo.
- **`vang/da/` (62 MB + 11 MB + 11 MB)**: thư mục `_truoc_mo_ta_2026-12-14` và `_truoc_tay_9do_2026-12-14` tạo hôm nay, có thể đang có phiên khác dùng; không đề xuất xoá. Không thuộc phạm vi "dòng code".
- **Không kiểm được**: nhóm D, nhóm G, và các cặp test trùng tên (Tóc–vải: 20 cặp, Da, Dong) chỉ so tên chưa so thân.
