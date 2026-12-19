# Miền Mặt: tối ưu thời gian cổng, đo 2026-12-14

Lệnh: `python kiem/cong_tong.py --tang day-du --mien mat` (cwd = xuong/, XUONG_VANG_BAT_BUOC=1, tuần tự).
Trước = `kiem/ra_tong/20261214_110520`; lượt 1 = `kiem/ra_tong/20261214_133801`; lượt 2 = `kiem/ra_tong/20261214_134623`.
Tổng miền (cộng giây cổng): trước 3763 s, lượt 1 491 s, lượt 2 495 s. Đạt: trước 44/44, lượt 1 44/44, lượt 2 44/44.
Build đã ấm từ trước nên lượt 1 và lượt 2 gần như bằng nhau (không có số biên dịch lạnh).
Mã thoát của trình cổng = 1 ở cả hai lượt chỉ vì lỗi KHUNG TẦNG (13 cổng `tang = "cham"` nay chạy < 10 s), không có cổng nào trượt.

| ID | s trước | s lượt 1 | s lượt 2 | trước → sau |
|---|---|---|---|---|
| MAT-0.0 | 1.2 | 1.5 | 1.2 | dat → dat |
| MAT-0.1 | 1.6 | 0.4 | 0.3 | dat → dat |
| MAT-0.2 | 32.7 | 4.5 | 4.1 | dat → dat |
| MAT-0.3 | 2.4 | 0.6 | 0.5 | dat → dat |
| MAT-1.1 | 0.3 | 0.2 | 0.3 | dat → dat |
| MAT-1.2 | 2.4 | 0.8 | 0.7 | dat → dat |
| MAT-1.3 | 1.3 | 0.7 | 0.6 | dat → dat |
| MAT-1.4 | 3.2 | 0.7 | 0.7 | dat → dat |
| MAT-1.5 | 0.2 | 0.2 | 0.2 | dat → dat |
| MAT-2.1 | 8.2 | 1.3 | 1.3 | dat → dat |
| MAT-2.2 | 0.2 | 0.2 | 0.2 | dat → dat |
| MAT-2.3 | 0.3 | 0.2 | 0.2 | dat → dat |
| MAT-2.4 | 0.4 | 0.2 | 0.2 | dat → dat |
| MAT-2.5 | 0.4 | 0.2 | 0.2 | dat → dat |
| MAT-3.1 | 1.1 | 0.6 | 0.5 | dat → dat |
| MAT-3.2 | 2.7 | 0.8 | 0.7 | dat → dat |
| MAT-3.3 | 1.0 | 0.6 | 0.5 | dat → dat |
| MAT-4.1 | 0.7 | 0.5 | 0.5 | dat → dat |
| MAT-4.2 | 39.6 | 3.3 | 3.1 | dat → dat |
| MAT-4.3 | 35.9 | 3.0 | 3.0 | dat → dat |
| MAT-4.4 | 62.8 | 4.7 | 4.6 | dat → dat |
| MAT-5.1 | 31.0 | 1.0 | 1.0 | dat → dat |
| MAT-5.2 | 307.9 | 19.3 | 18.9 | dat → dat |
| MAT-5.3 | 187.1 | 8.8 | 8.5 | dat → dat |
| MAT-5.4 | 29.1 | 1.0 | 1.0 | dat → dat |
| MAT-5.5 | 29.2 | 1.0 | 1.0 | dat → dat |
| MAT-5.6 | 182.3 | 19.4 | 19.2 | dat → dat |
| MAT-5.7 | 376.2 | 37.1 | 37.7 | dat → dat |
| MAT-5.8 | 16.4 | 1.8 | 2.0 | dat → dat |
| MAT-6.1 | 8.4 | 8.4 | 8.7 | dat → dat |
| MAT-6.2 | 95.0 | 6.7 | 7.1 | dat → dat |
| MAT-6.3 | 892.4 | 51.2 | 52.2 | dat → dat |
| MAT-7.1 | 14.0 | 10.6 | 10.7 | dat → dat |
| MAT-7.2 | 23.9 | 18.3 | 18.3 | dat → dat |
| MAT-7.3 | 34.6 | 2.4 | 2.3 | dat → dat |
| MAT-7.4 | 0.8 | 0.5 | 0.4 | dat → dat |
| MAT-8.1 | 32.1 | 3.0 | 2.9 | dat → dat |
| MAT-8.2 | 0.3 | 0.3 | 0.2 | dat → dat |
| MAT-8.3 | 200.8 | 13.0 | 12.9 | dat → dat |
| MAT-8.4 | 189.7 | 12.1 | 12.3 | dat → dat |
| MAT-9.1 | 0.5 | 0.3 | 0.3 | dat → dat |
| MAT-9.2 | 14.6 | 11.5 | 11.9 | dat → dat |
| MAT-10.1 | 896.8 | 237.8 | 241.3 | dat → dat |
| MAT-99.1 | 1.2 | 0.8 | 0.8 | dat → dat |
| TỔNG | 3763.0 | 491.4 | 495.4 | |
