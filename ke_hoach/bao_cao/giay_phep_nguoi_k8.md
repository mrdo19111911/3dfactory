# Nguồn gốc và giấy phép của `nguoi_k8` (tra cứu 2026-12-12, chỉ đọc, không tra mạng)

## Nó là gì
Ca thử "nhân vật thật" của miền XUAT: GLB + npz đối chiếu, K=8 xương/đỉnh, hạ tay 50 độ, 15 fps
(`xuong/vang_py/_sinh_xuat_ca.py` dòng 25). Lưới 36 030 đỉnh, 54 xương (`ke_hoach/bao_cao/xuat_kiem.md` dòng 194).
File: `xuong/vang/xuat/nguoi_k8.{glb,npz}` (bản cũ `_cu_2026-12-10/`), `xuong/vang/mat/nguoi_k8_cuoi.glb`,
`xuong/kiem/thu_vrm/ra/nguoi_k8.vrm`, `xuong/kiem/thu_gltf/ra/nguoi_k8.glb.json`, hai GLB `*_nghi.glb` trong `kiem/anh_moi/`.

## Chuỗi nguồn
| Bước | File / script | Đầu vào | Bằng chứng |
|---|---|---|---|
| 1 | CharMorph data, nhân vật Antonia (lưới, morph L1/L2/L3, xương, da) | gói CharMorph tải về | `nhan_vat_A/charmorph/tai/CharMorph/data/characters/Antonia/` (`config.yaml` dòng 1, 5) |
| 2 | `nguoi3d/vi_du/mo_rong_{dai,chu_vi,so_do}.py` -> `nguoi3d/du_lieu/mo_rong_Antonia_{dai,chu_vi,mat}.npz` | Antonia + tính toán riêng của dự án | docstring ghi "cho Antonia (CC-BY)"; script của `..._mat.npz` không thấy |
| 3 | `newcharmorph/vi_du/antonia_d.py` -> D (385 thanh) | bước 1 + 2 | `antonia_d.py` dòng 1-3 |
| 4 | `newcharmorph/vi_du/antonia_e.py` + `_net_mat_*.py` (các file `newcharmorph/_net_mat_*.py`) -> `newcharmorph/du_lieu/antonia_e.npz` | D + thanh "NM" tự tính | `antonia_e.py` dòng 1, 28-31 |
| 5 | `xuong/vang_py/_sinh_xuat_ca.py` `_ca_nguoi` | chỉ `antonia_e.npz` (không import ghep/phu) | dòng 5-6, 33, 53-60 |
| 6 | `bo_xuong.xuat_glb.ghi_glb` -> `nguoi_k8.glb/npz` | kết quả bước 5 | `xuong/vang/xuat/KHOA.md` dòng 1-4 |

## Giấy phép từng nguồn
- Antonia Polygon (tác giả Olaf Delgado-Friedrichs; cổng sang CharMorph do Upliner): CC-BY 3.0 Unported.
  - `.../Antonia/license.txt` dòng 65: "This work is licensed under the Creative Commons Attribution 3.0 Unported License."
  - `.../Antonia/config.yaml` dòng 1, 5: `title: Antonia Polygon (CC-BY)`, `license: CC-BY 3.0`.
  - Điều kiện: phải ghi công tác giả gốc và nói rõ giấy phép (`license.txt` dòng 28-32, 103-106). Lưới biến đổi vẫn là derivative nên giữ ghi công.
  - Dự án đã ghi công trong `newcharmorph/du_lieu/antonia_e.da.json` dòng 39 (chỉ ở phiếu da). `xuong/vang/xuat/vrm_meta.json` chỉ có `authors: ["bo_xuong"]`, chưa ghi Antonia.
- Mã CharMorph: GPL-3 (`CharMorph/license.txt` dòng 4-6). Không đi vào `nguoi_k8` (dữ liệu chỉ lấy từ thư mục Antonia, mã tự viết).
- Delta `mo_rong_Antonia_*` và thanh "NM": do dự án tự tính từ Antonia (docstring đã dẫn). Không có giấy phép riêng ghi trên đĩa.
- Meta VRM: `licenseUrl` = https://vrm.dev/licenses/1.0/ (`xuong/vang/xuat/vrm_meta.json` dòng 17). Đây là URL mẫu, chưa phải quyết định giấy phép dữ liệu.

## Ràng buộc dự án
- MB-Lab: không thấy dấu vết (tìm tên trong script + đọc chuỗi sinh; chưa chứng minh được từ nội dung các .npz). Chuỗi chỉ đi qua thư mục `Antonia`. Gói CharMorph có kèm thư mục MB-Lab (AGPL-3, `CharMorph/license.txt` dòng 24-28) nhưng không bước nào nạp nó. Grep MB-Lab trong `newcharmorph/{nap,vi_du}`, `newcharmorph/_net_mat_*.py` và `xuong/vang_py/_sinh_xuat*` không ra kết quả. `nguoi3d/INTERFACE.md` dòng 129: "KHÔNG dùng dữ liệu MB-Lab (AGPL)".
- Epic/MetaHuman/Megascans: không thấy dấu vết trong chuỗi (cùng cách kiểm như MB-Lab; chưa chứng minh được từ nội dung các .npz).

## Kết luận: XÁC ĐỊNH ĐƯỢC (có 2 điểm còn mờ)
Nguồn gốc duy nhất là Antonia Polygon (CC-BY 3.0, cần ghi công). Điểm còn mờ:
1. Không thấy script sinh `mo_rong_Antonia_mat.npz` (chỉ thấy script của dai/chu_vi/so_do); các delta đều tự tính từ Antonia nên coi là derivative của Antonia.
2. `nguoi3d/mo_rong` được nhắc là chưa chuyển sang gói (`antonia_d.py` dòng 4), nên chuỗi này không tái lập hết từ `newcharmorph`.

## Câu hỏi cho người dùng
1. Khi kèm `nguoi_k8` vào gói phát hành, anh có đồng ý ghi công "Antonia Polygon, Olaf Delgado-Friedrichs, CC-BY 3.0" vào `vrm_meta.json` (authors) và README gói không?
2. `mo_rong_Antonia_mat.npz` có phải do dự án tự tạo từ Antonia (không lấy từ nguồn ngoài) không?
