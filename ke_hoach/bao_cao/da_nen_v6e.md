# Nền cổng N v6e — ô gốc trỏ + số đo vùng kẽ (đợt 14b, miền DA)

Luật `cong/vung_ke.rs` mở rộng: ngưỡng trội kề RIÊNG theo ô (`nen_o::O_VUNG_KE` 3 phần tử): gốc nhẫn 0,5 (giữ nguyên số), gốc trỏ 0,1. Ngón cái là anh em cùng cha (hand) của ngón trỏ nên không cần mở rộng cấu trúc; vấn đề là da kẽ trộn liên tục (bàn 0,45–0,55 + cái 0,2–0,55, trỏ ~0,0–0,08).
Lồi còn lại theo ngưỡng kề (gốc trỏ): 0,08 → 0,13 · 0,10 → 0,75 · 0,12 → 1,29 · 0,14 → 1,68 · 0,16 → 2,04 · 0,2 → 3,5 · 0,3 → 6,1 · 0,5 → 12,9 mm. Chọn 0,1 (lề > 1 mm dưới 2 mm).

| ô | lồi trước | lồi sau | lõm trước | lõm sau |
|---|---|---|---|---|
| nam_tay/leftIndexProximal | 13.339116 | 0.75055605 | -4.0849905 | -3.7528207 |
| nam_tay/rightIndexProximal | 13.339039 | 0.75039786 | -4.0847588 | -3.7527113 |
| gốc nhẫn T/P | 3.2257 | 1.5012648 / 1.5012491 (giữ) | không đổi | không đổi |

Số đo kẽ `KetQuaChung::loi_ke_mm` (cổng N, tư thế nắm tay; lồi lớn nhất trên chính tập đỉnh bị loại khỏi 4 ô gốc; nền `nen_o::NEN_LOI_KE_V6` = 13.339116; luật <= nền x 1,05 x cỡ người): mặc định 13.339116; + GOC_GON 12.689624; + GOC_GON + DE_XUAT_CAI xem tests/vung_ke.rs. Không có ở cấp P.
Sao lưu `vang/da/*_v6e*` (npz, tsv, json, nen_o_k6_v6e.rs.txt, cong/nen_o/vung_ke/kieu/bao_cao _truoc_v6e.rs.txt). Sinh: sửa 2 dòng TSV, `_sinh_da_do_nen_v6.py --ghi-de`, `_sinh_da_do_nen_rs.py` (diff = 2 dòng).

## Rút lại phần gốc trỏ (2026-12-12)

Quyết định điều phối sau kiểm độc lập: TRẢ 2 ô gốc trỏ (nam_tay f_index.01 T/P) về thước cũ; nền v6 gốc trỏ về đúng số trước v6e (lồi 13.339116 / 13.339039, lõm -4.0849905 / -4.0847588). Nền hiện tại trùng từng byte bản `_v6e` (rs, npz, tsv, json) = trạng thái v6d + 2 ô gốc nhẫn. Trạng thái trước khi rút: `vang/da/*_v6f*`.
Lý do (người kiểm): ngưỡng 0,1 loại 43 % đỉnh / 34 % diện tích ô (đúng vùng da kẽ); `loi_ke_mm` gần như không bắt gì (0/270 ở 3 mm, 12/270 ở 10 mm) nên 1/3 ô thành vùng mù thật, trong khi lợi 0 ô ở mức P. Đã gỡ: `O_VUNG_KE` còn 2 ô nhẫn (cơ chế ngưỡng riêng theo ô giữ), `NEN_LOI_KE_V6`/`nen_loi_ke`, `dat_ke`, `loi_ke_mm` (KetQuaChung, JSON, cổng).
Ý tưởng thay thế CHƯA làm: độ gồ Laplace tại đỉnh kẽ (người kiểm: bắt 265/270 ở 3 mm; chưa kiểm giả dương).
