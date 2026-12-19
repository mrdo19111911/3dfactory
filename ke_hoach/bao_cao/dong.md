# Báo cáo miền CHUYỂN ĐỘNG (DONG) — cập nhật 2026-12-12 (xong đợt 8.1; 8.2 chờ người dùng duyệt ảnh)

## CÂU HỎI CẦN QUYẾT — ĐỌC TRƯỚC
1. (ĐÃ TRẢ LỜI 2026-12-12, xem mục Trạng thái) NGƯỜI DÙNG duyệt ảnh bằng mắt: mở `kiem/anh_moi/cho_duyet/dong_8_2_xem.html`; ghi chú ở `dong_8_2_ghi_chu.md`. File: `dong_8_2_{di_bo,tho,thu_bien_do,dung_nghi,chay,ngoi,quay_nguoi,ngoi_tay_tu_nhien}.svg`.
2. NGƯỜI DÙNG chọn kiểu ngồi: bản A (mặc định, đạt ngưỡng trọng tâm, tay đưa ra trước tới 150°, trông như sắp nhảy cầu) hay bản B (tay ≤ 90°, tự nhiên hơn, nhưng trọng tâm ra sau gót 8,6 mm trong 20 khung — tức phải nới thước trọng tâm cho ngồi). Tra tài liệu người thật: chỉ có định tính (người trẻ lúc rời/chạm ghế trọng tâm thường ở sau gót), chưa có số.
3. Quay người trên khung thật khuỵu gối tới 52° giữa clip (khung thật đứng rộng 0,40 m; người kiểm tính mức hạ hông tối thiểu 85,0 mm, bộ sinh dùng 85,4). Có chấp nhận không, hay cho đặt bước chụm hơn?
4. Câu cũ (không chặn): bảng de Leva và bảng giới hạn khớp 55 xương là chép tay — ai đối chiếu tài liệu gốc?

## Đợt refactor (2026-12-14 tối) — người dùng qua điều phối: "giờ refactor đi"
TRẠNG THÁI: XONG. Chỉ dời chỗ mã, 6 file src → 13 file (1637 → 1698 dòng, +61 dòng `mod`/`use`/`pub use`/chú thích đầu module). Không xoá gì, không đụng test/`lib.rs`/`Cargo.toml`/`vang/`.
- `xuong-dong/src/gioi_han.rs` 274 → 139 + `gioi_han_kep.rs` 147; `gia.rs` 256 → 200 + `gia_dong.rs` 65.
- `xuong-dong-nhap/src/bvh_doc.rs` 255 → 170 + `bvh_doc_khop.rs` 92.
- `xuong-dong-tron/src/chuyen_tiep.rs` 300 → 166 + `chuyen_tiep/quan_tinh.rs` 96 + `luat_dai.rs` 55.
- `xuong-dong-do/src/gia_toc.rs` 288 → 160 + `gia_toc/gai.rs` 136 (`trung_vi` dời nguyên văn, không gom).
- `xuong-dong-tac/src/chay.rs` 264 → 167 + `chay/hong.rs` 105.
- Sao lưu: `ke_hoach/bao_cao/refactor_sao_luu_2026-12-14/dong/crates/…`.
- Kiểm độc lập: mọi thân hàm giống từng dòng; dòng lệch chỉ là `use`/`mod`/`#[path]`/`pub use`/`//!`; chỉ thêm `pub(super)`, không lộ thêm ra ngoài crate; đường dẫn công khai cũ còn đủ. Lỗi tìm thấy: 3 cặp file bị đổi kiểu kết thúc dòng → đã sửa gom (sha256 sau chuẩn hoá trùng).
- Cổng miền sau tách: 39/40 đạt lượt đầu; DONG-99.1 trượt vì `xuong-kiem.exe` bị tiến trình miền khác giữ (Access is denied), chạy lại riêng ĐẠT. Sau sửa kết thúc dòng: `xuong-dong` 89 qua/3 ignored, `xuong-dong-nhap` 72/7, `xuong-dong-do` 126/0, `xuong-dong-tron` 75/0 (trước sửa gom), 0 đỏ. CHƯA chạy lại cả cổng 40 mục sau lần sửa kết thúc dòng (chỉ đổi `\r\n`).
- Danh sách "bỏ được": `bo_duoc_dong_2026-12-14.md` (quét theo tên, chưa qua compiler).

## Đợt DONG-0.1 (2026-12-14) — người dùng cho phép qua điều phối: "đồng ý, sửa đi", "okie, accepted, please keep going"
TRẠNG THÁI: XONG. Cổng miền 40/40 ĐẠT. Biên bản `DONG-0.1.toml` `[kiem_lai_2026_12_14]` = "dat"; `DONG-3.1.toml` `[sinh_lai_bang_2026_12_14]`. Không còn agent hay cargo của miền.
- Nguyên nhân test `test_dong_khuyu::test_that_da_khuyu_va_khoang_ho_tay_hong` đỏ: 12-10 `_dong_di.py::_tay` đổi sang `q_gap(lech=0)`, cẳng tay bớt xoắn ~41°, bàn tay lún đùi; hằng `TAY_NGOAI` 8° không được chỉnh lại.
- Sửa: `bo_xuong/_dong_di.py` `TAY_NGOAI` 8° → 9° (+ chú thích); Rust `xuong-dong-tac/src/di_bo/tay.rs:14` 8° → 9°. Không sửa test, không nới ngưỡng 5 mm.
- Số (kiểm độc lập đo lại): hở tay–hông −2,483 → +7,837 mm; `bo_xuong/tests` 210/1 → 211/0; `sinh_dong.py --kiem` 12/27 → 27/27 mới.
- Sinh lại 15 npz (`--chi khop,vai,di,di_buoc,tho,thu`) + `KHOA.md`. 9 `di_bo_*`: chỉ tay đổi (≤ 11 mm), do 9° (ép 8° trùng bản cũ 1,8e-15). `khop_chot_sau`, `vai_chot_sau`, 2 `thu_bien_do_*_chot_sau`: đổi do nguồn sửa 12-10 14:52 sau lần sinh 14:16, KHÔNG do 9° (ép 8° trùng bit bản mới). 2 `tho_*`: chỉ đổi mô tả. 12 npz còn lại giữ bit.
- Lộ thêm: bảng `DU_LIEU` nhúng trong `tests/kiem_3_1.rs` sinh lúc 8° → DONG-3.1 đỏ (9,03 mm / 0,02 mm). Đã sinh lại từ Python 9° (script tái lập bảng cũ từng ký tự khi ép 8°); ngưỡng không đổi.
- Sao lưu (chưa xoá): `bo_xuong/_dong_di.py.truoc_dong01_2026-12-14`; `di_bo/tay.rs.truoc_dong01_2026-12-14`; `tests/kiem_3_1.rs.truoc_dong01_2026-12-14`; `vang/dong/_truoc_dong01_2026-12-14/` (34 file). Script nháp: scratchpad `dong01\`, `chan_doan_01\`, `kiem_dong01\`.
- Tồn: 4 test `#[ignore]` "chờ Python chốt" (`khop::so_golden_chinh_thuc`, 2 ở `xuong_don.rs`, `thu_bien_do.rs`) chạy `--ignored` đều qua nhưng CHƯA gỡ `#[ignore]` (ngoài phép); đáp án Da `do_khuyu_dibo_f15/f31` và Xuất `nguoi_k8`/`nguoi_phu` do hai miền đó tự sinh lại; dòng "CU theo file nguồn" của `--kiem` chỉ là thông tin; `dung_nghi.rs:27` và `xuong-dong/src/tay.rs:10` vẫn 8° (khớp Python `q_ha_tay`, không đổi).

## Đợt mở lại (2026-12-12 tối → 12-13) — người dùng: "làm thôi" (FBX thật + video)
TRẠNG THÁI (2026-12-13): ĐÓNG ĐỢT. Sửa gom đã biên dịch, test + cổng chạy xong, kiểm độc lập vòng 2 ĐẠT cho 8.2 (`DONG-8.2.toml` `[sua_sau_kiem]`, `[vong_2_fbx_that]`). Không có agent hay lệnh cargo nào của miền đang chạy.
- Kết quả chạy: `xuong-dong-nhap` 0 đỏ (6 test `#[ignore]`); `--include-ignored` chỉ `fbx_that_kenney_run` đỏ ("0 < 4 khoảng chạm"); `xuong-dong-tac` 35 binary, 120 qua, 0 đỏ (debug, 38 phút); 4 crate còn lại xanh (lượt trước sửa gom, không đổi mã); cổng DONG-8.2 lệnh mới ĐẠT bằng chạy thật (13,6–16,3 s), trỏ Blender sai thì TRƯỢT; cổng miền 40 mục: **39 đạt / 1 trượt (DONG-0.1)**; không file nào > 300 dòng.
- Phá thử vòng 2: Blender sai đường dẫn + bắt buộc → đỏ; exe không phải Blender → đỏ kể cả không bật bắt buộc; đổi băm nguồn của một npz bvh → `--kiem` báo cũ (không nới). Chưa phá thử được: thư mục FBX rỗng (test không có biến trỏ).
- **DONG-0.1: người kiểm đổi biên bản thành "truot"** (`[kiem_lai_2026_12_13]`), theo đúng chữ tiêu chuẩn. Vế đạt: ≥ 12 npz (có 27), đủ nhóm, có ngày + sha256, đổi trục. Vế CHƯA đạt: "sinh lại khi sha256 đổi" — 15/27 npz cũ (13 `*_chot_sau` + 2 `tho_*`) vì 4 file nguồn `bo_xuong` đổi sau khi sinh; "pytest xanh trước khi sinh" — `test_dong_khuyu::test_that_da_khuyu_va_khoang_ho_tay_hong` đỏ (ho = −0,00248, cần > 0,005). Cổng không chặt hơn tiêu chuẩn. Để xanh: miền sở hữu `bo_xuong` làm xanh test đó → sinh lại 15 npz ra file mới → so bit → bỏ `#[ignore]` của 1.2. Miền DONG không được sửa `bo_xuong`. Biên bản cũ (12-10) ghi "dat" là coi các npz tạm là không chặn — lệch với cổng, nay đã sửa cho khớp.
- Ghi nhẹ: `--kiem` trên cp1252 cần `PYTHONIOENCODING=utf-8`.
- **FBX thật (8.2)** — nguồn: Kenney "Animated Characters Protagonists" 1.2, CC0, `ngoai/kenney_protagonists/` (walk/run/idle.fbx, `NGUON.md` có SHA-256). Là animation keyframe làm tay (Kenney xuất bằng Blender 2.79/2.80), KHÔNG phải mocap. Mixamo/Rokoko/AMASS/ActorCore bỏ qua vì cần tài khoản.
  - Lỗi FBX thật lộ ra và đã sửa trong `cong_cu/fbx_sang_bvh.py`: nhiều take (Blender gán take 2 khung) → chọn take dài nhất / `--action`; tư thế nghỉ = khung đầu clip → `--nghi-action` lấy tư thế T từ take "Targeting Pose" (người kiểm xác nhận không phải mẹo che lỗi: bỏ cờ thì idle chìm 52 mm, vượt giới hạn 171°).
  - Số (khung thật A, 60 fps): lệch khớp BVH↔FBX 0,002–0,007 mm (người kiểm đo lại độc lập); T-trượt trước → sau 6.5: walk 4,636 → 0,560 mm, idle 10,733 → 0,278 mm (ngưỡng 3 mm, không đổi); chìm 0; vượt giới hạn sau 6.5 = 0; 32/58 xương ánh xạ, đủ 17 xương VRM bắt buộc (26 xương còn lại là điều khiển IK/`_end`).
  - Kiểm độc lập (`DONG-8.2.toml` `[fbx_that]`): ĐẠT theo chữ kế hoạch với walk + idle. TỒN: clip run 0 khoảng chạm (chưa đo được, test `#[ignore]` đỏ); walk chỉ đo T-trượt trên 17/64 khung và phụ thuộc tốc độ mặt đất tự ước; sau 6.5 walk có 60/64 khung bay, gia tốc 84 → 241 m/s²; cả ba clip FAIL `khung_bay` theo thước 8.1 (ngoài tiêu chuẩn 8.2); chưa thử mocap thật, rig Maya/Mixamo, file đơn vị cm.
  - Sửa gom sau kiểm (`[sua_sau_kiem]`, CHƯA biên dịch): `tests/fbx_that.rs` + `fbx_that_chung/mod.rs` hết "bỏ qua" khi Blender lỗi (trước đó xanh giả), thêm `DONG_FBX_BAT_BUOC=1`; cổng DONG-8.2 trong `kiem/cong/dong.toml` đổi từ `dir` sang chạy thật test FBX (siết); `NGUON.md` sửa chữ.
  - Ảnh CHỜ NGƯỜI DÙNG DUYỆT: `kiem/anh_moi/cho_duyet/dong_8_2_fbx_that_{walk,idle,run}.svg`.
- **Video → BVH** (công cụ ngoài, không thuộc checklist; YOLO AGPL-3.0 → không đóng gói vào app; không crate Rust nào phụ thuộc): chạy được trên 2 video thật public domain (`ngoai/video_thu/`: TUG của CDC 16 s; Muybridge 1887); BVH đọc thẳng bằng bộ nhập Rust (`tests/video_bvh.rs` xanh; người kiểm phá thử NaN/thiếu xương/lộn ngược đều đỏ). Số đáng tin: hệ số biến thiên độ dài xương 8,1 % / 3,6 %; lệch trái/phải cẳng tay 18 % / 48 %; tốc độ 33,6 khung/s cả chuỗi. Số KHÔNG có nghĩa (người kiểm): sai số chiếu lại (so với chính đầu vào), trượt chân (lẫn chuyển động camera), ca chuẩn tổng hợp (YOLO chỉ nhận 29 % khung; MPJPE 104 mm chỉ tham khảo). Không có đáp án 3D thật nên chưa đo được sai số 3D tuyệt đối. Lưu ý giấy phép: trọng số MotionBERT huấn luyện trên Human3.6M (phi thương mại). Ảnh CHỜ DUYỆT: `dong_video_{tug,muybridge,ca_chuan}.png` + `dong_video_ghi_chu.md`. 4 video tải về không dùng (~102 MB) nằm ở `ngoai/video_thu/_bo_di/`, chưa xoá.
- **Giấy tờ**: `dong_0_1_ton.md` (cổng 0.1: sau khi sửa phép kiểm báo cũ oan ở `vang_py/_sinh_dong_kiem.py`, 12/27 npz mới; 15 npz chờ `bo_xuong` làm xanh `test_that_da_khuyu_va_khoang_ho_tay_hong`, hiện `ho = −0,00248` cần > 0,005); `dong_lam0.md` (λ0 = asin(w·f), `crates/xuong-dong/src/khop.rs:46-58`: độ lệch ngang của khuỷu lúc nghỉ; khung thật −23,70° hạ tay 0, −23,63° hạ tay 45; công thức "−23,7° + góc hạ tay" là SAI — người kiểm xác nhận); `dong_de_xuat_xoa.md` (đề xuất, KHÔNG xoá gì: chắc ≈ 3,5 GB, tối đa ≈ 8,3 GB); mô tả cổng 0.1/5.5/7.5/8.1/8.2 trong `kiem/cong/dong.toml` đã sửa chữ lỗi thời.
- **Test lượt này** (trước sửa gom): `xuong-dong-nhap`, `xuong-dong`, `-ik`, `-tron`, `-do` xanh, 0 đỏ; `xuong-dong-tac` DỞ (hơn 10 binary qua, kẹt ở `kiem_gai`); cổng 40 mục CHƯA chạy. Không file nào quá 300 dòng.
- **VIỆC CÒN LẠI khi máy rảnh** (một lệnh cargo một lúc): `cargo test -p xuong-dong-nhap --offline`; cổng `--muc DONG-8.2` (lệnh mới); `cargo test -p xuong-dong-tac --offline`; cổng miền 40 mục (kỳ vọng 39/40); cập nhật `[sua_sau_kiem].ket_qua_chay`; một vòng kiểm độc lập lại cho phần sửa gom.

## Trạng thái cũ (2026-12-12 chiều, chốt gọn — người dùng dồn việc sang miền Da)
- Không có gì đang chạy. Miền không mở việc cargo mới cho tới khi được gọi lại.
- ĐẾ CHÂN THẬT (điều phối quyết 2026-12-12) — XONG, kiểm độc lập vòng 4 ĐẠT (`DONG-8.1.toml` `[vong_4]`, `[vong_4b]`, `[doi_cach_cham.de_that_2d]`):
  - Cũ → mới: thêm chấm bao lồi 2D với đế thật (4 điểm mỗi chân từ `xuong_nguon::de_chan`), 0 mm, cho `dung_nghi`, `tho`, `ngoi` (tới lúc chạm ghế), `quay_nguoi`; thước trục trước–sau giữ song song (chỉ thêm kiểm). Khung không có đế (khung giả) chấm như cũ, in "không có đế — 2D không chấm". Khung thật thiếu đế → FAIL `thieu_de`.
  - Số trước/sau: `dung_nghi` 2D 14,8 → 0 mm (makima: gót 52,9 mm, mũi 81,9 mm). Ghế 0,40 (6,27/7,81 mm) và ngồi B (8,6/9,2 mm) không đổi — vẫn tồn.
  - Phá thử: lệch ngang ra ngoài đế bị bắt ở cả 4 động tác; phá thử cũ vẫn bị bắt; đế NaN → FAIL.
  - Thử thật thiếu đế (công tắc `DONG_THU_THIEU_DE=1`, do tác giả chạy, không phải người kiểm): `do_dong_that` mã thoát 1, 7/7 FAIL `thieu_de`; không có biến: mã 0, 7/7 PASS.
  - Test release 6 crate: **544 qua, 0 đỏ, 10 bỏ qua**. Cổng miền: **39 đạt / 1 trượt** trên 40 (chỉ 0.1, chờ golden Python). Không file `.rs` nào quá 300 dòng.
- Duyệt ảnh 8.2 (2026-12-12): người dùng gõ ở phiên DONG "bạn tự duyệt cho tôi" → phiên DONG duyệt thay; ở phiên điều phối người dùng trả lời "ổn" (diễn giải của điều phối: ảnh duyệt như đang có, ngồi giữ bản A, gối khuỵu 52° chấp nhận). Ghi ở `dong_8_2_ghi_chu.md` và `DONG-8.2.toml` `[duyet_anh]`. Điều kiện FBX thật của 8.2 vẫn CHƯA ĐẠT.
- ĐỂ SAU, chỉ làm khi người dùng bảo: (a) video → BVH — công cụ đã cài ở `crates/xuong-dong-nhap/cong_cu/video_sang_bvh.py` (YOLO11 pose + MotionBERT-Lite, Apache 2.0; môi trường `_moi_truong_yolo` ~4,5 GB; nguồn + SHA-256 ở `yolo_phien_ban.txt`), mới thử trên dữ liệu giả, chưa có video thật, chưa nhập BVH đó vào bộ nhập Rust; (b) thử FBX thật cho 8.2.

## Đợt 8.1 / 8.2 (2026-12-12)
Kết luận: **DONG-8.1 "dat"** (biên bản `kiem/bien_ban/DONG-8.1.toml`, 4 lượt kiểm độc lập: vòng 1, 2, 3 trượt → 3b đạt). **DONG-8.2**: vòng kín FBX→BVH qua Blender đạt (0,038 mm), chưa thử FBX thật; ảnh CHỜ NGƯỜI DÙNG DUYỆT.

Khung thật A = dựng sống từ `newcharmorph/du_lieu/antonia_e.npz` + `tham_so_makima.json`, hạ tay 45°. Định nghĩa phép đo: góc hạ tay 45° là tham số dựng (`TuyChonDung.ha_tay_do`); trên khung A khuỷu nghỉ gập 33,7°, gối nghỉ 5,5°, hai tay lệch nhau ~6 mm, hông sau cổ chân ~65 mm. CHƯA GHI ĐƯỢC định nghĩa "λ0 = −23,7°": con số này không còn trong mã, test hay biên bản hiện tại (bộ sinh ngồi đã viết lại), nên tôi không xác minh được nó đo cái gì — không ghi bừa.

Đổi cách chấm (cũ → mới, nguồn duyệt):
- (Người dùng, 2026-12-12: "duyệt 3 ảnh đứng nghỉ, cho đổi cả hai cách chấm") Khớp bản lề: cũ = so góc với bảng trên trục chuẩn; mới = trục gập lấy từ hình học thật + cộng góc gập nghỉ. Khung giả trùng bit (26.700 ca).
- (Người dùng, như trên) Đối xứng: cũ = so thẳng 1 mm; mới = trừ lệch tĩnh của khung (chuẩn hoá chiều dài) rồi so 1 mm. Khung thật: đi bộ 0,571 mm / 0,131°, chạy 0,786 mm. Khung giả lệch 2,18e-7.
- (Điều phối, 2026-12-12, SIẾT) Giật thân ≤ 1°/khung quy về 30 fps; miễn `thu_bien_do` (2,82, vẫn in).
- (Điều phối) Trọng tâm trong đế 0 mm theo trục trước–sau cho `dung_nghi`, `tho`, `ngoi` tới lúc chạm ghế; đi bộ, chạy miễn (thăng bằng động). `quay_nguoi`: bao lồi 2D của đế chân đang chạm, 0 mm. Bề ngang đế = 0 vì khung không có dữ liệu (đã gửi `yeu_cau/dong_gui_nguon.md`).
- (Điều phối) "Chạm" = có khai chạm VÀ cao ≤ 0,5 mm. Đoạn tì ghế chỉ được bỏ qua khi đáy chậu ở mặt ghế ± 5 mm (số của 4.3).
- (Điều phối) Kiểm chặn `khung_bay` = 0; miễn bằng tên cứng cho `chay` (pha bay thật, 2 khung) và `thu_bien_do` (thân treo tại hông, không khai chạm đất; 84/90 khung, vẫn in). Là giới hạn phạm vi của kiểm chặn mới, không phải nới ngưỡng.
- Test `d_ngoi` của người kiểm: tiêu chí tạm "đỉnh > 4 lần trung vị" (số cũ 5,19 / 0,060 = 86 lần) → thước giật thân đã chốt (đo 0,900).

Sửa bộ sinh (luật chung, không theo tên model):
- Đi bộ/chạy: chỉnh cổ chân theo biên thật (`bien_chan`, `dat_nhanh`); tốc độ release sải 0,85: 7,2 ms (ngưỡng 10).
- Ngồi viết lại: đường hông cong, trần ngả thân 60°, tay đưa trước làm đối trọng, đầu cúi theo thân (điều phối đồng ý), giật chặn 0,9°/khung. Trước: giật thân 17,7–37,5°/khung, trọng tâm ngoài đế 70 mm.
- Quay người viết lại: dồn trọng tâm sang chân trụ rồi mới nhấc chân; tâm xoay bàn chân đúng; hạ hông theo từng khung (hai đầu clip = tư thế nghỉ, lệch ≤ 0,007°). Mặc định `giay` 1,5 → 2,3 s (điều phối đồng ý). Trước: trọng tâm ngoài đế 117–210 mm.
- Đứng nghỉ: đưa hông 3 cm làm xoắn cổ chân vượt ~1° (khung thật nghỉ đã 14,2°/15°) → quay hướng gối tối đa 2,83°, ghi meta. 48/48 ca đạt.
- Thử biên độ: gối khung antonia mặc định vượt 1,209° → hết.

Số lượt test cuối (2026-12-12):
- Release 6 crate (target riêng): **532 qua, 0 đỏ, 10 bỏ qua**.
- `do_dong` 7/7 PASS; `do_dong_that` hạ tay 0 và 45: 7/7 PASS, mã 0. Khung thật 45: di_bo a 48,23 gai 1,67 giật 0,104; ngoi a 31,07 gai 1,43 giật 0,900; quay_nguoi a 41,00 gai 1,69; chay a 97,31.
- Cổng: **39 đạt / 1 trượt** trên 40 (chỉ 0.1, chờ golden Python). Cổng lâu: 4.4 = 275 s, 7.2 = 514 s (debug).
- Phá thử đều bị bắt: thân nhảy 33°, hông lùi 7 cm (63 mm), quay bỏ dồn trọng tâm, chân nhấc 8 mm, khai thiếu chạm, khai ghế sớm, khai độ cao ghế giả, 15 tên gần giống tên được miễn.

Tồn đợt 8.1 (khoá trần trong test `kiem_8_1.rs`, sổ 33 ca; tệ hơn thì đỏ):
- Đi sải ≥ 0,75 khung thật: vượt giới hạn 7,4–29,1°, a 89–189, đối xứng 1,13–2,31 mm.
- Chạy `ti_le_sai` ≥ 1,5: vượt 10,1–25,6°.
- Ghế 0,40 khung thật: trọng tâm sau gót 6,27 mm (hạ tay 45) / 7,81 mm (hạ tay 0). Không nằm trong ma trận cổng.
- Đi chậm: a 60,8–96,8 > 60 (có từ trước, khung giả cũng vậy).
- Ngồi ghế 0,45: lề trọng tâm tới gót chỉ ~1,1 mm; giật 0,900 sát ngưỡng 1.
- Quay người: a_max tăng 29 → 41–45 ở cẳng chân vung (chưa rõ nguyên nhân; không bị chấm trần).
- Vùng trộn phép đo bản lề (gập nghỉ 5–15°) đo thiếu tới 6,33°.
- Clip không khai chạm nào thì thước trượt không đo gì (có từ trước).
- Thước tì ghế cho mông cách ghế tới 5 mm.
- Việc chữ nhỏ: dòng in của `do_dong_that` ghi "10 khung" (thật là 20).

## Quyết định đã nhận (2026-12-11)
Nguồn A = người dùng uỷ quyền qua điều phối ("theo đề nghị của bạn cả các câu, nếu k biết làm thì hỏi codex"); nguồn B = người dùng nói trực tiếp ở phiên DONG ("tôi đang k biết, bạn quyết hộ tôi đi"). Chữ trong `03_chuyen_dong.md` đã sửa kèm ngày, số cũ → mới.
- (A) 1.2 port `phan_ra`/`q_gap`. 1.4 xoắn bàn tay ±90°; gập mu cổ chân 20° → 30°, không nâng tiếp.
- (A) 3.1 `ha_hong` 1e-9 → 1e-7; T-gioi-han chấm bộ mặc định + sải ngắn. 3.4 chấm sải ≤ 0,65 m.
- (A) 4.2 sải 0,85–1,7 × dài chân. 5.3 tự nâng độ dài chuyển tiếp, tính bằng giây, ca 120 fps.
- (A) Được thêm dev-dependency `xuong-dong-tac` vào `xuong-dong-tron`; "7.7" = 7.4; `tests/tam_c.rs` GIỮ tới cuối dự án.
- (A+B) 6.5 chấm trên clip trong giới hạn khớp; sải dài ghi tồn.
- (A+B) Gai: max/p95 → phát hiện đỉnh một khung, giữ ngưỡng ≤ 4; cụm ≥ 3 khung không tính. Gia tốc max < 0,1 m/s² → gai 0.
- (A+B) `thu_bien_do` miễn tiêu chí chìm (vẫn in −46,3 mm; Python cùng số).
- (A+B) 5.3 chấp nhận ca xấu nhất 1,4964× (≤ 1,5), bỏ đích nội bộ 1,4, ghi rủi ro sát ngưỡng.
- (A) Tồn sải dài/chạy/gối trụ: ghi tồn, cho thử sửa một lượt bằng luật chung. Được đo bản release với `CARGO_TARGET_DIR` trong scratchpad.
- (A, và người dùng bấm "Theo đề nghị" ở phiên DONG) 7.2: yêu cầu phát hiện gai giả một khung = từ 3 cm bắt ≥ 99 % ca, từ 5 cm bắt 100 %; 2 cm trở xuống chỉ ghi số; lỗ gối/mũi chân ghi tồn.
- (A, như trên) 3.1: `giu_co_chan` là tuỳ chọn THỬ NGHIỆM, mặc định tắt, ghi tồn (gia tốc 1,067×); test `giu_co_chan_gia_toc_duoi_1_05` giữ nhưng đánh dấu `#[ignore]` thử nghiệm.

## Tóm tắt
- Test 6 crate (release, target riêng): **544 qua, 0 đỏ, 10 bỏ qua** (2026-12-12).
- Cổng miền (debug): 40 cổng, **39 đạt, 1 trượt** — 0.1 (6/21 npz chờ Python sinh lại).
- `do_dong` và `do_dong_that`: 7 PASS, 0 FAIL, mã thoát 0.
- Biên bản "dat": mọi mục; 8.2 còn chờ người dùng duyệt ảnh. Không xoá gì; golden cũ còn nguyên.

## Bảng trạng thái (số do người kiểm đo)
| ID | trạng thái | kết quả chính |
|---|---|---|
| 0.1, 0.2, 0.3, 1.1, 2.1, 5.1, 6.1, 6.3, 7.4 | đạt (đợt 1) | xem `kiem/bien_ban/DONG-<ID>.toml`; cổng 0.1 đỏ vì 6/21 npz chờ Python sinh lại |
| 1.2 | đạt | `q_gap` lệch Python 1,4e-15 |
| 1.3 | đạt | tay lệch Python 1,05e-7 m |
| 1.4 | đạt | `thu_bien_do` 0 khung vượt; 0 panic |
| 2.2 | đạt | lệch golden ≤ 7,4e-9 m |
| 2.3 | đạt | cổ chân sai 4,1e-5 mm |
| 2.4 | đạt | 500 đích sai 4e-5 mm |
| 2.5 | đạt (vòng 3) | trong giới hạn lệch ≤ 0,00026°; nhảy 90°/180° gia tốc góc đầu 2900°/s² (≤ 3000) theo cả hai cách đo; 0 khung vượt; pitch −65° lệch 1,136° là thị sai (đích xa 10 m còn 0,22°) |
| 2.6 | đạt (vòng 4) | trượt 30 → 0 mm; gai theo định nghĩa mới 0,06 |
| 3.1 | đạt (vòng 4; `giu_co_chan` là thử nghiệm, ghi tồn) | lệch Python 7,9e-8 m; 0 khung vượt ở bộ mặc định + sải ngắn; release 0,7–1,4 ms/clip |
| 3.2 | đạt | lệch Python 3,8e-8 m |
| 3.3 | đạt | lệch Python hiện tại 1,4e-7 m; miễn chìm |
| 3.4 | đạt | sải ≤ 0,65: gối 3,3–3,7°, hông 1,12× |
| 4.1 | đạt | trọng tâm trong đế 3240/3240 khung |
| 4.2 | đạt | mặc định 0 khung vượt; pha bay lệch 0,005; gối đáp 22°; gia tốc 93,4 |
| 4.3 | đạt | chạm ghế lệch 0,000 mm |
| 4.4 | đạt (vòng 5) | lưới 1260 clip: đầu dẫn 3–5 khung, hông cuối lệch 0°, trượt 0, 0 ô vượt giới hạn (vòng 4: 480 clip, tới 76°), gai ≤ 1,73 (vòng 4: 60,9), gia tốc góc ≤ 2377°/s². Tồn: clip tự dài hơn `giay` tới 3,6× (khung thiếu cổ 4,5×) và tự đổi số bước (180° → 7 bước); có ghi meta `giay_xin`/`giay_thuc`/`so_buoc_xin`/`so_buoc` |
| 4.5 | đạt | đủ 7 bộ; 0 panic |
| 5.2 | đạt | đi + chạy thật rồi bám sàn: trượt 0,828 mm, T-lặp 0,509 |
| 5.3 | đạt | xấu nhất 1,4964× (≤ 1,5), sát ngưỡng |
| 5.4 | đạt | lớp nghỉ / mặt nạ 0 trùng bit |
| 5.5 | đạt (vòng 2) | cắt (kể cả trong vùng trộn) rồi ghép: tham số ≤ 1e-9, nướng lệch 0; hai nửa chưa ghép lệch ≤ 4,2e-9 (1 ulp f32); tốc độ 2× → ½; mối nối ≤ 1,02; nướng 10 s: 3,2 ms release |
| 6.2 | đạt | Rust vs Blender ≤ 0,00071 mm |
| 6.4 | đạt | hướng đoạn lệch 0° |
| 6.5 | đạt (vòng 2) | p1 0,038 mm, p2 0,008 mm; p3 sải dài ghi tồn (15,6 mm) |
| 7.1 | đạt | trượt 30,000001 mm; chìm −4,999999888 mm |
| 7.2 | đạt (vòng 4, theo yêu cầu chốt) | gai giả một khung: 3 cm bắt 99,8 % (lọt 1/462: quay_nguoi khung 45/46, gối, gai 3,95); 5 cm bắt 100 %; 2 cm lọt 6, 1 cm lọt 26, 0,5 cm lọt 74; NaN → ∞ |
| 7.3 | đạt | lệch 5 mm đo 5,00001 |
| 7.5 | đạt | 7/7 PASS; chỉ `thu_bien_do` được miễn chìm |
| 99.1 | đạt | 40/40 mục có cổng |
| 8.1 | đạt (vòng 3b, 2026-12-12) | khung thật 7/7 PASS; xem mục "Đợt 8.1 / 8.2" |
| 8.2 | chờ người dùng duyệt ảnh | vòng kín Blender 0,038 mm; chưa thử FBX thật |

## Tồn (có số, không chặn đóng miền)
- Đi sải dài: `giu_co_chan` làm sải 0,75 hết vượt; sải 0,80 còn vượt 2,33°, sải 0,85 còn 5,69°. Không bật thì sải 0,75 vượt 4,88° (cổ chân), 0,5° (đùi).
- Chạy: mặc định 0 khung vượt; lưới 90 clip còn 46 clip vượt, tối đa 26,7° (góc xa: sải 1,4 m, 5 m/s).
- Gối trụ sải 0,70–0,85: gối tới 24–40°, gia tốc hông 2,1–5,7× — chưa sửa.
- Gai: hai khung liền 5–20 mm không bắt (1,2–2,4); cụm 3 khung sát đầu/cuối clip không lặp bị tính oan (tới 9,6); gai xoay +15° ở mũi chân đi bộ 3,85 (lọt).
- Nhìn theo: đích nhanh hơn khả năng (sóng 1,5 Hz biên 75°) thì mặt trễ, cuối clip còn lệch 50°; clip 300 khung có nhảy mất 40 ms (release).
- `kiem_gai` bản debug mất ~400 s (cổng 7.2 mất 235 s); release 3 s.

## 8 test `#[ignore]`
- Thử nghiệm: `giu_co_chan_gia_toc_duoi_1_05` (3.1).
- Chờ Python xanh: `so_golden_chinh_thuc` (1.2), `vang_dat_canh_tay_co_don_chot_sau`, `vang_goc_don_chot_sau` (1.3), `vang_python_hien_tai` (3.3).
- Đo tốc độ / độ sâu: `do_toc_do_ik`, `do_toc_do_1mb`, `long_sau_200k`.

## Chờ ngoài miền
- pytest Python đỏ: `bo_xuong/tests/test_dong_khuyu.py::test_that_da_khuyu_va_khoang_ho_tay_hong`. Khi xanh: sinh golden chính thức ra file mới, bỏ 4 ignore trên, cổng 0.1 sẽ xanh.
- md5 nguồn: `_dong_khop.py` b0c0f3ec6c7283996b29c52ffb33b37a, `_dong_thu.py` 4e5f12b8e5e27f159fc5854d3a5c7022, `_dong_di.py` e3878f7cc5272de05f45ee6723f66115, `dong_tac.py` d7667529b9812d2cbc7296ee1b1b8001.
- 8.2 chờ người dùng duyệt ảnh và một file FBX thật để thử.

## Việc nhỏ còn mở (không chặn)
- ĐÃ DỌN 2026-12-12: khối `[vong_2]` trùng của DONG-3.1; hai dòng trống đầu DONG-5.5; chú thích `KetQuaDo::gai` trong `kieu.rs`; chú thích đầu `quay_nguoi.rs`; `chay.sai_buoc` đã ghi chú khoảng thật [0,694; 1,402] (giá trị khai 0,3–3,0 giữ nguyên vì có chỗ dùng để kiểm).
- Hai example cùng tên `do_dong` (xuong-dong-tac 66 dòng — cổng 7.5 trong `dong.toml` gọi cái này; xuong-dong-do 23 dòng — chữ mục 7.5 trong `03_chuyen_dong.md` gọi cái này) gây cảnh báo "output filename collision". ĐÃ SỬA 2026-12-12 (điều phối quyết): bản của xuong-dong-do đổi tên thành `do_dong_mau.rs` (không xoá), chữ mục 7.5 sửa khớp cổng; hết cảnh báo. Chạy lại `cargo run -q -p xuong-kiem --offline -- cong --mien dong --muc DONG-7.5 --goc .`: 1 ĐẠT, 0 TRƯỢT (10,6 s). Còn sót chữ cũ: `xuong-dong-do/tests/kiem_7_5.rs:2` nhắc "Ví dụ `do_dong`" và ghi chú cổng 7.5 trong `dong.toml` còn nói "sẽ TRƯỢT vì 4 động tác FAIL" (nay đã đạt).
- 6.3 thiếu Rigify/CMU/`mixamorig1_`. 7.3: NaN ở xương gốc không phải VRM không bị báo.

## Lệch so với kế hoạch (đề nghị điều phối sửa file miền)
- Khung giả 53 xương (23 + 30 ngón), không phải 54/84.
- `dat_chan`/`voi_tay`/`nhin_theo` trả `Result`; `goc_gap` → `goc_gap_nghi`; `lay_mau` trả độ lệch cục bộ; FK f64 riêng.
- Clip lặp dài F/fps, không lặp (F−1)/fps.
- API thêm: `dat_chan_khung`, `DichChan`, `lam_muot_dich_quanh`, `gia_toc_goc_xoay`, `dai_toi_thieu`, `thu_kiem_xuong`/`thu_kep_xuong`, `ti_le_sai`, `di_bo_giu_co_chan`, `trong_tam_xap_xi`, `day_chau`, `thu_nuong`, `chi_so_gai`, `vi_tri_va_ngon_la`; `GiaTocKhop` thêm trường `p`, `dich`.
- Dòng thời gian: `tron_vao`/`tron_ra` ÂM nghĩa là "nối tiếp dốc của đoạn kề" (sinh ra khi cắt trong vùng trộn).
- `quay_nguoi`: clip tự dài hơn `giay` khi quay quá nhanh; meta `giay_xin`, `giay_thuc`.
- Ví dụ `do_dong` đặt ở `xuong-dong-tac/examples/`.

## Yêu cầu gửi miền khác
- `ke_hoach/yeu_cau/dong_gui_loi.md`: #1 serde cho `ChuyenDong`/`TuThe`, `slerp` f64 ở lõi; #2 bản thuần 3 điểm của khớp bản lề + `phan_ra`/`q_gap`.
- `ke_hoach/yeu_cau/dong_gui_nguon.md` (2026-12-12): xin 4 điểm đế mỗi bàn chân lấy từ lưới thật, để thước trọng tâm có bề ngang đế. Không chặn.

## Đợt bỏ code thừa nhóm C + D (2026-12-14 đêm → 12-15)

- Đã bỏ: `lay_ten` (`xuong-dong/src/kieu.rs` 192 → 184). Đã gộp: `doi_xung` → `xuong-dong-tac/tests/doi_xung_chung/mod.rs` (20 dòng; `chay.rs` 159 → 144, `di_bo.rs` 206 → 191); `ba_diem`/`goc_thuc`/`goc_q`/`r` → `xuong-dong/tests/khop_chung/mod.rs` (24 dòng; `khop.rs` 273 → 254, `kiem_1_2.rs` 236 → 221). Tổng 1066 → 1038 (−28). Không xoá tệp nào.
- Giữ lại (gộp không lãi hoặc vùng cấm): `yaw`, `goc_q` ở `kiem_1_4.rs`, `clips`/`chen`, `dong_loi`, `lech`/`ghep_het`, `goc_goi`, `q_tu_mt` (2 crate khác nhau), `khung_that`/`sang_tg` (example `cd_*`), `nap_di` (chỉ gần giống).
- Sao lưu: `ke_hoach/bao_cao/bo_sao_luu_2026-12-14/dong/crates/` (6 tệp; `kiem_1_4.rs` sao lưu thừa, không sửa).
- `cargo check --all-targets` (tác giả chạy 23:30 12-14): xuong-dong 0 lỗi 0 cảnh báo; xuong-dong-tac 0 lỗi, 2 cảnh báo cũ ở `kiem_8_1_cham.rs`. Số test `--list`: 92 → 92, 122 → 122.
- Kiểm độc lập (chỉ đọc, không cargo): ĐẠT 5/5 điểm.
- Cổng miền: CHƯA có lượt sạch. Lượt 12-15 sáng: 35 đạt / 5 trượt (7.5, 8.2 mã 0xC0000374; 8.1, 99.1 mã 0xC0000005; 7.3 mã 101, chạy riêng lại đạt) trong lúc máy sập toàn hệ thống → điều phối bảo không tính, HOÃN tới khi báo "máy ổn". `do_dong` example từng báo tràn stack ở `ThuBienDo` — chưa phân biệt được do máy hay do mã; phải chạy lại khi máy ổn. `cargo test` hai crate cũng chưa chạy.
- CHẠY LẠI khi máy ổn (2026-12-15 chiều, MacType đã tắt): cổng miền **40 ĐẠT, 0 TRƯỢT**; `cargo check --all-targets` 2 crate 0 lỗi (2 cảnh báo cũ ở `kiem_8_1_cham.rs`); `cargo test` xuong-dong 89 qua/0 đỏ/3 ignored, xuong-dong-tac 120 qua/0 đỏ/2 ignored; `do_dong.exe` 5/5 lần mã 0, không tràn stack. Kết luận: 5 cổng sập đêm qua là do MÁY, không do mã. Log: scratchpad `dong01\on\`. Đợt bỏ code thừa ĐÓNG.
