# Toc + Vai: luot test (nguoi chay test, khong sua code)

Log: `C:\Users\Ryzen\AppData\Local\Temp\claude\s\279084766631\scratchpad\luot_test\` (`*_debug.log`, `*_ignored.log`, `r2_*`, `r3_*`, `r4_*`). Trang thai: XONG.

## 1. Tong hop crate
| crate | debug qua | debug truot | ignored (debug) | release --ignored qua | release --ignored truot |
|---|---|---|---|---|---|
| xuong-va-cham | 48 | 0 | 2 | 2 | 0 |
| xuong-lo-xo | 44 | 0 | 4 | 1 | 3 (xem do) |
| xuong-toc | 48 | 0 | 5 | 4 | 1 |
| xuong-pbd | 65 | 0 | 4 | 4 | 0 |
| xuong-vai | 79 | 1 | 13 | xem muc 3 | 4 (vua_dang, dau_cuoi, mat_na_an, toan_kho) |

## 2. DANH SACH DO
| # | test | so do | assert | tai may |
|---|---|---|---|---|
| 1 | xuong-vai `vay_lo_xo::sau_tu_the_khong_xuyen_dui_qua_5mm` (DEBUG, khong ignored) | squat: 12/12 chuoi xuyen > 5 mm, max 18.98 mm | `12 dinh xuyen > 5 mm` left 12 right 0 (vay_lo_xo.rs:82) | - |
| 2 | xuong-vai `vua_dang::that_kho_xuyen_nghi_2mm` | chi 7/23 bo dat (can >= 81 %); 15 bo xuyen 3.9-4.5 mm | `chi 7/23 bo xuyen max <= 2 mm` (vua_dang.rs:193) | thap |
| 3 | xuong-vai `dau_cuoi::ba_bo_that_dau_cuoi` | thieu bo trong kho: gloria, tifa suon xam, capheny kimono (sau loai cung) | `thieu bo trong kho` (dau_cuoi.rs:74) | - |
| 4 | xuong-vai `mat_na_an::quet_do_cao_nhin_khong_thung` | ao 1-1.4, do cao 70 do: da lo 0.1675 % (80 do: 0.0668 %; -80 do: 0.1457 %) | assert mat_na_an.rs:199 (da lo > nguong) | - |
| 5 | xuong-vai `toan_kho::toan_kho_6_tu_the_81_phan_tram` | DAT 0/23 bo (can >= 81 %); chay 608 s | xem 3c | - |
| 11 | xuong-pbd `buoc::toc_do_luoi_5k` | 7.248 (qua, log cu) / 9.025 (TRUOT, chay chung toan_kho) / sau do idle 7.046, 6.777, 7.858 (qua) ; nguong 8 ms | buoc.rs:190 | cpu 76 / ~100 / 54, 100, 86 % |
| 6 | xuong-toc `dau_cuoi::that_dau_cuoi` (non-ignored, release) | White hair: 0.3078 / 0.3140 / 0.3814 ms (nguong 0.3) | assert dau_cuoi.rs:57 | cpu 94 / 10 / 76 % |
| 7 | xuong-lo-xo `buoc_toc_do::toc_do_40_chuoi_8_khop_12_collider` | 0.2000 (log cu) / 0.1690 (qua) / 0.2106 ms (nguong 0.2) | assert buoc_toc_do.rs:120; 3 lan: tuot, qua, tuot | cpu 35 / 68 / 85 % |
| 8 | xuong-lo-xo `doi_chieu_vang::tang_b_chay_tu_do_mac_dinh` | lech max 0.1214 m, 2.035 rad (buoc 392, chuoi 2), 2404 ca | doi_chieu_vang.rs:154 | - |
| 9 | xuong-lo-xo `doi_chieu_vang::tang_b_mot_buoc_mac_dinh` | lech max 0.0277 m, 0.883 rad (buoc 162, chuoi 2), 1384 ca | doi_chieu_vang.rs:142 | - |
| 10 | xuong-toc `va_cham_toc::that_6_tu_the_tieu_chi_lo_xo` (#[ignore], co chu dich theo cong toc.toml: duong chi lo xo) | 88 dinh xuyen dau/co/vai > 3 mm (gio_tay_160 35 dinh 25.8 mm; cui_40_quay_70 48 dinh 26.3 mm) | left 88 right 0 | - |

Ghi chu: #8, #9 la 2 ca "khac chu dich thuat toan" ma cong toc.toml da loai khoi cong. #10 cung bi loai khoi cong.

## 3. Test toc do (release, qua)
- pbd `toc_do_luoi_5k`: 7.248 ms/khung (4 luong) < 8 ms: QUA (sat nguong).
- toc `day_toc_that::that_6_tu_the_tieu_chi_app` (release): buoc day tb 0.609 / p99 1.254 / max 1.714 ms; lo xo 0.265; gan da toc 0.150: QUA (assert tb).
- vai: day_ao 20k 0.634-0.841 ms trung vi; proxy 531k tam giac 2.55 s (< 5 s); proxy_ca_kiem 4.39 s; do_xuyen 149 ms; bam_truot 76.9 ms; chuyen_trong_so 78.9 ms: QUA.
- vai `vai_rong` (2 test): QUA; vay_day gian max 3.72 %, xuyen 0.
- vai `vay_than_that`: QUA (squat: 40 dinh xuyen chan max 19.0 mm @12 chuoi, test van xanh).
- vai `vay_lo_xo`: khong co test ignored.

## 3b. Kho quan ao that (`vua_dang::that_kho_xuyen_nghi_2mm`, CSV: `D:\single-person-v4\xuong\_thu\vai\bang.csv`, `bang_manh.csv`)
DAT (<= 2 mm): ada_wong vay_xanh (0), ada_wong vay_xanh_tim_kinh (0), dolia yu_tien_ca (1.05), dyadia ao_cang_cua (0), mai ao_thun_kinh (0), sci_fi_girl vay_giay (0), tifa_piss bikini_tim_dep (0).
TRUOT: capheny kimono 3.90; dolia ren 4.49; dong_the vai 4.38; evita giap_ao_choang 4.41; gloria bo_cong_so 4.30; hayley harley_cong_so 4.46; mint ao_khoac_beo 4.44; quiet do_chien 4.43; realistic_1 ao_quan_tam 4.47; sci_fi_girl_than_moi ao_quan_nen 4.51; sinestrea vay_xanh_mu 4.32; tifa suon_xam 4.47; topless_heels giay_cao_got_quan_lot 4.49; vay_den vay_den_boot 4.40; women_in_jeans jean_ao_len 4.46. mai_shiranui bo_do_mai: file GLB khong ton tai (loi nap).

## 3c. toan_kho (6 tu the, CSV: `D:\single-person-v4\xuong\_thu\vai\toan_kho.csv`), 0/23 DAT, 608 s
- 15 bo: panic `chon_ghim: khong co vong ghim nao om quanh truc than (nguong 0.01 m)` (src/ghim_than.rs:19:64): ada_wong vay_xanh, vay_xanh_tim_kinh, capheny kimono, dolia ren, dolia yu_tien_ca, dyadia ao_cang_cua, evita giap_ao_choang, gloria bo_cong_so, hayley harley_cong_so, mint ao_khoac_beo, quiet do_chien, sci_fi_girl vay_giay, tifa suon_xam, tifa_piss bikini_tim_dep, vay_den vay_den_boot.
- gian > 5 %: mai ao_thun_kinh 2469 % (132 ms/khung), realistic_1 ao_quan_tam 5661 %, sci_fi_girl_than_moi ao_quan_nen 5914 %, topless_heels giay_cao_got 4276 %, women_in_jeans jean_ao_len 879 %.
- xuyen + gian: dong_the vai 574 dinh, max 25.22 mm, gian 717 %; sinestrea vay_xanh_mu 39 dinh, 7.11 mm, gian 781 %.
- mai_shiranui bo_do_mai: loi nap, file GLB khong ton tai.

## 4. Cong xuong-kiem (`cargo run --offline -p xuong-kiem --release -- cong --mien <m>`, cwd = xuong/)
- toc: 23/23 DAT, 0 TRUOT (log r4_cong_toc.log; TOC-1.5 102 s la lau nhat).
- vai: 25 cong: 20 DAT, 5 TRUOT (ma thoat 101): VAI-1.8 (pbd buoc+nhan --include-ignored: toc_do_luoi_5k > 8 ms khi may tai cao, idle thi qua), VAI-2.3 (vua_dang 7/23), VAI-3.4 (vay_lo_xo debug squat xuyen 18.98 mm, muc 2 #1), VAI-3.5 (dau_cuoi thieu 3 bo), VAI-3.6 (toan_kho 0/23, 595 s).

## 5. File .rs > 300 dong trong 5 crate (ke ca tests)
Khong co. Lon nhat: xuong-vai/tests/day_ao.rs 295, xuong-vai/src/kieu.rs 283.
