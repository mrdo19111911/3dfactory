# Golden miền XUAT — `xuong/vang/xuat/` (sinh bởi `python xuong/vang_py/sinh_xuat.py`; bảng tự sinh)
Mỗi ca: `<ca>.glb` (GLB do `bo_xuong.xuat_glb.ghi_glb` ghi, không vrm, `hinh=True`, `ten="nhan_vat"`) + `<ca>.npz`.
npz: `_dinh_dang`="xuong.vang", `_phien_ban`=1, `_truc`="gltf", `_mo_ta` JSON (lệnh, seed/tham số, băm sha256/md5 các
file `bo_xuong` dùng + script sinh + nguồn người thật + chính file GLB, `thong_ke_ghi_glb`, `sai_so_vong_kin_mm_py`).
Số vô hướng lưu shape (1,) → đọc phần tử 0. Chuỗi = `<U`. Đơn vị mét, radian, giây.

## Bố cục
- Ma trận (…,4,4) lưu **hàng-cột như numpy**: `M[i][j]` = hàng i, cột j; cột 3 = tịnh tiến. glam là cột-chính:
  `Mat4::from_cols_array_2d` cần CHUYỂN VỊ (GLB thì ghi IBM theo cột — đúng chuẩn glTF).
- Quaternion **(x, y, z, w)**. So quaternion theo q ≡ −q (TRS nút: từng nút; kênh hoạt ảnh: CẢ KÊNH một dấu, vì
  `cung_ban_cau` chỉ cố định dấu tương đối giữa các khung — dấu khung 0 là tuỳ cách tính quaternion nghỉ).
- CSR: hàng i = `[con_tro[i], con_tro[i+1])`.

## Quy ước trục: `vao.*` = quy ước Rust/`chung`; `ra.*` = cái bộ xuất RUST sẽ ghi (không đổi trục)
C = [[1,0,0],[0,0,1],[0,−1,0]], C4 = diag(C, 1). Python z lên → glTF y lên. Thế giới Rust W_r = C4·W_py (hệ cục bộ
xương giữ nguyên: `nghi_r = C4·nghi_py`, `ChuyenDong.xoay` không đổi, `tinh_tien` chỉ đổi ở xương gốc).
GLB Python dùng W_glb = C4·W_py·C4ᵀ (`_glb_dem.doi_ma_tran`, `doi_q`). Hai bên chung lưới sau gắn da. Công thức
chuyển giá trị GLB Python → quy ước Rust (đã TỰ KIỂM trong script, xem `_sinh_xuat_glb.py`):
| đại lượng | GLB Python → Rust |
|---|---|
| thế giới xương (mọi khung) | W_r = W_glb · C4 |
| TRS cục bộ xương gốc (cha −1) | L_r = L_glb · C4 → t_r = t_glb, q_r = q_glb ∘ q_C |
| TRS cục bộ xương con | L_r = C4ᵀ · L_glb · C4 → t_r = (x, −z, y) của t_glb, q_r = q_C⁻¹ ∘ q_glb ∘ q_C = (x, −z, y, w) |
| `goc_chung`, nút lưới | đơn vị ở cả hai |
| inverseBind | IBM_r = C4ᵀ · IBM_glb = nghi_r⁻¹ (hàng cuối ép (0,0,0,1)) |
| POSITION, NORMAL, delta nút gạt, JOINTS, WEIGHTS, weights hoạt ảnh, trục thời gian | giống hệt |
q_C = (−√½, 0, 0, √½) (quaternion của C). Hệ quả: W_r·IBM_r = W_glb·IBM_glb.
Tự kiểm: dựng lại lưới CHỈ từ npz (TRS `ra.nut` + kênh `ra.ha<i>` → thế giới theo `ra.nut.con` → ·`ra.ibm` → da
`ra.da.khop/trong_so` trên `vao.dinh` + Σ w·`vao.hinh`) trùng `ra.luoi*` ≤ 1e-5 m ở mọi khung.

## Khoá (`<i>` = chỉ số chuyển động/animation, `<t>` = tên nút gạt)
| khoá | dtype | shape | ý nghĩa |
|---|---|---|---|
| `vao.cd.so` | int32 | (1,) | số chuyển động |
| `vao.cd<i>.fps` | float64 | (1,) | khung/giây |
| `vao.cd<i>.hinh.<t>` | float64 | (F,) | giá trị nút gạt theo khung |
| `vao.cd<i>.hinh_ten` | <U1 / <U5 | (h,) | tên nút gạt có giá trị trong chuyển động |
| `vao.cd<i>.lap` | bool | (1,) | cờ lặp |
| `vao.cd<i>.ten` | <U13 / <U3 / <U5 | () | tên chuyển động (= tên animation) |
| `vao.cd<i>.tinh_tien` | float64 | (F,B,3) | tịnh tiến lệch; chỉ xương gốc đã đổi trục |
| `vao.cd<i>.xoay` | float64 | (F,B,4) | xoay lệch hệ xương, KHÔNG đổi trục (có thể w<0) |
| `vao.da.con_tro` | int32 | (N+1,) | da CSR (bỏ ô trọng số 0, giữ thứ tự hàng của Da Python = giảm dần) |
| `vao.da.trong_so` | float32 | (nnz,) | trọng số f32 của Da Python |
| `vao.da.xuong` | int32 | (nnz,) | chỉ số xương |
| `vao.dinh` | float64 | (N,3) | đỉnh nghỉ, = C·đỉnh_py |
| `vao.hinh.<t>.chi_so` | int32 | (m,) | đỉnh của nút gạt thưa, tăng dần |
| `vao.hinh.<t>.delta` | float32 | (m,3) | delta = C·delta_py |
| `vao.hinh.ten` | <U1 / <U5 | (H,) | tên nút gạt theo thứ tự (= thứ tự morph target); không có khi H = 0 |
| `vao.khung.cha` | int32 | (B,) | cha, gốc = −1 |
| `vao.khung.dai` | float64 | (B,) | dài xương |
| `vao.khung.lop` | <U5 | (B,) | lớp xương (toàn "chinh") |
| `vao.khung.nghi` | float64 | (B,4,4) | xương→thế giới lúc nghỉ = C4·nghi_py (cột 1 = hướng đầu→đuôi) |
| `vao.khung.ten` | <U14 / <U18 / <U2 / <U3 / <U4 / <U8 | (B,) | tên xương, cha trước con |
| `vao.khung.vrm_ten` | <U12 / <U23 | (V,) | tên VRM (thứ tự dict Python) — chỉ gia, nguoi_k8 |
| `vao.khung.vrm_xuong` | int32 | (V,) | chỉ số xương ứng vrm_ten |
| `vao.tam` | int32 | (T,3) | tam giác |
| `vao.tham_so.hinh` | bool | (1,) | ghi nút gạt (luôn True) |
| `vao.tham_so.so_xuong_moi_dinh` | int32 | (1,) | K truyền cho bộ ghi (0 = đủ dùng = max(4, bội 4 ≥ số xương/đỉnh)) |
| `vao.tham_so.ten` | <U8 | () | tên lưới/nút lưới |
| `ra.da.K` | int32 | (1,) | K thực ghi (bội 4) |
| `ra.da.cat` | float64 | (1,) | phần trọng số bị cắt lớn nhất (0 = không cắt) |
| `ra.da.khop` | int32 | (N,K) | JOINTS_0..n ghép (đọc từ GLB): sắp ổn định giảm, ô trọng số 0 → khớp 0 |
| `ra.da.kieu_khop` | <U5 / <U6 | () | "ubyte" (≤255 xương) hoặc "ushort" |
| `ra.da.trong_so` | float32 | (N,K) | WEIGHTS ghép (f32 từ GLB), Σ = 1 sau khi cắt |
| `ra.ha<i>.hinh.gia_tri` | float64 | (F,H) | kênh weights (chỉ khi so_kenh_hinh = 1); GLB ghi phẳng F·H |
| `ra.ha<i>.kenh.loai` | <U11 / <U8 | (nk,) | thứ tự kênh trong GLB Python: rotation (xương tăng) → translation → weights |
| `ra.ha<i>.kenh.nut` | int32 | (nk,) | nút đích từng kênh |
| `ra.ha<i>.so_kenh_hinh` | int32 | (1,) | 0/1 |
| `ra.ha<i>.so_kenh_tinh_tien` | int32 | (1,) |  |
| `ra.ha<i>.so_kenh_xoay` | int32 | (1,) |  |
| `ra.ha<i>.t` | float32 | (F,) | trục thời gian chung = khung/fps (f32) |
| `ra.ha<i>.ten` | <U13 / <U3 / <U5 | () | tên animation |
| `ra.ha<i>.tinh_tien.gia_tri` | float64 | (nt,F,3) | translation tuyệt đối quy ước Rust |
| `ra.ha<i>.tinh_tien.xuong` | int32 | (nt,) | xương có kênh translation (‖tinh_tien‖∞ > 1e-9) |
| `ra.ha<i>.xoay.gia_tri` | float64 | (nx,F,4) | rotation tuyệt đối quy ước Rust, chuẩn hoá, cùng bán cầu giữa các khung |
| `ra.ha<i>.xoay.xuong` | int32 | (nx,) | xương có kênh rotation (tăng dần; max ‖xoay.xyz‖∞ > 1e-7; animation rỗng → [0]) |
| `ra.hinh.<t>.dac` | float32 | (N,3) | morph target POSITION đặc (f32, đọc từ GLB) |
| `ra.ibm` | float64 | (B,4,4) | inverseBind quy ước Rust = nghi_r⁻¹, hàng cuối (0,0,0,1); f64 (GLB ghi f32) |
| `ra.luoi.ha<i>` | float32 | (F,N,3) | lưới mọi khung = C·dong_hoc.lbs(da GỐC, chưa cắt), f32 |
| `ra.luoi.nghi` | float32 | (N,3) | POSITION (f32) = lưới nghỉ |
| `ra.luoi_cat.ha<i>` | float32 | (F,N,3) | chỉ ca da bị cắt: lbs với bảng K đã cắt (= cái GLB thật sự cho), f32 |
| `ra.nut.con` | int32 | (Nn−1,) | children theo đúng thứ tự Python |
| `ra.nut.con_tro` | int32 | (Nn+1,) | CSR children |
| `ra.nut.goc_chung` | bool | (1,) | có nút goc_chung |
| `ra.nut.goc_scene` | int32 | (s,) | scenes[0].nodes |
| `ra.nut.luoi` | int32 | (1,) | chỉ số nút lưới (mesh 0, skin 0, không TRS) |
| `ra.nut.r` | float64 | (Nn,4) | rotation cục bộ (x,y,z,w), w ≥ 0 (ma_tran_thanh_q), q ≡ −q; scale luôn 1 (không ghi) |
| `ra.nut.t` | float64 | (Nn,3) | translation cục bộ lúc nghỉ, quy ước Rust (goc_chung/lưới = 0) |
| `ra.nut.ten` | <U14 / <U18 / <U8 / <U9 | (Nn,) | tên nút: 0..B−1 xương, [B = goc_chung nếu nhiều gốc], cuối = lưới |
| `ra.phap_tuyen` | float64 | (N,3) | pháp tuyến đỉnh theo diện tích trên vao.dinh, đỉnh lẻ → (0,1,0); f64 |
| `ra.skin.khop_nut` | int32 | (B,) | skin.joints = 0..B−1 |
| `ra.skin.skeleton` | int32 | (1,) | skin.skeleton |
| `ra.thong_ke.<k>` | <U5 / <U6 / float64 / int64 | (1,)/() | thống kê ghi_glb: so_nut, so_xuong, so_dinh, so_tam, so_hinh, so_hoat_anh, so_khung, trong_so_cat_lon_nhat, kieu_khop |
| `ra.thong_ke.co_tep_tham_khao` | int64 | (1,) | cỡ GLB Python (byte) — CHỈ THAM KHẢO, không so |
| `ra.thong_ke.ha<i>.<k>` | int32 | (1,) | so_khung, kenh_xoay, kenh_tinh_tien, kenh_hinh, so_hinh_bo_qua |

## Ca
Gốc: số xương gốc (cha −1). K: tham số → K thực. cắt: `ra.da.cat`. F: số khung từng chuyển động.
| ca | B | gốc | N | K | cắt | khớp | H | F | tham số |
|---|---|---|---|---|---|---|---|---|---|
| `ng_g1_k4_s4` | 12 | 1 | 150 | 4 → 4 | 0 | ubyte | 2 | [6] | {'so_xuong': 12, 'so_goc': 1, 'so_k': 4, 'so_dinh': 150, 'hat': 11, 'K': 4, 'cd': [(6, 11, False)]} |
| `ng_g3_k8_s4` | 16 | 3 | 200 | 4 → 4 | 0.4419 | ubyte | 2 | [8] | {'so_xuong': 16, 'so_goc': 3, 'so_k': 8, 'so_dinh': 200, 'hat': 12, 'K': 4, 'cd': [(8, 12, False)]} |
| `ng_g1_k8_s8_lat` | 20 | 1 | 180 | 8 → 8 | 0 | ubyte | 2 | [10] | {'so_xuong': 20, 'so_goc': 1, 'so_k': 8, 'so_dinh': 180, 'hat': 13, 'K': 8, 'cd': [(10, 13, True)]} |
| `ng_g3_k12_s0` | 24 | 3 | 160 | 0 → 12 | 0 | ubyte | 2 | [7] | {'so_xuong': 24, 'so_goc': 3, 'so_k': 12, 'so_dinh': 160, 'hat': 14, 'K': 0, 'cd': [(7, 14, False)]} |
| `ng_g1_k12_s8_2cd` | 16 | 1 | 150 | 8 → 8 | 0.2681 | ubyte | 2 | [6, 9] | {'so_xuong': 16, 'so_goc': 1, 'so_k': 12, 'so_dinh': 150, 'hat': 15, 'K': 8, 'cd': [(6, 15, False), (9, 25, True)]} |
| `ng_g3_k4_s8_lat` | 10 | 3 | 120 | 8 → 8 | 0 | ubyte | 2 | [12] | {'so_xuong': 10, 'so_goc': 3, 'so_k': 4, 'so_dinh': 120, 'hat': 16, 'K': 8, 'cd': [(12, 16, True)]} |
| `ng_g1_b300_k4` | 300 | 1 | 400 | 4 → 4 | 0 | ushort | 2 | [5] | {'so_xuong': 300, 'so_goc': 1, 'so_k': 4, 'so_dinh': 400, 'hat': 17, 'K': 4, 'cd': [(5, 17, False)]} |
| `ng_g3_b260_k8_s0_2cd` | 260 | 3 | 300 | 0 → 8 | 0 | ushort | 2 | [4, 6] | {'so_xuong': 260, 'so_goc': 3, 'so_k': 8, 'so_dinh': 300, 'hat': 18, 'K': 0, 'cd': [(4, 18, False), (6, 28, True)]} |
| `gia` | 4 | 1 | 300 | 4 → 4 | 0 | ubyte | 1 | [16] | {'K': 4, 'so_khung': 16} |
| `nguoi_k8` | 54 | 1 | 36030 | 8 → 8 | 0 | ubyte | 0 | [16] | {'K': 8, 'ha_tay_do': 50.0, 'fps': 15.0} |
| `nguoi_phu` | 174 | 1 | 36030 | 8 → 8 | 0 | ubyte | 0 | [16] | {'K': 8, 'ha_tay_do': 50.0, 'fps': 15.0, 'so_xuong_thuc': 174, 'so_xuong_chinh': 54} |

Ca `nguoi_k8` dùng CHỈ nguồn mặc định `newcharmorph/du_lieu/antonia_e.npz` (đường dẫn mặc định của `ghep.nap_nguon`), `tu_newcharmorph(…, ha_tay_do=50, so_xuong_moi_dinh=8)`, `di_bo(fps=15)`, không xương phụ/nút gạt mặt. Ca `nguoi_phu`: cùng nguồn mặc định qua `ghep.nap_nguon(None)` + `ghep.k_nguon(8)`, thêm xương phụ `phu.them_sua_khop(phu.them_xoan(nv))` và `phu.nuong` (như `ghep.dung_nguoi(phu=True, mat=False)`, di_bo fps 15); số xương thực ở cột B; băm `phu.py`/`_phu_*.py` trong `_mo_ta`. Ca `ng_*` từ `_glb_thu` (`hat` cố định).

## Sinh lại 2026-12-11 (chỉ `nguoi_k8`, `nguoi_phu`)
Lý do: Python động tác đi bộ (`di_bo`, miền khác) đổi sau lần sinh 2026-12-10 nên hai ca người thật không còn tái lập (KIEM-2.2 đỏ); 9 ca còn lại không đổi. Bản cũ giữ nguyên ở `xuat/_cu_2026-12-10/` (`nguoi_k8.*`, `nguoi_phu.*`, `KHOA.md`). Sinh bằng `sinh_xuat.py --ca nguoi_k8 --ca nguoi_phu`.
| ca | glb sha256 cũ → mới | npz sha256 mới (byte đổi mỗi lần vì `_mo_ta` có ngày/đường dẫn; so MẢNG, không so byte) |
|---|---|---|
| `nguoi_k8` | `4e3beb80…` → `0ea877f8978c0b816944231633d33ecce538f35a21e2ed4a1ebe1d9c187ca315` | `5a9f3ce9…` |
| `nguoi_phu` | `e1d43b6a…` → `4867535c7b3cb5d19013837076e72a8c381f735ed89e0a3e422cf25ec16daebc` | `9ab4d476…` |

## GLB vàng ngoài thư mục này (ghi 2026-12-12)
Không do `sinh_xuat.py` sinh; ghi ở đây để miền Xuất/Kiểm thử tra sha khi dùng.
| tệp | cỡ | sha256 | dùng cho |
|---|---|---|---|
| `vang/mat/nguoi_k8_cuoi.glb` (miền Mặt sinh) | 3 208 816 B | `c664653b5961dc81fe1115919fd23d9e1aa1e0ceafb668c3b803778cb3f16d19` | nguồn ca ảnh chuẩn `mat_cuoi` (KIEM-3.1, phương án B): khi chụp, `kiem/chup_anh_chuan.py` bỏ khoá `animations` trên bản sao; tệp gốc không đổi |

## Sinh lại 2026-12-14 (chỉ `nguoi_k8`, `nguoi_phu`)
Lý do: miền Chuyển động đổi góc dang tay đi bộ `TAY_NGOAI` 8° → 9° (`bo_xuong/_dong_di.py`, `xuong-dong-tac/src/di_bo/tay.rs:14`) nên hai ca người thật không còn tái lập; 9 ca còn lại không đổi. Bản cũ giữ nguyên ở `xuat/_truoc_tay9_2026-12-14/` (`nguoi_k8.*`, `nguoi_phu.*`, `KHOA.md`). Sinh bằng `sinh_xuat.py --ca nguoi_k8 --ca nguoi_phu` (bước ghi KHOA.md tự sinh của script đã bị bỏ, vì nó xoá mục "GLB vàng ngoài thư mục này"; mục này nối tay).
| ca | glb sha256 cũ → mới | npz sha256 cũ → mới (byte đổi mỗi lần vì `_mo_ta` có ngày/đường dẫn; so MẢNG, không so byte) |
|---|---|---|
| `nguoi_k8` | `0ea877f8…` → `23d2d8ae09f41749511dc64cd9b09ced6687a33e51a1f7e5dd3d5dd4085dc7be` | `5a9f3ce9…` → `23007595…` |
| `nguoi_phu` | `4867535c…` → `7e37a768fa593228ea930e71675e3ab136fba073a24a337700e5d2bf6de2b460` | `9ab4d476…` → `988801da…` |
