"""Phần tĩnh của KHOA_MAT.md: cách Rust `doc_mat` đọc thẳng các tệp nguồn (để người viết Rust không phải đọc Python)."""

DAU = r"""
# Golden dữ liệu MẶT — `xuong/vang/nguon/mat_*.npz` (NGUON-7.1; sinh bởi `python xuong/vang_py/sinh_nguon_mat.py`)

Phần đầu viết tay (trong `_sinh_nguon_mat_khoa_doc.py`), bảng khoá tự sinh từ file thật. Chỉ nhân vật Antonia mặc định.
Rust đọc tương ứng: `xuong/crates/xuong-nguon/src/doc_mat*.rs` (`doc_mat::nap`), test `doc_mat_vang.rs`.
Mọi file: `_dinh_dang`="xuong.vang", `_phien_ban`=1, `_truc`="gltf", `_mo_ta` (JSON: lệnh, NGÀY không giờ, numpy,
`ghi_chu`, `tep_nguon` [{duong_dan, kich_thuoc, bam "sha256=… md5=…"}]). `tep_nguon` của mỗi ca = (1) mọi file
vang_py của script; (2) MỌI module newcharmorph/vang_py có trong sys.modules lúc ghi (gồm module kéo theo khi import
bộ đọc: newcharmorph/__init__, kieu, nap/__init__, nap/nap, nap/_lech, nap/bang_rigify, nap/doc_tho, nap/ten_morph,
nap/xuong); (3) `CM/morphs/L1/Default.npy` — chỉ đọc để kiểm chặn (lưới nền trùng antonia_e), không góp số;
(4) MỌI tệp dữ liệu ca đó đọc. Trùng byte khi cùng ngày + cùng mã/dữ liệu + cùng numpy. Số vô hướng lưu shape (1,).
Chuỗi `<U`. CSR: mục i = [con_tro[i], con_tro[i+1]). glTF: y lên, mặt +z, +x = trái nhân vật;
(x, y, z)_py → (x, z, −y). Mét.

## Tệp nguồn và cách `doc_mat` phải đọc (đường dẫn tính từ gốc dự án, `SP4_GOC`)

`CM` = `nhan_vat_A/charmorph/tai/CharMorph/data/characters/Antonia` (thư mục CharMorph gốc; gói newcharmorph CHƯA
đóng L3 / 93 nhóm đầu vào npz — xem `xuong/ke_hoach/yeu_cau/nguon_tra_loi_mat.md`). Số đỉnh N = 36 030; thứ tự đỉnh
của `antonia_e.npz` trùng `CM/morphs/L1/Default.npy` (lệch 0) nên dùng thẳng chỉ số đỉnh.

**Nén zip** (xuong-npz đọc được cả hai): `CM/morphs/L3.npz` KHÔNG nén (stored); `CM/weights/rigify.npz`,
`CM/joints/rigify.npz`, `thu_vien_net/ra/truot1/mau.npz` nén deflate; `newcharmorph/du_lieu/antonia_e.npz` KHÔNG nén.

**Gói CharMorph** (`names`, `cnt`, `idx`, `delta|weights`): `names` là các tên UTF-8 nối bằng byte NUL — ở L3 và
joints là mảng `uint8 (n,)`, ở weights là MỘT chuỗi byte vô hướng `|S2700` shape () (xuong-npz trả `Chuoi([s])`:
tách `s` theo '\0', bỏ chuỗi rỗng cuối). `cnt` (u1/i2/u2) = số ô từng mục, mục i = [Σcnt[<i], Σcnt[≤i]); ở 3 tệp
này không có cnt âm (−1 morph đầy / −2 separator) — gặp thì báo lỗi. `idx` u2 (→ u32). `joints/rigify.npz`: cnt u1,
weights f8 THÔ, CHƯA chuẩn hoá (tổng mỗi khớp 1…22) — golden KHÔNG đọc trọng số từ đây mà từ antonia_e (đã chia tổng);
chỉ dùng joints thô thì phải tự chia cho tổng hàng. `moc_ten`/`khop_ten` là `<U` (UTF-32LE, xuong-npz giải sẵn);
`meta` của mau.npz là MỘT chuỗi JSON `<U5626` vô hướng (đọc `mot_chuoi` rồi parse JSON).

| dữ liệu | tệp | khoá | Rust làm |
|---|---|---|---|
| (a) 33 hình L3 | `CM/morphs/L3.npz` | names u1 (403,), cnt i2 (33,), idx u2 (19209,), delta f4 (19209,3) | mỗi mục → `Hinh { ten, chi_so, delta: đổi trục (dx, dz, −dy) }`; giữ mọi ô kể cả delta 0; 33 hình gồm ToeCurl, ToeSpread (không ở mặt) |
| (b) 93 nhóm đầu | `CM/weights/rigify.npz` | names `|S2700` (), cnt u2 (183,), idx u2, weights f4 (91523,) | lọc nhóm: tiền tố `DEF-`/`MCH-`/`ORG-` VÀ gốc tên (phần sau tiền tố, trước dấu chấm đầu) ∈ {brow, cheek, chin, ear, forehead, jaw, lid, lip, nose, pupil, temple, tongue, eye, teeth}; giữ thứ tự tệp, giữ ô 0; đỉnh mỗi nhóm đã tăng ngặt → `NhomTrongSo::them` |
| (c) khớp mặt | `newcharmorph/du_lieu/antonia_e.npz` | `xuong.khop_ten` <U30 (250,), `xuong.k_con_tro` i8 (251,), `xuong.k_chi_so` i4 (726,), `xuong.k_trong_so` f8 (Σ=1 từng khớp), `xuong.k_lech` f8 (250,3) | lọc khớp: tên `joint_<x>_head|_tail`, gốc tên của `<x>` (bỏ tiền tố DEF-/MCH-/ORG- nếu có) ∈ GOC_MAT ∪ {face, lip-handle}; `KhopDinh { chi_so, trong_so: f32, lech: đổi trục(k_lech) }`. Nền để thử vị trí: `nen` f4 (1,N,3)[kieu_mac_dinh] |
| (d) vật liệu | (không có tệp — xem mat_vat_lieu) | `tam` i4 (71980,3) của antonia_e; `CM/faces.npy` u2 (35990,4); `CM/config.yaml` `materials` (16 ô) | tam giác k thuộc tứ giác k // 2 (tách [0,1,2],[0,2,3], không có tứ giác suy biến); nhóm hiện là SUY RA, cách suy ở dưới |
| (e) 48 mốc | `thu_vien_net/ra/truot1/mau.npz` | `moc_ten` <U17 (48,), `moc_chi_so` i4 (48,) (đỉnh MẪU), `meta.dinh_goc` i4 (5922,) (đỉnh mẫu → đỉnh Antonia), `meta` JSON | đỉnh Antonia = `dinh_goc[moc_chi_so[i]]`; `KhopDinh { chi_so: [đỉnh], trong_so: [1.0], lech: 0 }`. 8 mốc ước lượng ở `meta` JSON `moc_uoc_luong` (tên → chỉ số MẪU; sắp theo tên) — ngoài 48 |

**Cách suy vật liệu (mat_vat_lieu, `ra.nguon`="suy")**: (1) thành phần liên thông theo cạnh tam giác: 5 thành phần;
thành phần lớn nhất (34 584 đỉnh) = da+răng+lưỡi; 2 thành phần 514 đỉnh = cầu mắt, 2 thành phần 209 đỉnh = mống
mắt; bên L nếu trung bình x_py > 0. (2) trong thành phần lớn: tổng trọng số `ORG-teeth.T`+`ORG-teeth.B` ≥ 0,5 →
răng (trên nếu T ≥ B, không thì dưới); còn lại, tổng `DEF-tongue`+`.001`+`.002` ≥ 0,5 → lưỡi; còn lại da.
(3) tam giác lấy mảnh có ≥ 2/3 đỉnh, ba đỉnh ba mảnh → da. (4) sắp tam giác ỔN ĐỊNH theo mã mảnh → `thu_tu`;
`NhomLuoi` i = [bat_dau[i], ket_thuc[i]) trên thứ tự mới (nhóm rỗng vẫn có mặt). Lợi/túi miệng (`Loi`) và
giác mạc/lòng trắng/đồng tử chưa tách được: cần material_index thật từ `CM/char.blend`.

Bảng mảnh → loại → ô vật liệu đề nghị (chỉ số vào 16 ô `materials` của config.yaml; số tam giác):

| mã | mảnh | LoaiBe | ô vật liệu | tam giác |
|---|---|---|---|---|
| 0 | da | Da | 2 (`cm_antonia_skin`) | 51 862 |
| 1, 2 | cau_mat_L, cau_mat_R | Mat | 8 (`cm_antonia_sclera`) | 1 024 × 2 |
| 3, 4 | mong_mat_L, mong_mat_R | Mat | 1 (`cm_antonia_iris`) | 384 × 2 |
| 5, 6 | rang_tren, rang_duoi | Rang | 4 (`cm_antonia_mouth`) | 8 296 / 7 856 |
| 7 | luoi | Luoi | 4 (`cm_antonia_mouth`) | 1 150 |

**Khớp đầu xương thiếu**: CharMorph chỉ lưu khớp đầu cho xương KHÔNG nối liền cha; xương nối liền lấy đầu = đuôi
cha (cây trong `CM/metarig.blend`, chưa đọc được nếu không mở Blender). 64/96 xương mặt không có khớp đầu riêng.
`ds_xuong.dau_suy` chỉ suy chuỗi số (X.00k ← đuôi X.00(k−1)) — suy được 51; còn 13 đầu chuỗi = −1:
brow.T.L, brow.T.R, cheek.B.L, cheek.B.R, chin, chin.L, chin.R, jaw.L, jaw.R, lid.B.L, lid.B.R, nose.L, nose.R
(việc của MAT: cây suy từ tên quy ước rigify, hoặc một bước Blender đọc metarig).
**Rust `doc_mat` KHÔNG sinh lại `ds_xuong.*`/`dau_suy`** (`DuLieuMat` chỉ có `khop: KhopRigify` theo tên khớp);
các khoá đó trong mat_khop.npz là tài liệu tham khảo cho MAT-4.1, không phải đáp án của `doc_mat`.

**Mốc — lưu ý**: 4 cặp mốc trùng đỉnh (goc_mui=sellion, chan_mui=subnasale, cam_mo_mem=pogonion,
ranh_cam=sublabiale). 14/15 cặp trái/phải (`_t`/`_p`, `_t` có x > 0 = trái) đối xứng tuyệt đối; riêng
`mi_duoi_giua_t`/`_p` lệch 3,1 mm theo x (0,17 mm y, 0,82 mm z) do bắt đỉnh ở mẫu (`lech_bat_m` 1,4 / 0,8 mm) —
MAT-4.2 (đường qua mốc ±1 mm) cần biết.

**Ngưỡng so**: hình/khớp/mốc sau đổi trục ≤ 1e-6 (f32); chỉ số, tên, con_tro, nhóm lưới bằng tuyệt đối.
"""
