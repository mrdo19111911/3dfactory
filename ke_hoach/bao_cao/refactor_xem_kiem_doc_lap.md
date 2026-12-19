# Kiểm độc lập refactor miền Xem–giao diện (2026-12-14)

Người kiểm: agent độc lập, CHỈ ĐỌC (không chạy cargo). Script so sánh để lại ở `kiem/anh_moi/refactor_xem/`:
`so_dong.py` (đa tập dòng), `so_khoi.py` (đa tập khối mục cấp cao, giữ nguyên thứ tự câu lệnh trong thân hàm),
`ham_dai.py`, `import_thua.py`. Chạy bằng `python -I -X utf8 <script>`.

## Kết luận từng mục
1. Đa tập dòng/khối so với bản sao lưu: ĐẠT (chỉ dời chỗ) — xem mục "Dòng khác biệt" bên dưới.
2. `#[test]`/`#[ignore]`/danh sách test: ĐẠT.
3. Đường dẫn công khai: ĐẠT, không nới mức hiển thị ra ngoài crate.
4. `phong.rs`: ĐẠT có lưu ý (OnceLock, vô hại thực tế).
5. Phạm vi/kích thước: ĐẠT.
6. File thừa: không có file nào bị thừa do đợt này (xem cuối).

## 1. Dòng khác biệt không phải dời chỗ (đủ 10 cặp)
Quy ước loại bỏ: `use`/`mod`/`pub use`/`#[path]`, `//!`, dòng trống, tiền tố `pub`/`pub(crate)`/`pub(super)`.
Kết quả đa tập dòng (bản gốc vs file mới + file con):
- `kho_luoi`, `ngoai_man`, `kiem_dot6_ve_a`, `kiem_xem_2_1_v2`, `kiem_dot6_ve_b`, `kiem_gd_xuat_nut`, `kiem_gd_4_1`: BẰNG TUYỆT ĐỐI
  (0 dòng thêm/bớt). Đa tập KHỐI cũng bằng (8/8, 14/14, 12/12, 21/21, 18/18, 15/15, 11/11) -> thân hàm, thứ tự câu lệnh, hằng số,
  ngưỡng, `assert`, `expect/unwrap`, `#[test]`, `#[ignore]` đều nguyên văn.
- `canh_ve`: thêm `impl BoVeGpu {` + `}` (cắt `impl BoVeGpu` thành 2 khối: `moi/dat_phoi_sang/cap_nhat/dat_may` ở file chính,
  `ve/ve_nen_cu/ve_phu/ve_mau/ve_doan/ve_vao` ở `canh_ve_ve.rs`). Mọi dòng thân hàm bằng nhau. VÔ HẠI.
- `kiem_xem_8_4`: `struct Rng(u64);` -> `struct Rng(pub u64);` (trường tuple phải `pub` để cha dựng `Rng(seed)`). VÔ HẠI (chỉ test).
- `kiem_gd_7_2`: `struct Ngau(u64);` -> `struct Ngau(pub u64);` (cùng lý do). VÔ HẠI.
- `kiem_xem_8_4`: có hằng/hàm chuyển sang `_phu` kèm `pub` (N, W, luoi, LuoiApp...): chỉ thêm `pub` trong test, vô hại.
- `use`: chỉ thêm/bớt/chia lại import; không có dòng `use` đổi nghĩa (vd `ong_dan::{CANH,DOAN,MAT,NEN,SAN}`
  chuyển sang `canh_ve_ve.rs`, `Mutex` chuyển sang `ngoai_man_chung.rs`). Không có dòng `use` thừa trong 2 file test đã sửa
  (`Duration`, `MayQuay` thừa ở lần chạy trước đã được dọn: file hiện tại không còn).
Soi riêng hằng số/ngưỡng/assert/#[ignore]/expect/unwrap: không thấy dòng nào lệch (đa tập bằng).

## 2. Test
- Đếm `#[test]` bản sao lưu vs file mới+`_phu`: ve_a 7/7, 2_1_v2 7/7, 8_4 3/3, ve_b 4/4, xuat_nut 9/9, 4_1 6/6, 7_2 4/4.
- `#[ignore]`: chỉ `kiem_xem_2_1_v2` có 1 cái, giữ nguyên 1/1; các file khác 0/0.
- `*_list_truoc_*` vs `*_list_sau_*` (sắp xếp, so dòng `: test`): giống nhau cả 7 cặp.
- `ve_list_truoc_kiem_xem_8_4.txt` dựng tay: 3 test (`byte_theo_tinh_huong`, `doan_doi_thuan_khop_vet_can`,
  `ket_qua_ve_trung_ghi_toan_bo`) — KHỚP tên với `grep -A1 '#[test]'` trên bản sao lưu.
- Mốc thời gian: mọi file `list_sau` được ghi SAU lần sửa cuối của file test tương ứng (vd 7_2: sửa 18:42:45, list 18:42:53).

## 3. Đường dẫn công khai
- Mọi `pub` bản gốc: `kho_luoi` (byte_ghi_khung_cuoi, LuoiGpu, KhoLuoi + phương thức, `pub use luoi_phu::{canh_tu_tam,tam_hop_le}`,
  `pub use ngoai::LuoiGpuNgoai`) vẫn ở `kho_luoi.rs`; chỉ `impl BoVe for KhoLuoi` (không có `pub`) dời sang `kho_luoi_bove.rs`.
- `ngoai_man`: `gpu_chung`, `NgoaiMan` ở lại; `SO_KHO_VE_NGOAI_TOI_DA`, `thong_ke_ve_ngoai`, `ve_ngoai` ở `ngoai_man_chung.rs`,
  nay `pub use chung::{...}` (mod `chung` riêng tư). Đường dẫn `xuong_ve::ngoai_man::...` giữ nguyên.
- `canh_ve`: `the_he`, `BoVeGpu` (+ `ve`, `ve_vao` vẫn `pub`) giữ đường dẫn; helper riêng tư `ve_nen_cu/ve_phu/ve_mau/ve_doan`
  chỉ gọi trong file con (grep: không nơi nào ngoài `canh_ve_ve.rs` dùng).
- Nơi dùng (grep `xuong-ve/app/cli/bang/anh`): chỉ các tên trên (gpu_chung, NgoaiMan, ve_ngoai, thong_ke_ve_ngoai,
  SO_KHO_VE_NGOAI_TOI_DA, KhoLuoi, BoVeGpu, the_he, byte_ghi_khung_cuoi, LuoiGpuNgoai) -> đều còn.
- Không có `pub` mới nào ở `src` (so_dong: VIS+ chỉ xuất hiện trong các `_phu` của test — test-crate, không phải API crate).
  Mod con (`bove`, `chung`, `ve_con`) đều riêng tư.
- `xuong-ve/src/phong.rs`: `pub use xuong_bang::phong::{bo_phong, cai_phong_chu}` -> `xuong_ve::phong::*` giữ nguyên tên/chữ ký.

## 4. phong.rs
- `xuong-bang/src/phong.rs` TRÙNG BYTE bản sao lưu (cmp OK) và mtime không đổi hôm nay.
- So bản `xuong-ve` cũ với `xuong-bang`: danh sách `THUONG` (6 đường) và `DEU_NET` (4 đường) GIỐNG HỆT; biến môi trường
  `XUONG_PHONG`, `XUONG_PHONG_DEU_NET` giống; `doc_phong`, `bo_phong() -> Option<FontDefinitions>` thân hàm giống từng dòng.
  Khác duy nhất: `cai_phong_chu` bản bang dùng `OnceLock` (`bo_phong_chung()`), đọc file một lần cho cả tiến trình và `set_fonts(bo.clone())`;
  bản cũ gọi `bo_phong()` mỗi lần. Chú thích khác. `bo_phong()` công khai vẫn KHÔNG cache (cả hai bản).
- Nơi gọi `cai_phong_chu`/`bo_phong` ngoài `xuong-xem`: `xuong-ve/src/giao_dien.rs:40` (1 lần mỗi tạo ctx), `xuong-bang/src/chay_thu.rs:20`,
  `xuong-bang/tests/bang_cu.rs:144`. `xuong-app`, `xuong-cli`: không gọi. KHÔNG test/example nào đặt `XUONG_PHONG*` hay `set_var`.
  => khác biệt cache không quan sát được trong thực tế (chỉ đổi nếu đổi biến môi trường hoặc xoá/thêm file phông GIỮA chừng một tiến trình,
  hoặc lần đầu không có phông rồi sau có — chưa có nơi nào làm). Ghi nhận: kết quả `None` cũng bị nhớ.
- Vòng phụ thuộc: KHÔNG. `xuong-bang` -> {xuong-kieu, glam, egui}; `xuong-kieu` -> {glam, serde?}, dev: xuong-vang -> xuong-npz; không crate nào
  dẫn tới xuong-ve/xuong-bang. `xuong-ve` -> {kieu, anh, bang}; `xuong-anh` -> kieu. `xuong-ve` dev-dep `xuong-xem` cũ không phụ thuộc ngược bang (xuong-bang
  không dev-dep gì). `Cargo.lock` gốc mtime 18:33:55 (cargo tự cập nhật thêm cạnh xuong-ve -> xuong-bang; `Cargo.toml` gốc 14:13, không đụng).

## 5. Phạm vi
- Sau 18:30 trong `xuong-{ve,bang,app,anh,xem,cli}` chỉ có đúng danh sách giao: `xuong-ve/Cargo.toml`, `src/{canh_ve,canh_ve_ve,kho_luoi,kho_luoi_bove,
  ngoai_man,ngoai_man_chung,phong}.rs`, 4 test + 4 `_phu/mod.rs` của ve, 3 test + 3 `_phu/mod.rs` của app. KHÔNG file ngoài danh sách.
  `xuong-bang`, `xuong-anh`, `xuong-xem`, `xuong-cli`: không file nào đổi. `viewer/`, `kiem/cong/*.toml`, `Cargo.toml` gốc: không đổi.
  (Các crate miền khác — xuong-da, xuong-dong*, xuong-mat*, xuong-nguon, xuong-vang... — có sửa 18:34–18:44 nhưng thuộc miền khác, không xét.)
- `crates/xuong-xem/src/main.rs.cho` còn nguyên. Không có bản sao lưu (`.bak/.orig/sao_luu`) trong crates liên quan.
- Cỡ: mọi file ≤ 273 dòng (ve_a 272, 4_1 250, xuat_nut 247 — dưới 300). Hàm dài nhất: `byte_theo_tinh_huong` 89 dòng
  (kiem_xem_8_4), `thieu_khoa_sai_kieu_phien_ban_la` 84 (kiem_gd_4_1); không hàm nào > 100. (Các hàm này vốn đã nguyên văn như bản gốc.)
- File mới tách: canh_ve_ve 103, ngoai_man_chung 103, kho_luoi_bove 98 (đúng mục tiêu ≤ 200).

## 6. Thừa
- Không file nào thành thừa (`xuong-ve/src/phong.rs` còn được `giao_dien.rs:40` dùng qua `crate::phong`).
- Import thừa: script heuristic chỉ nghi `UngDung` ở `kiem_gd_7_2.rs`/`_phu/mod.rs`, nhưng đây là trait nhập để gọi phương thức
  (lần biên dịch trước không cảnh báo) -> không phải lỗi.
- Đề xuất (không bắt buộc): nếu sau cùng không code nào gọi `xuong_ve::phong::bo_phong`, có thể bỏ khỏi `pub use` ở lượt sau; hiện giữ để khỏi đổi API.

## Lỗi theo mức
- Nghiêm trọng / Cao: không.
- Trung bình: không.
- Thấp (ghi nhận): `xuong-bang/src/phong.rs:46-49` `OnceLock` nhớ cả kết quả `None` và không đọc lại biến môi trường — đổi hành vi
  so với bản `xuong-ve` cũ chỉ trong kịch bản chưa có ở đâu; chấp nhận được (luật 4 cho phép gom, bản bang vốn đã có OnceLock từ trước đợt này).
- Chưa kiểm (không chạy cargo theo yêu cầu): biên dịch/cảnh báo `unused import` của lần sửa cuối `kiem_gd_7_2.rs` (18:42:45) — nên được cổng xác nhận.

## Kết luận chung
Chỉ đổi cấu trúc: ĐÚNG (dựa trên đa tập dòng + đa tập khối + danh sách test; ngoại lệ duy nhất là thêm `pub` vào trường tuple test
`Rng`/`Ngau` và cắt khối `impl BoVeGpu`, đều vô hại).
