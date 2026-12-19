# Nền cổng N v6d — ô gốc nhẫn nắm tay (đợt 14, miền DA)

Luật `cong/vung_ke.rs` (thuộc tính ô `nen_o::O_VUNG_KE`): bỏ khỏi vùng đo lồi/lõm đỉnh có >= 0,5 trọng số trên chuỗi anh em kề (xương chuẩn người cùng cha). Ô áp dụng: nam_tay leftRingProximal / rightRingProximal (đúng 2 ô). Chỉ lồi đổi; 65 ô còn lại và mọi chỉ số khác trùng từng bit (tests/vung_ke.rs).

| ô | lồi trước | lồi sau | lõm trước | lõm sau |
|---|---|---|---|---|
| nam_tay/leftRingProximal | 3.225662 | 1.5012648 | -4.0736465 | -4.0736465 |
| nam_tay/rightRingProximal | 3.2255983 | 1.5012491 | -4.073652 | -4.073652 |

Đỉnh lồi nhất cũ = đỉnh ngón út (trọng số kề 0,96). Lồi còn lại theo ngưỡng kề: 0,3 → 0,64; 0,4 → 0,94; 0,5 → 1,50; 0,6 → 1,87; 0,7 → 2,03; 0,9 → 2,92 (mm).
Sinh: sửa 2 dòng `vang/da/nen_antonia_phu18_k6_v6_rust.tsv` → `_sinh_da_do_nen_v6.py --ghi-de` → `_sinh_da_do_nen_rs.py` (diff = đúng 2 dòng). Bản trước: `vang/da/*_v6d*` (npz, tsv, json, nen_o_k6_v6d.rs.txt, cong_rs/nen_o_rs/tam_cha_rs_truoc_v6d.rs.txt).
