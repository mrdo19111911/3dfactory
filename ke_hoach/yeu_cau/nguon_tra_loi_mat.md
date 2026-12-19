# NGUON trả lời MAT (mục NGUON-7.1; 2026-12-10) — trả cho `mat_gui_nguon.md`

Golden: `xuong/vang/nguon/mat_{l3,nhom,khop,vat_lieu,moc}.npz` (sinh: `python xuong/vang_py/sinh_nguon_mat.py`,
~1 s, trùng md5 giữa 2 lần chạy cùng ngày). Bản đồ khoá + cách đọc tệp nguồn: `xuong/vang/nguon/KHOA_MAT.md`.
Rust: `xuong-nguon/src/doc_mat.rs` (+ `doc_mat_goi.rs`, `doc_mat_moc.rs`, `doc_mat_vl.rs`; test golden
`doc_mat_vang.rs`) — `doc_mat::nap(&NguonMat, &NcmNhanVat)` khớp golden 25/25 khoá (lệch max 2,4e-7 m ở vị trí khớp). Mọi `ra.*` đã đổi trục glTF, có bản `_py` khi vừa cỡ.

`CM` = `nhan_vat_A/charmorph/tai/CharMorph/data/characters/Antonia` (thư mục CharMorph gốc, chỉ đọc).

| # | yêu cầu | trạng thái | lấy từ đâu | số thật | ghi chú |
|---|---|---|---|---|---|
| 1 | L3: 33 hình | **CÓ** (golden `mat_l3`) | `CM/morphs/L3.npz` (names/cnt/idx/delta) — KHÔNG có trong `antonia_d/e.npz` | 33 = 31 mặt + ToeCurl, ToeSpread; 19 209 ô | tên giữ nguyên; `ra.o_mat` đánh dấu 2 hình chân |
| 2 | 93 nhóm trọng số đầu, không gộp `head` | **CÓ** (golden `mat_nhom`) | `CM/weights/rigify.npz` — trong `antonia_e.npz` đã bị gộp vào `head` (không tách lại được) | 93/183 nhóm, 29 960 ô, 0 ô bằng 0 | = 83 xương mặt + 10 tai; gồm MCH-eye.L/R, ORG-teeth.T/B; dạng CSR khớp `NhomTrongSo` |
| 3 | Khớp rigify dạng tổ hợp đỉnh | **CÓ** (golden `mat_khop`) | `newcharmorph/du_lieu/antonia_e.npz` khoá `xuong.khop_ten/k_con_tro/k_chi_so/k_trong_so/k_lech` (đủ cả 250 khớp, trọng số đã chuẩn hoá; trùng chỉ số đỉnh `CM/joints/rigify.npz`) | 128 khớp của 96 xương (93 xương có nhóm + `face` + 2 `MCH-lip-handle`) | **64/96 xương không có khớp ĐẦU riêng** (nối liền cha: đầu = đuôi cha). `ds_xuong.dau_suy` suy được 51 theo chuỗi số; còn 13 đầu chuỗi (brow.T.L/R, cheek.B.L/R, chin, chin.L/R, jaw.L/R, lid.B.L/R, nose.L/R) cần cây cha–con trong `CM/metarig.blend` → MAT suy từ quy ước rigify, hoặc cần một bước Blender đọc metarig |
| 4 | Vật liệu từng mặt → `NhomLuoi` | **TẠM (SUY RA)** (golden `mat_vat_lieu`, `ra.nguon`="suy") | chỉ số vật liệu thật CHỈ có trong `CM/char.blend` (`polygons.material_index` của `cm_antonia`); npz chỉ có tên 16 ô (`config.yaml` / `antonia_e.da.json`) | 8 mảnh: da 25 933 đỉnh, cầu mắt 514×2, mống mắt 209×2, răng trên 4 149, răng dưới 3 926, lưỡi 576 | suy bằng thành phần liên thông + trọng số răng/lưỡi ≥ 0,5; mỗi tam giác đúng 1 nhóm (sau hoán vị `thu_tu`). **Thiếu**: `Loi` (lợi/túi miệng) và tách giác mạc/lòng trắng/đồng tử |
| 5 | 48 mốc mặt | **CÓ** (golden `mat_moc`) | `thu_vien_net/ra/truot1/mau.npz` (`moc_ten`, `moc_chi_so`, `meta.dinh_goc`) — không có trong newcharmorph | 48; 4 cặp trùng đỉnh (goc_mui=sellion, chan_mui=subnasale, cam_mo_mem=pogonion, ranh_cam=sublabiale) | mỗi mốc là 1 đỉnh Antonia (KhopDinh w=1); 8 mốc mày/má chỉ ƯỚC LƯỢNG (`uoc.*`, ngoài 48) |

## Cần ai quyết

1. **Chủ gói newcharmorph**: có đóng L3 + 93 nhóm đầu vào npz không? Hiện golden và (sắp tới) `doc_mat.rs` đọc thẳng
   `CM/…` (định dạng gói CharMorph thô, xuong-npz đọc được: u1/i2/u2, `|S` vô hướng, deflate). Nếu đóng gói thì chỉ
   đổi đường dẫn/khoá trong `_sinh_nguon_mat_doc.TEP` và `doc_mat.rs`.
2. **Vật liệu thật (mục 4)** cần MỘT bước Blender (agent này không chạy): mở `CM/char.blend`, đọc
   `cm_antonia.data.polygons[i].material_index` (35 990 tứ giác, trùng thứ tự `CM/faces.npy`), ghi ra file npz mới
   ngoài `newcharmorph/` (hoặc chủ gói thêm khoá kiểu `vat_lieu.mat` int8 (F,) vào gói). Tam giác k thuộc tứ giác k // 2
   (`ra.mat_goc`), nên Rust chỉ cần lặp lại. Khi có, `Loi` và giác mạc/lòng trắng/đồng tử tách được.
3. **Đầu 13 xương đầu chuỗi (mục 3)**: MAT tự suy theo quy ước rigify, hay cần bước Blender đọc `CM/metarig.blend`?
