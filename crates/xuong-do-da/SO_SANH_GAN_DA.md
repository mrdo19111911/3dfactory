# So sánh 3 cách gắn da: LBS / DQS / CoR, có và không xương phụ (DA-1.8; in lại ở DA-5.2) — 2026-12-10

**DA-5.2 (2026-12-10):** người dùng ĐÃ CHỐT mặc định = **LBS + xương phụ**, xương phụ mặc định = cấu hình #14 (206 xương),
nền cổng N v5. Bảng dưới in lại với "+phụ" = #14 và nền v5. Bảng cũ (V1 174 xương, nền v4) tóm tắt ở cuối file.

**Mọi số trong file do code in ra** (`tests/so_sanh.rs::so_sanh_antonia_in_bang`, thư viện `src/so_sanh.rs` +
`src/so_sanh/bang.rs`). Phần bảng dưới đây là nguyên văn đầu ra của lệnh (in lại 2026-12-10 sau khi ngưỡng P "w cắt"
nới 3 % → 5 %), chỉ thêm tiêu đề và kết luận. Riêng cột ms/khung và chuẩn bị ms là số đo thời gian, dao động giữa
các lần chạy (±10 %) nên chỉ đọc là "khoảng"; mọi cột khác trùng bit giữa các lần chạy.

Lệnh tái hiện (~18 s, chạy trong `xuong/`):
```
cargo test -p xuong-do-da --release --test so_sanh -- --ignored --nocapture --test-threads=1
```

## Cách đo

- Nhân vật: Antonia golden `da/lbs_antonia` (54 xương chính). "+phụ" = xương phụ MẶC ĐỊNH `xuong_phu::cau_hinh::
  them_mac_dinh` (#14: 206 xương = 54 chính + 24 xoắn + 96 sửa + 32 vành nới), tính lại mỗi tư thế (`chuoi::tinh_ghi`).
- Cổng: `cong::chay_cong_k` với `CauHinhCong::default()` (cắt k = `NEN_K` = 6, như nền), cấp N và P, 17 tư thế
  chuẩn (`bo_17`), 67 ô; cùng thước một ô, cùng ngưỡng, cùng chỉ số toàn cục. Không sửa gì trong `cong.rs`: cổng vốn
  nhận `GanDa` bất kỳ qua `tao_gan`.
- Bộ gắn: `xuong_da::kieu::tao(CachGan::Lbs | Dqs)`; CoR = `GanCor` (tâm xoay tính đa luồng ở bước chuẩn bị, gắn da
  1 luồng). ms/khung = trung bình `GanDa::gan` (1 luồng, 20 lần × 17 tư thế, ma trận da dựng sẵn, sau cắt k = 6).
  "chuẩn bị ms" = `tao(...)` gồm `chuan_bi` (CoR = tính tâm xoay, mọi luồng máy).
- **Lưu ý khi đọc cột N**: nền N chính là LBS+phụ (golden Python `nen_antonia_phu14_k6_v5`), nên LBS+phụ đạt N 67/67 theo
  định nghĩa; với cách khác, "đạt N" = "không tệ hơn LBS+phụ ở mọi chỉ số của ô". So sánh công bằng giữa các cách
  là cột **P** (ngưỡng tuyệt đối bảng A) và các cột số đo.
- Đếm trong bảng tóm tắt = cộng trên 67 ô; V/V0 xấu = ô xa 1 nhất (giữ dấu).

## Kết quả (nguyên văn đầu ra, DA-5.2: +phụ = #14, nền v5)

k = 6 (NEN_K), luồng gắn da = 1

| cách | xương | N đạt | P đạt | toàn cục trượt N | toàn cục trượt P | lật Σ | xuyên Σ | nếp Σ | giãn>2 Σ | bẹp<0,5 Σ | V/V0 xấu | r/r0 min | lồi max mm | lõm min mm | cạnh max | \|V thân−1\| | lệch T/P mm | ms/khung | chuẩn bị ms |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| LBS+phụ | 206 | 67/67 | 24/67 | — | lech_trai_phai_mm | 1023 | 5610 | 1414 | 770 | 6059 | 0.4882 | 0.5991 | +5.42 | -7.37 | 7.236 | 0.00463 | 2.883 | 0.363 | 0 |
| DQS+phụ | 206 | 18/67 | 19/67 | lech_trai_phai_mm, the_tich_than | lech_trai_phai_mm | 653 | 4488 | 1173 | 1143 | 6692 | 0.7010 | 0.7418 | +5.54 | -5.38 | 7.343 | 0.00489 | 3.036 | 1.467 | 0 |
| CoR+phụ | 206 | 14/67 | 17/67 | — | lech_trai_phai_mm | 1586 | 6214 | 1737 | 931 | 6670 | 0.6228 | 0.6502 | +5.43 | -6.83 | 7.295 | 0.00292 | 2.923 | 0.966 | 201 |
| LBS | 54 | 39/67 | 16/67 | the_tich_than | the_tich_than | 1832 | 6243 | 1569 | 729 | 7380 | 0.4882 | 0.5991 | +3.30 | -69.11 | 5.736 | 0.07611 | 0.048 | 0.312 | 0 |
| DQS | 54 | 5/67 | 11/67 | the_tich_than | — | 1124 | 5072 | 1399 | 1366 | 7472 | 0.7010 | 0.6039 | +3.47 | -5.38 | 7.439 | 0.01896 | 0.048 | 1.371 | 0 |
| CoR | 54 | 2/67 | 11/67 | lech_trai_phai_mm, the_tich_than | lech_trai_phai_mm | 3000 | 7138 | 2244 | 1025 | 7864 | 0.6228 | 0.6329 | +14.54 | -27.92 | 7.595 | 0.01523 | 6.060 | 0.904 | 128 |

**Số ô trượt P theo chỉ số**

| chỉ số | LBS+phụ | DQS+phụ | CoR+phụ | LBS | DQS | CoR |
|---|---|---|---|---|---|---|
| bep05 | 6 | 10 | 10 | 10 | 14 | 14 |
| canh_max | 1 | 1 | 1 | 2 | 2 | 1 |
| canh_min | 2 | 2 | 2 | 2 | 2 | 2 |
| gian2 | 0 | 1 | 0 | 1 | 3 | 3 |
| lat | 24 | 22 | 32 | 34 | 32 | 42 |
| loi | 2 | 2 | 2 | 2 | 2 | 2 |
| lom | 0 | 0 | 0 | 2 | 0 | 0 |
| nep | 0 | 0 | 0 | 5 | 4 | 5 |
| r_min | 0 | 0 | 0 | 2 | 0 | 0 |
| v_max | 0 | 0 | 0 | 0 | 4 | 0 |
| v_min | 37 | 33 | 34 | 49 | 42 | 44 |
| xuyen | 4 | 4 | 6 | 12 | 12 | 12 |


**Ô đạt N / P (trên số ô của tư thế)**

| tư thế | LBS+phụ | DQS+phụ | CoR+phụ | LBS | DQS | CoR |
|---|---|---|---|---|---|---|
| khuyu_45 | 2/2 · 2/2 | 2/2 · 2/2 | 2/2 · 2/2 | 0/2 · 2/2 | 0/2 · 2/2 | 0/2 · 2/2 |
| khuyu_70 | 2/2 · 2/2 | 2/2 · 2/2 | 2/2 · 2/2 | 0/2 · 0/2 | 0/2 · 0/2 | 0/2 · 0/2 |
| khuyu_90 | 2/2 · 2/2 | 2/2 · 2/2 | 2/2 · 2/2 | 0/2 · 0/2 | 0/2 · 0/2 | 0/2 · 0/2 |
| khuyu_120 | 2/2 · 0/2 | 2/2 · 0/2 | 0/2 · 0/2 | 0/2 · 0/2 | 0/2 · 0/2 | 0/2 · 0/2 |
| khuyu_140 | 2/2 · 0/2 | 0/2 · 0/2 | 0/2 · 0/2 | 0/2 · 0/2 | 0/2 · 0/2 | 0/2 · 0/2 |
| goi_120 | 2/2 · 2/2 | 0/2 · 1/2 | 0/2 · 2/2 | 0/2 · 0/2 | 0/2 · 0/2 | 0/2 · 0/2 |
| hang_90 | 2/2 · 0/2 | 0/2 · 0/2 | 1/2 · 0/2 | 0/2 · 0/2 | 0/2 · 0/2 | 0/2 · 0/2 |
| vai_90 | 2/2 · 0/2 | 2/2 · 1/2 | 1/2 · 0/2 | 0/2 · 0/2 | 0/2 · 0/2 | 0/2 · 0/2 |
| vai_150 | 2/2 · 0/2 | 1/2 · 0/2 | 0/2 · 0/2 | 0/2 · 0/2 | 0/2 · 0/2 | 0/2 · 0/2 |
| co_cui_40 | 2/2 · 2/2 | 0/2 · 0/2 | 0/2 · 0/2 | 2/2 · 2/2 | 0/2 · 0/2 | 0/2 · 0/2 |
| co_ngua_40 | 2/2 · 1/2 | 1/2 · 2/2 | 1/2 · 2/2 | 2/2 · 1/2 | 1/2 · 2/2 | 1/2 · 2/2 |
| co_xoay_40 | 2/2 · 2/2 | 0/2 · 0/2 | 0/2 · 0/2 | 2/2 · 2/2 | 0/2 · 0/2 | 0/2 · 0/2 |
| co_nghieng_40 | 2/2 · 2/2 | 0/2 · 0/2 | 0/2 · 0/2 | 1/2 · 2/2 | 0/2 · 0/2 | 0/2 · 0/2 |
| ngoi_xom | 6/6 · 4/6 | 0/6 · 4/6 | 2/6 · 2/6 | 0/6 · 2/6 | 0/6 · 2/6 | 0/6 · 2/6 |
| van_than_45 | 3/3 · 3/3 | 1/3 · 3/3 | 1/3 · 3/3 | 2/3 · 3/3 | 1/3 · 3/3 | 1/3 · 3/3 |
| van_cang_tay_90 | 2/2 · 2/2 | 2/2 · 2/2 | 2/2 · 2/2 | 0/2 · 2/2 | 0/2 · 2/2 | 0/2 · 2/2 |
| nam_tay | 30/30 · 0/30 | 3/30 · 0/30 | 0/30 · 0/30 | 30/30 · 0/30 | 3/30 · 0/30 | 0/30 · 0/30 |

**V/V0 xa 1 nhất · r/r0 nhỏ nhất**

| tư thế | LBS+phụ | DQS+phụ | CoR+phụ | LBS | DQS | CoR |
|---|---|---|---|---|---|---|
| khuyu_45 | 0.998 · 1.000 | 0.998 · 1.000 | 0.998 · 1.000 | 0.988 · 1.000 | 0.989 · 1.000 | 0.989 · 1.000 |
| khuyu_70 | 0.990 · 1.000 | 0.993 · 1.000 | 0.991 · 1.000 | 0.955 · 1.000 | 0.965 · 1.000 | 0.966 · 1.000 |
| khuyu_90 | 0.983 · 1.000 | 0.988 · 1.000 | 0.985 · 1.000 | 0.926 · 1.000 | 0.946 · 1.000 | 0.948 · 1.000 |
| khuyu_120 | 0.915 · 1.000 | 0.925 · 1.000 | 0.918 · 1.000 | 0.884 · 1.000 | 0.917 · 1.000 | 0.922 · 1.000 |
| khuyu_140 | 0.863 · 1.000 | 0.877 · 1.000 | 0.868 · 1.000 | 0.863 · 0.843 | 0.898 · 0.979 | 0.907 · 0.954 |
| goi_120 | 0.978 · 1.000 | 1.002 · 1.000 | 0.983 · 1.000 | 0.794 · 1.000 | 0.916 · 1.000 | 0.932 · 1.000 |
| hang_90 | 0.998 · 0.767 | 1.025 · 0.770 | 1.003 · 0.767 | 0.809 · 0.631 | 1.085 · 0.673 | 0.978 · 0.671 |
| vai_90 | 0.935 · 1.000 | 0.940 · 1.000 | 0.935 · 1.000 | 0.837 · 1.000 | 0.889 · 1.000 | 0.865 · 1.000 |
| vai_150 | 0.858 · 1.000 | 0.881 · 1.000 | 0.856 · 1.000 | 0.644 · 1.000 | 0.756 · 1.000 | 0.700 · 1.000 |
| co_cui_40 | 1.023 · 0.942 | 1.027 · 0.947 | 1.026 · 0.949 | 1.023 · 0.942 | 1.027 · 0.947 | 1.026 · 0.949 |
| co_ngua_40 | 0.960 · 1.003 | 0.974 · 1.003 | 0.970 · 1.003 | 0.961 · 1.003 | 0.974 · 1.003 | 0.971 · 1.003 |
| co_xoay_40 | 0.982 · 0.986 | 1.000 · 0.994 | 0.993 · 0.994 | 0.982 · 0.986 | 1.000 · 0.994 | 0.992 · 0.994 |
| co_nghieng_40 | 0.988 · 0.988 | 1.003 · 0.999 | 0.994 · 1.000 | 0.985 · 0.988 | 1.000 · 0.999 | 0.990 · 1.000 |
| ngoi_xom | 0.954 · 0.747 | 1.041 · 0.748 | 0.961 · 0.746 | 0.678 · 0.680 | 1.113 · 0.604 | 0.917 · 0.633 |
| van_than_45 | 0.983 · 0.993 | 1.000 · 0.994 | 0.998 · 0.994 | 0.983 · 0.993 | 1.000 · 0.994 | 0.998 · 0.994 |
| van_cang_tay_90 | 0.984 · 1.000 | 0.995 · 1.000 | 0.986 · 1.000 | 0.923 · 1.000 | 0.981 · 1.000 | 0.978 · 1.000 |
| nam_tay | 0.488 · 0.599 | 0.701 · 0.742 | 0.623 · 0.650 | 0.488 · 0.599 | 0.701 · 0.742 | 0.623 · 0.650 |

**lật · xuyên thêm · nếp mới (cộng các ô)**

| tư thế | LBS+phụ | DQS+phụ | CoR+phụ | LBS | DQS | CoR |
|---|---|---|---|---|---|---|
| khuyu_45 | 0 · 0 · 0 | 0 · 0 · 0 | 0 · 0 · 0 | 0 · 0 · 0 | 0 · 0 · 0 | 0 · 0 · 0 |
| khuyu_70 | 0 · 0 · 0 | 0 · 0 · 0 | 0 · 0 · 0 | 0 · 0 · 3 | 0 · 0 · 2 | 0 · 0 · 4 |
| khuyu_90 | 0 · 0 · 0 | 0 · 0 · 0 | 0 · 0 · 0 | 31 · 50 · 31 | 30 · 34 · 23 | 52 · 50 · 41 |
| khuyu_120 | 0 · 0 · 0 | 0 · 0 · 0 | 0 · 0 · 0 | 90 · 146 · 38 | 100 · 167 · 44 | 114 · 162 · 56 |
| khuyu_140 | 0 · 0 · 0 | 0 · 0 · 0 | 0 · 0 · 0 | 100 · 197 · 34 | 125 · 175 · 53 | 132 · 218 · 67 |
| goi_120 | 0 · 0 · 0 | 0 · 0 · 0 | 0 · 0 · 0 | 74 · 145 · 49 | 27 · 102 · 36 | 162 · 208 · 68 |
| hang_90 | 96 · 169 · 83 | 91 · 152 · 82 | 98 · 161 · 83 | 250 · 264 · 49 | 152 · 270 · 84 | 367 · 340 · 126 |
| vai_90 | 0 · 0 · 0 | 0 · 0 · 0 | 0 · 0 · 0 | 0 · 0 · 0 | 0 · 0 · 0 | 0 · 0 · 0 |
| vai_150 | 0 · 0 · 0 | 0 · 0 · 0 | 0 · 0 · 0 | 48 · 72 · 28 | 0 · 0 · 2 | 39 · 53 · 40 |
| co_cui_40 | 0 · 0 · 0 | 0 · 0 · 0 | 0 · 0 · 0 | 0 · 0 · 0 | 0 · 0 · 0 | 0 · 0 · 0 |
| co_ngua_40 | 0 · 0 · 0 | 0 · 0 · 0 | 0 · 0 · 0 | 0 · 0 · 0 | 0 · 0 · 0 | 0 · 0 · 0 |
| co_xoay_40 | 0 · 0 · 0 | 0 · 0 · 4 | 2 · 0 · 6 | 0 · 0 · 0 | 0 · 0 · 4 | 2 · 0 · 6 |
| co_nghieng_40 | 0 · 0 · 2 | 4 · 0 · 2 | 4 · 0 · 2 | 0 · 0 · 2 | 4 · 0 · 2 | 4 · 0 · 2 |
| ngoi_xom | 210 · 524 · 159 | 188 · 579 · 155 | 221 · 533 · 176 | 504 · 434 · 130 | 303 · 567 · 187 | 854 · 587 · 324 |
| van_than_45 | 0 · 0 · 0 | 0 · 0 · 0 | 0 · 0 · 0 | 0 · 0 · 0 | 0 · 0 · 0 | 0 · 0 · 0 |
| van_cang_tay_90 | 0 · 0 · 0 | 0 · 0 · 0 | 0 · 0 · 0 | 18 · 18 · 35 | 13 · 0 · 32 | 13 · 0 · 40 |
| nam_tay | 717 · 4917 · 1170 | 370 · 3757 · 930 | 1261 · 5520 · 1470 | 717 · 4917 · 1170 | 370 · 3757 · 930 | 1261 · 5520 · 1470 |

**giãn>2 · bẹp<0,5 · cạnh max**

| tư thế | LBS+phụ | DQS+phụ | CoR+phụ | LBS | DQS | CoR |
|---|---|---|---|---|---|---|
| khuyu_45 | 0 · 0 · 1.09 | 0 · 0 · 1.09 | 0 · 0 · 1.09 | 0 · 0 · 1.10 | 0 · 0 · 1.10 | 0 · 0 · 1.10 |
| khuyu_70 | 0 · 0 · 1.29 | 0 · 0 · 1.29 | 0 · 0 · 1.29 | 0 · 70 · 1.30 | 0 · 61 · 1.34 | 0 · 71 · 1.30 |
| khuyu_90 | 0 · 0 · 1.47 | 0 · 0 · 1.47 | 0 · 0 · 1.47 | 0 · 99 · 1.41 | 0 · 118 · 1.54 | 0 · 125 · 1.43 |
| khuyu_120 | 4 · 4 · 1.51 | 4 · 0 · 1.52 | 2 · 4 · 1.51 | 0 · 70 · 1.51 | 0 · 94 · 1.84 | 0 · 84 · 1.59 |
| khuyu_140 | 4 · 27 · 1.60 | 4 · 20 · 1.65 | 4 · 28 · 1.60 | 0 · 56 · 1.53 | 8 · 84 · 2.04 | 8 · 83 · 2.10 |
| goi_120 | 22 · 9 · 2.24 | 30 · 5 · 2.31 | 23 · 9 · 2.23 | 24 · 306 · 2.80 | 80 · 193 · 3.19 | 65 · 317 · 3.03 |
| hang_90 | 195 · 196 · 5.51 | 186 · 199 · 5.56 | 178 · 202 · 5.53 | 194 · 360 · 4.64 | 210 · 226 · 5.55 | 174 · 345 · 5.50 |
| vai_90 | 12 · 0 · 2.60 | 12 · 0 · 2.61 | 12 · 0 · 2.59 | 20 · 0 · 3.46 | 26 · 0 · 3.65 | 14 · 0 · 2.90 |
| vai_150 | 73 · 220 · 4.72 | 77 · 204 · 4.79 | 69 · 214 · 4.66 | 51 · 256 · 5.74 | 115 · 259 · 7.44 | 55 · 259 · 4.69 |
| co_cui_40 | 0 · 24 · 1.39 | 0 · 26 · 1.41 | 0 · 26 · 1.38 | 0 · 24 · 1.39 | 0 · 26 · 1.41 | 0 · 26 · 1.38 |
| co_ngua_40 | 0 · 0 · 1.70 | 0 · 0 · 1.69 | 0 · 0 · 1.70 | 0 · 0 · 1.70 | 0 · 0 · 1.69 | 0 · 0 · 1.70 |
| co_xoay_40 | 6 · 20 · 2.21 | 0 · 30 · 2.19 | 0 · 30 · 2.15 | 6 · 20 · 2.21 | 0 · 30 · 2.19 | 0 · 30 · 2.15 |
| co_nghieng_40 | 8 · 14 · 2.21 | 4 · 14 · 2.20 | 6 · 20 · 2.21 | 8 · 14 · 2.21 | 4 · 14 · 2.20 | 6 · 20 · 2.21 |
| ngoi_xom | 323 · 338 · 7.24 | 356 · 278 · 7.34 | 330 · 334 · 7.29 | 294 · 855 · 5.38 | 434 · 430 · 7.37 | 380 · 677 · 7.59 |
| van_than_45 | 0 · 0 · 1.50 | 0 · 0 · 1.51 | 0 · 0 · 1.50 | 0 · 0 · 1.43 | 0 · 0 · 1.44 | 0 · 0 · 1.43 |
| van_cang_tay_90 | 0 · 0 · 1.42 | 0 · 0 · 1.45 | 0 · 0 · 1.44 | 9 · 43 · 3.49 | 19 · 21 · 3.88 | 16 · 24 · 3.71 |
| nam_tay | 123 · 5207 · 2.34 | 470 · 5916 · 2.58 | 307 · 5803 · 2.77 | 123 · 5207 · 2.34 | 470 · 5916 · 2.58 | 307 · 5803 · 2.77 |

**lồi max · lõm min (mm)**

| tư thế | LBS+phụ | DQS+phụ | CoR+phụ | LBS | DQS | CoR |
|---|---|---|---|---|---|---|
| khuyu_45 | +0.6 · +0.0 | +0.6 · +0.0 | +0.6 · +0.0 | +0.0 · -0.2 | +0.0 · -0.0 | +0.0 · -0.1 |
| khuyu_70 | +2.0 · -0.0 | +2.0 · +0.2 | +2.0 · -0.0 | +0.0 · -2.1 | +0.0 · -0.0 | +0.2 · -0.6 |
| khuyu_90 | +3.2 · -0.1 | +3.2 · +0.3 | +3.2 · -0.2 | +0.0 · -5.0 | +0.0 · -0.0 | +0.4 · -1.4 |
| khuyu_120 | +3.5 · -0.6 | +3.5 · +0.3 | +3.5 · -0.7 | +0.0 · -11.5 | +0.0 · -0.0 | +0.9 · -2.8 |
| khuyu_140 | +3.5 · -1.1 | +3.5 · +0.3 | +3.5 · -1.3 | +0.0 · -16.8 | +0.0 · -0.0 | +1.3 · -3.7 |
| goi_120 | +5.1 · -1.7 | +5.2 · +0.9 | +5.1 · -1.9 | -0.0 · -43.2 | +0.0 · -0.0 | +6.2 · -17.5 |
| hang_90 | +0.0 · -5.3 | +0.0 · -3.3 | +0.0 · -5.0 | +0.0 · -40.5 | +0.6 · -0.1 | +8.7 · -16.2 |
| vai_90 | +3.0 · -0.5 | +3.0 · -0.0 | +3.0 · -0.7 | +0.0 · -6.0 | +0.0 · -0.0 | +2.1 · -5.6 |
| vai_150 | +4.6 · -2.3 | +4.7 · -0.1 | +4.6 · -3.1 | +0.0 · -25.6 | +0.0 · -0.0 | +9.1 · -24.9 |
| co_cui_40 | +1.0 · -3.3 | +1.1 · -3.3 | +1.0 · -3.1 | +1.0 · -3.3 | +1.1 · -3.3 | +1.0 · -3.1 |
| co_ngua_40 | +3.3 · -1.4 | +3.5 · -1.1 | +3.5 · -1.2 | +3.3 · -1.4 | +3.5 · -1.1 | +3.5 · -1.2 |
| co_xoay_40 | +0.2 · -1.0 | +0.5 · -0.5 | +0.5 · -0.6 | +0.2 · -1.0 | +0.5 · -0.5 | +0.5 · -0.7 |
| co_nghieng_40 | +2.3 · -2.6 | +2.5 · -2.5 | +2.4 · -2.4 | +2.3 · -2.6 | +2.5 · -2.5 | +2.4 · -2.5 |
| ngoi_xom | +5.4 · -7.4 | +5.5 · -3.7 | +5.4 · -6.8 | +0.0 · -69.1 | +0.8 · -0.1 | +14.5 · -27.9 |
| van_than_45 | +0.0 · -2.0 | +0.5 · -0.5 | +0.5 · -0.5 | +0.0 · -2.0 | +0.5 · -0.5 | +0.5 · -0.5 |
| van_cang_tay_90 | -0.0 · -1.1 | +0.0 · -0.0 | -0.0 · -0.9 | +0.0 · -12.8 | +0.0 · -0.0 | +1.2 · -2.4 |
| nam_tay | +3.2 · -4.8 | +3.4 · -5.4 | +3.2 · -5.4 | +3.2 · -4.8 | +3.4 · -5.4 | +3.2 · -5.4 |


**Ô đạt P theo vùng (cộng các tư thế)**

| vùng | LBS+phụ | DQS+phụ | CoR+phụ | LBS | DQS | CoR |
|---|---|---|---|---|---|---|
| f_index.01.L | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 |
| f_index.01.R | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 |
| f_index.02.L | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 |
| f_index.02.R | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 |
| f_index.03.L | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 |
| f_index.03.R | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 |
| f_middle.01.L | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 |
| f_middle.01.R | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 |
| f_middle.02.L | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 |
| f_middle.02.R | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 |
| f_middle.03.L | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 |
| f_middle.03.R | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 |
| f_pinky.01.L | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 |
| f_pinky.01.R | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 |
| f_pinky.02.L | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 |
| f_pinky.02.R | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 |
| f_pinky.03.L | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 |
| f_pinky.03.R | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 |
| f_ring.01.L | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 |
| f_ring.01.R | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 |
| f_ring.02.L | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 |
| f_ring.02.R | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 |
| f_ring.03.L | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 |
| f_ring.03.R | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 |
| foot.L | 1/1 | 1/1 | 1/1 | 1/1 | 1/1 | 1/1 |
| foot.R | 1/1 | 1/1 | 1/1 | 1/1 | 1/1 | 1/1 |
| forearm.L | 4/6 | 4/6 | 4/6 | 2/6 | 2/6 | 2/6 |
| forearm.R | 4/6 | 4/6 | 4/6 | 2/6 | 2/6 | 2/6 |
| head | 4/4 | 1/4 | 1/4 | 4/4 | 1/4 | 1/4 |
| neck | 3/4 | 1/4 | 1/4 | 3/4 | 1/4 | 1/4 |
| shin.L | 2/2 | 1/2 | 1/2 | 0/2 | 0/2 | 0/2 |
| shin.R | 2/2 | 2/2 | 1/2 | 0/2 | 0/2 | 0/2 |
| spine.001 | 1/1 | 1/1 | 1/1 | 1/1 | 1/1 | 1/1 |
| spine.002 | 1/1 | 1/1 | 1/1 | 1/1 | 1/1 | 1/1 |
| spine.003 | 1/1 | 1/1 | 1/1 | 1/1 | 1/1 | 1/1 |
| thigh.L | 0/2 | 0/2 | 0/2 | 0/2 | 0/2 | 0/2 |
| thigh.R | 0/2 | 0/2 | 0/2 | 0/2 | 0/2 | 0/2 |
| thumb.01.L | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 |
| thumb.01.R | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 |
| thumb.02.L | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 |
| thumb.02.R | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 |
| thumb.03.L | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 |
| thumb.03.R | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 | 0/1 |
| upper_arm.L | 0/2 | 1/2 | 0/2 | 0/2 | 0/2 | 0/2 |
| upper_arm.R | 0/2 | 0/2 | 0/2 | 0/2 | 0/2 | 0/2 |

## Kết luận

**Cổng P: không cách nào đạt.** Nhiều ô P nhất là **LBS + phụ (24/67)**; LBS thuần 16/67 nhưng trượt toàn cục
|V thân − 1| = 7,6 % (> 2 %, cả N lẫn P); DQS+phụ 19, CoR+phụ 17. Mọi cách "+phụ" cùng trượt toàn cục P ở lệch T/P
(2,88–3,04 mm > 0,05; do lưới/trọng số vai không đối xứng, xem dưới); lỗi này không phụ thuộc cách gắn. W cắt k = 6
(3,94 %) đạt P (ngưỡng 5 %, người dùng chốt 2026-12-10).

**ĐÃ CHỐT (người dùng, 2026-12-10): mặc định = LBS + xương phụ.** (Trước đây "LBS thuần nhiều ô P hơn" khiến cách đọc
tiêu chí phải chờ xác nhận; với xương phụ #14 thì LBS+phụ đạt P nhiều ô nhất cả khi tính LBS thuần.)

1. **Mặc định: LBS + xương phụ.** Đạt P nhiều ô nhất, nhanh nhất (khoảng 0,36 ms/khung 1 luồng, 36k đỉnh), không cần
   chuẩn bị, và là đường duy nhất xuất được GLB/VRM. Xương phụ sửa gần hết phần LBS hỏng ở khuỷu/gối/vai/vặn cẳng tay
   (lật/xuyên/nếp về 0 ở khuỷu, gối 120°, vai, vặn cẳng tay; lõm khuỷu 140° −16,8 → −1,1 mm; |V thân| 7,6 % → 0,46 %).
2. **DQS chỉ đáng thử ở bàn tay/ngón** (xương sửa đốt ngón DA-2.10 KHÔNG ĐẠT, mặc định TẮT — người dùng quyết GHI TỒN
   2026-12-10): nắm tay V xấu 0,488 → 0,701, r 0,599 → 0,742, lật 717 → 370, xuyên 4917 → 3757, nếp 1170 → 930 — nhưng
   vẫn trượt P cả 30 ô ngón và giãn>2 123 → 470. **Không bật DQS ở cổ/đầu** (LBS đạt P 4/4 head, 3/4 neck; DQS 1/4, 1/4)
   và **không bật ở khuỷu/gối** khi đã có phụ (DQS+phụ mất ô N khuỷu 140°, gối 120° chỉ 1/2 P; vai_90 thêm 1 ô P).
   Chưa đo bản trộn cách gắn theo vùng.
3. **Có xương phụ rồi thì DQS/CoR lợi gì:** về số đo, DQS+phụ tốt hơn LBS+phụ ở tổng lật (1023 → 653), xuyên
   (5610 → 4488), nếp (1414 → 1173), lõm — gần như toàn bộ phần lợi đến từ nắm tay và háng/ngồi xổm; |V thân| hơi
   tệ hơn (0,46 % → 0,49 %). Về cổng thì không: mất ô P ở cổ/đầu, khuỷu-gối không thêm ô nào. CoR+phụ thua DQS+phụ ở
   gần mọi cột (lật 1586, xuyên 6214).
4. **CoR (bản hiện tại) không nên làm mặc định cho trình xem**, trái với đề xuất ở 02_da.md mục 8: không phụ trợ,
   CoR có lật Σ 3000 (LBS 1832, DQS 1124), háng_90 lật 367 / ngồi xổm 854 (nhiều nhất bảng), lồi tới +14,5 mm, và
   lệch T/P 6,06 mm (LBS/DQS 0,048). Ưu điểm thật của CoR so với LBS thuần: thể tích (khuỷu/gối/vai, V thân
   7,6 % → 1,5 %), lõm nhỏ hơn nhiều. Thời gian khoảng 0,9–1,0 ms/khung + khoảng 130–200 ms chuẩn bị (đa luồng).

**Vì sao CoR lệch trái/phải ở vai** (không xương phụ: vai_90 1,44 mm, vai_150 6,06 mm): lưới Antonia đối xứng nhưng
**trọng số da vùng vai thì không** — ví dụ đỉnh 27860 (bên phải) có shoulder 0,24 / spine.003 0,08, còn đỉnh đối xứng
31826 (bên trái) có 0,30 / 0,03. LBS/DQS chỉ trộn ma trận theo trọng số nên lệch nhỏ (0,048 mm); CoR còn dùng trọng
số để tính TÂM XOAY của từng đỉnh (trung bình có trọng số theo độ giống trọng số), nên chênh trọng số hai bên bị
khuếch đại thành chênh vị trí tâm. Người kiểm (DA-1.8) đã thử ống vặn 180° và kết luận code CoR không lỗi — lệch
đến từ dữ liệu trọng số, không phải từ cách tính.

## Chưa làm / giới hạn

- Đề 02_da.md ghi file ở `xuong-da/SO_SANH_GAN_DA.md`; theo giao việc, file đặt ở `xuong-do-da/` (cạnh bộ đo). Tổng kết
  chốt cấu hình da: `xuong/crates/xuong-da/SO_SANH_DA.md` (DA-5.2).
- Không có đáp án Python cho DQS/CoR trên Antonia: số DQS/CoR chỉ từ Rust (bộ đo của cổng đã trùng golden Python ở
  LBS / LBS+phụ — `tests/cong.rs`, `tests/nen_cong.rs`).
- Thời gian đo trên một máy, 1 luồng gắn da; không kể pháp tuyến. Chưa thử DQS/CoR theo vùng (trộn cách gắn theo
  mặt nạ đỉnh) — kết luận (2) là đề xuất từ bảng theo tư thế, chưa đo trên bản trộn.

## Bảng cũ (DA-1.8, xương phụ V1 174 xương, nền v4) — tóm tắt

| cách | xương | N đạt | P đạt | lật Σ | xuyên Σ | nếp Σ | giãn>2 Σ | \|V thân−1\| | lệch T/P mm |
|---|---|---|---|---|---|---|---|---|---|
| LBS+phụ | 174 | 67/67 | 14/67 | 1024 | 5727 | 1461 | 876 | 0,01088 | 4,299 |
| DQS+phụ | 174 | 20/67 | 10/67 | 658 | 4608 | 1216 | 1255 | 0,00461 | 4,468 |
| CoR+phụ | 174 | 19/67 | 9/67 | 1587 | 6338 | 1785 | 1028 | 0,00658 | 4,335 |

Nguồn: biên bản `kiem/bien_ban/DA-1.8.toml` (vòng 2) và bản file này trước DA-5.2. Ba hàng không phụ không đổi.

## Đếm một lần theo ô (`cong::gan_lat` + `cong::xuong_chu`, cờ `CauHinhCong::lat_mot_o` / `dem_mot_o`, đợt 13, mặc định TẮT)

Mỗi phần tử lỗi của một tư thế chỉ tính cho MỘT ô. Phần tử là tam giác (lật, giãn2, bẹp), cạnh (nếp) hoặc cặp tam giác (xuyên).
Ô ứng viên là các ô đường cũ đã đếm phần tử đó.

**Vòng 1, luật A (tâm khớp gần nhất): SAI ở ngón cái.** Người kiểm (`tests/kiem_lat_mot_o.rs`) chỉ ra hai lỗi:
- Tam giác lật thật của xương sửa ngón cái về ô `f_index.01`, và tam giác của xương kẽ cái–trỏ về ô trỏ.
- Tam giác sát đoạn xương của ô `.01` lại về ô `.02`.

Vì thế `thumb.01` lật 19 → 0 (P +2/67) là do cách gán, không phải thật.

**Vòng 2, luật D (đang dùng):**
1. Xương chủ là xương CHÍNH có tổng trọng số da lớn nhất trên các đỉnh của phần tử. Xương phụ được quy về xương chính theo ghi `GhiPhu`:
   - xương xoắn → `tren`;
   - xương sửa khớp → `duoi`;
   - xương kẽ: t > ½ → chuỗi B, còn lại → chuỗi A.
2. Đi lên tổ tiên của xương chủ tới ô ứng viên đầu tiên.
3. Không có → luật A.

Đo trong cùng một lần chạy (`tests/dem_mot_o_cong.rs`), lúc mặc định đã là #18+#16 và tư thế nắm tay đã đổi (`thumb.02.L` V 1,200). Bật lật hoặc bật cả 5 chỉ số:
- KHÔNG ô nào đổi trạng thái, ở P lẫn N, trong cả 5 cấu hình (#14, mặc định #18+#16, + GOC_GON, + GOC_KE, #18+#16 tường minh). Ví dụ: mặc định P 32, N 46, nắm tay 2/30; GOC_GON P 48, N 30, nắm tay 18/30.
- Chỉ số đếm giảm. Mặc định, Σ P [lật, xuyên, nếp, giãn2, bẹp]: [995, 3866, 1317, 1527, 5284] → [455, 1596, 494, 830, 1893].
- Ô nắm tay còn trượt vì có lỗi thật trong phần của chính nó, hoặc vì V/lồi.