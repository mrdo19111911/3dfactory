# ĐỀ XUẤT XOÁ — DANH SÁCH TỔNG (2026-12-13)

**CHƯA XOÁ GÌ. Danh sách chờ người dùng duyệt.**

Gom từ 7 miền + danh sách cũ. Đường dẫn tính từ `D:\single-person-v4\xuong\` (viết tắt `xuong/`). Dung lượng lấy nguyên từ danh sách gốc, không đo lại. Dự án không có git: xoá là mất hẳn. Không đưa vào nhóm A thứ gì thuộc `_cho_xoa/`, `models/`, `nguoi3d/`, `newcharmorph/`, `quan_ao/`, `bo_xuong/`, `viewer/`, `.claude/` hay `target/release/xuong-xem.exe`.

Nguồn: `da_`, `mat_`, `loi_nguon_`, `xem_gd_`, `dong_de_xuat_xoa.md` (trong `ke_hoach/bao_cao/`), `_thu/vai/de_xuat_xoa_2026-12-12.md` (Tóc+Vải), `kiem/de_xuat_xoa_xuat_kiem_2026-12-12.md` (Xuất+Kiểm), `kiem/de_xuat_xoa.tsv` (cũ). Cả 8 file đều tìm thấy.

Quy ước: mã nguồn không ai gọi, bản sao lưu, biên bản/golden cũ đều xếp nhóm B dù miền ghi "chắc"; chỗ lệch ghi trong cột lý do. Đường dẫn `...\claude\...` là thư mục tạm ngoài dự án (`C:\Users\Ryzen\AppData\Local\Temp\claude\...`).

## 1. Tóm tắt theo miền

| Miền (file gốc) | Số mục theo miền | Dung lượng ước tính (theo danh sách gốc) |
|---|---|---|
| DA (`da_de_xuat_xoa.md`) | 30 (A 11, B 8, C 10, D 1) | khoảng 0,4 MB code/ghi chú; golden `.npz` chưa đo |
| MAT (`mat_de_xuat_xoa.md`) | 7 (6 file + 1 đoạn mã), 17 mục giữ | 39 334 B + khoảng 1,8 KiB, tổng khoảng 41 KB |
| LÕI+NGUỒN (`loi_nguon_...`) | 6 | tối đa khoảng 631 MB, gần hết ngoài dự án |
| XEM+GD (`xem_gd_...`) | 21 (hàng nghìn tệp, khoảng 64 000 tệp) | khoảng 580 MB (38 MB chắc, 540 MB nên hỏi) |
| DONG (`dong_...`) | 5 mục lớn (14 example, 8 test + 2 thư mục rỗng, 2 môi trường video, ảnh duyệt, scratchpad) | tối đa khoảng 8,3 GB (3,5 GB chắc, 4,8 GB nên hỏi) |
| TÓC+VẢI (`_thu/vai/...`) | 6 module, 11 hàm, 7 test/nháp, 8 tệp `_thu` | khoảng 33 KB mã + 9,2 MB PPM |
| XUẤT+KIỂM (`xuat_kiem_...`) | 33 (A 4, B 12, C 1, D1 4, E 4, F 1, G 7) | khoảng 515 MB trong dự án + 9,04 GB scratchpad |
| `kiem/de_xuat_xoa.tsv` (cũ) | 31 dòng, phần lớn đã nằm trong danh sách Xuất+Kiểm | không cộng lại để khỏi tính trùng |

Tổng theo nhóm (đã chia lại, không tính trùng):

| Nhóm | Số dòng bảng (số mục gộp) | Dung lượng |
|---|---|---|
| A chắc chắn xoá được | 12 dòng (74 mục) | khoảng 3,76 GB: trong dự án khoảng 0,20 GB, ngoài dự án (tạm) khoảng 3,55 GB |
| B nên hỏi kỹ | 46 dòng (hàng nghìn tệp, nhiều thư mục) | khoảng 15,3 GB: trong dự án khoảng 5,64 GB (4,78 GB là môi trường video), ngoài dự án khoảng 9,63 GB |
| C miền đề nghị GIỮ | 14 dòng | từ 1,9 GB trở lên (chủ yếu `target-phat-hanh` 1,76 GB) |

## 2A. Nhóm A: chắc chắn xoá được (nháp, cache, tự sinh lại, bản trùng)

| Đường dẫn | Miền | Dung lượng | Lý do ngắn |
|---|---|---|---|
| `vang_py/__pycache__/` (10 file .pyc) | LÕI, DA, XUẤT | 144 KB | Cache Python, mỗi .pyc có .py nguồn |
| `kiem/__pycache__/`, `kiem/thu_gltf/__pycache__/` (2 mục) | XUẤT | 173,8 KB (+ phần thứ hai chưa đo) | Cache Python tự sinh |
| `%TEMP%\xuong_cong_vang\{loi_33,nguon_61,nguon_62}` (3 mục, ngoài dự án) | LÕI | 34,5 MB | Golden do cổng tự ghi lại mỗi lần chạy |
| `kiem/ra_tong/20261212_112152/` | XUẤT | 69,6 KB | Kết quả chạy `cong_tong.py`; báo cáo gộp đã có |
| `scratch_run.log` | XEM | 73 B | Log nháp một lần biên dịch |
| `kiem/anh_moi/kiem_dot10/{a, g.glb, c.png, them_vong.py, _bang_b.md}` (5 mục) | XEM | 41 KB | Nháp, không ai trỏ; `_bang_b.md` đã gộp vào `RA_SOAT.md` |
| `kiem/anh_moi/tam/` (3 file) | XEM, XUẤT | 572 KB | Ảnh tạm trùng byte với `cho_duyet/*_v3.png`; test tự ghi đè |
| `kiem/anh_moi/gd_8_1/kich_ban_gia_<giây>.bmp` (30 file) | XEM | 22 MB | Test thêm ảnh mới mỗi lần chạy; giữ 1 tệp mới nhất nếu muốn |
| `kiem/anh_moi/app_gia/kich_ban_gia_<giây>.bmp` (21 file; giữ `kich_ban_gia.bmp`) | XEM | 15,7 MB | Như trên |
| `phat_hanh/ra/{thu_kho_2026-12-12, sua_015549, sua_015618, gp_022858, xuong-0.1.1-win64, zip_0.1.3_remap}` (6 thư mục) | XUẤT | 150,5 MB | Gói chạy khô / thử / lần đóng bị cổng chặn; gói thật đã ra |
| `kiem/anh_moi/chup_lai_duyet_9_{debug,phathanh}` (2 thư mục) | XUẤT | 14,2 MB | Chụp lại 9 ảnh, trùng từng byte với bản chuẩn |
| `...\claude\s\622584946987\scratchpad\` (scratchpad DONG, khoảng 16 thư mục + tệp lẻ, ngoài dự án) | DONG | khoảng 3,5 GB (`target_dong` 3364 MB cache build) | Cache build sinh lại được + nháp. Lưu ý: `kiem_dong01` (6 MB) là bằng chứng DONG-0.1; chỉ xoá khi phiên DONG đã đóng |

## 2B. Nhóm B: nên hỏi kỹ

### DA

| Đường dẫn | Miền | Dung lượng | Lý do ngắn |
|---|---|---|---|
| `crates/xuong-da/src/{be_luong,phap,song_song}.rs.truoc_da19_2026-12-12`, `crates/xuong-da/tests/song_song.rs.truoc_da19_2026-12-12`, `crates/xuong-da/SO_SANH_DA.md.truoc_da19_2026-12-12`, `ke_hoach/cong_cu/dong_bo.sh.truoc_bo_2026-12-12` (6) | DA | 38,4 KB | Bản sao lưu trước DA-1.9; không file nào nhắc tên. DA gọi là "an toàn nhất" |
| `kiem/bien_ban/DA-{2.10,4.2,5.2}.toml.truoc_vong_cuoi_2026-12-12` (3) | DA | 127,5 KB | Hồ sơ vòng trước; số đo đã chép sang bản mới |
| `crates/xuong-do-da/tests/{kiem_lat_mot_o,kiem_nam_tay}.rs.truoc_don_2026-12-12.txt` (2) | DA | 28,2 KB | Bản code trước khi dọn, không biên dịch |
| `vang/da/nen_o_k6_v6{a,b,d}.rs.txt`, `vang/da/{nen_o,tam_cha,cong}_rs_truoc_v6d.rs.txt` (6) | DA | 54,1 KB | Bản nền cũ đã thay; DA: an toàn nhất |
| `vang/da/*_rs_truoc_v6e.rs.txt` (5), `nen_o_k6_v6f.rs.txt`, `*_truoc_v6f.rs.txt` (6) (12) | DA | 104,7 KB | Trạng thái trước khi rút gốc trỏ. `bao_cao_rs_truoc_v6f.rs.txt` từng dùng khôi phục `bao_cao.rs`, giữ tới khi chắc |
| `vang/da/nen_antonia_phu18_k6_v6{a,d,f}.npz` + `_rust.tsv`, `nen_tong_k6_v6{a,b,d,f}.json` (10) | DA | chưa đo | Golden nền cũ; DA grep không ai tham chiếu (mới kiểm theo tên) |
| `vang/da/do_soi_da_goc_cu_2026-12-11.json` | DA | 42,5 KB | **MÂU THUẪN**: DA đề xuất xoá; Xuất+Kiểm và tsv cũ bảo GIỮ (DA-0.3b, `kiem/cong/da.toml:17` trích; tsv ghi trùng byte với `do_soi_da_goc.json`) |
| `vang/da/_cu_2026-12-10/` (3 file) | DA | chưa đo | Chưa kiểm còn ai đọc |
| `crates/xuong-do-da/tests/{nguong_kha_thi,khuyu18_cd}.rs` + thư mục cùng tên (2 nhóm) | DA | khoảng 6,2 KB + chưa đo | Test chẩn đoán một lần, ít phụ thuộc; xoá thì mất cách tái lập số đo |
| `crates/xuong-do-da/tests/kiem_lat_mot_o.rs`: 2 hàm test `#[ignore]` (`c_pha_thu_antonia`, `d_bao_toan_va_e_lot`) | DA | vài chục dòng | Luật A đã thay; là sửa code, không xoá file |

### MAT

| Đường dẫn | Miền | Dung lượng | Lý do ngắn |
|---|---|---|---|
| `crates/xuong-mat-vung/src/{ham_luoi_lui,moi_tach,moi_cai,moi_cai_sua,moi_ep,moi_ep_cot}.rs` (6, 707 dòng) | MAT | 39 334 B | Mã mồ côi, không `mod`. MAT ghi "chắc". `moi_ep_cat.rs` (tên giống) CÒN SỐNG: không xoá. Xoá `moi_cai`, `moi_cai_sua`, `moi_ep`, `moi_ep_cot` cùng nhau |
| `crates/xuong-mat-vung/src/ham_nhap.rs` dòng 38-78: `R_DA_RANG`, `da_gan_rang_tren` | MAT | khoảng 1,8 KiB | Đã tắt 2026-12-12 (jawOpen giãn hơn 5 lần); `mat.md:10` nói có thể dùng lại với xương chỉ há. MAT ghi "cần hỏi" |

### LÕI+NGUỒN

| Đường dẫn | Miền | Dung lượng | Lý do ngắn |
|---|---|---|---|
| `%TEMP%\xuong_cong_vang\{da_02,da_03,da_03b,doc_dac_py,xuat_22}` (5, ngoài dự án) | LÕI (dùng chung DA, XUẤT) | 332 MB | Golden cổng tự sinh lại, nhưng của miền khác dùng chung; miền kia xác nhận |
| `...\claude\s\743756534728\scratchpad\` (19 thư mục + 49 tệp lẻ) | LÕI | khoảng 229 MB | Nháp phiên cũ; có thể đang là đầu vào của phiên khác |
| `...\claude\e30642458b71404c\7f97a4fc-...\scratchpad\` (5 mục) | LÕI | khoảng 36 MB | Nháp phiên cũ. **Cùng thư mục gốc `e30642458b71404c` với phiên đang chạy: chỉ xoá đúng thư mục con này, không xoá gốc** |
| `vang_py/_sinh_dong_thu_moi.py`, `vang_py/kiem_da_phu/guong2.py` (2) | LÕI (thuộc DONG / DA) | 4,9 KB | Lõi chỉ nhờ miền kia quyết; DONG và DA chưa có ý kiến |

### XEM+GD

| Đường dẫn | Miền | Dung lượng | Lý do ngắn |
|---|---|---|---|
| `kiem/anh_moi/lan0/` (4 file) | XEM | 3 MB | **MÂU THUẪN**: Xem+GD bảo trùng byte `anh_chuan/xem` (chắc); Xuất+Kiểm xếp GIỮ `lan0`, `xem_kieu` (chưa so sha) |
| `kiem/anh_moi/{xem_gia_ben,xem_gia_truoc,xem_nguoi_ben,xem_nguoi_truoc}.bmp` (4) | XEM | 3 MB | Trùng `anh_chuan/xem`; `XEM-1.1.toml` nhắc tên tệp |
| `kiem/anh_moi/{hien_xem_nguoi_ben.bmp,luoi_4_anh.png,xem14_thu_ve.png}` (3) | XEM | khoảng 0,95 MB | Ảnh lẻ, không ai trỏ; chưa rõ nguồn `luoi_4_anh.png` |
| `kiem/anh_moi/kiem_xem_1_4/bin/` (exe thử) | XEM | khoảng 132 MB | Dựng lại bằng `cargo build --example`; biên bản trỏ thư mục cha |
| `kiem/anh_moi/kiem_xem_1_4/` phần còn lại (28 tệp) | XEM | khoảng 20 MB | Bằng chứng so cũ/mới XEM-1.4 |
| `kiem/anh_moi/kiem_xem_1_1/` (31 tệp) | XEM | 8,4 MB | `XEM-1.1.toml:59-61` trỏ |
| `kiem/anh_moi/kiem_dot4/{gd51_*,quay_*,gd70_*}` (khoảng 716 thư mục) | XEM | khoảng 238 MB | Đầu ra test sinh lại; giữ `chatluong.py`, `chay*.sh`, `log`, `XEM-2.1_vong1_sao_luu.toml`, ảnh `ảnh chụp thử ★ 7.1.png`, `kiem_7_1_ghi_de.png` |
| `kiem/anh_moi/kiem_dot3/app_*_<pid>/` (khoảng 436 thư mục) | XEM | 52 MB | Thư mục tạm test GD-4.2/6.1; biên bản trỏ `kiem_dot3` |
| `kiem/anh_moi/kiem_dot2/tep_*` (157 tệp) | XEM | 28 MB | Đầu ra test GD-4.1, XEM-2.1; biên bản trỏ |
| `kiem/anh_moi/xem_7_1/` (9 tệp) | XEM | 29 MB | Ảnh 4K do `chup_lon.rs` ghi lại |
| `kiem/anh_moi/luot_test_{1,2,3}/` (51 tệp) | XEM | khoảng 0,33 MB | Giữ `KET_QUA.md` của lượt 1 và 2 (`xem_gd.md:230,237` trích); lượt 3 không ai trỏ |
| `kiem/anh_moi/kiem_dot8/bien_ban_truoc_khi_sua/` (335 tệp) | XEM | 2,7 MB | Bản chép duy nhất của biên bản trước đợt sửa 8 (có cả miền khác). Chính miền Xem **khuyến nghị giữ** dù để trong bảng xoá |

### DONG

| Đường dẫn | Miền | Dung lượng | Lý do ngắn |
|---|---|---|---|
| `crates/xuong-dong-tac/examples/{cd_quay_nguoi_can_bang,cd_that_chan,cd_that_de_chan,cd_that_di_bo_chan,cd_that_do_ban_le,cd_that_doi_xung,cd_that_doi_xung2,cd_that_dung_nghi_bien,cd_that_khuyu,cd_that_khuyu2,cd_that_ngoi,cd_that_quay_nguoi_tam,cd_that_than_trong_tam,do_xuong_ban_chan}.rs` (14) | DONG | 79 KB | Example chẩn đoán một lần; DONG ghi "chắc". Nên GIỮ `cd_that_khuyu.rs` (nơi duy nhất in λ0 = −23,7°). Không xoá `do_dong*.rs` |
| `crates/xuong-dong-tac/tests/{kiem_8_1_v2,kiem_8_1_v2b,kiem_8_1_v2c,kiem_8_1_v3,kiem_8_1_v3b,kiem_8_1b,kiem_gai2,kiem_dau_dan}.rs` + thư mục rỗng `kiem_8_1_chung`, `kiem_8_1_v2_chung` (10) | DONG | khoảng 86 KB | Vòng cũ; biên bản DONG-8.1/7.2/4.4 nhắc làm bằng chứng |
| `crates/xuong-dong-nhap/cong_cu/_moi_truong_yolo` | DONG | 4675 MB | Môi trường Python video; việc video 6.x còn dùng `do_dang_video.py`, `nang_3d.py` |
| `crates/xuong-dong-nhap/cong_cu/_trong_so` | DONG | 102 MB | Trọng số video, như trên |
| `kiem/anh_moi/cho_duyet/dong_8_2_*` (9 svg + .md + .html) | DONG | khoảng 0,3 MB | Đã duyệt thay 2026-12-12; là bằng chứng duyệt |

### TÓC+VẢI

| Đường dẫn | Miền | Dung lượng | Lý do ngắn |
|---|---|---|---|
| `crates/xuong-vai/src/{cau_phong_dui,day_muot,khau_vo}.rs`, `crates/xuong-toc/src/day_dinh.rs` (4) | VAI | 12 KB | 0 người gọi kể cả test. `khau_vo` đi qua `vai_rong.rs` **[ĐANG LÀM]**, đợi xong; `day_dinh` chờ miền tóc xác nhận; mỗi file cần gỡ thêm `pub mod` ở `lib.rs` |
| Hàm lẻ: `thu_bam` (`xuong-vai/src/bam_truot.rs:119`), `dem_mau` (`mau_mat.rs:54`), `neo_tu_kc` (`xuong-pbd/src/trac_dia_mat.rs:122`), `tim_gan` (`xuong-va-cham/src/luoi_bam.rs:127`), `va_cham_the_gioi` (`xuong-toc/src/mo_phong.rs:64`) (5) | VAI | vài dòng mỗi hàm | 0 người gọi; là sửa code, không xoá file |
| `crates/xuong-pbd/tests/tam_chan_doan.rs` | VAI (nằm ở pbd) | 1,0 KB | Tự ghi "FILE NHÁP chờ phép xoá", `#[ignore]`; `kiem/cong/vai.toml:6` ghi không vào cổng |
| `_thu/vai/luot_test_2026-12-12.md`, `luot_test_2_...`, `luot_test_3_...` (3) | VAI | 21,1 KB | VAI: gộp thành một báo cáo rồi xoá ba bản nháp |

### XUẤT+KIỂM

| Đường dẫn | Miền | Dung lượng | Lý do ngắn |
|---|---|---|---|
| `phat_hanh/xuong-0.1.{1,2,3}-win64.zip`, `phat_hanh/xuong-0.1.3-win64.zip.lan1_loi_home` (4) | XUẤT | 46,9 MB | Bị 0.1.4 thay; biên bản XUAT-7.2 trích sha |
| `phat_hanh/ra/{zip_082449,zip_104700,zip_0.1.3_remap2}` (3) | XUẤT | 84,3 MB | Nguồn của 3 zip cũ; xoá cùng nhóm trên |
| `phat_hanh/ra/{kiem_014358,kiem2_015856,kiem3_023407}` (3) | XUẤT | 73,3 MB | Gói người kiểm độc lập, là bằng chứng XUAT-7.2; Grep biên bản trước khi xoá |
| `phat_hanh/exe_truoc_dung_lai_105427/` (5 exe) | XUẤT | 26,0 MB | Bản hoàn tác trước khi dựng lại có remap; exe hiện hành còn ở `target-phat-hanh/release` |
| `kiem/anh_moi/cho_duyet_mat_cuoi_134933/` | XUẤT | 6,05 MB | Phương án A mắt cuối, không chọn; biên bản có thể trích |
| `kiem/so_do_tang/*` (11 JSON) | XUẤT | 62,4 KB | `do_lai_2026-12-12b.json` có thể là bằng chứng |
| `_thu/` (cả thư mục) | XUẤT, tsv cũ (VAI, DONG liên quan) | khoảng 112,6 MB | **MÂU THUẪN**: Xuất+tsv đề xuất xoá cả thư mục vì test sinh lại; Tóc+Vải xếp GIỮ 5 CSV (`ba_bo*.csv`, `bang*.csv`, `toan_kho.csv`) và 12 PPM `_thu/toc` **[ĐANG LÀM]**; trong đó còn chứa `_thu/vai/de_xuat_xoa_2026-12-12.md` |
| `target/release/` khoảng 55 exe thử (trừ 5 exe chính) | XUẤT, tsv cũ | chưa đo | Từng miền xác nhận exe của mình; KHÔNG đụng `xuong-xem.exe`, `xuong.exe`, `xuong-kiem.exe`, `xuong-app.exe`, `kiem-vrm.exe` |
| `...\claude\s\607002077361\scratchpad` (khoảng 75 thư mục, ngoài dự án) | XUẤT | khoảng 9,04 GB | Xoá sau khi đóng miền; giữ các tệp `*.truoc*`, `LUAT_*.md`, `bo_theo_loi`, `duyet_them`, `giay_to` (khoảng 0,3 MB) |

Ghi chú: Xuất+Kiểm mục D2 liệt kê tuỳ chọn `kiem_dot4` (154,6 MB), `kiem_xem_1_4` (155,4 MB), `kiem_dot3`, `xem_7_1`, `kiem_dot2`, `gd_8_1`, `app_gia`, `kiem_xem_1_1`: đã tính trong bảng XEM+GD, không cộng lại.

## 2C. Nhóm C: miền đề nghị GIỮ / không nên xoá

| Đường dẫn / mẫu | Miền | Dung lượng | Lý do giữ |
|---|---|---|---|
| `crates/xuong-do-da/src/nguong/{bang_p_cu,nguong_cu,nen_o_cu}_2026-12-12.rs.txt` (3) | DA | 19,4 KB | Bản sao DUY NHẤT của bảng ngưỡng/nền cũ; chuẩn của `BangP::Cu` và `kiem_dot14` |
| `vang/da/nen_antonia_phu18_k6_v6e.npz` (+ `_rust.tsv`), `nen_tong_k6_v6e.json`, `nen_o_k6_v6e.rs.txt`; `nen_..._v6.npz`/`v6b.npz`, v5/v4/k6/k0/lbs, các `nen_tong*.json` còn dùng | DA | 8,9 KB (.rs.txt); còn lại chưa đo | Nền hiện tại và các nền test còn đọc; đừng xoá hàng loạt theo mẫu tên |
| `ke_hoach/02_da.md.truoc_nguong_2026-12-12`, `vang/da/do_da_goc_2026-12-11.json`, `do_soi_da_goc.json`, mọi `.npz` golden khác, `kiem/bien_ban/DA-*.toml` | DA | 31,8 KB + chưa đo | Hồ sơ nghiệm thu / số đo gốc đang dùng |
| 8 nhóm test hồ sơ: `ngoi_xom_cd`, `goc_ngon_cd`, `co_ngua_cd`, `ngon_cai_cd`, `nam_tay_cd`, `moc_tham_chieu`, 4 file `nguong_*`/`kiem_nguong*`, `xuong-hinh-sua/tests/ke_cd.rs` | DA | khoảng 40 KB file chính | Dùng chung `#[path]` (`moc_tham_chieu/` do 9 test dùng, `nam_tay_cd` 16 test); báo cáo dẫn cách tái lập |
| 21 script `vang_py/_sinh_da_*.py` | DA | chưa đo | Cả 21 còn được test hoặc script khác tham chiếu |
| MAT: `vang/mat/` (4 file), `vang_py/sinh_mat*.py`, `moi_ep_cat.rs`, `examples/do_mat.rs`, `examples/mat_cuoi_glb/`, `ke_hoach/bao_cao/mat*.md`, `ke_hoach/yeu_cau/mat_gui_*.md`, mọi `.rs` còn lại của 8 crate `xuong-mat*` (17 mục) | MAT | khoảng 21,2 MB (`vang/mat`) + 150 KB báo cáo + 21 KB example | Đều còn dùng (KIEM-3.1, test nạp `vang_mat.npz`, báo cáo chính) |
| LÕI: 4 golden `vang/loi/*`, 18 golden `vang/nguon/*`, `KHOA_THAM_SO.md`, mọi `*_thu.rs` / `*_vang.rs` (gắn bằng `#[path]`), `vang_py/_sinh_*`, `kiem_da_0_2/`, `kiem_chot.py`, fixture `xuong-npz/tests/du_lieu` | LÕI | chưa đo | Test và cổng so từng byte; không có `.rs` mồ côi |
| XEM+GD: `kiem/anh_chuan/{xem,gd,kiem}`, `cho_duyet/` (phần Xem/GD), 4 ảnh `cho_duyet/xem_4_{2,3}_*_v2.png`, `kiem_dot{5..9,11..13}/`, `kiem_dot10/{RA_SOAT.md,md5_*,cong_*.log}`, `xem_{2_1,3_3,4_1,4_2,5,6_2}/`, `plugins/ffmpeg/`, mọi `tests/*_v2.rs`, `crates/xuong-xem/` (70 file, 485 KB) | XEM | khoảng 6 MB (`anh_chuan`) + 485 KB (crate) + chưa đo | Ảnh chuẩn / bằng chứng 4+ biên bản / test đọc ghi trực tiếp. `crates/xuong-xem/src/main.rs.cho` (804 B): Xem ghi "nên hỏi" nhưng `lib.rs:9` và Xuất+tsv cũ bảo GIỮ theo quyết định người dùng |
| DONG: `crates/xuong-dong-tron/tests/tam_c.rs`, `do_dong.rs`, `do_dong_that.rs`, `do_dong_mau.rs`, mọi `kiem_N_M.rs` có trong biên bản/cổng | DONG | 153 B + vài chục KB | Người dùng bảo giữ `tam_c.rs`; còn lại là cổng 7.5 và biên bản |
| VAI giữ tạm: `xuong-vai/src/{vo_bam_than,ghim_vong}.rs`, hàm `ghim_thanh_phan`, `theo_hinh`, `keo_sau_va_cham`; test `chan_doan.rs`, `chan_doan_bam.rs`, `chan_doan_vua.rs`, `vua_soi.rs` (33,1 KB, `#[ignore]`) | VAI | khoảng 10 KB + 33,1 KB | Hướng thử dở / chẩn đoán VAI-3.6; VAI: xoá khi chốt. Cộng `_thu/vai/*.csv` (5), `tam_soi.rs` (giữ, nên đổi tên), fixture `di_bo_gia`, `do_rong`, `gia_chan`, và mọi tệp **[ĐANG LÀM]** (`vai_rong`, `ghim_khung`, `lib`, `day_vay_than`, `om_gioi_han`, `chan_doan_rong`...) |
| XUẤT: `phat_hanh/xuong-0.1.4-win64.zip` (11,75 MB) + `phat_hanh/ra/zip_0.1.4_113000` (28,2 MB) | XUẤT | 40 MB | Gói hiện hành và nguồn |
| `target-phat-hanh/` (5 exe sạch + `THONG_TIN_DUNG.json`; phần dựng lại được `build`, `incremental`, `*.pdb` không khuyến nghị xoá) | XUẤT | 1,76 GB | Exe đã remap đường dẫn của gói 0.1.4/0.1.3; dựng lại tốn thời gian |
| `kiem/anh_moi/{cho_duyet_062152,cho_duyet_dung_nghi_121103,cho_duyet_mat_cuoi_dung_nghi_135122}`; `kiem/anh_chuan/kiem/DUYET.toml.truoc_*`, `_thay_the/` | XUẤT | 21,9 MB | BMP nguồn ảnh chuẩn / bằng chứng duyệt |
| `vang/xuat/_cu_2026-12-10/`, `plugins/khung/chay.py`; scratchpad XUẤT: `*.truoc*` | XUẤT, tsv cũ | khoảng 32 MB + 2 KB | KIEM-2.2, XUAT-2.10, 2.11 trích; `chay.py` chỉ xoá sau GD-9.2 |

## 3. Chưa kiểm chắc

Chưa miền nào chạy cargo. Mọi kết luận "không ai gọi" dựa vào Grep tên, không biên dịch.

- DA: chưa kiểm hết từng `do_*.npz`, `lbs_antonia_*.npz`, `phu_*`; `vang/da/_cu_2026-12-10/` chưa kiểm còn ai đọc; golden v6a/v6d/v6f chỉ kiểm tham chiếu theo tên; các test hồ sơ chỉ biết `#[path]`, chưa chạy.
- MAT: 6 file mồ côi suy từ "không có `mod`" qua Grep; `da_gan_rang_tren`: sau khi gỡ phải kiểm `use` thừa bằng biên dịch.
- LÕI+NGUỒN: golden `vang/loi`, `vang/nguon` chỉ kiểm tên, không chứng minh test chạy (có thể `#[ignore]`); scratchpad chỉ liệt kê tên + cỡ, không mở; hai script `_sinh_dong_thu_moi.py`, `guong2.py` chỉ Grep tên; mã chết trong code chưa quét; ngoài phạm vi (`luong/`, `ngoai/`, `phat_hanh/`, `plugins/`, `_thu/`) chưa kiểm.
- XEM+GD: cỡ lấy từ `du` làm tròn, số thư mục theo mốc thời gian là ước lượng; nguồn `luoi_4_anh.png` chưa rõ; `kiem_dot4`, `kiem_dot3`, `kiem_dot2` là "nên hỏi" vì biên bản trỏ.
- DONG: 14 example chỉ kiểm bằng tên (không cổng, không biên bản nhắc), chưa biên dịch; kích thước scratchpad theo ước tính của miền.
- TÓC+VẢI: tham chiếu chỉ Grep tên trong `xuong/crates`; 6 agent đang sửa nên mọi tệp **[ĐANG LÀM]** (khoảng 15 tệp) chưa được đánh giá; `phan_loai_manh.rs::theo_hinh` còn hỏi người phụ trách.
- XUẤT+KIỂM: `kiem/anh_moi/tam/` chưa xem nội dung (nhưng Xem+GD đã so md5 trùng); `lan0` và `xem_kieu` có thể trùng nhau, chưa so sha; ảnh gốc `anh_moi` chưa so sha; `target/release` ~55 exe chưa đo; `kiem/thu_gltf/__pycache__` không đo; Xuất ghi 3 thư mục người kiểm "cần Grep biên bản" trước khi xoá.
- tsv cũ: `kiem/anh_moi/` cả thư mục (33 mục, khoảng 90 test tham chiếu) chỉ nên xoá từng ảnh mà test không còn dùng, chưa kiểm từng ảnh.
- Thư mục ảnh `kiem/anh_moi/{can_mat,go_cai,khoe_dong}/` (miền Mắt) và `target/release` (exe thử): chưa miền nào nhận.

## 4. Kiểm chéo nhẹ: 15 mục mã nguồn ở nhóm B (Grep trong `crates` và `kiem`, ngày 2026-12-13)

| # | Mục | Còn ai nhắc? | Nhận xét |
|---|---|---|---|
| 1 | `xuong-mat-vung/src/ham_luoi_lui.rs` | Chỉ `kiem/bien_ban/MAT-5.7.toml` (dòng 5, 19, 40, bằng chữ). Không `mod`, không `use` | Khớp MAT: mồ côi |
| 2 | `.../moi_tach.rs` | Chỉ `MAT-5.6.toml` (dòng 440, 461, 481, chữ; dòng 440 ghi "hỏi người dùng rồi mới xoá") | Khớp: mã chết |
| 3 | `.../moi_cai.rs` | `lib.rs:9`, `moi.rs:5` (chú thích "ngừng dùng"); `moi_cai_sua.rs` (cũng chết); `tests/ham_moi_that.rs:4` (chú thích) | Không `mod` nào nạp; khớp |
| 4 | `.../moi_cai_sua.rs` | `lib.rs:9`, `moi.rs:5,122`, `ham_moi_that.rs:4` (chú thích) | Khớp; phải xoá cùng `moi_cai` |
| 5 | `.../moi_ep.rs` | `lib.rs:9`, `go_cai_khep.rs:5` (chú thích), `MAT-5.6.toml` (chữ); `moi_ep_cat.rs:1` chỉ chú thích tên giống | Khớp; `moi_ep_cat.rs` là file khác, còn sống |
| 6 | `.../moi_ep_cot.rs` | `lib.rs:9`, `go_cai_khep.rs:20` (chú thích), `moi_cai.rs:24`, `moi_ep.rs:5,17` (đều là file chết), `MAT-5.6.toml` | Khớp: chỉ file chết nhắc nhau |
| 7 | `xuong-vai/src/cau_phong_dui.rs` | `lib.rs:14` (`pub mod`); `them_cau_phong` chỉ ở chính nó | Khớp VAI |
| 8 | `xuong-vai/src/day_muot.rs` | `lib.rs:74` (`pub mod`); `MuotDoi` chỉ ở chính nó | Khớp |
| 9 | `xuong-vai/src/khau_vo.rs` | `vai_rong.rs:13,14` (khai báo `#[path]`), `vai_rong.rs:61`, `vo_theo.rs:3` (chú thích "đã bỏ") | Khớp; gỡ phải sửa `vai_rong.rs` (đang làm) |
| 10 | `xuong-vai/src/vo_bam_than.rs` | `lib.rs:76`, `vo_theo.rs:15` (chú thích); `bam_vo_than` 0 người gọi; không test | Khớp: GIỮ TẠM |
| 11 | `xuong-vai/src/ghim_vong.rs` | `lib.rs:30`, `ghim_khung.rs:1`, `ghim_lui.rs:51` (chú thích); `tests/ghim_than.rs:41`, `tests/vai_rong.rs:74` chỉ là TÊN hàm test chứa chữ "ghim_vong", không gọi; `VAI-3.1.toml:13` | Khớp: không có người gọi |
| 12 | `xuong-toc/src/day_dinh.rs` | `lib.rs:12` (`pub mod`); `day_nhanh.rs:2`, `mo_phong.rs:63` chỉ là chú thích | Khớp: mồ côi |
| 13 | `vang_py/_sinh_dong_thu_moi.py` | Chỉ `kiem/bien_ban/LOI-NGUON-giayto.toml:30,37` (báo cáo đề xuất xoá). **Nhưng** golden nó sinh (`thu_bien_do_h0_*_moi.npz`) được `xuong-dong-tac/tests/thu_bien_do.rs:84`, `xuong-dong/tests/{gioi_han_bang.rs:135, kiem_1_4.rs:247}` và `DONG-0.1`, `DONG-1.4.toml` nhắc | Xoá script = mất cách sinh lại golden đó; DONG chưa có ý kiến |
| 14 | `vang_py/kiem_da_phu/guong2.py` | Chỉ `LOI-NGUON-giayto.toml`; `xuong-pbd/src/uon.rs:64` chỉ là chữ `nguong2` (trúng nhầm) | Khớp: không ai nhắc; DA chưa có ý kiến |
| 15 | `xuong-pbd/tests/tam_chan_doan.rs` | Chỉ `kiem/cong/vai.toml:6` (chú thích "không đưa vào cổng") | Khớp: nháp |

Không đủ lượt Grep cho 14 example của DONG (nhóm B) nên chưa kiểm chéo.
