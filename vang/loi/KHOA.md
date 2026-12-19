# Golden miền LÕI — `xuong/vang/loi/*.npz` (sinh bởi `python xuong/vang_py/sinh_loi.py`; bảng tự sinh)
Mọi file: `_dinh_dang`="xuong.vang", `_phien_ban`=1 (int32), `_truc`="gltf", `_mo_ta` (JSON: lệnh, ngày KHÔNG giờ,
seed, numpy, băm sha256/md5 mọi module bo_xuong/newcharmorph/vang_py đã nạp + dữ liệu). TRÙNG BYTE khi: cùng ngày,
cùng mã nguồn và dữ liệu (băm trong `_mo_ta`), cùng numpy, OPENBLAS_NUM_THREADS=1; khác ngày: chỉ `_mo_ta` khác.
Chuỗi = `<U`. Ma trận (…,4,4)/(…,3,3) lưu hàng-cột như numpy: `M[i][j]` hàng i, cột j (glam là cột-chính:
`Mat4::from_cols_array_2d` cần CHUYỂN VỊ). Quat (x,y,z,w). Đơn vị mét, radian.
Hệ glTF: y lên, mặt +z, +x = trái nhân vật; đổi từ Python bằng C = [[1,0,0],[0,0,1],[0,−1,0]]. Số vô hướng
lưu shape (1,) (chung.ghi_vang ép ≥ 1 chiều): đọc phần tử 0. CSR: hàng i = [con_tro[i], con_tro[i+1]).
## toan.npz — hàm toán thuần (đầu vào ngẫu nhiên, không đổi trục); `goc_lech`: KHÔNG có đáp án Python
| khoá | shape | dtype | ý nghĩa |
|---|---|---|---|
| `vao.truc_goc.v` | (200, 3) | float64 | vectơ trục-góc (hướng = trục, độ dài = góc rad); gồm góc 0, < 1e-12, gần π, tới 3π |
| `vao.ma_tran_q.m` | (250, 3, 3) | float64 | ma trận 3×3 (hàng-cột như numpy, m[i][j]); 0..149 sạch (0 = I, 1..30 gần 180°), 150..249 có nhiễu |
| `vao.ma_tran_q.sigma` | (250,) | float64 | độ lệch chuẩn nhiễu Gauss đã cộng vào từng phần tử (0 = sạch) |
| `vao.ma_tran_q.q_sach` | (250, 4) | float64 | quat sinh ra m trước khi cộng nhiễu (w ≥ 0) — chỉ tham khảo |
| `vao.khung.dau` | (200, 3) | float64 | đầu xương (m) |
| `vao.khung.duoi` | (200, 3) | float64 | đuôi xương; ‖duoi−dau‖ ∈ [0.01, 1] |
| `vao.khung.truc_phu` | (200, 3) | float64 | trục phụ, KHÔNG chuẩn hoá; 170..199: song song duoi−dau (nhánh dự phòng) |
| `vao.khung_loi.dau` | (10, 3) | float64 | ca lỗi: ‖duoi − dau‖ < 1e-9 |
| `vao.khung_loi.duoi` | (10, 3) | float64 |  |
| `vao.khung_loi.truc_phu` | (10, 3) | float64 |  |
| `ra.truc_goc.q` | (200, 4) | float64 | q_tu_truc_goc: (v·sin(θ/2)/θ, cos(θ/2)), θ ≤ 1e-12 → (0.5·v, cos(θ/2)); w có thể < 0; so từng thành phần |
| `ra.ma_tran_q.q` | (250, 4) | float64 | ma_tran_thanh_q Python (trị riêng Bar-Itzhack, w ≥ 0); so bằng goc_lech (q ≡ −q) |
| `ra.khung.m` | (200, 4, 4) | float64 | khung_xuong_tu_dau_duoi: cột0 = X = Y×Z, cột1 = Y = (duoi−dau)/‖·‖, cột2 = Z, cột3 = dau; m[i][j] hàng i cột j |
| `ra.khung.du_phong` | (200,) | bool | True = ‖phu − (phu·Y)Y‖ < 1e-6 → Z lấy từ (1,0,0) nếu abs(Y.x) < 0.9, không thì (0,0,1) |
| `ra.khung_loi.la_loi` | (10,) | bool | True hết = Python ném lỗi (ngưỡng độ dài 1e-9) → Rust phải trả LoiKieu |

## da_cat.npz — `bo_xuong.tu_ncm.da_tu_csr` (không đổi chỉ số xương)
| khoá | shape | dtype | ý nghĩa |
|---|---|---|---|
| `vao.con_tro` | (501,) | int32 | CSR theo đỉnh: hàng i = [con_tro[i], con_tro[i+1]); N = 500; 1..12 xương/hàng |
| `vao.xuong` | (3254,) | int32 | chỉ số xương, KHÔNG sắp (thứ tự CSR quyết định hoà khi sắp ổn định) |
| `vao.trong_so` | (3254,) | float32 | trọng số > 0, Σ hàng (f64 từ f32) lệch 1 ≤ 5e-8 |
| `vao.loai_hang` | (500,) | int32 | 0 ngẫu nhiên, 1 bằng nhau hết, 2 nhiều giá trị trùng (thử sắp ỔN ĐỊNH) |
| `vao.so_xuong` | (1,) | int32 | số xương B = 40 |
| `ra.k4.chi_so` | (500, 4) | int32 | da_tu_csr K=4: sắp giảm ỔN ĐỊNH (argsort stable của −w), giữ K đầu, ô đệm = 0 |
| `ra.k4.trong_so` | (500, 4) | float32 | chuẩn hoá Σ=1 SAU khi cắt; ô đệm = 0.0 (ô đệm = mọi ô có trọng số 0) |
| `ra.k4.cat` | (1,) | float64 | max theo đỉnh của Σ phần bị cắt (trên trọng số đã chuẩn hoá trước khi cắt) |
| `ra.k8.chi_so` | (500, 8) | int32 | như k4 với K=8 |
| `ra.k8.trong_so` | (500, 8) | float32 |  |
| `ra.k8.cat` | (1,) | float64 |  |
| `ra.k0.chi_so` | (500, 12) | int32 | K=0 = không cắt: rộng = max xương/hàng (12), chỉ sắp + chuẩn hoá |
| `ra.k0.trong_so` | (500, 12) | float32 |  |
| `ra.k0.cat` | (1,) | float64 | = 0 |
| `ra.k4.cat_k8` | (1,) | float64 | cat[8] từ cùng lời gọi K=4 (= ra.k8.cat) |

## gia_fk.npz / antonia_fk.npz — FK + LBS bằng `bo_xuong.dong_hoc`, đã đổi trục glTF
gia: `bo_xuong.gia.nhan_vat_gia()` + `chuyen_dong_gia(nv, 16)`. antonia: nguồn mặc định `antonia_e.npz` qua
`tu_ncm.tu_newcharmorph(…, ha_tay_do=0, so_xuong_moi_dinh=0)` (da không cắt), 5 tư thế: mỗi xương xoay ≤ 40°,
gốc tịnh tiến N(0, 5 cm). Lớp xương: toàn "chinh". Không ghi = không có trong file đó.
| khoá | shape gia_fk | shape antonia_fk | dtype | ý nghĩa |
|---|---|---|---|---|
| `vao.dinh` | (300, 3) | (36030, 3) | float64 | đỉnh lưới nghỉ (m, glTF) |
| `vao.khung.ten` | (4,) | (54,) | <U8 / <U14 | tên xương; cha đứng trước con |
| `vao.khung.cha` | (4,) | (54,) | int32 | chỉ số cha, gốc = −1 |
| `vao.khung.nghi` | (4, 4, 4) | (54, 4, 4) | float64 | xương→thế giới lúc nghỉ, glTF (= C4·nghi_py); M[i][j] hàng i cột j, cột 3 = đầu xương |
| `vao.khung.dai` | (4,) | (54,) | float64 | dài đầu→đuôi (m) |
| `vao.khung.vrm_ten` | (3,) | (52,) | <U12 / <U23 | tên VRM (theo thứ tự dict Python) |
| `vao.khung.vrm_xuong` | (3,) | (52,) | int32 | chỉ số xương ứng vrm_ten |
| `vao.da.con_tro` | (301,) | (36031,) | int32 | CSR da theo đỉnh (bỏ ô trọng số 0) |
| `vao.da.xuong` | (408,) | (56600,) | int32 | chỉ số xương, giảm dần theo trọng số |
| `vao.da.trong_so` | (408,) | (56600,) | float32 | trọng số (f32 đúng như Da Python; Σ hàng lệch 1 ≤ 5e-8; antonia ≤ 6 xương/đỉnh) |
| `vao.cd.xoay` | (16, 4, 4) | (5, 54, 4) | float64 | ChuyenDong.xoay (x,y,z,w), hệ XƯƠNG, KHÔNG đổi trục |
| `vao.cd.tinh_tien` | (16, 4, 3) | (5, 54, 3) | float64 | ChuyenDong.tinh_tien (m): hệ CHA; xương gốc: hệ thế giới glTF (đã đổi) |
| `vao.cd.fps` | (1,) | (1,) | float64 | khung/giây |
| `vao.tam` | (576, 3) | (71980, 3) | int32 | tam giác (chỉ số đỉnh) |
| `vao.hinh.phinh.chi_so` | (72,) | — | int32 | nút gạt "phinh": đỉnh bị đổi (tăng dần) |
| `vao.hinh.phinh.delta` | (72, 3) | — | float32 | delta (m, glTF) |
| `vao.cd.hinh.phinh` | (16,) | — | float64 | giá trị nút gạt theo khung |
| `ra.nghi_cuc_bo.t` | (4, 3) | (54, 3) | float64 | tịnh tiến nghỉ so với cha (hệ cha; gốc: thế giới) |
| `ra.nghi_cuc_bo.r` | (4, 4) | (54, 4) | float64 | quat nghỉ so với cha, w ≥ 0 |
| `ra.nghi_cuc_bo.s` | (4, 3) | (54, 3) | float64 | toàn 1 |
| `ra.the_gioi` | (16, 4, 4, 4) | (5, 54, 4, 4) | float64 | ma trận xương→thế giới mỗi khung (glTF) |
| `ra.ma_tran_da` | (16, 4, 4, 4) | (5, 54, 4, 4) | float64 | the_gioi · nghi⁻¹ |
| `ra.dinh` | (16, 300, 3) | (5, 36030, 3) | float64 | đỉnh sau LBS mỗi khung (có cộng nút gạt trước) |
| `ra.dinh_khong_hinh` | (16, 300, 3) | — | float64 | LBS khi mọi nút gạt = 0 |

Công thức (đã tự kiểm ≤ 1e-9 bằng numpy thuần): L0 = nghi[cha]⁻¹·nghi[b] (gốc: nghi[b]);
cục bộ = T(t0 + tinh_tien[f,b]) · R(R0 · R(xoay[f,b])) — xoay nhân BÊN PHẢI (hệ xương); the_gioi = the_gioi[cha]·cục bộ;
LBS: x = dinh + Σ float(giá_trị)·delta (phép nhân làm ở f32 như numpy), rồi Σ_k w_k·(Mda[x_k]·x).
