# Phạm vi refactor xuong (soát chỉ đọc, 2026-12-14)

Cách đo: script Python đọc `crates/**/*.rs` và `Cargo.toml`, không chạy cargo. Số liệu là ước lượng bằng regex (hàm dài tính bằng khớp ngoặc theo thụt lề; `unwrap` cắt ở `#[cfg(test)]`). Đủ để xếp thứ tự, chưa phải số chốt.

## 1. Bức tranh chung

- 42 crate, khoảng 2.060 file .rs, khoảng 248.000 dòng.
- Không có vòng phụ thuộc. Không có crate tầng thấp phụ thuộc ngược lên `xuong-app`, `xuong-ve`, `xuong-xem` hay `xuong-cli`.
- Lõi dùng chung: `xuong-kieu` (34 crate dùng), `xuong-vang` và `xuong-npz` (ít crate dùng trực tiếp). Tầng sâu nhất: `xuong-cli` (5), rồi `xuong-vai`, `xuong-app` (4).
- Crate lớn nhất (dòng / file): `xuong-do-da` 26.779 / 250 (phần lớn là test); `xuong-vai` 21.341 / 153; `xuong-ve` 17.642 / 129; `xuong-app` 15.819 / 118; `xuong-mat-vung` 14.548 / 112; `xuong-phu` 11.401 / 97; `xuong-dong-tac` 10.275 / 86.
- Không có file .rs nào > 300 dòng. Có 6 file đúng 300 dòng (xem mục 3). Không có file .py nào trong phạm vi > 300 (lớn nhất 273 dòng). Test KIEM-1.8 đang xanh nên phần này ổn.

### Crate "mồ côi" (không crate nào phụ thuộc kiểu thường)
- Là bin/cổng cuối, bình thường: `xuong-cli`, `xuong-kiem-vrm` (chỉ là bin kiểm), `xuong-app` thì có `xuong-cli` dùng.
- Chỉ được dùng trong `dev-dependencies` (nghĩa là lib chỉ phục vụ test): `xuong-dong-do`, `xuong-dong-nhap`, `xuong-mat-khop`, `xuong-mat-vung`, `xuong-vai`, `xuong-xem`.
- Không ai dùng cả: `xuong-dong-tron`, `xuong-hinh-sua`, `xuong-mat-nep`, `xuong-mat-song`, `xuong-mat-tach`. Cần hỏi: đây là crate đang chờ đấu nối (miền chưa nối vào app) hay đã hết dùng? Đừng xoá khi chưa trả lời.
- `xuong-xem` (cũ) KHÔNG phải mồ côi hoàn toàn: `xuong-ve` giữ nó trong dev-dependencies (`xuong-ve/examples/so_cu.rs`), và `xuong-kiem` gọi `xuong-xem.exe` (test bị `#[ignore]` chờ XEM-1.1). Nó có bản sao nhiều phần với `xuong-ve` và `xuong-bang` (xem mục 3).

## 2. Hàm dài và file sát trần

File sát trần (src, không tính tests), 21 file từ 250 dòng trở lên:
- 300: `xuong-vai/src/giai_lap.rs`, `xuong-vai/src/day_truot.rs`, `xuong-dong-tron/src/chuyen_tiep.rs`
- 280–288: `xuong-dong-do/src/gia_toc.rs` (288), `xuong-vai/src/day_dep.rs` (284), `xuong-vai/src/kieu.rs` (283), `xuong-mat-vung/src/mi_tiep_ho.rs` (282), `xuong-phu/src/ngon.rs` (281)
- 250–277: `xuong-dong-ik/src/nhin.rs` (277), `xuong-kiem-vrm/src/qt_gltf.rs` (275), `xuong-dong/src/gioi_han.rs` (274), `xuong-dong-tac/src/chay.rs` (264), `xuong-vai/src/gian_canh.rs` (263), `xuong-ve/src/kho_luoi.rs` (262), `xuong-da/src/cat_k/qp.rs` (260), `xuong-ve/src/ngoai_man.rs` (259), `xuong-ve/src/canh_ve.rs` (259), `xuong-mat/src/cong_mat_test.rs` (259), `xuong-dong/src/gia.rs` (256), `xuong-dong-nhap/src/bvh_doc.rs` (255), `xuong-toc/src/day_nhanh.rs` (251)

File test sát trần (≥ 290): `xuong-ve/tests/kiem_dot6_ve_a.rs` (300), `xuong-do-da/tests/vai150_cd.rs` (300), `xuong-app/tests/kiem_gd_xuat_nut.rs` (300), `xuong-dong/tests/xoay_tg.rs` và `kiem_1_3.rs` (299), nhiều file 290–296. Tổng khoảng 71 file test từ 240 dòng trở lên. Các file test này khó thêm test mới mà không vượt trần; nên tách bằng thư mục con có `mod.rs` như `xuong-do-da/tests/kiem_dot2/`.

Hàm dài: không có hàm trong `src` nào ≥ 100 dòng. Gần trần nhất trong src: `xuong-toc/src/do_sau_soi.rs:96 van_chuyen` (84), `xuong-vai/src/vua_dang_thoi.rs:87 thoi_dan` (79), `xuong-vai/src/vo_theo.rs:106 tach_vo_theo` (78), `xuong-vai/src/vua_dang_chon.rs:104 chon_lien_tuc` (77), `xuong-mat-vung/src/mi_cat.rs:17 cat_cap_nhanh` (77), `xuong-phu/src/khop_cau.rs:48` (75).
Hàm vượt/gần 100 nằm ở test, ước theo script (đủ lớn để nghi vượt 100): `xuong-vai/tests/chan_doan_rong.rs:168` (125), `xuong-vai/tests/chan_doan_bam.rs:29` (113), `xuong-mat-vung/tests/ham_that.rs:122` (106), `xuong-mat-vung/tests/_kiem20_tam.rs:125` (106), `xuong-vai/tests/chan_doan.rs:142` (103). Test KIEM-1.8 đang xanh, nên có thể script này đếm khác (hoặc test KIEM-1.8 chỉ ép file, không ép hàm trong tests). Cần người làm đối chiếu quy tắc trước khi sửa.

Python (`kiem/*.py`, `vang_py/*.py`, `ke_hoach/cong_cu`): 38 + 88 file .py. Không file nào > 300. Hàm dài nhất ước: `vang_py/_moc_tham_chieu.py` `main` ~87 dòng, `vang_py/sinh_toc.py` `mo_phong` ~67 dòng. Không có vi phạm; lặp giữa các `cong_tong_*.py` (doc/do/in/tang/chay/dung) chưa đọc kỹ, có thể có lặp trình bày.

## 3. Code lặp giữa các crate (ứng viên gom)

Lặp rõ ràng, giá trị cao:
1. Tải phông chữ egui `phong.rs` (`doc_phong`, `bo_phong`, `cai_phong_chu`) có 3 bản: `xuong-bang/src/phong.rs`, `xuong-ve/src/phong.rs`, `xuong-xem/src/bang/phong.rs`. Mã băm khác nhau nên đã trôi lệch. Ứng viên: một bản duy nhất trong `xuong-bang` (xuong-ve nên dùng).
2. `nhan_vat_gia` / `chuyen_dong_gia` / `khung_gia` có ở `xuong-kieu/src/gia.rs`, `xuong-xem/src/gia.rs`, `xuong-xuat/src/gia.rs`, `xuong-xuat-web/src/gia.rs`, `xuong-vrm/src/gia.rs`, `xuong-phu/src/gia_toan.rs`. Chú thích trong `xuong-xuat/src/gia.rs`, `xuong-phu/src/gia_toan.rs`, `xuong-da/src/gia.rs` còn nói lõi "còn `todo!`" (đã cũ: không còn `todo!` thật nào trong crate). Gom về `xuong-kieu::gia` rồi bỏ các bản sao và sửa chú thích.
3. `xuong-xem` (cũ) và `xuong-ve`/`xuong-bang` lặp lớp vẽ (`ve/`, `bang/`, `doc/`, `da.rs`). Nếu `xuong-ve` đã thay hoàn toàn thì đây là mảng lớn nhất; nhưng cần hỏi vì còn người gọi `xuong-xem.exe`.
4. `trung_vi` (trung vị) viết lại ở 6 chỗ: `xuong-dong-do/src/gia_toc.rs:165`, `xuong-mat-tach/src/cau.rs:51`, `xuong-nguon/src/khung_luat.rs:91`, `xuong-vai/src/cung_khop.rs:105`, `xuong-vai/src/lech_cung.rs:46`, `xuong-ve/src/do_on_dinh.rs:72`. Có bản f32, f64, nhận `&mut` hoặc `Vec`: gom về `xuong-kieu::toan` (bản generic hoặc 2 bản) có cần thận trọng với cách sắp xếp NaN (đổi kết quả số nếu khác).
5. `gan_nhat` (điểm gần nhất trên tam giác/đoạn) có ở 9 chỗ với chữ ký khác nhau (`xuong-da/src/cat_k/mau.rs:210`, `xuong-mat-vung/src/mi_cau.rs:37`, `moi_do.rs:56`, `moi_mep.rs:23`, `xuong-nguon/src/moc_than_thu.rs:11`, `xuong-va-cham/src/vien_nang.rs:21`, `kc_luoi.rs:95`, ...). Khác kiểu (f32 `Vec3` / f64 `DVec3`) và có chỗ trả thêm barycentric nên khó gom hết; ứng viên là phần cốt "điểm gần nhất trên tam giác" của `xuong-va-cham` (đã có sẵn).
6. `doc_tep` trùng tên nhưng khác việc ở `xuong-anh`, `xuong-glb` (hai lần), `xuong-kiem` (hai lần): không phải trùng thân, chỉ cần quy tắc đặt tên. Ưu tiên thấp.
7. Đọc biến môi trường và đường gốc dự án: `SP4_GOC` đọc ở 4 chỗ, `XUONG_GOC` ở 3 chỗ (`xuong-cli/src/lenh_kiem.rs`, `xuong-kiem/src/chup.rs`, `xuong-kiem/src/lenh.rs`, `xuong-nguon/src/doc_mat_vang.rs`, `doc_ncm_thu.rs`, `tham_so_thu.rs`, `thanh_vang.rs`, `xuong-ve/src/quay_video.rs`...). Ứng viên: một hàm `goc_du_an()` trong `xuong-vang` hoặc `xuong-loi`/`xuong-kieu` để mọi nơi gọi chung (không đổi hành vi nếu ưu tiên biến giống nhau; cần đọc từng chỗ).
8. Các tên chung (`default`, `chuan_bi`, `vi_tri`, `trong_so`...) trùng nhiều nhưng là phương thức/ngữ cảnh khác nhau, bỏ qua.
9. `doc_json`/`sang_json` ở `xuong-app`, `xuong-nguon`, `xuong-xuat`, `xuong-do-da`, `xuong-dong-tron`, `xuong-xem` đều là hàm riêng theo kiểu, không phải bản sao.

## 4. Nợ rõ ràng (theo crate)

Không có `todo!()`/`unimplemented!()` thật trong code (chỉ có 5 chú thích cũ nhắc "còn todo!": `xuong-da/src/gia.rs:4`, `xuong-phu/src/gia_toan.rs:3`, `xuong-phu/tests/gia.rs:42`, `xuong-xuat/src/gia.rs:4`, `xuong-xuat/src/gia_thu.rs:5`). Có 2 chú thích TODO/FIXME trong `xuong-do-da`.

`#[ignore]` (tổng khoảng 340): `xuong-do-da` 144 (đa số "nặng/chẩn đoán", chạy tay bằng `--release -- --ignored`; có 2 cái "luật A đã thay bằng luật D, xem kiem_dem_mot_o" nên là test hết hạn), `xuong-vai` 61, `xuong-hinh-sua` 28, `xuong-da` 23, `xuong-dong-nhap` 10, `xuong-toc` 9, `xuong-pbd` 8, `xuong-mat-vung` 7, `xuong-lo-xo` 6, `xuong-nguon` 6, `xuong-mat` 5, còn lại ≤ 4. Phân loại lý do:
- Nặng/chẩn đoán (chạy tay): hợp lệ, không cần sửa.
- Chờ đối tượng ngoài: `xuong-dong` 2 cái "chờ Python chốt" (golden `khop_chot_sau.npz`, `vai_chot_sau.npz`), `xuong-dong-tac` 2 cái "chờ Python chốt" (golden `thu_bien_do_*_moi.npz`), `xuong-kiem` ("cần xuong-xem.exe thật, chờ XEM-1.1"), `xuong-dong-nhap` ("cần BVH từ Blender", "run Kenney chưa đạt").
- Chưa đạt mục tiêu/đổi quyết định: `xuong-dong-tac` (giu_co_chan 1,067× so với 1,05×), `xuong-lo-xo` (khác chủ đích thuật toán va chạm), `xuong-toc` (TOC-3.6 đường chỉ lò xo chưa đạt), `xuong-ve` (2 cái "hạn chế đã biết"), `xuong-app` ("lỗi 'vừa' ghi biên bản GD-7.0: canh.rs:199 panic khi lưới tầ…").
- Nhiều `#[ignore]` không ghi lý do (`xuong-anh`, `xuong-bang`, `xuong-kieu` 4, `xuong-mat` 5…): nên điền lý do.

`#[allow(dead_code)]` (khoảng 150): `xuong-do-da` 38, `xuong-mat-khop` 20, `xuong-mat-vung` 19, `xuong-mat-song` 12, `xuong-vai` 12, `xuong-xem` 2, còn lại ≤ 7. Nhiều trong nhóm mặt (mat-khop/song/nep) có thể là hàm chờ đấu nối; xem cùng mục "mồ côi" ở mục 1.

`unwrap()` trong `src` ngoài test (ước lượng sau khi bỏ file `*_thu.rs`, `*_test.rs`, `#[cfg(test)]`): `xuong-nguon` 227 (nhiều nhất, gần như toàn bộ ở `doc_mat_vang.rs` 41, `doc_bo_xuong_vang.rs` 30, `dung_vang.rs` 27, `tu_the_ncm_vang.rs` 23, `tham_so_thu.rs` 21... đây là bộ nạp dữ liệu vàng; nên đọc xem là cổng kiểm cố ý hay lỗi nuốt), `xuong-cli` 45, `xuong-vai` 9, `xuong-phu` 3, `xuong-tien-trinh` 2, còn lại ≤ 1. Cần xác định các file `*_thu.rs` trong `src` có thật sự chỉ dùng cho test không; nếu có thì chuyển sang `tests/` hoặc bọc `#[cfg(test)]`. `expect(` trong src: `xuong-dong-tac` 39 (kèm 48 unwrap thô đếm cả file test-trong-src), `xuong-glb` 13, `xuong-ve` 10, `xuong-phu` 8, `xuong-vai` 8, còn lại ≤ 7.

Tệp lệch/đã thay (CHỈ LIỆT KÊ, không xoá):
- `xuong-da`: `src/be_luong.rs.truoc_da19_2026-12-12`, `src/phap.rs.truoc_da19_2026-12-12`, `src/song_song.rs.truoc_da19_2026-12-12`, `SO_SANH_DA.md.truoc_da19_2026-12-12`, `tests/song_song.rs.truoc_da19_2026-12-12`; ngoài ra `src/cor_tam.rs`, `tests/cor_tam.rs`, `tests/da_cu.rs` (hậu tố `_cu`/`_tam`; cần kiểm xem là mã thật hay bản nháp).
- `xuong-do-da/tests`: `kiem_lat_mot_o.rs.truoc_don_2026-12-12.txt`, `kiem_nam_tay.rs.truoc_don_2026-12-12.txt`.
- `xuong-dong-tac`: `src/di_bo/tay.rs.truoc_dong01_2026-12-14`, `tests/kiem_3_1.rs.truoc_dong01_2026-12-14`, `examples/cd_that_quay_nguoi_tam.rs`, `examples/cd_that_than_trong_tam.rs`.
- `xuong-dong-do`: `src/trong_tam.rs`, `src/than_trong_tam.rs`, `tests/trong_tam.rs`, `tests/than_trong_tam.rs`, `tests/cham_than_trong_tam.rs` (khớp mẫu "tam" của script theo "trong_tam", có thể là dương tính giả vì "tam" = trọng tâm; không phải nháp).
- `xuong-bang/tests/bang_cu.rs`, `xuong-mat-vung/tests/_kiem20_tam.rs` (trùng nội dung với `ham_that.rs`: cùng hàm `ham_that` 106 dòng), `xuong-vai/src/ke_tam.rs`, `mat_tam.rs`, `vua_dang_cu.rs`, `xuong-ve/examples/so_cu.rs`, `xuong-xem/src/main.rs.cho`.
- Ngoài `crates/`: `xuong/Cargo.toml.truoc_opt3_2026-12-14.bak`, `ke_hoach/bao_cao/da.md.truoc_*`, `ke_hoach/02_da.md.truoc_nguong_2026-12-12`.
Lưu ý: `xuong-vai/src/ke_tam.rs`, `mat_tam.rs` chữ "tam" có thể là "tâm" hoặc "tấm" thật (code dùng), cần đọc `mod` trong `lib.rs` để biết có còn được khai báo.

## 5. main.rs / entry chứa logic

- `xuong-cli/src/main.rs` (28 dòng), `xuong-app/src/main.rs` (24), `xuong-xem/src/main.rs` (10), `xuong-kiem-vrm/src/main.rs` (6), `xuong-kiem/src/main.rs` (4): đều chỉ khởi tạo. Tốt. Riêng `xuong-xem/src/main.rs` có logic `--help` in thẳng (nhỏ, chấp nhận được).
- Ngoại lệ ngoài `main.rs`: `xuong-mat-khop/examples/mat_cuoi_glb/main.rs` 193 dòng, 8 hàm (là example, không phải entry sản phẩm; đã có logic trong example).
- Cần để mắt: `xuong-cli` có 45 `unwrap` ở `src/thu_luong.rs`, `thu_chay.rs`, `xem.rs`; nếu các file `thu_*` là test lẫn trong src thì tách; nếu là mã chạy thật thì đổi sang `?`.

## 6. Python công cụ

- `kiem/*.py` (38 file) và `vang_py/*.py` (88 file): không có file > 300 dòng, không có hàm > 100 dòng theo ước lượng. Việc còn có thể làm: gộp lặp giữa nhóm `cong_tong_*.py` (doc/do/in/tang/chay/dung) và nhóm `duyet_*.py`; chỉ nên làm nếu có người sửa các file này tiếp, không cấp bách.
- `kiem/_truoc_sua`, `kiem/thu_*`, `kiem/anh_*`: chưa quét (thư mục nháp/ảnh).

## 7. Đề xuất việc theo miền

Quy ước cổng: "cổng X" là bộ test của miền X (cargo test -p ...) cộng KIEM-1.8 (ép file ≤ 300) phải xanh trước và sau. Công: S = nửa ngày, M = một ngày, L = nhiều ngày.

### Nên làm ngay (thuần cấu trúc, rủi ro thấp)

| # | Miền | Việc | Lợi ích | Rủi ro | Cách kiểm | Công |
|---|---|---|---|---|---|---|
| 1 | Xem–GD | Gom `phong.rs` 3 bản về 1 (xuong-bang), `xuong-ve` dùng chung | Bỏ 3 bản đã lệch, sửa một chỗ | Thấp: không đổi số, đổi lib phụ thuộc `xuong-ve`→`xuong-bang` (kiểm không tạo vòng: bang không phụ thuộc ve) | Cổng Xem–GD, test xuong-ve + xuong-bang | S |
| 2 | Lõi | Sửa chú thích cũ "lõi còn todo!" ở 5 chỗ; gom `nhan_vat_gia`/`chuyen_dong_gia` các crate về `xuong-kieu::gia` nếu chữ ký khớp | Bỏ 4–5 bản sao dữ liệu giả | Thấp nhưng chạm 4 miền khác nhau (xuat, xem, vrm, phu): giao theo miền | Cổng Lõi, Xuất–kiểm, Xem | M |
| 3 | Chuyển động | Tách các file sát trần (`xuong-dong-tron/src/chuyen_tiep.rs` 300, `xuong-dong-do/src/gia_toc.rs` 288, `xuong-dong/src/gioi_han.rs` 274, `xuong-dong-tac/src/chay.rs` 264, `xuong-dong/src/gia.rs` 256, `xuong-dong-nhap/src/bvh_doc.rs` 255) thành module con | Chừa chỗ để thêm code | Thấp: chỉ di chuyển hàm | Cổng Chuyển động (so bit golden) trước và sau | M |
| 4 | Tóc–quần áo | Tách `xuong-vai/src/giai_lap.rs` (300), `day_truot.rs` (300), `day_dep.rs`, `kieu.rs`, `gian_canh.rs`, `xuong-phu/src/ngon.rs`, `xuong-toc/src/day_nhanh.rs`; chia hàm 75–84 dòng | Gỡ 3 file đã chạm trần | Thấp nếu giữ thứ tự tính toán; có thể đổi kết quả nếu tách làm đổi thứ tự cộng float | Cổng Tóc–áo, so bit 1/8 luồng nếu có | M |
| 5 | Xem–GD | Tách `xuong-ve/src/kho_luoi.rs`, `ngoai_man.rs`, `canh_ve.rs`; tách test sát trần của `xuong-ve`, `xuong-app` (`kiem_gd_xuat_nut.rs` 300 ...) | Chừa chỗ thêm test | Thấp | Cổng Xem–GD | S–M |
| 6 | Xuất–kiểm | Tách `xuong-kiem-vrm/src/qt_gltf.rs` (275), `qt_humanoid.rs` (247); xử lý `unwrap` ở `xuong-cli` (45) | Chặn panic ở CLI | Thấp | Cổng Xuất–kiểm | S |
| 7 | Mặt | Tách `mi_tiep_ho.rs` 282, `mi_truoc.rs` 248, `tron_bo.rs` 246, `cong_mat_test.rs` 259 (file `_test` nằm trong src); điền lý do cho `#[ignore]` trống | Gọn | Thấp | Cổng Mặt | S |
| 8 | Da | Tách `xuong-da/src/cat_k/qp.rs` (260); điền lý do cho `#[ignore]` trống; xử lý 2 test ignore "luật A đã thay bằng luật D" (xoá hoặc cập nhật: cần hỏi) | Dọn test hết hạn | Thấp | Cổng Da | S |
| 9 | Lõi–nguồn | Điều tra 227 `unwrap` trong `xuong-nguon/src` (nhiều file `*_vang.rs`, `*_thu.rs`): đổi sang `?` với `LoiNguon`, hoặc chuyển file `_thu` sang tests | Giảm panic ở bộ nạp dữ liệu | Thấp–vừa: đổi thông điệp lỗi có thể đụng test mong "panic" | Cổng Lõi–nguồn | M |
| 10 | Lõi | `goc_du_an()` dùng chung cho `SP4_GOC`/`XUONG_GOC` (đọc env ở 7+ chỗ) | Một nguồn sự thật về đường dẫn | Thấp nếu giữ nguyên thứ tự ưu tiên | Cổng Lõi + miền gọi | S–M |
| 11 | Tất cả | Tách các test sát 290–300 dòng thành thư mục con có `mod.rs` (71 file ≥ 240 dòng) | Giữ KIEM-1.8 xanh khi thêm test | Thấp | KIEM-1.8 | M (chia theo miền) |
| 12 | Tất cả | Gom `trung_vi` 6 bản về `xuong-kieu::toan` | Bỏ lặp | Vừa: có thể đổi kết quả khi mảng có NaN hoặc số lẻ; cần so bit | Cổng từng miền dùng | S–M |

### Nên hỏi người dùng trước

1. Crate không ai dùng: `xuong-dong-tron`, `xuong-hinh-sua`, `xuong-mat-nep`, `xuong-mat-song`, `xuong-mat-tach` (và 6 crate chỉ dùng trong dev-dependencies). Là chờ đấu nối hay nên gom? Gom crate là đổi interface công khai.
2. Số phận `xuong-xem` (cũ): `xuong-ve` đã thay chưa? Còn `xuong-kiem` gọi `xuong-xem.exe`, `xuong-ve` dev-depend, và tệp `main.rs.cho`. Nếu bỏ: xoá cả crate (cần phép), nếu giữ: gom phần lặp với `xuong-ve`.
3. Các tệp `.truoc_*`, `*_cu*`, `*_tam*`, `.cho` trong `crates/` (danh sách mục 4): chờ quyết xoá (quy định không xoá khi chưa hỏi). Nên gom vào `DE_XUAT_XOA_TONG.md`.
4. Các `#[ignore]` chờ "Python chốt" golden ở `xuong-dong`, `xuong-dong-tac`: bỏ chờ, hay vẫn đợi? Test hết hạn (luật A → D) ở `xuong-do-da` xoá hay cập nhật?
5. Gom `gan_nhat` các kiểu và các hàm hình học lõi (`xuong-va-cham`): đổi interface công khai, có thể đổi dung sai số.
6. Test dài hơn quy định (nếu script đúng, vài hàm trong `tests/` > 100 dòng, ví dụ `xuong-vai/tests/chan_doan_rong.rs:168`): quy định "hàm ≤ 100" có áp cho tests không? Nếu có, KIEM-1.8 cần kiểm cả hàm.

## 8. Gợi ý chia song song (mỗi bên giữ crate riêng, không đụng chung file)

- Lõi–nguồn: `xuong-kieu`, `xuong-nguon`, `xuong-vang`, `xuong-npz`, `xuong-loi`: việc 2 (chỉ phần kieu), 9, 10.
- Da: `xuong-da`, `xuong-do-da`, `xuong-hinh-sua`: việc 8, 11 (cho test).
- Chuyển động: `xuong-dong*`: việc 3, 11.
- Xuất–kiểm: `xuong-glb`, `xuong-vrm`, `xuong-kiem*`, `xuong-xuat*`, `xuong-cli`: việc 2 (phần bản sao giả), 6.
- Mặt: `xuong-mat*`: việc 7.
- Tóc–áo: `xuong-toc*`, `xuong-vai`, `xuong-pbd`, `xuong-phu`, `xuong-lo-xo`, `xuong-va-cham`: việc 4, 12 (phần bản sao trong crate của họ).
- Xem–GD: `xuong-ve`, `xuong-xem`, `xuong-bang`, `xuong-app`, `xuong-anh`: việc 1, 5.
Việc cắt ngang (`trung_vi`, `goc_du_an`, `gia`) nên do miền Lõi dựng interface trước (hàm mới trong `xuong-kieu`/`xuong-vang` kèm test), rồi các miền thay lệnh gọi trong crate của mình ở lượt sau. Thứ tự: lượt 1 Lõi thêm hàm dùng chung; lượt 2 các miền tách file và thay lệnh gọi song song; lượt 3 chạy test một lượt, review một lượt.

## 9. Lưu ý về độ tin cậy

- Số `unwrap`, hàm dài và `allow(dead_code)` là ước lượng bằng regex: có thể đếm cả `unwrap` trong file `*_thu.rs` nằm trong `src` (đã loại bớt theo tên file) và hàm lồng.
- Danh sách phụ thuộc đọc theo dòng `xuong-… =` trong `Cargo.toml` mỗi crate, bao gồm `[dev-dependencies]` đã tách riêng; không đọc `Cargo.lock`.
- Chưa mở nội dung các file `ke_hoach/cong_cu/*` (chỉ đếm, không phát hiện vi phạm cỡ).
