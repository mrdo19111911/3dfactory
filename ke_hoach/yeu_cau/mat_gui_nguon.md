# Yêu cầu MAT → NGUON (mục NGUON-7.1; từ MAT-0.1/0.2, 2026-12-10)

Mọi dữ liệu ĐÃ đổi trục sang glTF (mét, y lên, mặt +z, +x = trái nhân vật), kèm golden đọc từ Python.

| # | dữ liệu | dạng Rust MAT nhận | dùng ở |
|---|---|---|---|
| 1 | `morphs/L3.npz`: 33 hình L3 của mặt gốc | `Vec<xuong_kieu::Hinh>` thưa (tên giữ nguyên như L3, vd `UprLidDnLeft`, `SmileLeft`) | `VaoVung.l3`; MAT-1.2, 2.5, 6.1 |
| 2 | `weights/rigify.npz`: GIỮ RIÊNG 93 nhóm trọng số vùng đầu (không gộp vào `head`) | `NhomTrongSo` (xem `mat_gui_loi.md` #1) | `VaoVung.nhom`; MAT-3.1/3.2, 4.4 |
| 3 | `joints/rigify.npz`: khớp dạng tổ hợp đỉnh (k_trong_so · đỉnh + k_lech), tên `joint_<xương>_head/_tail` | `KhopRigify` (xem `mat_gui_loi.md` #2) | `VaoVung.khop`; MAT-4.1 (83 xương) |
| 4 | Chỉ số vật liệu từng mặt (cornea/iris/sclera/mouth/skin…) | `NhanVat.nhom: Vec<NhomLuoi>` với `loai` đúng (Mat, Rang, Luoi, Loi, Da) | MAT-3.1 tách lưới riêng |
| 5 | 48 mốc mặt | `Vec<(String, KhopDinh)>` hoặc chỉ số đỉnh + tên | MAT-4.2 (đường đi qua mốc ±1 mm) |

## Yêu cầu bổ sung 2026-12-10 (MAT-3.1 vòng 2 → MAT-3.2/3.3; nguồn: biên bản `kiem/bien_ban/MAT-3.1.toml`)

| # | việc | chi tiết | dùng ở |
|---|---|---|---|
| 6 | `xuong-nguon::doc_mat` đọc vật liệu THẬT | Đọc `xuong/vang/mat/vat_lieu_mat.npz` (`ra.vat_lieu_mat`, material_index của `CM/char.blend`; tam giác t thuộc mặt t // 2) thay cho vật liệu SUY hiện nay (`doc_mat.rs`: `vat_lieu_suy = true`, `doc_mat_vl.rs::suy`). | MAT-3.1 (mảnh lợi + túi miệng), 3.3 |
| 7 | Sắp tam giác ổn định theo loại vật liệu + giữ hoán vị | `NhomLuoi` chỉ có một khoảng `tam: Range` → khi nạp, sắp tam giác ỔN ĐỊNH theo loại vật liệu thành các khoảng liền; GIỮ bảng hoán vị tam mới → tam gốc (để ánh xạ ngược, so golden theo thứ tự gốc). Cách làm mẫu: `xuong-mat-tach/tests/chung/mod.rs::nap_vat_lieu`. | MAT-3.1, mọi miền cần chỉ số tam giác gốc |
| 8 | Bảng ô vật liệu → loại vật liệu theo CHỈ SỐ ô, cho TỪNG nhân vật | KHÔNG suy được từ tên (ô 4, 13, 14 cùng tên `cm_antonia_mouth`; ô 2, 3, 9–12 cùng `cm_antonia_skin`). Antonia: 0 giác mạc, 1 mống mắt, 2 da khoé mắt, 3 da môi, 4 lợi/khoang miệng, 5–6 móng, 7 đồng tử, 8 lòng trắng, 9–12 da, 13 răng, 14 lưỡi, 15 rỗng. Đề nghị cấp cả loại (`LoaiBe`: 0,1,7,8 → Mat; 4 → Loi; 13 → Rang; 14 → Luoi; còn lại → Da) lẫn ô chi tiết (giác mạc/lòng trắng/mống/đồng tử) vì MAT-3.3 cần riêng lòng trắng để kiểm tâm cầu mắt. Hiện bảng này chỉ nằm trong test (`tests/chung/mod.rs::loai_o`). | MAT-3.1, 3.3, XEM/XUAT (vật liệu) |
