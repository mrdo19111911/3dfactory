# CHỈ ĐỀ XUẤT, chưa xoá gì, chờ người dùng

Miền Xem + Giao diện, quét 2026-12-12. Không file nào bị xoá, sửa hay di chuyển. Kích thước đo bằng `du` (KB làm tròn); dòng nào "~" là ước lượng.
Phạm vi: `crates/xuong-{xem,ve,bang,app,cli}`, `kiem/anh_moi/` (chỉ phần Xem/GD), `kiem/anh_chuan/`, gốc `xuong/`, `plugins/ffmpeg/`.
Bổ sung (không trùng) với `kiem/de_xuat_xoa.tsv` của miền Xuất; các thư mục `cho_duyet_*`, `chup_lai_duyet_*`, `phat_hanh/ra/*` thuộc miền khác nên không lặp lại ở đây.

Lưu ý chung: nhiều thư mục `kiem_dot*`, `xem_*` là ĐẦU RA của test (`create_dir_all` rồi ghi), nên xoá xong chạy lại test là sinh lại; nhưng biên bản trích chúng làm bằng chứng, xoá là mất bằng chứng chạy cũ.

## 1. Đề xuất xoá

| # | Đường dẫn (tính từ `xuong/`) | Số file / kích thước | Lý do | Mức chắc | Ai còn tham chiếu |
|---|---|---|---|---|---|
| 1 | `scratch_run.log` | 1 / 73 B | log nháp một lần biên dịch (`Compiling xuong-ve`) | chắc | chỉ `xem_gd.md:93` nêu là "tệp nháp chờ xoá" |
| 2 | `kiem/anh_moi/kiem_dot10/a` | 1 / 0 B | tệp rỗng do lỗ hổng #11 (tên có `:`) tạo ra khi thử | chắc | `RA_SOAT.md` mô tả; không code |
| 3 | `kiem/anh_moi/kiem_dot10/g.glb`, `c.png` | 2 / 36 KB | đầu ra thử tạm của người kiểm | chắc | không (grep 0) |
| 4 | `kiem/anh_moi/kiem_dot10/them_vong.py` | 1 / 0,7 KB | script nháp thêm vòng vào biên bản (đã chạy xong) | chắc | `xem_gd.md:93` liệt kê nháp |
| 5 | `kiem/anh_moi/kiem_dot10/_bang_b.md` | 1 / 4,3 KB | bản nháp bảng B, đã gộp vào `RA_SOAT.md` | chắc (nội dung đã nằm trong RA_SOAT) | `RA_SOAT.md` cuối tệp nhắc "không xoá theo luật" |
| 6 | `kiem/anh_moi/tam/` | 3 / 572 KB | ảnh tạm; `ghi_cho_duyet/mod.rs` ghi đè mỗi lần chạy; trùng byte với `cho_duyet/*_v3.png` (đã md5) | chắc | `crates/xuong-ve/tests/ghi_cho_duyet/mod.rs` (tự tạo lại) |
| 7 | `kiem/anh_moi/lan0/` | 4 / 3 MB | trùng byte với `kiem/anh_chuan/xem/xem_{gia,nguoi}_{truoc,ben}.bmp` (đã md5) | chắc | không (grep code/cổng/biên bản 0) |
| 8 | `kiem/anh_moi/{xem_gia_ben,xem_gia_truoc,xem_nguoi_ben,xem_nguoi_truoc}.bmp` (gốc thư mục) | 4 / 3 MB | trùng byte với `anh_chuan/xem/*` | nên hỏi (XEM-1.1.toml có nhắc tên tệp, có thể là đường dẫn đối chiếu) | `kiem/bien_ban/XEM-1.1.toml` |
| 9 | `kiem/anh_moi/hien_xem_nguoi_ben.bmp`, `luoi_4_anh.png`, `xem14_thu_ve.png` | 3 / ~0,95 MB | ảnh nháp lẻ ở gốc, không ai trỏ tới | nên hỏi (chưa rõ nguồn gốc `luoi_4_anh.png`) | không (grep 0) |
| 10 | `kiem/anh_moi/gd_8_1/kich_ban_gia_<giây>.bmp` (30 tệp, mọi tệp đều có hậu tố giây) | 30 / 22 MB | ảnh ứng viên lặp: `kich_ban.rs` ghi tên mới mỗi lần chạy, không ghi đè; xem_gd.md ghi đây là lỗi nhẹ | chắc (giữ 1 tệp mới nhất nếu muốn) | `crates/xuong-app/tests/kich_ban.rs:7` (tự tạo lại); ảnh chuẩn nằm ở `anh_chuan/gd/` |
| 11 | `kiem/anh_moi/app_gia/kich_ban_gia_<giây>.bmp` (21 tệp có hậu tố giây, giữ `kich_ban_gia.bmp`) | 21 / ~15,7 MB | cùng cơ chế: mỗi lần chạy thêm 1 ảnh | chắc | `crates/xuong-app/tests/kich_ban_gia.rs` |
| 12 | `kiem/anh_moi/kiem_xem_1_4/bin/` | 1 thư mục (so_cu.exe, thu_ve*.exe ...) / ~132 MB | bản exe thử chép ra (nhị phân dựng lại được bằng `cargo build --example`) | nên hỏi (nặng nhất; biên bản XEM-1.4 trỏ thư mục này, nhưng exe không phải bằng chứng cần đọc) | `kiem/bien_ban/XEM-1.1.toml`/XEM-1.4 trỏ `kiem_xem_1_4` |
| 13 | `kiem/anh_moi/kiem_xem_1_4/*.bmp,*.log,*.sh,so_anh.py` (phần còn lại) | 28 / ~20 MB | đầu ra so cũ vs mới XEM-1.4 | nên hỏi (là bằng chứng) | biên bản XEM-1.1/1.4 |
| 14 | `kiem/anh_moi/kiem_xem_1_1/` | 31 / 8,4 MB | ảnh A/B XEM-1.1 chụp tay theo `LENH.md` | nên hỏi (biên bản trỏ đường dẫn này) | `kiem/bien_ban/XEM-1.1.toml:59-61` |
| 15 | `kiem/anh_moi/kiem_dot4/gd51_*`, `quay_*`, `gd70_*` (thư mục tạm theo giây) | ~716 thư mục / phần lớn 238 MB, 53 150 file toàn `kiem_dot4` | đầu ra test GD-5.1/7.0 và XEM-7.2 (thư mục theo mốc thời gian, sinh lại) | nên hỏi (giữ `chatluong.py`, `chay*.sh`, `log`, `XEM-2.1_vong1_sao_luu.toml`, ảnh `ảnh chụp thử ★ 7.1.png`, `kiem_7_1_ghi_de.png`) | `kiem_gd_5_1*.rs`, `kiem_gd_7_0*.rs`, `kiem_xem_6_2/7_1/7_2.rs`; 9 biên bản |
| 16 | `kiem/anh_moi/kiem_dot3/app_*_<pid>/` | ~436 thư mục / 52 MB (10 597 file) | thư mục tạm của test GD-4.2/6.1 (tên theo pid) | nên hỏi (biên bản trỏ `kiem_dot3`) | `kiem_gd_4_2.rs`, `kiem_gd_6_1.rs`; 8 biên bản |
| 17 | `kiem/anh_moi/kiem_dot2/tep_*` (tệp thử lưu/giết) | 157 tệp / 28 MB | đầu ra test GD-4.1 và XEM-2.1 (`.tam<pid>_<n>`) | nên hỏi (biên bản trỏ `kiem_dot2`) | `kiem_gd_4_1*.rs`, `kiem_xem_2_1.rs`; 8 biên bản |
| 18 | `kiem/anh_moi/xem_7_1/` | 9 / 29 MB | ảnh 4K thử (`chup_3840x2160.png`, `ngoai_*.bmp`) do `chup_lon.rs` ghi lại | nên hỏi | `crates/xuong-ve/tests/chup_lon.rs` |
| 19 | `kiem/anh_moi/luot_test_3/` (17), `luot_test_2/` (7), `luot_test_1/` (27) | 51 / ~330 KB | log và script lượt test cũ | nên hỏi (`xem_gd.md:230,237` trích `KET_QUA.md` của lượt 1 và 2: nên giữ 2 tệp này) | `xem_gd.md`; lượt 3 không ai trỏ |
| 20 | `kiem/anh_moi/kiem_dot8/bien_ban_truoc_khi_sua/` | 335 / 2,7 MB | bản sao lưu biên bản (cả miền DA, XUAT...) trước đợt sửa 8; không ai trỏ theo đường dẫn | nên hỏi (đây là bản sao duy nhất của biên bản cũ, gồm biên bản miền khác) | không (grep "bien_ban_truoc_khi_sua" 0); chỉ khớp chuỗi nội dung `main.rs.cho` |
| 21 | `crates/xuong-xem/src/main.rs.cho` | 1 / 804 B | main cũ dùng `XemNhanVat::moi`, không build; thay bằng `main.rs` gọi `khoi_chay::chay` | nên hỏi (lib.rs:9 ghi "giữ theo quyết định của người dùng"; `de_xuat_xoa.tsv` dòng 3 cũng đề nghị GIỮ). Nếu xoá: sửa luôn dòng chú thích `lib.rs:9` | `lib.rs:9`, `de_xuat_xoa.tsv`, `07_xuat_kiem.md:239`, biên bản XEM-0.5 và XUAT-7.4 |

Tổng ước: dòng "chắc" khoảng 38 MB (chủ yếu #10, #11); dòng "nên hỏi" khoảng 540 MB (chủ yếu #12-#17). Tổng đề xuất khoảng 580 MB trên 21 dòng. Số file: khoảng 64 000 (do `kiem_dot4`).

## 2. KHÔNG NÊN XOÁ dù trông như rác

| Đường dẫn | Lý do giữ |
|---|---|
| `kiem/anh_chuan/xem/*` (18 tệp, ~6 MB cả `anh_chuan`), `anh_chuan/gd/`, `anh_chuan/kiem/` | ảnh chuẩn, test so với chúng (`so_chuan`, `kiem_xem_chup_tat_dinh`). `DUYET.toml.truoc_*` và `_thay_the/` thuộc miền Kiểm, không đụng |
| `kiem/anh_moi/cho_duyet/` phần của Xem/GD (`xem_*`, `gd_8_1_kich_ban_gia*.bmp`) | nguồn ảnh chuẩn chờ người dùng duyệt; test ghi/so ở đây (`bong.rs`, `nen.rs`, `den.rs`, `kich_ban.rs`...) |
| 4 ảnh `cho_duyet/xem_4_2_bong_v2.png`, `xem_4_2_bong_tren_v2.png`, `xem_4_3_nen_v2.png`, `xem_4_3_nen_khong_bong_v2.png` (~400 KB) | KHÁC byte bản không `_v2` (đã md5). Biên bản XEM-4.2/4.3 ghi đây là "bản vật lý hiện tại" sau đổi nền; md5 đợt 10 (`kiem_dot10/md5_*.txt`) trỏ chúng. Chưa duyệt thì còn là ứng viên. Giữ cho tới khi người dùng duyệt |
| `crates/xuong-ve/tests/dl/do_min5*.txt`, `do_min5_may_ban.txt` | log đo mà test/biên bản đọc làm số liệu |
| `kiem/anh_moi/kiem_dot5/log/do.txt`, `rel_4_2.txt` | bằng chứng đo XEM-4.2 (biên bản trỏ) |
| `kiem/anh_moi/kiem_dot{6,7,8,9,11,12,13}/` (logs cổng, ảnh `that_*`, `hieu_*`) | bằng chứng 4+ biên bản mỗi thư mục; `kiem_dot7` còn là nơi `kiem_dot7_anh.rs` ghi/đọc (5,4 MB) |
| `kiem/anh_moi/kiem_dot10/{RA_SOAT.md,cong_gd.log,cong_xem.log,md5_truoc.txt,md5_sau.txt}` | rà soát toàn miền; md5 là bằng chứng "không đổi ảnh chuẩn" |
| `kiem/anh_moi/{xem_2_1,xem_3_3,xem_4_1,xem_4_2,xem_5,xem_6_2,kiem_xem_3_2}/` | test (`ngoai_man`, `vl_da`, `den`, `bong`, `nen`, `vl_*`, `gizmo`, `kiem_xem_3_2`) ghi/so trực tiếp |
| `kiem/anh_moi/can_mat/`, `go_cai/`, `khoe_dong/` | thuộc miền Mắt (`anh_moi_that.rs` của `xuong-mat-vung`); không phải của miền này |
| `plugins/ffmpeg/` (chỉ `plugin.toml`, 4 KB) | không phải rác: `xuong-ve/src/quay_video.rs`, `tests/kiem_xem_7_2.rs`, `tests/quay.rs`, biên bản XEM-7.3 và XEM-99.1 tham chiếu. (Bản ffmpeg tải về đã được xoá trước đó theo lời người dùng.) |
| Mọi `crates/*/tests/*_v2.rs` (`kiem_xem_2_1_v2/v3`, `kiem_xem_6_2_v2`, `kiem_gd_1_1_v2`, `kiem_gd_3_4_v2`, `kiem_gd_3_5_v2`, `kiem_gd_4_2_v2`) | KHÔNG phải bản bị thay: mỗi cái thêm ca mới cho lỗi đã sửa (đã đọc dòng đầu), không lặp bản v1; biên bản trích 4-16 lần |
| `crates/xuong-bang/tests/bang_cu.rs`, `xuong-ve/src/quay_cua_so.rs`, `xuong-bang/src/bo_cuc.rs` | tên có "cu"/"bo" nhưng đang dùng (cổng GD-3.1, XEM-7.2, GD-3.6) |
| `crates/xuong-cli/src/{khung_rs,lenh_xuat,lenh_kiem}.rs`, `tests/tac_gia_*`, `kiem_gd_9_*` ; `xuong-app/tests/tac_gia_*`, `kiem_gd_*`, `kich_ban*.rs` | đều là code/test đang dùng, không thấy mục chết; test `tac_gia_*` không có trong cổng nhưng là test của tác giả (giữ làm hồi quy) |
| `crates/xuong-xem/` (toàn crate, xem mục 3) | còn dùng |
| `vang/`, `luong/`, `target*` | ngoài phạm vi, thuộc miền khác hoặc dựng lại |

## 3. Đánh giá riêng

### `crates/xuong-xem/src/main.rs.cho`
- 804 B, ngày 2026-12-10. Là phiên bản `main.rs` đầu tiên (gọi trực tiếp `xuong_xem::ve::chay(Box::new(XemNhanVat::moi(tep)))`), đã bị `main.rs` hiện tại (387 B, chỉ gọi `khoi_chay::chay`) thay.
- Không có `[[bin]]`/`mod` nào trỏ tới nó (đuôi `.cho` nên Cargo bỏ qua). Không test, không cổng nào đọc.
- Giữ lại chỉ vì `lib.rs:9` ghi "giữ theo quyết định của người dùng" và `kiem/de_xuat_xoa.tsv` đã khuyến nghị GIỮ. Kết luận: mức "nên hỏi"; nếu người dùng đồng ý xoá thì sửa thêm dòng chú thích `lib.rs:9`.

### Phần "crate `xuong-xem` cũ" (quyết định D3: "giữ nguyên tới cuối dự án")
Cụ thể (70 file, 485 KB):
- Thư viện: `src/{da,hoat,kieu,gia,ung_dung,ung_dung_nap,khoi_chay}.rs`, `src/doc/{hoat,kiem,luoi,mod,nhip,xuong}.rs`, `src/ve/*` (17 file: canh, chup, cua_so, may_quay*, vong, thiet_bi, duong/luoi `.wgsl`...), `src/bang/*` (7 file); `examples/thu_ve.rs`; 27 test.
- Còn được dùng bởi:
  1. `xuong-ve` dev-dependency, chỉ cho `examples/so_cu.rs` (dùng `xuong_xem::{doc,gia,da,hoat}`) và các cổng XEM-1.1, 1.4 (`cargo check --examples`);
  2. cổng `kiem/cong/xem.toml` mục XEM-0.1 đến 0.5 (chạy `-p xuong-xem --test doc, da, hoat, kiem_doc_lap*, --lib`...);
  3. exe `xuong-xem.exe` release của người dùng (và gói `phat_hanh/`: `goi_can.py`, `goi_gom.py`, `goi_thu.py` nhắc xuong-xem);
  4. `xuong-app/Cargo.toml:7-8` ghi bin tạm `xuong-app`, "đổi thành `xuong-xem` khi gỡ crate cũ — việc gỡ phải hỏi người dùng".
- Kết luận: KHÔNG xoá thư viện lẫn test. Không file nào trong crate chết riêng lẻ ngoài `main.rs.cho`. Gỡ nguyên crate chỉ làm được sau khi: XEM-1.1/1.4 có ảnh chuẩn thay `so_cu`, XEM-0.x có biên bản/bản thay trong `xuong-glb` + `xuong-da`, và người dùng chấp nhận bỏ exe `xuong-xem` cũ. Ghi vào danh sách "hỏi người dùng cuối dự án".

### `kiem/anh_moi/kiem_dot8/bien_ban_truoc_khi_sua/`
335 tệp (2,7 MB) là bản sao lưu toàn bộ `kiem/bien_ban/*.toml` ngày trước đợt sửa 8 (có cả DA-*, XUAT-*, XEM-*...). Không có script/cổng nào đọc; không có tài liệu nào trỏ đường dẫn. Nhưng nó là bản chép duy nhất của biên bản trước đợt sửa (hữu ích để đối chiếu "đạt rồi sửa lại"). Mức "nên hỏi", rủi ro thấp, lợi ích thấp (2,7 MB): khuyến nghị giữ trừ khi người dùng cần dọn.

### 4 ảnh `cho_duyet/xem_4_2_*_v2.png`, `xem_4_3_*_v2.png`
Không phải bản trùng: khác byte với bản không `_v2` (md5 đã so; bản không `_v2` trùng ảnh chuẩn `anh_chuan/xem/*`). Biên bản XEM-4.2/4.3 nêu rõ đây là bản "vật lý hiện tại" (sau đổi nền/bóng), cần người dùng duyệt. Không code đọc chúng, nhưng md5 đợt 10 và biên bản trỏ tới. Đề xuất: GIỮ đến khi người dùng quyết duyệt hay loại; không đưa vào danh sách xoá.

### `kiem/anh_moi/kiem_dot10/{a,_bang_b.md,them_vong.py,g.glb,c.png}`
Năm tệp nháp mà `xem_gd.md:93` đã liệt kê "không xoá, chờ người dùng". Đều không ai tham chiếu trong code, cổng, biên bản. `a` rỗng (0 B); `g.glb`, `c.png` là đầu ra thử; `them_vong.py` là script nháp (đã chạy xong, đã thêm vòng vào biên bản); `_bang_b.md` đã gộp vào `RA_SOAT.md`. Tổng 41 KB. Đề xuất xoá cả năm (mức chắc). Giữ `RA_SOAT.md`, `md5_*.txt`, `cong_*.log`.

## 4. Quét code: không thấy mã chết

Đã kiểm trong `xuong-{xem,ve,bang,app,cli}`: không có tệp `.bak`, `.orig`, `.old`, `.tmp`, `.log` hay `.rej`; chỉ có `main.rs.cho`. Các tệp tên `_cu`, `_v2` đều đang dùng. Không có tệp ảnh nhị phân nằm trong `crates/` (không có .bmp/.png/.glb). `xuong-cli` (`khung_rs.rs`, `lenh_xuat.rs`, `lenh_kiem.rs`, `tac_gia_*`, `kiem_gd_9_*`) và `xuong-app` đều khớp với cổng hoặc biên bản. Vài test không nằm trong cổng nhưng có biên bản trỏ (ví dụ `kiem_dot6_ve_*`, `kiem_xem_7_3`, `kiem_nhom_anh_vl`); các test `gd_7_*`, `vo_*`, `thu_vien_*`, `khoa_cai_dat`, `tac_gia_*` của `xuong-app` không có cổng lẫn biên bản trỏ tên, nhưng là test hồi quy chạy trong `cargo test`, không đề xuất xoá.
