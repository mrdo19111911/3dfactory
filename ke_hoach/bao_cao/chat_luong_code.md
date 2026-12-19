# Báo cáo chất lượng code (file ≤300 dòng, hàm ≤100 dòng, main/lib mỏng)

Số liệu từ lệnh thật: `find` + script `do_ham.py` (scratchpad) đếm dòng và đo hàm. Phạm vi: `crates/*/{src,tests,benches,examples}/**/*.rs`, `vang_py/**/*.py`, `ke_hoach/cong_cu/**/*.py`; bỏ `target/`, `vang/`, `_thu/`. Không chạy cargo.

- Tổng: **1037 file, 102712 dòng**. Vi phạm file >300 dòng: **4**. Cảnh báo 201–300: **46**. Hàm >100 dòng: **0** (dài nhất 99 dòng, xem mục 3).

## 1. Bảng theo crate

| Crate / thư mục | Miền | Số file | Tổng dòng | >300 (vi phạm) | 201–300 (cảnh báo) |
|---|---|---:|---:|---:|---:|
| xuong-dong | Chuyển động | 18 | 1937 | 0 | 3 |
| xuong-dong-do | Chuyển động | 23 | 1846 | 0 | 3 |
| xuong-dong-ik | Chuyển động | 13 | 686 | 0 | 0 |
| xuong-dong-nhap | Chuyển động | 16 | 2007 | 2 | 3 |
| xuong-dong-tac | Chuyển động | 23 | 605 | 0 | 0 |
| xuong-dong-tron | Chuyển động | 16 | 878 | 0 | 1 |
| xuong-da | Da | 31 | 4606 | 1 | 3 |
| xuong-do-da | Da | 66 | 8371 | 0 | 11 |
| xuong-phu | Da | 40 | 5402 | 0 | 5 |
| xuong-kieu | Lõi | 45 | 4156 | 0 | 0 |
| xuong-loi | Lõi | 5 | 391 | 0 | 0 |
| xuong-nguon | Lõi | 64 | 7172 | 0 | 0 |
| xuong-npz | Lõi | 9 | 878 | 0 | 0 |
| xuong-vang | Lõi | 10 | 1024 | 0 | 0 |
| xuong-mat | Mặt | 20 | 2476 | 0 | 1 |
| xuong-mat-hinh | Mặt | 31 | 2913 | 0 | 0 |
| xuong-mat-khop | Mặt | 6 | 231 | 0 | 0 |
| xuong-mat-nep | Mặt | 6 | 381 | 0 | 0 |
| xuong-mat-song | Mặt | 9 | 478 | 0 | 0 |
| xuong-mat-tach | Mặt | 19 | 1822 | 0 | 0 |
| xuong-mat-vung | Mặt | 23 | 1946 | 0 | 0 |
| xuong-mat-xuong | Mặt | 36 | 4146 | 0 | 0 |
| xuong-toc | Tóc và quần áo | 15 | 1556 | 1 | 2 |
| xuong-vai | Tóc và quần áo | 16 | 711 | 0 | 0 |
| xuong-app | Xem / giao diện | 31 | 2270 | 0 | 3 |
| xuong-ve | Xem / giao diện | 53 | 4653 | 0 | 1 |
| xuong-xem | Xem / giao diện | 50 | 6314 | 0 | 6 |
| xuong-kiem | Xuất và kiểm thử | 19 | 2294 | 0 | 1 |
| xuong-kiem-vrm | Xuất và kiểm thử | 22 | 2770 | 0 | 2 |
| xuong-vrm | Xuất và kiểm thử | 11 | 578 | 0 | 0 |
| xuong-xuat | Xuất và kiểm thử | 23 | 1666 | 0 | 0 |
| xuong-xuat-web | Xuất và kiểm thử | 10 | 714 | 0 | 0 |
| ke_hoach/cong_cu | chưa rõ | 4 | 367 | 0 | 0 |
| vang_py | chưa rõ | 100 | 9686 | 0 | 1 |
| xuong-anh | chưa rõ | 13 | 1126 | 0 | 0 |
| xuong-bang | chưa rõ | 22 | 1138 | 0 | 0 |
| xuong-cli | chưa rõ | 14 | 1520 | 0 | 0 |
| xuong-glb | chưa rõ | 28 | 3073 | 0 | 0 |
| xuong-lo-xo | chưa rõ | 15 | 1152 | 0 | 0 |
| xuong-luong | chưa rõ | 11 | 1149 | 0 | 0 |
| xuong-pbd | chưa rõ | 20 | 2008 | 0 | 0 |
| xuong-tien-trinh | chưa rõ | 11 | 1302 | 0 | 0 |
| xuong-va-cham | chưa rõ | 20 | 2313 | 0 | 0 |

Ghi chú: Đã gồm cả `examples/` (các crate bang, dong-do, kieu, ve, xem); `benches/` không có file `.rs`. `vang_py` là Python (chưa rõ miền, theo tên là phần "vàng" của Lõi).

## 2a. File >300 dòng (vi phạm) và cách tách

| Dòng | File | Miền | Đề xuất tách |
|---:|---|---|---|
| 496 | crates/xuong-da/tests/kiem_da_1_dot2.rs | Da | tách theo nhóm test t12/t13/t14 thành `tests/kiem_da_1_dot2/{chung,t12_lbs,t13_dqs,t14_cor}.rs` (hàm giúp `luoi`,`mats`,`lbs64`,`xem_gan` vào `chung`), file cũ chỉ còn `mod`. |
| 339 | crates/xuong-toc/src/chan_toc.rs | Tóc và quần áo | tách `src/chan_toc/{mod,thanh_phan,do_sau,truong_huong,van_chuyen}.rs`: `mod` giữ `tim_chan`/`chan_va_do_sau`; `truong_huong`+`tim_phu_thuoc`, `van_chuyen` thành module riêng. |
| 331 | crates/xuong-dong-nhap/tests/kiem_6_1.rs | Chuyển động | tách `tests/kiem_6_1/{dung_bvh,nguoi_21_khop,file_hong,chong_panic,long_sau}.rs`; sinh chuỗi BVH (`ghi_khop`,`nguoi`,`chuoi`,`day_du`) vào `dung_bvh`. |
| 306 | crates/xuong-dong-nhap/tests/kiem_6_3.rs | Chuyển động | tách `tests/kiem_6_3/{bo_ten_mau,danh_gia,ca_kho}.rs`: dựng bộ tên (`mixamo`,`cmu_cgspeed`,`rigify`,`vroid`) tách khỏi các `#[test]`. |

## 2b. File 201–300 dòng: 20 file dài nhất

| Dòng | File | Miền | Hàm >100 |
|---:|---|---|---|
| 299 | crates/xuong-dong/tests/xoay_tg.rs | Chuyển động | không |
| 298 | crates/xuong-do-da/tests/kiem_da_3_dot4.rs | Da | không |
| 298 | crates/xuong-xem/tests/kiem_xem_0_4.rs | Xem / giao diện | không |
| 297 | crates/xuong-do-da/src/tu_the_chuan.rs | Da | không |
| 294 | crates/xuong-dong/tests/kiem_1_1.rs | Chuyển động | không |
| 289 | crates/xuong-toc/src/cum_soi.rs | Tóc và quần áo | không |
| 284 | crates/xuong-xem/tests/kiem_xem_0_4_b.rs | Xem / giao diện | không |
| 279 | crates/xuong-xem/tests/da.rs | Xem / giao diện | không |
| 275 | crates/xuong-kiem-vrm/src/qt_gltf.rs | Xuất và kiểm thử | không |
| 269 | crates/xuong-da/tests/kiem_da_1_dot4.rs | Da | không |
| 264 | crates/xuong-dong-do/tests/kiem_0_3.rs | Chuyển động | không |
| 263 | crates/xuong-kiem/src/kieu.rs | Xuất và kiểm thử | không |
| 263 | crates/xuong-phu/tests/chung_b/mod.rs | Da | không |
| 256 | crates/xuong-dong/src/gia.rs | Chuyển động | không |
| 255 | crates/xuong-dong-nhap/src/bvh_doc.rs | Chuyển động | không |
| 251 | crates/xuong-do-da/tests/kiem_dot2/bvh_xuyen.rs | Da | không |
| 249 | crates/xuong-app/tests/kiem_gd_2_1.rs | Xem / giao diện | không |
| 247 | crates/xuong-kiem-vrm/src/qt_humanoid.rs | Xuất và kiểm thử | không |
| 247 | crates/xuong-xem/tests/bang.rs | Xem / giao diện | không |
| 244 | crates/xuong-dong-nhap/tests/bvh_doc.rs | Chuyển động | không |

Tổng số file 201–300: 46 (đều không có hàm >100 dòng, đã đo trên toàn bộ file).

## 3. Hàm >100 dòng

**Không có.** Script đo mọi hàm `fn` của toàn bộ 1037 file (Rust: đếm ngoặc nhọn sau khi bỏ chú thích/chuỗi; Python: theo thụt lề `def`). Hàm dài nhất: `trong_so_that` (crates/xuong-mat-xuong/tests/trong_so_that.rs) 99 dòng, `duong_that` (cùng crate) 97 dòng, `lop_that` 83, `doi_xung_that` 80, `rigify_that` 79. Gần ngưỡng nhưng chưa vi phạm; không cần tách.

Giới hạn đo: bộ phân tích là regex/ngoặc nhọn, không phải trình phân tích cú pháp Rust; macro sinh `fn` và hàm lồng chỉ đếm theo ngoặc nên có thể lệch vài dòng.

## 4. main.rs / lib.rs

Có 45 file main.rs/lib.rs. Không file nào là kiểu "chứa logic nặng"; kết quả kiểm:

| File | Dòng | Nhận xét |
|---|---:|---|
| crates/xuong-luong/src/lib.rs | 71 | >60 dòng: chứa kiểu `TuyChon`/`KetQuaBuoc`/`BaoCao` + 3 hàm chỉ ủy quyền sang `doc`/`kiem`/`chay`; riêng `kiem_luong` có 1 dòng map nhỏ. Gần đúng quy tắc; đề xuất chuyển 3 struct sang `kieu.rs` và `pub use`. |
| crates/xuong-tien-trinh/src/lib.rs | 49 | ≤60, nhưng có `impl Plugin for PluginTienTrinh` và 2 hàm bọc; toàn ủy quyền. Có thể chuyển sang `plugin.rs`. |
| crates/xuong-cli/src/main.rs, xuong-app/src/main.rs, xuong-xem/src/main.rs | 24 / 18 / 17 | Chỉ đọc đối số, in trợ giúp, gọi `chay`; đạt. |

Các lib.rs còn lại ≤60 dòng, chỉ `mod`/`pub use`.

## 5. Tóm tắt
- Vi phạm cứng: 4 file test/src >300 dòng (3 file test, 1 file src). Không hàm >100. Python: không file >300 (lớn nhất `vang_py/_sinh_da_do_nen_cat.py` 205).
- Ưu tiên sửa: `xuong-toc/src/chan_toc.rs` (src duy nhất vi phạm).
