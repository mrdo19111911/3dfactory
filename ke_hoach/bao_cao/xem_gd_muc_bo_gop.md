# Miền Xem + Giao diện: rà các mục "bỏ / gộp" và việc "để sau" (2026-12-12)

Chỉ đọc, không sửa gì ngoài tệp này. Nguồn: `CHECKLIST.md`, `06_xem_giao_dien.md`, `bao_cao/xem_gd.md`, `kiem/bien_ban/*.toml`, `kiem/anh_moi/kiem_dot10/RA_SOAT.md`, `bao_cao/xuat_kiem.md`.

## A. Năm mục ở trạng thái "bỏ" của miền (XEM-*; GD-* không có mục nào bỏ/gộp)

Chỉ có 5 dòng, đều là mục XEM bị gộp hoặc chuyển miền theo `KIEN_TRUC.md` quyết định #2 (bỏ crate `xuong-gan-da`, đọc GLB về `xuong-glb`). Không có mục GD nào bỏ.

| Mục | Phân loại | Mục nhận | Bằng chứng mục nhận đã phủ tiêu chí |
|---|---|---|---|
| XEM-1.2 Chuyển gắn da CPU | (a) gộp | DA-1.2 | `bien_ban/DA-1.2.toml` ket_luan = dat (2026-12-10): golden <= 2e-5 m, trùng bản cũ từng bit, LBS <= 2 ms; test `xuong-da` (`kiem_da_1_dot2`, `lbs`). Cổng XEM-0.2 vẫn chạy `xuong-xem --test da` (bản cũ còn). |
| XEM-1.3 Chuyển đọc GLB | (a) chuyển | XUAT-8.1 (`xuong-glb`) | `bien_ban/XUAT-8.1.toml` dat vòng 2 (2026-12-11): fuzz 100 000 biến thể x doc/doc_bo, test `doc`, `doc_hong`, `doc_vang`. Tiêu chí "NhanVat người thật trùng bản cũ" do test `xuong-glb/tests/doc.rs` giữ. Chỉ lệch tên (`xuong-doc-glb` -> `xuong-glb`, đã ghi trong XEM-1.0). |
| XEM-2.2 so ảnh + ghi PNG | (a) gộp | KIEM-1.5 (`xuong-anh`) | `bien_ban/KIEM-1.5.toml` dat vòng 2: 1 điểm lệch -> 1/(W.H); PNG khứ hồi; chặn PNG bom (cỡ khai 100000^2 -> Err <= 0,1 ms). Dùng thật ở XEM-2.3, 7.1 (phụ thuộc KIEM-1.5 và đều dat). |
| XEM-3.1 Đọc UV, ảnh, vật liệu | (a) chuyển | XUAT-8.2 | `bien_ban/XUAT-8.2.toml` dat vòng 2: GLB tự dựng UV + PNG 4x4 đọc đúng, `doc_vat_lieu`, `doc_vat_lieu_hong`, `doc_quan_ao`; fuzz chung với XUAT-8.1. |
| XEM-8.2 Gắn da đa luồng | (a) rồi (c) | DA-1.9 -> chính DA-1.9 bị BỎ | XEM-8.2 gộp vào DA-1.9, nhưng DA-1.9 bị người dùng bỏ ngày 2026-12-12 ("tập trung làm da thôi, mấy cái kia bỏ qua", `bao_cao/xuat_kiem.md` dòng 1). `bien_ban/DA-1.9.toml` vòng 2: `truot` (500k/8 luồng đo 3,59-4,07 ms, 4/5 lượt <= 4 ms; trùng bit và an toàn bộ nhớ đã đạt). Xem ghi chú dưới: coi là (c). |

Phân loại tổng:
- (a) gộp vào mục khác, mục nhận đã phủ tiêu chí: 4 mục (XEM-1.2, 1.3, 2.2, 3.1).
- (b) thật sự chưa làm: 0 mục từ nhóm "bỏ/gộp".
- (c) bỏ có lý do còn hiệu lực: 1 mục (XEM-8.2, qua DA-1.9). Lý do: người dùng chọn ưu tiên da; LBS 1 luồng đã đạt (0,82-0,92 ms ở 36k đỉnh), đa luồng chỉ cần khi 500k đỉnh. Hậu quả duy nhất: tiêu chí "500k đỉnh/8 luồng <= 4 ms" không còn ai giữ; không ảnh hưởng app (nhân vật 36k đỉnh). Mở lại nếu cần: công thấp-vừa (1 agent-lượt, vì mã đã có `xuong-da/src/{be_luong,song_song}.rs` và chỉ còn vấn đề đuôi p90).

## B. Việc "để sau" khác của miền (từ `xem_gd.md` và `RA_SOAT.md`)

Cột "kiểu": (b) thật sự chưa làm; hoặc ghi chú chờ. "Công" tính agent-lượt (1 lượt = 1 agent viết + 1 lượt test chung). Độ khó T/V/C = thấp/vừa/cao. "Phụ thuộc": M = miền khác, D = dữ liệu thật, N = người dùng.

### B1. Mục đạt nhưng còn phần chờ (từ RA_SOAT mục (c))

| Mục | Còn thiếu | Phụ thuộc | Công | Khó |
|---|---|---|---|---|
| XEM-8.1 trượt (đo <= 10 % cần máy rảnh) | chạy lại khi máy rảnh; tiêu chuẩn giữ nguyên | máy rảnh (N báo khung giờ) | 0,3 lượt đo | T (nếu chập chờn kéo dài: V, thêm "min 5 lượt" đã có) |
| GD-8.1 biên bản cũ "truot" | ghi biên bản vòng mới (cổng đã đạt) + ảnh chuẩn `gd_8_1_kich_ban_gia_v2.bmp` chờ duyệt | N (duyệt ảnh) | 0,2 lượt | T |
| Ảnh chờ duyệt: XEM-3.3, 4.1, 5.1, 5.3, 5.4, GD-7.1, 7.4 | người dùng duyệt `kiem/anh_moi/cho_duyet/*` thành ảnh chuẩn | N | 0 (chỉ người) + 0,2 lượt chuyển ảnh | T |
| XEM-5.1 nguồn tóc sợi thật | nguồn lọn tóc thật (hiện khối đều/dữ liệu giả) | M (TOC) | 1 lượt khi có nguồn | V |
| XEM-8.3 bật feature `gpu` trong `xuong-app` | nối `xuong-ve = { features=["gpu"] }`; đo 1M đỉnh trên GPU thật | M (điều phối) + máy có GPU | 0,5 lượt | T-V |
| GD-7.1 | tầng Thân với NGUON thật; mở mẫu <= 3 s; `app_mac_dinh.png` | M (NGUON), D, N | 1 lượt | V |
| GD-7.3 | khuỷu 120 độ người thật; xương phụ nướng | M (DA, NGUON), D | 1 lượt | V |
| GD-7.4 | rig mặt thật 150-200 xương; "nhìn theo, chớp" (`ghep/mat.rs:5` ghi chưa nối); ảnh cười | M (MAT), N | 2 lượt | V-C |
| GD-7.5 | kho tóc/vải thật; tóc/áo theo tư thế (12/192 đỉnh áo xuyên 28,8 mm khi gập khuỷu). Phần TOC-3.8, VAI-3.5 đã BỎ theo lời người dùng, nên phần này gần như treo | M (VAI, TOC), D | 2 lượt nếu mở lại | C |
| GD-7.6 | tóc/áo chưa vào tệp xuất | M (Xuất) | 1 lượt | V |
| GD-2.3 | số đo người thật (p95 núm mặt/tóc/thân); cổng chập chờn khi máy tải | D, chờ GD-7.x thật | 0,5 lượt | T |
| GD-8.1 trên người thật; GD-9.1, 9.2 nguồn `.npz` thật (hiện "người giả") | chờ NGUON-4.5 | M (NGUON), D | 1 lượt | V |
| XEM-2.1 so ảnh cửa sổ vs ngoài màn hình <= 0,1 % | chưa có test | không | xem B2 #2 | T-V |
| GD-2.1 tài liệu `LenhXem` lệch `tang.rs` | GD chốt một bên, sửa tài liệu hoặc code | không | 0,2 lượt | T |
| Mục khung XEM-0.1/0.2/0.3, GD-0.1/0.2 chưa có biên bản | 5 biên bản cho mục "xong từ trước"; XEM-0.1 test `doc` tự bỏ qua phần người thật 36 030 đỉnh nếu thiếu tệp | không | 1 lượt kiểm độc lập | T |

### B2. 15 lỗ hổng tiêu chí chưa có phép thử (RA_SOAT mục (d))

Ưu tiên theo "làm được ngay bằng dữ liệu giả, không phụ thuộc miền khác".

| # | Lỗ hổng | Phụ thuộc | Công | Khó | Ghi chú |
|---|---|---|---|---|---|
| 1 | Ngưỡng thời gian chỉ chấm release, cổng chạy debug (XEM-2.3, 4.2, 7.1, 5.1, 8.3; GD-5.1, 2.3, 7.0/7.3/7.4) | không | 1 lượt | T | thêm mục cổng `cargo test --release -p ... --test ...` (luật cho phép) |
| 2 | XEM-2.1 cửa sổ vs `ve_ngoai` <= 0,1 % | không | 0,5 lượt | V | cửa sổ ẩn (`XUONG_XEM_AN_CUA_SO=1`) với cảnh giả; nhớ lỗi treo ~1/6 lần chạy đầu |
| 3 | XEM-1.1/1.4 so 4 ảnh chuẩn thật (chỉ chạy tay) | không | 0,5 lượt | T | chạy exe debug ẩn 4 lệnh, so 2/255 |
| 4 | `.png` qua `xuong-xem.exe` ra BMP (exe release người dùng bản cũ) | N (build lại exe) | 0,2 lượt | T | đã sửa ở bản debug; HUONG_DAN:67 phải khớp |
| 5 | GD-4.1 `bam_nguon` không tính/kiểm | không | 0,5 lượt | T-V | nguồn giả 2 bản -> mở lệch phải báo |
| 6 | Chuột/bàn phím thật winit -> egui (đổi cỡ, 0x0, mất focus, nhả ngoài cửa sổ) | không | 1-2 lượt | V-C | cần giả `WindowEvent` hoặc cửa sổ ẩn |
| 7 | DPI khác 100 % (1,25/1,5/2) cho GD-3.6 | không | 0,5 lượt | T | `set_pixels_per_point` trong `ctx_moi()` |
| 8 | GD-7.4 nhìn theo/chớp (chưa nối) | M (MAT) | xem B1 | V-C | |
| 9 | GD-7.2 "xem GLB, nạp lại nóng" trong app (app chưa mở GLB, biên bản "dat" không tách bạch) | M (xuong-glb dùng được, nối tay) | 1 lượt nối + 0,5 lượt test | V | HUONG_DAN:16-18, 37 đang nói sai |
| 10 | Xuất nền bị tắt ngang để lại `.tam` dở | không | 0,5 lượt | V | tiến trình con bị giết giữa chừng |
| 11 | CLI `xuong xuat` tên có `:` -> mã 1, để lại tệp rỗng (luồng NTFS) | không | 0,3 lượt | T | `ghi_tep` chặn thêm ký tự cấm |
| 12 | "không ghi đè" chỉ đúng ở CLI; app đè khi 2 app cùng thư mục (30/30 vòng còn 1 tệp; test `#[ignore]`) | không | 0,5 lượt | V | `cho_de = false` ở nút Xuất + đưa test vào cổng |
| 13 | `ve_ngoai` kho theo địa chỉ ứng dụng, rò tối đa 8 kho | không | 0,3 lượt | T | test tạo/huỷ 100 lần |
| 14 | `example bang -- tao_than` chưa từng chạy | không | 0,3 lượt | T | |
| 15 | Biên bản/cổng lệch (XEM-0.x, GD-8.1; cổng XEM-2.1 không chạy v2/v3; cổng XEM-1.1 trước đợt 10) | không | 0,5 lượt | T | trùng B1 hàng cuối |

Tổng ước: lỗ hổng làm được ngay (1-3, 5, 7, 10-15) khoảng 6-7 agent-lượt, khó thấp-vừa. Có thể gộp 3 lượt song song (ve / app+bang / cli).

### B3. Lỗi nhẹ còn tồn (`xem_gd.md` C2, đợt sau RA_SOAT)

| Lỗi | Công | Khó |
|---|---|---|
| `vat_lieu.rs:178` `Nen::default()` vẫn `TroiCu` (test kiểm cũ dùng mặc định) | 0,2 | T |
| `chung.wgsl:141` mã hoá sRGB trước MSAA resolve (mép tóc mảnh tối: 50 % ra 124 thay vì ~186) | 0,5 | V (đổi toàn bộ ảnh chuẩn dùng MSAA) |
| `den.rs:52` cường độ vô cực = 0 (đã "giữ hợp đồng test cũ") | 0,1 | T |
| `ngoai_man.rs:150` trần 8 kho | 0,3 | T |
| `gizmo_keo.rs` vòng nhìn đúng cạnh sai tới 8,79 độ (mơ hồ hình học) | khó sửa triệt để | V-C |
| `ung_dung_chon.rs:29` gizmo lệch cỡ sau cuộn chuột tới sự kiện kế (cần `cua_so.rs` báo máy quay đổi) | 0,3 | T-V |
| `chon.rs:96` kéo ra về đúng điểm vẫn tạo 1 bước hoàn tác (4,5e-8) | 0,1 | T |
| `toc_soi.wgsl:60-67` hạt lấp lánh khi xoay (băm theo điểm ảnh, nên theo mã sợi) | 0,3 | V |
| `ghep/toc_vai.rs:67-69` toàn món lạ -> áo dự án trước còn hiện; `ung_dung.rs:155` tầng Xuong lỗi mà `xuat_tep` vẫn Ok | 0,3 | T |
| `xuong-app` cửa sổ ẩn treo ~1/6 lần chạy đầu (nghi `cua_so.rs:30,97`, `man_hinh.rs:33`) | 1 | C (chưa rõ nguyên nhân) |
| XEM-8.4 đổi 10 % đỉnh rải rác ghi 99,3 % bộ đệm; XEM-0.4 nút gạt trùng tên bị gộp; XEM-3.2 không tách đỉnh kiểu MikkTSpace; GD-2.2 huỷ ở mức tầng | 1 gộp | V |
| Nhãn "(debug)" in sai khi chạy `--release` (`kiem_gd_3_2`, `kiem_xem_2_3`) | 0,1 | T |
| File gần ngưỡng: `bo_do.rs` 264, `ngoai_man.rs` 259, `canh_ve.rs` 256, `kho_luoi.rs` 249 (dưới 300 nhưng trên đích 200) | không bắt buộc | T |
| Kế hoạch `06_xem_giao_dien.md` cần đổi tên `canh_gia`->`luoi_gia`+`UngDungGia`, `do.rs`->`bo_do.rs`; HUONG_DAN dòng 16-18, 37, 67 | 0,2 | T |

Tổng ước lỗi nhẹ: khoảng 5 agent-lượt, phần lớn thấp.

## C. Kết luận ngắn

- 5 mục bỏ/gộp của miền: không có mục nào "thật sự chưa làm". 4 mục gộp có bằng chứng đạt ở mục nhận; XEM-8.2 chết theo DA-1.9 (người dùng bỏ).
- Việc còn lại của miền chủ yếu: chờ dữ liệu/miền khác (GD-7.x, 9.x, XEM-5.1) và ảnh chờ người dùng duyệt; việc làm được ngay là nhóm 15 lỗ hổng (khoảng 6-7 lượt) và lỗi nhẹ (khoảng 5 lượt).
