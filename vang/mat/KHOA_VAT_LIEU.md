# vat_lieu_mat.npz — material_index THẬT của Antonia (CharMorph `char.blend`)

Sinh bởi `xuong/vang_py/sinh_mat_vat_lieu.py` (Blender 5.3 nền, chỉ đọc `obj.data` thô, không modifier/shape key;
cách gọi ở docstring). Ghi bằng `numpy.savez_compressed` (deflate). Nguồn: `CM/char.blend`
(CM = `nhan_vat_A/charmorph/tai/CharMorph/data/characters/Antonia`), 7 410 024 byte,
sha256 `5264334068928305207ecf570c27e03515e419b9e02263880aba777564e9c80c` (đầy đủ trong `_mo_ta.tep_nguon`).
Khoá chung: `_dinh_dang`="xuong.vang", `_phien_ban`=1, `_truc`="gltf", `_mo_ta` (JSON: lenh, ngay, numpy, ghi_chu, tep_nguon).

## Đối chiếu (đã kiểm 2026-12-10)

- char.blend chỉ có MỘT đối tượng: mesh `cm_antonia` (dữ liệu `antonia`), 36 030 đỉnh, 35 990 mặt, toàn tứ giác,
  1 modifier, 0 shape key, ma trận thế giới = đơn vị. Không có thư viện liên kết.
- Vị trí đỉnh trùng tuyệt đối (lệch 0) với `antonia_e.npz` `nen[0]` và `CM/morphs/L1/Default.npy` → thứ tự đỉnh trùng.
- `dinh_mat.reshape(-1, 4)` trùng tuyệt đối `CM/faces.npy` (cùng thứ tự mặt, cùng thứ tự đỉnh trong mặt).
- `antonia_e.tam` = tách mỗi tứ giác k thành [0,1,2], [0,2,3] (trùng tuyệt đối) → **tam giác t thuộc mặt t // 2**:
  `vat_lieu_tam = ra.vat_lieu_mat[np.arange(71980) // 2]` (hay `[mat_vat_lieu.ra.mat_goc]`).
- Ô vật liệu trong char.blend đều RỖNG (`ten_vat_lieu` toàn ""); tên lấy theo chỉ số từ `CM/config.yaml` `materials`.

## Khoá

| khoá | shape | dtype | ý nghĩa |
|---|---|---|---|
| `vao.tep` | () | <U69 | char.blend (tính từ gốc dự án) |
| `vao.doi_tuong` | () | <U10 | `cm_antonia` |
| `vao.phien_ban_blender` | () | <U5 | 5.3.0 |
| `ra.ten_doi_tuong` / `ra.ten_mesh` | () | <U | `cm_antonia` / `antonia` |
| `ra.so_dinh` / `ra.so_mat` / `ra.so_loop` | (1,) | int64 | 36 030 / 35 990 / 143 960 |
| `ra.vat_lieu_mat` | (35990,) | int32 | `polygons.material_index` (0…14; ô 15 không dùng) |
| `ra.so_dinh_mat` | (35990,) | int32 | số đỉnh mỗi mặt (toàn 4) |
| `ra.dinh_mat` | (143960,) | int32 | đỉnh các mặt nối phẳng theo thứ tự loop |
| `ra.con_tro_mat` | (35991,) | int64 | CSR: mặt i = dinh_mat[con_tro[i]:con_tro[i+1]] |
| `ra.ten_vat_lieu` | (16,) | <U1 | tên material ô (toàn rỗng trong char.blend) |
| `ra.ten_vat_lieu_luoi` | (16,) | <U1 | `mesh.materials` (toàn rỗng) |
| `ra.lien_ket_o` | (16,) | <U4 | `slot.link` (toàn DATA) |
| `ra.so_mat_moi_vat_lieu` / `ra.so_dinh_moi_vat_lieu` | (16,) | int64 | thống kê theo ô |
| `ra.vi_tri_py` | (36030,3) | float32 | `vertices.co` (hệ Blender, mét) |
| `ra.vi_tri` | (36030,3) | float32 | glTF (x, z, −y) |
| `ra.ma_tran_the_gioi_py` | (4,4) | float64 | đơn vị |
| `ra.so_shape_key` / `ra.so_modifier` | (1,) | int64 | 0 / 1 |
| `ra.khac.{ten,so_dinh,so_mat,vat_lieu,cha}` | (0,) | | mesh khác — không có |
| `ra.tat_ca_doi_tuong.{ten,kieu}` | (1,) | <U | mọi đối tượng: `cm_antonia` MESH |
| `ra.thu_vien_lien_ket` | (0,) | <U1 | không có |

## Bảng ô vật liệu (tên theo config.yaml; "vùng" là đoán theo hộp bao + so với mảnh suy, CHƯA kiểm bằng mắt)

| ô | tên config | mặt | đỉnh | vùng (đoán) | mảnh suy cũ (tam giác) |
|---|---|---|---|---|---|
| 0 | cm_antonia_cornea | 128 | 162 | giác mạc | cau_mat 256 |
| 1 | cm_antonia_iris | 352 | 400 | mống mắt | mong_mat 704 |
| 2 | cm_antonia_skin | 104 | 130 | khoé mắt / mí trong | da |
| 3 | cm_antonia_skin | 408 | 450 | môi | da |
| 4 | cm_antonia_mouth | 4 750 | 5 266 | lợi + khoang miệng | rang 9 234, da 246, luoi 20 |
| 5 | cm_antonia_nails | 560 | 650 | móng tay | da |
| 6 | cm_antonia_nails | 320 | 390 | móng chân | da |
| 7 | charmorph_pupil | 32 | 50 | đồng tử | mong_mat 64 |
| 8 | cm_antonia_sclera | 896 | 930 | lòng trắng | cau_mat 1 792 |
| 9 | cm_antonia_skin | 7 432 | 7 528 | tay (cánh tay, bàn tay) | da |
| 10 | cm_antonia_skin | 4 688 | 4 777 | thân | da |
| 11 | cm_antonia_skin | 5 280 | 5 352 | đầu | da |
| 12 | cm_antonia_skin | 7 016 | 7 108 | chân | da |
| 13 | cm_antonia_mouth | 3 456 | 4 000 | răng | rang 6 912 |
| 14 | cm_antonia_mouth | 568 | 585 | lưỡi | luoi 1 130, rang_duoi 6 |
| 15 | charmorph_eyelashes | 0 | 0 | (lông mi là đối tượng riêng, không ở đây) | — |

Gộp theo tên: skin 24 928 mặt / 25 069 đỉnh; mouth 8 774 / 8 795; nails 880 / 1 040; sclera 896 / 930;
iris 352 / 400; cornea 128 / 162; pupil 32 / 50. Đỉnh: 34 282 thuộc đúng 1 ô, 1 748 thuộc 2 ô, không đỉnh nào
thuộc ≥3 ô. Cặp chung đỉnh: 4–13 (1 024), 5–9 (160), 6–12 (120), 10–12 (80), 0–8 (64), 10–11 (56), 2–11 (48),
9–10 (48), 3–11 (44), 3–4 (40), 1–7 (32), 4–14 (32). Mỗi ô gồm cả hai bên trái/phải (x trung bình 0).
