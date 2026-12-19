# Đợt 19 - người kiểm độc lập số 2: MÔI, MÍ, PHỐI HỢP, TRỘN, SỐNG (2026-12-12)

Bản chép 13:00 (`scratchpad\kiem_dot19b\ws` = `xuong\crates` lúc đó). Mã đo riêng (chỉ ở bản chép): `b` (kb.exe, lệnh `bam` băm toàn RaVung), `b18` (cùng mã, trỏ bản chép đợt 18), `kiem18_close/phoi/thap/nuong.rs` (thêm biến NN/SEED/FUN/SC). Máy 100 % CPU suốt đợt (nhóm test B chạy cùng): mọi con số ms/s chỉ tham khảo. Nhóm test B (`phoi_that`) chưa có `KET_QUA_B.md` lúc viết: số của tác giả ở phoi_that CHƯA dùng.

## Bảng phần của tôi
| Mục | Kết luận | Số chính | Ghi chú |
|---|---|---|---|
| MAT-5.2 mí | ĐẠT (vòng 4) | RaVung mí + nhãn cầu TRÙNG BIT với đợt 18: băm toàn bộ `0db9db5f8c634c4c` / `5a3072d6878b0ce5`, hình sửa mí `9a9541ba1d74d816` (230), băm tác giả `6362217c2f5620b2` trùng; kb xuyen/khe/dada/khenhin/gian giống hệt đợt 18 (khe 0,040/0,140; sạch 0,210; da-da 0/252; giãn 1,965x) | Thời gian dựng mí không đo sạch (3,1-5,5 s khi máy tải); lời tác giả 2,5-3,3 s khớp đợt 18; tồn |
| MAT-5.6 môi | ĐẠT (vòng 11) | 0 xuyên môi-môi > 0,1 mm: 1200 điểm hạt mới, 1200 điểm Funnel dày (600 Funnel), 400 x0,8, 400 x1,25 cho cả nghĩa mới/cũ/không Close; tái lập 33/9/3 ở bản đợt 18 -> 0/0/0; lưới dày 0/1180+; funnel_close_that 0/120, 0/96, ngẫu nhiên 0; khe Close 0,360 (chéo <= 0,474), Press 0,289/0,260, Roll 68,66 %; C1 và KHE y hệt đợt 18 | Khe Close x0,8 = 2,06 mm (y hệt đợt 18); răng/lưỡi-da 10,2 % (không đổi) |
| MAT-6.3 phối hợp | ĐẠT (vòng 7) | 20/20 combo, 0 cặp thêm > 0,1 mm ở 80 hàng + 20 combo x 75 điểm tháp, 0 điểm tệ hơn; giãn 1,978x (không-há) / 3,733x (có-há); w<0,125 2,375-2,449x = núm đơn; khe jawOpen+Close 0,360 | Sinh hình sửa 30-40 s (máy tải; cảnh báo > 20 s, không loại) |
| MAT-7.1 trộn | ĐẠT (vòng 4) | 52/52 lái được; mặt thật 0,270 ms (max 1,137); rig chuẩn 0,571 ms (max 0,925); 299 xương, 303 hình sửa | |
| MAT-8.3 viseme | ĐẠT (vòng 5) | 15/15 lái, 0 lật hơn jawOpen (315 ca + 91 khung); PP khe 0,289 mm | Y hệt đợt 18 |
| MAT-8.1, 8.4 | xác nhận (không vòng mới) | 8.1 hội tụ 0,0054 mm; 8.4 âm 40 ms min 0,902, đạo hàm 24,50/s (sát 25), 1 phút thoại 0,39 ms | |
| 6.1, 6.2, 7.3, 8.2, 9.x, 0.0, 99.1 | không chạy lại | nhóm A của lượt test chung xanh | Không thêm dòng xác nhận |

## Mã mới (môi, mí, example)
- `moi_khep_hop.rs` 62 dòng (hàm dài nhất `sua_khep_hop` 34), `moi.rs` 206 (mã sản xuất 177; `dung_moi` 61), `moi_nut.rs` 58: đạt (<= 300 dòng, hàm <= 100, 0 unsafe/todo!/unwrap/expect ở mã sản xuất, luật chung). Nạp bằng `#[path]` trong `moi.rs`, cùng phong cách mi.rs.
- Mí: mi_khe 208, mi_kin 61, mi_tiep 239, mi_tiep_ho 283 (sát trần 300), mi_truoc 248; hàm dài nhất mi_khe::do_khe_nho 64.
- `xuong-mat-khop/examples/mat_cuoi_glb` (main 193, glb 177, khop 73 dòng): 0 unsafe/todo!/unwrap/expect (dùng `?` + `Kq<T>`); `expect` chỉ trong module test dùng lại qua `#[path]` (mức chấp nhận). `lib.rs` chỉ mod + pub use; `phoi_o` khai báo trong lib.rs.
  - Chạy thử `--vao vang/xuat/nguoi_k8.glb --ra <nháp> --muc 1` (scratchpad, không ghi vào dự án): 36 030 đỉnh / 71 980 tam giác giữ nguyên, chỉ số (indices) giống hệt; JSON giống hệt; 0 byte BIN khác ngoài POSITION/NORMAL (kiểm bằng Python riêng); 1817 đỉnh POSITION dời (max 14,935 mm), toàn nằm y in [1,492; 1,638] m, |x| <= 0,070 m (vùng mặt); 2167 pháp tuyến đổi. Dạng `--morph`: 2 morph target (1569/1566 đỉnh, delta max 14,867 mm), POSITION nghỉ không đổi. Cờ sai / --muc 2 / file thiếu: thoát mã 1 kèm thông báo.

## Tồn cập nhật (số mới)
- Lật thêm do hình sửa phối hợp: combo 6 +1, combo 10 +7 (LƯỚI) / +4 / +2, combo 19 +3 (y hệt đợt 18).
- Núm đơn giãn > 2x: UpperUp/LowerDown 2,441x, RollUpper 2,375x, RollLower 2,072x (JawOpen 2,114x, <= 5x); Roll gập 14/4, lật so nghỉ 177/52 (theo thiết kế).
- Răng/lưỡi xuyên da môi khi Close x jaw: 122/1200 (10,2 %).
- Khe nhắm + nhìn lên 0,50-0,52 mm; dựng mí ~3 s; hình sửa mí 230.

## Phát hiện mới
1. Funnel x Close / Press x Funnel xuyên môi đã HẾT (tái lập được số đợt 18 rồi 0).
2. Khe Close ở đầu co x0,8: 2,061 mm (C=1) / 2,190 (chéo), x1,25 0,440 / 0,574 (y hệt ở bản đợt 18, không phải hồi quy; có thể do hằng mm tuyệt đối hoặc thủ thuật co giãn của tôi).
3. Thời gian: dựng vùng môi trong test 2,7-3,2 s (bản đợt 18 cùng điều kiện 2,1 s; vòng 9 ghi 170-210 ms), sinh 22 hình sửa 30-40 s (đợt 18 13,5-14,2 s), mí 3,1-5,5 s: máy 100 % tải nên chưa kết luận; cần đo lại lúc rảnh.
4. Đạo hàm trọng số đồng phát 24,50/s sát trần 25.
5. Biến NN/SEED/FUN/SC của mã đo chỉ ở bản chép; nhãn "320 điểm" trong chuỗi in của kiem18_close.rs là chữ cứng, số điểm thật theo NN.
