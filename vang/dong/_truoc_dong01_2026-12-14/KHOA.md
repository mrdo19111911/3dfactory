# Golden miền CHUYỂN ĐỘNG — `xuong/vang/dong/*.npz` (DONG-0.1; bảng tự sinh bởi `python xuong/vang_py/sinh_dong.py`)
Mọi file: `_dinh_dang`="xuong.vang", `_phien_ban`=1, `_truc`="gltf", `_mo_ta` (JSON: lenh, ngay, tep_nguon [sha256+md5
của bo_xuong/dong_tac.py, _dong_*.py, kieu.py, dong_hoc.py], tep_sinh, tam, seed, he_truc, ghi_chu). Chuỗi `<U`.
Số vô hướng lưu shape (1,). Ma trận lưu hàng-cột như numpy (glam cột-chính: CHUYỂN VỊ). Quat (x, y, z, w). Mét, radian.
**Hệ glTF** (y lên, mặt +z, +x = trái nhân vật), đổi từ Python bằng `chung.C` = [[1,0,0],[0,0,1],[0,−1,0]]:
điểm/hướng p→C·p; ma trận xương thế giới C4·M; xoay thế giới 3×3 C·D·Cᵀ; quat thế giới (x,y,z,w)→(x,z,−y,w);
quat CỤC BỘ ChuyenDong.xoay KHÔNG đổi; tinh_tien chỉ đổi ở xương gốc (cột "hệ" = `gltf*`). Hệ "xương" = hệ cục bộ.
Khoá có đoạn `.py.` = bản hệ Python. Hằng hướng glTF: TRUOC=(0,0,1), TRAI=(1,0,0), LEN=(0,1,0), sàn y = 0.
So sánh động tác bên Rust theo VỊ TRÍ/HƯỚNG THẾ GIỚI (`the_gioi.*`), không theo quat cục bộ (roll giả do RNG numpy).
FK (đã tự kiểm ≤ 1e-9 từ chính khoá đã lưu): L0 = nghi[cha]⁻¹·nghi[b]; cục bộ = T(t0 + tinh_tien)·R(R0·R(xoay));
the_gioi = the_gioi[cha]·cục bộ. Khung giả dùng chung: xem `khung_gia.npz` (prefix = tên ca khung).

**TẠM (`_chot_sau`, `_mo_ta.tam = true`)**: phụ thuộc `_dong_khop.py`/`_dong_thu.py` đang sửa → sẽ sinh lại bằng
`python xuong/vang_py/sinh_dong.py --chi chot_sau`. di_bo gọi `_dong_khop` GIÁN TIẾP (tay: phan_ra, q_xoan_ve,
q_gap, dat_canh_tay) nên cũng là tạm; tho KHÔNG gọi `_dong_khop`/`_dong_thu`.

| npz | MB | tạm |
|---|---|---|
| `buoc.npz` | 0.364 | chốt |
| `chan.npz` | 1.661 | chốt |
| `di_bo_h0_thieu_chot_sau.npz` | 0.154 | TẠM |
| `di_bo_h1_ngon_chot_sau.npz` | 0.364 | TẠM |
| `di_bo_p1_tai_cho_chot_sau.npz` | 0.364 | TẠM |
| `di_bo_p1_tien_chot_sau.npz` | 0.364 | TẠM |
| `di_bo_p2_tai_cho_chot_sau.npz` | 0.402 | TẠM |
| `di_bo_p2_tien_chot_sau.npz` | 0.402 | TẠM |
| `di_bo_p3_tai_cho_chot_sau.npz` | 0.271 | TẠM |
| `di_bo_p3_tien_chot_sau.npz` | 0.271 | TẠM |
| `di_bo_tung_buoc_chot_sau.npz` | 1.573 | TẠM |
| `ik_hai_doan.npz` | 0.346 | chốt |
| `khop_chot_sau.npz` | 0.339 | TẠM |
| `khung_gia.npz` | 0.138 | chốt |
| `tay.npz` | 0.913 | chốt |
| `tho_h0_ngon.npz` | 1.180 | chốt |
| `tho_h0_thieu.npz` | 0.284 | chốt |
| `thu_bien_do_h0_ngon_chot_sau.npz` | 6.167 | TẠM |
| `thu_bien_do_h0_thieu_chot_sau.npz` | 2.019 | TẠM |
| `vai_chot_sau.npz` | 1.503 | TẠM |
| `xoay.npz` | 0.897 | chốt |

## Băm nguồn Python đã dùng (sha256 + md5; `--kiem` so lại)
| file bo_xuong | sha256 | md5 | số npz |
|---|---|---|---|
| `_dong_chan.py` | `b3a3f2c6193fa12fce661871ea585f376f62dbc89c8df522228a127e9c9941ad` | `7b29da876d6aefe534f904bf6042b44f` | 21 |
| `_dong_di.py` | `c2c6066010d0e2227dd2c5354cf45af3c30e07a4494db165147ae15c3e614985` | `b6a22a7b30a9b5bb4783916fc5c9a7c7` | 21 |
| `_dong_gia.py` | `9414dfb177b4fe3f2e5abe9079f1ec76dcd18abca92eb7fd5f427f6d6256165a` | `d9755a1164c09923bad238ddfeef00ab` | 21 |
| `_dong_khop.py` | `579985532942a8469d6e4cd19174f2fd3dbb5acdd37d712e2761f431baa9a065` | `caa76a61f4def046b505b4acd93f1865` | 21 |
| `_dong_tay.py` | `8e094e90a574fb515a9ef43bc30ec78f60673a4d3ca0aa4f23055b80edf796a0` | `c4c38918ba413b386b129e85e590b310` | 21 |
| `_dong_thu.py` | `d8859ff6ef0423699996d5e30f2c5b2d2cd04a6b2ff42b8715c5ab8c4d64e46b` | `4b35e328634d2a569226737bb58ccb46` | 21 |
| `_dong_ve.py` | `d55a1a49eec39838a8eb8a8a849cc7836b8b56154d420a48729a5f279396371c` | `377f7310095125690b6725a741ee078a` | 21 |
| `_dong_xoay.py` | `a9baf87fc8fc423f2edeb6f677591fa39b6fc47d0b8abfbe0a85e6dab6a3c0e6` | `7cb3990152d77e9520b69286abb93ebd` | 21 |
| `dong_hoc.py` | `2fb9c9975e19772606c33754dd6829ac791d9cbdccd211a6429b599092ec8894` | `dd866b3dc6e1290d06920f9be2d32160` | 21 |
| `dong_tac.py` | `d8ca666abf880d1646a2783bde256e0da62ad0a282cc78fe253001f64a57a5c1` | `742c06186ee5b15366a192c2e114b977` | 21 |
| `kieu.py` | `f8a482c74cfffd4539ba17c39328f74c76fd938c819de16be529877701a310de` | `a03822b269879b51eeb53636ebf14deb` | 21 |

## buoc.npz  (0.364 MB, `_truc`=gltf)
quy_dao_buoc(u, sai_buoc, r_got, **ts): tien/ho/goc/bam là VÔ HƯỚNG (theo TRUOC/LEN) nên giống nhau ở hai hệ; r_got đổi trục. noi_muot thuần vô hướng.

| khoá | shape | dtype | đơn vị | hệ | nghĩa |
|---|---|---|---|---|---|
| `vao.u` | (1000,) | float64 | — | — | u, mốc, giá trị của noi_muot / pha |
| `vao.u_ngoai` | (1000,) | float64 | — | — | u, mốc, giá trị của noi_muot / pha |
| `vao.quy_dao_buoc.p_di_bo.r_got` | (3,) | float64 | m | gltf | điểm/vectơ thế giới |
| `vao.quy_dao_buoc.p_di_bo.py.r_got` | (3,) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.quy_dao_buoc.p_di_bo.khung` | () | <U7 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.quy_dao_buoc.p_di_bo.ben` | () | <U4 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.quy_dao_buoc.p_di_bo.ts.sai_buoc` | (1,) | float64 | m / độ / tỉ lệ (goc: rad) | — | tham số quy_dao_buoc (ts.*: sai_buoc m, goc_* độ, còn lại tỉ lệ chu kỳ) / góc chúc mũi (rad) |
| `vao.quy_dao_buoc.p_di_bo.ts.ti_le_cham` | (1,) | float64 | m / độ / tỉ lệ (goc: rad) | — | tham số quy_dao_buoc (ts.*: sai_buoc m, goc_* độ, còn lại tỉ lệ chu kỳ) / góc chúc mũi (rad) |
| `vao.quy_dao_buoc.p_di_bo.ts.truoc` | (1,) | float64 | m / độ / tỉ lệ (goc: rad) | — | tham số quy_dao_buoc (ts.*: sai_buoc m, goc_* độ, còn lại tỉ lệ chu kỳ) / góc chúc mũi (rad) |
| `vao.quy_dao_buoc.p_di_bo.ts.phang` | (1,) | float64 | m / độ / tỉ lệ (goc: rad) | — | tham số quy_dao_buoc (ts.*: sai_buoc m, goc_* độ, còn lại tỉ lệ chu kỳ) / góc chúc mũi (rad) |
| `vao.quy_dao_buoc.p_di_bo.ts.dap_got` | (1,) | float64 | m / độ / tỉ lệ (goc: rad) | — | tham số quy_dao_buoc (ts.*: sai_buoc m, goc_* độ, còn lại tỉ lệ chu kỳ) / góc chúc mũi (rad) |
| `vao.quy_dao_buoc.p_mac_dinh.r_got` | (3,) | float64 | m | gltf | điểm/vectơ thế giới |
| `vao.quy_dao_buoc.p_mac_dinh.py.r_got` | (3,) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.quy_dao_buoc.p_mac_dinh.khung` | () | <U7 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.quy_dao_buoc.p_mac_dinh.ben` | () | <U5 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.quy_dao_buoc.p_mac_dinh.ts.sai_buoc` | (1,) | float64 | m / độ / tỉ lệ (goc: rad) | — | tham số quy_dao_buoc (ts.*: sai_buoc m, goc_* độ, còn lại tỉ lệ chu kỳ) / góc chúc mũi (rad) |
| `vao.quy_dao_buoc.p_khac.r_got` | (3,) | float64 | m | gltf | điểm/vectơ thế giới |
| `vao.quy_dao_buoc.p_khac.py.r_got` | (3,) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.quy_dao_buoc.p_khac.khung` | () | <U8 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.quy_dao_buoc.p_khac.ben` | () | <U4 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.quy_dao_buoc.p_khac.ts.sai_buoc` | (1,) | float64 | m / độ / tỉ lệ (goc: rad) | — | tham số quy_dao_buoc (ts.*: sai_buoc m, goc_* độ, còn lại tỉ lệ chu kỳ) / góc chúc mũi (rad) |
| `vao.quy_dao_buoc.p_khac.ts.ti_le_cham` | (1,) | float64 | m / độ / tỉ lệ (goc: rad) | — | tham số quy_dao_buoc (ts.*: sai_buoc m, goc_* độ, còn lại tỉ lệ chu kỳ) / góc chúc mũi (rad) |
| `vao.quy_dao_buoc.p_khac.ts.truoc` | (1,) | float64 | m / độ / tỉ lệ (goc: rad) | — | tham số quy_dao_buoc (ts.*: sai_buoc m, goc_* độ, còn lại tỉ lệ chu kỳ) / góc chúc mũi (rad) |
| `vao.quy_dao_buoc.p_khac.ts.phang` | (1,) | float64 | m / độ / tỉ lệ (goc: rad) | — | tham số quy_dao_buoc (ts.*: sai_buoc m, goc_* độ, còn lại tỉ lệ chu kỳ) / góc chúc mũi (rad) |
| `vao.quy_dao_buoc.p_khac.ts.dap_got` | (1,) | float64 | m / độ / tỉ lệ (goc: rad) | — | tham số quy_dao_buoc (ts.*: sai_buoc m, goc_* độ, còn lại tỉ lệ chu kỳ) / góc chúc mũi (rad) |
| `vao.quy_dao_buoc.p_khac.ts.nhac` | (1,) | float64 | m / độ / tỉ lệ (goc: rad) | — | tham số quy_dao_buoc (ts.*: sai_buoc m, goc_* độ, còn lại tỉ lệ chu kỳ) / góc chúc mũi (rad) |
| `vao.quy_dao_buoc.p_khac.ts.goc_nhon` | (1,) | float64 | m / độ / tỉ lệ (goc: rad) | — | tham số quy_dao_buoc (ts.*: sai_buoc m, goc_* độ, còn lại tỉ lệ chu kỳ) / góc chúc mũi (rad) |
| `vao.quy_dao_buoc.p_khac.ts.goc_ngua` | (1,) | float64 | m / độ / tỉ lệ (goc: rad) | — | tham số quy_dao_buoc (ts.*: sai_buoc m, goc_* độ, còn lại tỉ lệ chu kỳ) / góc chúc mũi (rad) |
| `vao.quy_dao_buoc.p_khac.ts.tha_ngon` | (1,) | float64 | m / độ / tỉ lệ (goc: rad) | — | tham số quy_dao_buoc (ts.*: sai_buoc m, goc_* độ, còn lại tỉ lệ chu kỳ) / góc chúc mũi (rad) |
| `vao.quy_dao_buoc.p_ngan.r_got` | (3,) | float64 | m | gltf | điểm/vectơ thế giới |
| `vao.quy_dao_buoc.p_ngan.py.r_got` | (3,) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.quy_dao_buoc.p_ngan.khung` | () | <U8 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.quy_dao_buoc.p_ngan.ben` | () | <U5 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.quy_dao_buoc.p_ngan.ts.sai_buoc` | (1,) | float64 | m / độ / tỉ lệ (goc: rad) | — | tham số quy_dao_buoc (ts.*: sai_buoc m, goc_* độ, còn lại tỉ lệ chu kỳ) / góc chúc mũi (rad) |
| `vao.quy_dao_buoc.p_ngan.ts.ti_le_cham` | (1,) | float64 | m / độ / tỉ lệ (goc: rad) | — | tham số quy_dao_buoc (ts.*: sai_buoc m, goc_* độ, còn lại tỉ lệ chu kỳ) / góc chúc mũi (rad) |
| `vao.quy_dao_buoc.p_ngan.ts.dap_got` | (1,) | float64 | m / độ / tỉ lệ (goc: rad) | — | tham số quy_dao_buoc (ts.*: sai_buoc m, goc_* độ, còn lại tỉ lệ chu kỳ) / góc chúc mũi (rad) |
| `vao.quy_dao_buoc.p_ngan.ts.goc_ngua` | (1,) | float64 | m / độ / tỉ lệ (goc: rad) | — | tham số quy_dao_buoc (ts.*: sai_buoc m, goc_* độ, còn lại tỉ lệ chu kỳ) / góc chúc mũi (rad) |
| `vao.noi_muot.ca0.u` | (405,) | float64 | — | — | u, mốc, giá trị của noi_muot / pha |
| `vao.noi_muot.ca0.khoa_u` | (5,) | float64 | — | — | u, mốc, giá trị của noi_muot / pha |
| `vao.noi_muot.ca0.khoa_v` | (5,) | float64 | — | — | u, mốc, giá trị của noi_muot / pha |
| `vao.noi_muot.ca1.u` | (404,) | float64 | — | — | u, mốc, giá trị của noi_muot / pha |
| `vao.noi_muot.ca1.khoa_u` | (4,) | float64 | — | — | u, mốc, giá trị của noi_muot / pha |
| `vao.noi_muot.ca1.khoa_v` | (4,) | float64 | — | — | u, mốc, giá trị của noi_muot / pha |
| `vao.noi_muot.ca2.u` | (406,) | float64 | — | — | u, mốc, giá trị của noi_muot / pha |
| `vao.noi_muot.ca2.khoa_u` | (6,) | float64 | — | — | u, mốc, giá trị của noi_muot / pha |
| `vao.noi_muot.ca2.khoa_v` | (6,) | float64 | — | — | u, mốc, giá trị của noi_muot / pha |
| `vao.noi_muot.ca3.u` | (404,) | float64 | — | — | u, mốc, giá trị của noi_muot / pha |
| `vao.noi_muot.ca3.khoa_u` | (4,) | float64 | — | — | u, mốc, giá trị của noi_muot / pha |
| `vao.noi_muot.ca3.khoa_v` | (4,) | float64 | — | — | u, mốc, giá trị của noi_muot / pha |
| `vao.noi_muot.ca4.u` | (404,) | float64 | — | — | u, mốc, giá trị của noi_muot / pha |
| `vao.noi_muot.ca4.khoa_u` | (4,) | float64 | — | — | u, mốc, giá trị của noi_muot / pha |
| `vao.noi_muot.ca4.khoa_v` | (4,) | float64 | — | — | u, mốc, giá trị của noi_muot / pha |
| `vao.noi_muot.ca5.u` | (405,) | float64 | — | — | u, mốc, giá trị của noi_muot / pha |
| `vao.noi_muot.ca5.khoa_u` | (5,) | float64 | — | — | u, mốc, giá trị của noi_muot / pha |
| `vao.noi_muot.ca5.khoa_v` | (5,) | float64 | — | — | u, mốc, giá trị của noi_muot / pha |
| `ra.quy_dao_buoc.p_di_bo.tien` | (1000,) | float64 | m | — | mũi lệch về TRƯỚC so với nghỉ (vô hướng, hệ máy chạy bộ) |
| `ra.quy_dao_buoc.p_di_bo.ho` | (1000,) | float64 | m | — | khoảng hở điểm thấp nhất của đế với sàn |
| `ra.quy_dao_buoc.p_di_bo.goc` | (1000,) | float64 | m / độ / tỉ lệ (goc: rad) | — | tham số quy_dao_buoc (ts.*: sai_buoc m, goc_* độ, còn lại tỉ lệ chu kỳ) / góc chúc mũi (rad) |
| `ra.quy_dao_buoc.p_di_bo.bam` | (1000,) | float64 | 0..1 | — | độ bám ngón chân / mức nắm tay |
| `ra.quy_dao_buoc.p_di_bo.ngoai.tien` | (1000,) | float64 | m | — | mũi lệch về TRƯỚC so với nghỉ (vô hướng, hệ máy chạy bộ) |
| `ra.quy_dao_buoc.p_di_bo.ngoai.ho` | (1000,) | float64 | m | — | khoảng hở điểm thấp nhất của đế với sàn |
| `ra.quy_dao_buoc.p_di_bo.ngoai.goc` | (1000,) | float64 | m / độ / tỉ lệ (goc: rad) | — | tham số quy_dao_buoc (ts.*: sai_buoc m, goc_* độ, còn lại tỉ lệ chu kỳ) / góc chúc mũi (rad) |
| `ra.quy_dao_buoc.p_di_bo.ngoai.bam` | (1000,) | float64 | 0..1 | — | độ bám ngón chân / mức nắm tay |
| `ra.quy_dao_buoc.p_mac_dinh.tien` | (1000,) | float64 | m | — | mũi lệch về TRƯỚC so với nghỉ (vô hướng, hệ máy chạy bộ) |
| `ra.quy_dao_buoc.p_mac_dinh.ho` | (1000,) | float64 | m | — | khoảng hở điểm thấp nhất của đế với sàn |
| `ra.quy_dao_buoc.p_mac_dinh.goc` | (1000,) | float64 | m / độ / tỉ lệ (goc: rad) | — | tham số quy_dao_buoc (ts.*: sai_buoc m, goc_* độ, còn lại tỉ lệ chu kỳ) / góc chúc mũi (rad) |
| `ra.quy_dao_buoc.p_mac_dinh.bam` | (1000,) | float64 | 0..1 | — | độ bám ngón chân / mức nắm tay |
| `ra.quy_dao_buoc.p_mac_dinh.ngoai.tien` | (1000,) | float64 | m | — | mũi lệch về TRƯỚC so với nghỉ (vô hướng, hệ máy chạy bộ) |
| `ra.quy_dao_buoc.p_mac_dinh.ngoai.ho` | (1000,) | float64 | m | — | khoảng hở điểm thấp nhất của đế với sàn |
| `ra.quy_dao_buoc.p_mac_dinh.ngoai.goc` | (1000,) | float64 | m / độ / tỉ lệ (goc: rad) | — | tham số quy_dao_buoc (ts.*: sai_buoc m, goc_* độ, còn lại tỉ lệ chu kỳ) / góc chúc mũi (rad) |
| `ra.quy_dao_buoc.p_mac_dinh.ngoai.bam` | (1000,) | float64 | 0..1 | — | độ bám ngón chân / mức nắm tay |
| `ra.quy_dao_buoc.p_khac.tien` | (1000,) | float64 | m | — | mũi lệch về TRƯỚC so với nghỉ (vô hướng, hệ máy chạy bộ) |
| `ra.quy_dao_buoc.p_khac.ho` | (1000,) | float64 | m | — | khoảng hở điểm thấp nhất của đế với sàn |
| `ra.quy_dao_buoc.p_khac.goc` | (1000,) | float64 | m / độ / tỉ lệ (goc: rad) | — | tham số quy_dao_buoc (ts.*: sai_buoc m, goc_* độ, còn lại tỉ lệ chu kỳ) / góc chúc mũi (rad) |
| `ra.quy_dao_buoc.p_khac.bam` | (1000,) | float64 | 0..1 | — | độ bám ngón chân / mức nắm tay |
| `ra.quy_dao_buoc.p_khac.ngoai.tien` | (1000,) | float64 | m | — | mũi lệch về TRƯỚC so với nghỉ (vô hướng, hệ máy chạy bộ) |
| `ra.quy_dao_buoc.p_khac.ngoai.ho` | (1000,) | float64 | m | — | khoảng hở điểm thấp nhất của đế với sàn |
| `ra.quy_dao_buoc.p_khac.ngoai.goc` | (1000,) | float64 | m / độ / tỉ lệ (goc: rad) | — | tham số quy_dao_buoc (ts.*: sai_buoc m, goc_* độ, còn lại tỉ lệ chu kỳ) / góc chúc mũi (rad) |
| `ra.quy_dao_buoc.p_khac.ngoai.bam` | (1000,) | float64 | 0..1 | — | độ bám ngón chân / mức nắm tay |
| `ra.quy_dao_buoc.p_ngan.tien` | (1000,) | float64 | m | — | mũi lệch về TRƯỚC so với nghỉ (vô hướng, hệ máy chạy bộ) |
| `ra.quy_dao_buoc.p_ngan.ho` | (1000,) | float64 | m | — | khoảng hở điểm thấp nhất của đế với sàn |
| `ra.quy_dao_buoc.p_ngan.goc` | (1000,) | float64 | m / độ / tỉ lệ (goc: rad) | — | tham số quy_dao_buoc (ts.*: sai_buoc m, goc_* độ, còn lại tỉ lệ chu kỳ) / góc chúc mũi (rad) |
| `ra.quy_dao_buoc.p_ngan.bam` | (1000,) | float64 | 0..1 | — | độ bám ngón chân / mức nắm tay |
| `ra.quy_dao_buoc.p_ngan.ngoai.tien` | (1000,) | float64 | m | — | mũi lệch về TRƯỚC so với nghỉ (vô hướng, hệ máy chạy bộ) |
| `ra.quy_dao_buoc.p_ngan.ngoai.ho` | (1000,) | float64 | m | — | khoảng hở điểm thấp nhất của đế với sàn |
| `ra.quy_dao_buoc.p_ngan.ngoai.goc` | (1000,) | float64 | m / độ / tỉ lệ (goc: rad) | — | tham số quy_dao_buoc (ts.*: sai_buoc m, goc_* độ, còn lại tỉ lệ chu kỳ) / góc chúc mũi (rad) |
| `ra.quy_dao_buoc.p_ngan.ngoai.bam` | (1000,) | float64 | 0..1 | — | độ bám ngón chân / mức nắm tay |
| `ra.noi_muot.ca0.v` | (405,) | float64 | — | — | u, mốc, giá trị của noi_muot / pha |
| `ra.noi_muot.ca1.v` | (404,) | float64 | — | — | u, mốc, giá trị của noi_muot / pha |
| `ra.noi_muot.ca2.v` | (406,) | float64 | — | — | u, mốc, giá trị của noi_muot / pha |
| `ra.noi_muot.ca3.v` | (404,) | float64 | — | — | u, mốc, giá trị của noi_muot / pha |
| `ra.noi_muot.ca4.v` | (404,) | float64 | — | — | u, mốc, giá trị của noi_muot / pha |
| `ra.noi_muot.ca5.v` | (405,) | float64 | — | — | u, mốc, giá trị của noi_muot / pha |

## chan.npz  (1.661 MB, `_truc`=gltf)
mui_nghi, diem_de (thứ tự got/de/dau_ngon; thiếu → co=False, xuong=-1, diem=NaN), ban_chan_tu_mui, dat_chan (left: có D_ngon, huong_goi=TRUOC; right: D_ngon=None, huong_goi lệch ngẫu nhiên). SAN = 0.

| khoá | shape | dtype | đơn vị | hệ | nghĩa |
|---|---|---|---|---|---|
| `vao.h0_ngon.khung.ten` | (53,) | <U13 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.h0_ngon.khung.cha` | (53,) | int32 | — | — | chỉ số cha (−1 = gốc), cha đứng trước con |
| `vao.h0_ngon.khung.nghi` | (53, 4, 4) | float64 | m | gltf | ma trận xương→thế giới lúc nghỉ, M[i][j] hàng i cột j; cột 1 = hướng đầu→đuôi, cột 3 = đầu |
| `vao.h0_ngon.khung.dai` | (53,) | float64 | m | — | độ dài đầu→đuôi |
| `vao.h0_ngon.khung.dau` | (53, 3) | float64 | m | gltf | đầu xương lúc nghỉ |
| `vao.h0_ngon.khung.duoi` | (53, 3) | float64 | m | gltf | đuôi xương lúc nghỉ = đầu + cột1·dai |
| `vao.h0_ngon.khung.vrm_ten` | (52,) | <U23 | — | — | tên VRM (thứ tự dict Python) |
| `vao.h0_ngon.khung.vrm_xuong` | (52,) | int32 | — | — | chỉ số xương ứng vrm_ten |
| `vao.h0_ngon.khung.nghi_cuc_bo.t` | (53, 3) | float64 | m | gltf | tịnh tiến nghỉ so với cha (hệ cha; gốc: thế giới) |
| `vao.h0_ngon.khung.nghi_cuc_bo.r` | (53, 4) | float64 | — | gltf | quat nghỉ so với cha (x,y,z,w), w ≥ 0 |
| `vao.h0_ngon.khung.py.nghi` | (53, 4, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h0_ngon.khung.ten_ca` | () | <U7 | — | — | tên ca khung giả (xem bảng khung) |
| `vao.h0_ngon.khung.hat_giong` | (1,) | int32 | — | — | hạt RNG roll của khung_nguoi_gia |
| `vao.h0_ngon.khung.co_ngon` | (1,) | bool | — | — | khung có xương ngón tay / kết quả co_ngon |
| `vao.h0_ngon.khung.bo` | () | <U1 | — | — | tên VRM đã bỏ, ngăn bởi dấu phẩy (rỗng = không bỏ) |
| `vao.h0_ngon.diem_de.ten` | (3,) | <U8 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.h0_ngon.left.ban_chan_tu_mui.mui` | (120, 3) | float64 | m | gltf | điểm/vectơ thế giới |
| `vao.h0_ngon.left.ban_chan_tu_mui.py.mui` | (120, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h0_ngon.left.ban_chan_tu_mui.goc_ban` | (120,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `vao.h0_ngon.left.ban_chan_tu_mui.bam` | (120,) | float64 | 0..1 | — | độ bám ngón chân / mức nắm tay |
| `vao.h0_ngon.right.ban_chan_tu_mui.mui` | (120, 3) | float64 | m | gltf | điểm/vectơ thế giới |
| `vao.h0_ngon.right.ban_chan_tu_mui.py.mui` | (120, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h0_ngon.right.ban_chan_tu_mui.goc_ban` | (120,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `vao.h0_ngon.right.ban_chan_tu_mui.bam` | (120,) | float64 | 0..1 | — | độ bám ngón chân / mức nắm tay |
| `vao.h0_ngon.dat_chan.cd_truoc.xoay` | (40, 53, 4) | float64 | — | xương | ChuyenDong.xoay TRƯỚC khi gọi hàm (quat cục bộ x,y,z,w, không đổi trục) |
| `vao.h0_ngon.dat_chan.cd_truoc.tinh_tien` | (40, 53, 3) | float64 | m | gltf* | ChuyenDong.tinh_tien TRƯỚC khi gọi hàm (hệ cha; gốc: thế giới glTF) |
| `vao.h0_ngon.dat_chan.left.co_chan` | (40, 3) | float64 | m | gltf | điểm/vectơ thế giới |
| `vao.h0_ngon.dat_chan.left.D_ban` | (40, 3, 3) | float64 | — | gltf | ma trận xoay THẾ GIỚI 3×3 (độ lệch so với nghỉ) = C·D_py·Cᵀ |
| `vao.h0_ngon.dat_chan.left.huong_goi` | (3,) | float64 | — | gltf | hướng / vectơ |
| `vao.h0_ngon.dat_chan.left.py.co_chan` | (40, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h0_ngon.dat_chan.left.py.D_ban` | (40, 3, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h0_ngon.dat_chan.left.co_D_ngon` | (1,) | bool | — | — | True = có truyền D_ngon; False = D_ngon=None (ngón theo bàn chân) |
| `vao.h0_ngon.dat_chan.left.D_ngon` | (40, 3, 3) | float64 | — | gltf | ma trận xoay THẾ GIỚI 3×3 (độ lệch so với nghỉ) = C·D_py·Cᵀ |
| `vao.h0_ngon.dat_chan.left.py.D_ngon` | (40, 3, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h0_ngon.dat_chan.right.co_chan` | (40, 3) | float64 | m | gltf | điểm/vectơ thế giới |
| `vao.h0_ngon.dat_chan.right.D_ban` | (40, 3, 3) | float64 | — | gltf | ma trận xoay THẾ GIỚI 3×3 (độ lệch so với nghỉ) = C·D_py·Cᵀ |
| `vao.h0_ngon.dat_chan.right.huong_goi` | (3,) | float64 | — | gltf | hướng / vectơ |
| `vao.h0_ngon.dat_chan.right.py.co_chan` | (40, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h0_ngon.dat_chan.right.py.D_ban` | (40, 3, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h0_ngon.dat_chan.right.co_D_ngon` | (1,) | bool | — | — | True = có truyền D_ngon; False = D_ngon=None (ngón theo bàn chân) |
| `vao.h1_ngon.khung.ten` | (53,) | <U13 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.h1_ngon.khung.cha` | (53,) | int32 | — | — | chỉ số cha (−1 = gốc), cha đứng trước con |
| `vao.h1_ngon.khung.nghi` | (53, 4, 4) | float64 | m | gltf | ma trận xương→thế giới lúc nghỉ, M[i][j] hàng i cột j; cột 1 = hướng đầu→đuôi, cột 3 = đầu |
| `vao.h1_ngon.khung.dai` | (53,) | float64 | m | — | độ dài đầu→đuôi |
| `vao.h1_ngon.khung.dau` | (53, 3) | float64 | m | gltf | đầu xương lúc nghỉ |
| `vao.h1_ngon.khung.duoi` | (53, 3) | float64 | m | gltf | đuôi xương lúc nghỉ = đầu + cột1·dai |
| `vao.h1_ngon.khung.vrm_ten` | (52,) | <U23 | — | — | tên VRM (thứ tự dict Python) |
| `vao.h1_ngon.khung.vrm_xuong` | (52,) | int32 | — | — | chỉ số xương ứng vrm_ten |
| `vao.h1_ngon.khung.nghi_cuc_bo.t` | (53, 3) | float64 | m | gltf | tịnh tiến nghỉ so với cha (hệ cha; gốc: thế giới) |
| `vao.h1_ngon.khung.nghi_cuc_bo.r` | (53, 4) | float64 | — | gltf | quat nghỉ so với cha (x,y,z,w), w ≥ 0 |
| `vao.h1_ngon.khung.py.nghi` | (53, 4, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h1_ngon.khung.ten_ca` | () | <U7 | — | — | tên ca khung giả (xem bảng khung) |
| `vao.h1_ngon.khung.hat_giong` | (1,) | int32 | — | — | hạt RNG roll của khung_nguoi_gia |
| `vao.h1_ngon.khung.co_ngon` | (1,) | bool | — | — | khung có xương ngón tay / kết quả co_ngon |
| `vao.h1_ngon.khung.bo` | () | <U1 | — | — | tên VRM đã bỏ, ngăn bởi dấu phẩy (rỗng = không bỏ) |
| `vao.h1_ngon.diem_de.ten` | (3,) | <U8 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.h1_ngon.left.ban_chan_tu_mui.mui` | (120, 3) | float64 | m | gltf | điểm/vectơ thế giới |
| `vao.h1_ngon.left.ban_chan_tu_mui.py.mui` | (120, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h1_ngon.left.ban_chan_tu_mui.goc_ban` | (120,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `vao.h1_ngon.left.ban_chan_tu_mui.bam` | (120,) | float64 | 0..1 | — | độ bám ngón chân / mức nắm tay |
| `vao.h1_ngon.right.ban_chan_tu_mui.mui` | (120, 3) | float64 | m | gltf | điểm/vectơ thế giới |
| `vao.h1_ngon.right.ban_chan_tu_mui.py.mui` | (120, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h1_ngon.right.ban_chan_tu_mui.goc_ban` | (120,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `vao.h1_ngon.right.ban_chan_tu_mui.bam` | (120,) | float64 | 0..1 | — | độ bám ngón chân / mức nắm tay |
| `vao.h1_ngon.dat_chan.cd_truoc.xoay` | (40, 53, 4) | float64 | — | xương | ChuyenDong.xoay TRƯỚC khi gọi hàm (quat cục bộ x,y,z,w, không đổi trục) |
| `vao.h1_ngon.dat_chan.cd_truoc.tinh_tien` | (40, 53, 3) | float64 | m | gltf* | ChuyenDong.tinh_tien TRƯỚC khi gọi hàm (hệ cha; gốc: thế giới glTF) |
| `vao.h1_ngon.dat_chan.left.co_chan` | (40, 3) | float64 | m | gltf | điểm/vectơ thế giới |
| `vao.h1_ngon.dat_chan.left.D_ban` | (40, 3, 3) | float64 | — | gltf | ma trận xoay THẾ GIỚI 3×3 (độ lệch so với nghỉ) = C·D_py·Cᵀ |
| `vao.h1_ngon.dat_chan.left.huong_goi` | (3,) | float64 | — | gltf | hướng / vectơ |
| `vao.h1_ngon.dat_chan.left.py.co_chan` | (40, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h1_ngon.dat_chan.left.py.D_ban` | (40, 3, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h1_ngon.dat_chan.left.co_D_ngon` | (1,) | bool | — | — | True = có truyền D_ngon; False = D_ngon=None (ngón theo bàn chân) |
| `vao.h1_ngon.dat_chan.left.D_ngon` | (40, 3, 3) | float64 | — | gltf | ma trận xoay THẾ GIỚI 3×3 (độ lệch so với nghỉ) = C·D_py·Cᵀ |
| `vao.h1_ngon.dat_chan.left.py.D_ngon` | (40, 3, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h1_ngon.dat_chan.right.co_chan` | (40, 3) | float64 | m | gltf | điểm/vectơ thế giới |
| `vao.h1_ngon.dat_chan.right.D_ban` | (40, 3, 3) | float64 | — | gltf | ma trận xoay THẾ GIỚI 3×3 (độ lệch so với nghỉ) = C·D_py·Cᵀ |
| `vao.h1_ngon.dat_chan.right.huong_goi` | (3,) | float64 | — | gltf | hướng / vectơ |
| `vao.h1_ngon.dat_chan.right.py.co_chan` | (40, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h1_ngon.dat_chan.right.py.D_ban` | (40, 3, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h1_ngon.dat_chan.right.co_D_ngon` | (1,) | bool | — | — | True = có truyền D_ngon; False = D_ngon=None (ngón theo bàn chân) |
| `vao.h0_thieu.khung.ten` | (19,) | <U10 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.h0_thieu.khung.cha` | (19,) | int32 | — | — | chỉ số cha (−1 = gốc), cha đứng trước con |
| `vao.h0_thieu.khung.nghi` | (19, 4, 4) | float64 | m | gltf | ma trận xương→thế giới lúc nghỉ, M[i][j] hàng i cột j; cột 1 = hướng đầu→đuôi, cột 3 = đầu |
| `vao.h0_thieu.khung.dai` | (19,) | float64 | m | — | độ dài đầu→đuôi |
| `vao.h0_thieu.khung.dau` | (19, 3) | float64 | m | gltf | đầu xương lúc nghỉ |
| `vao.h0_thieu.khung.duoi` | (19, 3) | float64 | m | gltf | đuôi xương lúc nghỉ = đầu + cột1·dai |
| `vao.h0_thieu.khung.vrm_ten` | (18,) | <U13 | — | — | tên VRM (thứ tự dict Python) |
| `vao.h0_thieu.khung.vrm_xuong` | (18,) | int32 | — | — | chỉ số xương ứng vrm_ten |
| `vao.h0_thieu.khung.nghi_cuc_bo.t` | (19, 3) | float64 | m | gltf | tịnh tiến nghỉ so với cha (hệ cha; gốc: thế giới) |
| `vao.h0_thieu.khung.nghi_cuc_bo.r` | (19, 4) | float64 | — | gltf | quat nghỉ so với cha (x,y,z,w), w ≥ 0 |
| `vao.h0_thieu.khung.py.nghi` | (19, 4, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h0_thieu.khung.ten_ca` | () | <U8 | — | — | tên ca khung giả (xem bảng khung) |
| `vao.h0_thieu.khung.hat_giong` | (1,) | int32 | — | — | hạt RNG roll của khung_nguoi_gia |
| `vao.h0_thieu.khung.co_ngon` | (1,) | bool | — | — | khung có xương ngón tay / kết quả co_ngon |
| `vao.h0_thieu.khung.bo` | () | <U45 | — | — | tên VRM đã bỏ, ngăn bởi dấu phẩy (rỗng = không bỏ) |
| `vao.h0_thieu.diem_de.ten` | (3,) | <U8 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.h0_thieu.left.ban_chan_tu_mui.mui` | (120, 3) | float64 | m | gltf | điểm/vectơ thế giới |
| `vao.h0_thieu.left.ban_chan_tu_mui.py.mui` | (120, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h0_thieu.left.ban_chan_tu_mui.goc_ban` | (120,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `vao.h0_thieu.left.ban_chan_tu_mui.bam` | (120,) | float64 | 0..1 | — | độ bám ngón chân / mức nắm tay |
| `vao.h0_thieu.right.ban_chan_tu_mui.mui` | (120, 3) | float64 | m | gltf | điểm/vectơ thế giới |
| `vao.h0_thieu.right.ban_chan_tu_mui.py.mui` | (120, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h0_thieu.right.ban_chan_tu_mui.goc_ban` | (120,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `vao.h0_thieu.right.ban_chan_tu_mui.bam` | (120,) | float64 | 0..1 | — | độ bám ngón chân / mức nắm tay |
| `vao.h0_thieu.dat_chan.cd_truoc.xoay` | (40, 19, 4) | float64 | — | xương | ChuyenDong.xoay TRƯỚC khi gọi hàm (quat cục bộ x,y,z,w, không đổi trục) |
| `vao.h0_thieu.dat_chan.cd_truoc.tinh_tien` | (40, 19, 3) | float64 | m | gltf* | ChuyenDong.tinh_tien TRƯỚC khi gọi hàm (hệ cha; gốc: thế giới glTF) |
| `vao.h0_thieu.dat_chan.left.co_chan` | (40, 3) | float64 | m | gltf | điểm/vectơ thế giới |
| `vao.h0_thieu.dat_chan.left.D_ban` | (40, 3, 3) | float64 | — | gltf | ma trận xoay THẾ GIỚI 3×3 (độ lệch so với nghỉ) = C·D_py·Cᵀ |
| `vao.h0_thieu.dat_chan.left.huong_goi` | (3,) | float64 | — | gltf | hướng / vectơ |
| `vao.h0_thieu.dat_chan.left.py.co_chan` | (40, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h0_thieu.dat_chan.left.py.D_ban` | (40, 3, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h0_thieu.dat_chan.left.co_D_ngon` | (1,) | bool | — | — | True = có truyền D_ngon; False = D_ngon=None (ngón theo bàn chân) |
| `vao.h0_thieu.dat_chan.left.D_ngon` | (40, 3, 3) | float64 | — | gltf | ma trận xoay THẾ GIỚI 3×3 (độ lệch so với nghỉ) = C·D_py·Cᵀ |
| `vao.h0_thieu.dat_chan.left.py.D_ngon` | (40, 3, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h0_thieu.dat_chan.right.co_chan` | (40, 3) | float64 | m | gltf | điểm/vectơ thế giới |
| `vao.h0_thieu.dat_chan.right.D_ban` | (40, 3, 3) | float64 | — | gltf | ma trận xoay THẾ GIỚI 3×3 (độ lệch so với nghỉ) = C·D_py·Cᵀ |
| `vao.h0_thieu.dat_chan.right.huong_goi` | (3,) | float64 | — | gltf | hướng / vectơ |
| `vao.h0_thieu.dat_chan.right.py.co_chan` | (40, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h0_thieu.dat_chan.right.py.D_ban` | (40, 3, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h0_thieu.dat_chan.right.co_D_ngon` | (1,) | bool | — | — | True = có truyền D_ngon; False = D_ngon=None (ngón theo bàn chân) |
| `ra.h0_ngon.left.mui_nghi` | (3,) | float64 | m | gltf | điểm/vectơ thế giới |
| `ra.h0_ngon.left.diem_de.co` | (3,) | bool | — | — | điểm tì có mặt [got, de, dau_ngon] |
| `ra.h0_ngon.left.diem_de.xuong` | (3,) | int32 | — | — | chỉ số xương (mang điểm tì / được gọi hàm) |
| `ra.h0_ngon.left.diem_de.diem` | (3, 3) | float64 | m | gltf | điểm/vectơ thế giới |
| `ra.h0_ngon.right.mui_nghi` | (3,) | float64 | m | gltf | điểm/vectơ thế giới |
| `ra.h0_ngon.right.diem_de.co` | (3,) | bool | — | — | điểm tì có mặt [got, de, dau_ngon] |
| `ra.h0_ngon.right.diem_de.xuong` | (3,) | int32 | — | — | chỉ số xương (mang điểm tì / được gọi hàm) |
| `ra.h0_ngon.right.diem_de.diem` | (3, 3) | float64 | m | gltf | điểm/vectơ thế giới |
| `ra.h0_ngon.left.ban_chan_tu_mui.co_chan` | (120, 3) | float64 | m | gltf | điểm/vectơ thế giới |
| `ra.h0_ngon.left.ban_chan_tu_mui.D_ban` | (120, 3, 3) | float64 | — | gltf | ma trận xoay THẾ GIỚI 3×3 (độ lệch so với nghỉ) = C·D_py·Cᵀ |
| `ra.h0_ngon.left.ban_chan_tu_mui.D_ngon` | (120, 3, 3) | float64 | — | gltf | ma trận xoay THẾ GIỚI 3×3 (độ lệch so với nghỉ) = C·D_py·Cᵀ |
| `ra.h0_ngon.left.ban_chan_tu_mui.py.co_chan` | (120, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.h0_ngon.left.ban_chan_tu_mui.py.D_ban` | (120, 3, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.h0_ngon.left.ban_chan_tu_mui.py.D_ngon` | (120, 3, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.h0_ngon.right.ban_chan_tu_mui.co_chan` | (120, 3) | float64 | m | gltf | điểm/vectơ thế giới |
| `ra.h0_ngon.right.ban_chan_tu_mui.D_ban` | (120, 3, 3) | float64 | — | gltf | ma trận xoay THẾ GIỚI 3×3 (độ lệch so với nghỉ) = C·D_py·Cᵀ |
| `ra.h0_ngon.right.ban_chan_tu_mui.D_ngon` | (120, 3, 3) | float64 | — | gltf | ma trận xoay THẾ GIỚI 3×3 (độ lệch so với nghỉ) = C·D_py·Cᵀ |
| `ra.h0_ngon.right.ban_chan_tu_mui.py.co_chan` | (120, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.h0_ngon.right.ban_chan_tu_mui.py.D_ban` | (120, 3, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.h0_ngon.right.ban_chan_tu_mui.py.D_ngon` | (120, 3, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.h0_ngon.dat_chan.xoay` | (40, 53, 4) | float64 | — | xương | ChuyenDong.xoay SAU khi gọi (quat cục bộ (x,y,z,w), q nhân SAU xoay nghỉ, KHÔNG đổi trục) |
| `ra.h0_ngon.dat_chan.tinh_tien` | (40, 53, 3) | float64 | m | gltf* | ChuyenDong.tinh_tien (hệ cha; xương gốc: hệ thế giới glTF) |
| `ra.h0_ngon.dat_chan.the_gioi.dau` | (40, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đầu xương từng khung (F,B,3) |
| `ra.h0_ngon.dat_chan.the_gioi.duoi` | (40, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đuôi xương từng khung = đầu + cột1(xoay)·dai |
| `ra.h0_ngon.dat_chan.the_gioi.xoay` | (40, 53, 3, 3) | float64 | — | gltf | ma trận xoay xương→thế giới 3×3 từng khung (cột = 3 trục xương; = C·R_py) |
| `ra.h1_ngon.left.mui_nghi` | (3,) | float64 | m | gltf | điểm/vectơ thế giới |
| `ra.h1_ngon.left.diem_de.co` | (3,) | bool | — | — | điểm tì có mặt [got, de, dau_ngon] |
| `ra.h1_ngon.left.diem_de.xuong` | (3,) | int32 | — | — | chỉ số xương (mang điểm tì / được gọi hàm) |
| `ra.h1_ngon.left.diem_de.diem` | (3, 3) | float64 | m | gltf | điểm/vectơ thế giới |
| `ra.h1_ngon.right.mui_nghi` | (3,) | float64 | m | gltf | điểm/vectơ thế giới |
| `ra.h1_ngon.right.diem_de.co` | (3,) | bool | — | — | điểm tì có mặt [got, de, dau_ngon] |
| `ra.h1_ngon.right.diem_de.xuong` | (3,) | int32 | — | — | chỉ số xương (mang điểm tì / được gọi hàm) |
| `ra.h1_ngon.right.diem_de.diem` | (3, 3) | float64 | m | gltf | điểm/vectơ thế giới |
| `ra.h1_ngon.left.ban_chan_tu_mui.co_chan` | (120, 3) | float64 | m | gltf | điểm/vectơ thế giới |
| `ra.h1_ngon.left.ban_chan_tu_mui.D_ban` | (120, 3, 3) | float64 | — | gltf | ma trận xoay THẾ GIỚI 3×3 (độ lệch so với nghỉ) = C·D_py·Cᵀ |
| `ra.h1_ngon.left.ban_chan_tu_mui.D_ngon` | (120, 3, 3) | float64 | — | gltf | ma trận xoay THẾ GIỚI 3×3 (độ lệch so với nghỉ) = C·D_py·Cᵀ |
| `ra.h1_ngon.left.ban_chan_tu_mui.py.co_chan` | (120, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.h1_ngon.left.ban_chan_tu_mui.py.D_ban` | (120, 3, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.h1_ngon.left.ban_chan_tu_mui.py.D_ngon` | (120, 3, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.h1_ngon.right.ban_chan_tu_mui.co_chan` | (120, 3) | float64 | m | gltf | điểm/vectơ thế giới |
| `ra.h1_ngon.right.ban_chan_tu_mui.D_ban` | (120, 3, 3) | float64 | — | gltf | ma trận xoay THẾ GIỚI 3×3 (độ lệch so với nghỉ) = C·D_py·Cᵀ |
| `ra.h1_ngon.right.ban_chan_tu_mui.D_ngon` | (120, 3, 3) | float64 | — | gltf | ma trận xoay THẾ GIỚI 3×3 (độ lệch so với nghỉ) = C·D_py·Cᵀ |
| `ra.h1_ngon.right.ban_chan_tu_mui.py.co_chan` | (120, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.h1_ngon.right.ban_chan_tu_mui.py.D_ban` | (120, 3, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.h1_ngon.right.ban_chan_tu_mui.py.D_ngon` | (120, 3, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.h1_ngon.dat_chan.xoay` | (40, 53, 4) | float64 | — | xương | ChuyenDong.xoay SAU khi gọi (quat cục bộ (x,y,z,w), q nhân SAU xoay nghỉ, KHÔNG đổi trục) |
| `ra.h1_ngon.dat_chan.tinh_tien` | (40, 53, 3) | float64 | m | gltf* | ChuyenDong.tinh_tien (hệ cha; xương gốc: hệ thế giới glTF) |
| `ra.h1_ngon.dat_chan.the_gioi.dau` | (40, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đầu xương từng khung (F,B,3) |
| `ra.h1_ngon.dat_chan.the_gioi.duoi` | (40, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đuôi xương từng khung = đầu + cột1(xoay)·dai |
| `ra.h1_ngon.dat_chan.the_gioi.xoay` | (40, 53, 3, 3) | float64 | — | gltf | ma trận xoay xương→thế giới 3×3 từng khung (cột = 3 trục xương; = C·R_py) |
| `ra.h0_thieu.left.mui_nghi` | (3,) | float64 | m | gltf | điểm/vectơ thế giới |
| `ra.h0_thieu.left.diem_de.co` | (3,) | bool | — | — | điểm tì có mặt [got, de, dau_ngon] |
| `ra.h0_thieu.left.diem_de.xuong` | (3,) | int32 | — | — | chỉ số xương (mang điểm tì / được gọi hàm) |
| `ra.h0_thieu.left.diem_de.diem` | (3, 3) | float64 | m | gltf | điểm/vectơ thế giới |
| `ra.h0_thieu.right.mui_nghi` | (3,) | float64 | m | gltf | điểm/vectơ thế giới |
| `ra.h0_thieu.right.diem_de.co` | (3,) | bool | — | — | điểm tì có mặt [got, de, dau_ngon] |
| `ra.h0_thieu.right.diem_de.xuong` | (3,) | int32 | — | — | chỉ số xương (mang điểm tì / được gọi hàm) |
| `ra.h0_thieu.right.diem_de.diem` | (3, 3) | float64 | m | gltf | điểm/vectơ thế giới |
| `ra.h0_thieu.left.ban_chan_tu_mui.co_chan` | (120, 3) | float64 | m | gltf | điểm/vectơ thế giới |
| `ra.h0_thieu.left.ban_chan_tu_mui.D_ban` | (120, 3, 3) | float64 | — | gltf | ma trận xoay THẾ GIỚI 3×3 (độ lệch so với nghỉ) = C·D_py·Cᵀ |
| `ra.h0_thieu.left.ban_chan_tu_mui.D_ngon` | (120, 3, 3) | float64 | — | gltf | ma trận xoay THẾ GIỚI 3×3 (độ lệch so với nghỉ) = C·D_py·Cᵀ |
| `ra.h0_thieu.left.ban_chan_tu_mui.py.co_chan` | (120, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.h0_thieu.left.ban_chan_tu_mui.py.D_ban` | (120, 3, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.h0_thieu.left.ban_chan_tu_mui.py.D_ngon` | (120, 3, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.h0_thieu.right.ban_chan_tu_mui.co_chan` | (120, 3) | float64 | m | gltf | điểm/vectơ thế giới |
| `ra.h0_thieu.right.ban_chan_tu_mui.D_ban` | (120, 3, 3) | float64 | — | gltf | ma trận xoay THẾ GIỚI 3×3 (độ lệch so với nghỉ) = C·D_py·Cᵀ |
| `ra.h0_thieu.right.ban_chan_tu_mui.D_ngon` | (120, 3, 3) | float64 | — | gltf | ma trận xoay THẾ GIỚI 3×3 (độ lệch so với nghỉ) = C·D_py·Cᵀ |
| `ra.h0_thieu.right.ban_chan_tu_mui.py.co_chan` | (120, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.h0_thieu.right.ban_chan_tu_mui.py.D_ban` | (120, 3, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.h0_thieu.right.ban_chan_tu_mui.py.D_ngon` | (120, 3, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.h0_thieu.dat_chan.xoay` | (40, 19, 4) | float64 | — | xương | ChuyenDong.xoay SAU khi gọi (quat cục bộ (x,y,z,w), q nhân SAU xoay nghỉ, KHÔNG đổi trục) |
| `ra.h0_thieu.dat_chan.tinh_tien` | (40, 19, 3) | float64 | m | gltf* | ChuyenDong.tinh_tien (hệ cha; xương gốc: hệ thế giới glTF) |
| `ra.h0_thieu.dat_chan.the_gioi.dau` | (40, 19, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đầu xương từng khung (F,B,3) |
| `ra.h0_thieu.dat_chan.the_gioi.duoi` | (40, 19, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đuôi xương từng khung = đầu + cột1(xoay)·dai |
| `ra.h0_thieu.dat_chan.the_gioi.xoay` | (40, 19, 3, 3) | float64 | — | gltf | ma trận xoay xương→thế giới 3×3 từng khung (cột = 3 trục xương; = C·R_py) |
| `ra.SAN` | (1,) | float64 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.TI_LE_GOT` | (1,) | float64 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.TI_LE_NGON` | (1,) | float64 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |

## di_bo_h0_thieu_chot_sau.npz  (0.154 MB, `_truc`=gltf, **TẠM — sẽ sinh lại khi _dong_khop/_dong_thu chốt**)
bo_xuong.dong_tac.di_bo(khung_nguoi_gia(**{'hat_giong': 0, 'co_ngon': False, 'bo': ('leftToes', 'rightToes', 'leftShoulder', 'rightShoulder')}), **{'tai_cho': False}); xoay cục bộ (x,y,z,w) không đổi trục; vị trí/hướng thế giới đã đổi glTF; so sánh Rust theo THẾ GIỚI

| khoá | shape | dtype | đơn vị | hệ | nghĩa |
|---|---|---|---|---|---|
| `vao.khung.ten` | (19,) | <U10 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.khung.cha` | (19,) | int32 | — | — | chỉ số cha (−1 = gốc), cha đứng trước con |
| `vao.khung.nghi` | (19, 4, 4) | float64 | m | gltf | ma trận xương→thế giới lúc nghỉ, M[i][j] hàng i cột j; cột 1 = hướng đầu→đuôi, cột 3 = đầu |
| `vao.khung.dai` | (19,) | float64 | m | — | độ dài đầu→đuôi |
| `vao.khung.dau` | (19, 3) | float64 | m | gltf | đầu xương lúc nghỉ |
| `vao.khung.duoi` | (19, 3) | float64 | m | gltf | đuôi xương lúc nghỉ = đầu + cột1·dai |
| `vao.khung.vrm_ten` | (18,) | <U13 | — | — | tên VRM (thứ tự dict Python) |
| `vao.khung.vrm_xuong` | (18,) | int32 | — | — | chỉ số xương ứng vrm_ten |
| `vao.khung.nghi_cuc_bo.t` | (19, 3) | float64 | m | gltf | tịnh tiến nghỉ so với cha (hệ cha; gốc: thế giới) |
| `vao.khung.nghi_cuc_bo.r` | (19, 4) | float64 | — | gltf | quat nghỉ so với cha (x,y,z,w), w ≥ 0 |
| `vao.khung.py.nghi` | (19, 4, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.khung.ten_ca` | () | <U8 | — | — | tên ca khung giả (xem bảng khung) |
| `vao.khung.hat_giong` | (1,) | int32 | — | — | hạt RNG roll của khung_nguoi_gia |
| `vao.khung.co_ngon` | (1,) | bool | — | — | khung có xương ngón tay / kết quả co_ngon |
| `vao.khung.bo` | () | <U45 | — | — | tên VRM đã bỏ, ngăn bởi dấu phẩy (rỗng = không bỏ) |
| `vao.dong_tac` | () | <U5 | — | — | tên hàm động tác / tham số gọi (JSON) |
| `vao.tham_so_json` | () | <U18 | — | — | tên hàm động tác / tham số gọi (JSON) |
| `vao.fps` | (1,) | float64 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.cd.xoay` | (32, 19, 4) | float64 | — | xương | ChuyenDong.xoay SAU khi gọi (quat cục bộ (x,y,z,w), q nhân SAU xoay nghỉ, KHÔNG đổi trục) |
| `ra.cd.tinh_tien` | (32, 19, 3) | float64 | m | gltf* | ChuyenDong.tinh_tien (hệ cha; xương gốc: hệ thế giới glTF) |
| `ra.cd.the_gioi.dau` | (32, 19, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đầu xương từng khung (F,B,3) |
| `ra.cd.the_gioi.duoi` | (32, 19, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đuôi xương từng khung = đầu + cột1(xoay)·dai |
| `ra.cd.the_gioi.xoay` | (32, 19, 3, 3) | float64 | — | gltf | ma trận xoay xương→thế giới 3×3 từng khung (cột = 3 trục xương; = C·R_py) |
| `ra.so_khung` | (1,) | int32 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.fps` | (1,) | float64 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.lap` | (1,) | bool | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.ten` | () | <U5 | — | — | cd.ten (tên clip) |
| `ra.meta_json` | () | <U315 | — | — | toàn bộ cd.meta dạng JSON (nguyên văn Python) |
| `ra.meta.dong_tac` | () | <U5 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.toc_do` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.sai_buoc` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.tai_cho` | (1,) | bool | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.ha_hong` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.ti_le_cham` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.ti_le_phang` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.ti_le_dap_got` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.quang_duong_chu_ky` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.pha` | () | <U106 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |

## di_bo_h1_ngon_chot_sau.npz  (0.364 MB, `_truc`=gltf, **TẠM — sẽ sinh lại khi _dong_khop/_dong_thu chốt**)
bo_xuong.dong_tac.di_bo(khung_nguoi_gia(**{'hat_giong': 1, 'co_ngon': True, 'bo': ()}), **{'tai_cho': False}); xoay cục bộ (x,y,z,w) không đổi trục; vị trí/hướng thế giới đã đổi glTF; so sánh Rust theo THẾ GIỚI

| khoá | shape | dtype | đơn vị | hệ | nghĩa |
|---|---|---|---|---|---|
| `vao.khung.ten` | (53,) | <U13 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.khung.cha` | (53,) | int32 | — | — | chỉ số cha (−1 = gốc), cha đứng trước con |
| `vao.khung.nghi` | (53, 4, 4) | float64 | m | gltf | ma trận xương→thế giới lúc nghỉ, M[i][j] hàng i cột j; cột 1 = hướng đầu→đuôi, cột 3 = đầu |
| `vao.khung.dai` | (53,) | float64 | m | — | độ dài đầu→đuôi |
| `vao.khung.dau` | (53, 3) | float64 | m | gltf | đầu xương lúc nghỉ |
| `vao.khung.duoi` | (53, 3) | float64 | m | gltf | đuôi xương lúc nghỉ = đầu + cột1·dai |
| `vao.khung.vrm_ten` | (52,) | <U23 | — | — | tên VRM (thứ tự dict Python) |
| `vao.khung.vrm_xuong` | (52,) | int32 | — | — | chỉ số xương ứng vrm_ten |
| `vao.khung.nghi_cuc_bo.t` | (53, 3) | float64 | m | gltf | tịnh tiến nghỉ so với cha (hệ cha; gốc: thế giới) |
| `vao.khung.nghi_cuc_bo.r` | (53, 4) | float64 | — | gltf | quat nghỉ so với cha (x,y,z,w), w ≥ 0 |
| `vao.khung.py.nghi` | (53, 4, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.khung.ten_ca` | () | <U7 | — | — | tên ca khung giả (xem bảng khung) |
| `vao.khung.hat_giong` | (1,) | int32 | — | — | hạt RNG roll của khung_nguoi_gia |
| `vao.khung.co_ngon` | (1,) | bool | — | — | khung có xương ngón tay / kết quả co_ngon |
| `vao.khung.bo` | () | <U1 | — | — | tên VRM đã bỏ, ngăn bởi dấu phẩy (rỗng = không bỏ) |
| `vao.dong_tac` | () | <U5 | — | — | tên hàm động tác / tham số gọi (JSON) |
| `vao.tham_so_json` | () | <U18 | — | — | tên hàm động tác / tham số gọi (JSON) |
| `vao.fps` | (1,) | float64 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.cd.xoay` | (32, 53, 4) | float64 | — | xương | ChuyenDong.xoay SAU khi gọi (quat cục bộ (x,y,z,w), q nhân SAU xoay nghỉ, KHÔNG đổi trục) |
| `ra.cd.tinh_tien` | (32, 53, 3) | float64 | m | gltf* | ChuyenDong.tinh_tien (hệ cha; xương gốc: hệ thế giới glTF) |
| `ra.cd.the_gioi.dau` | (32, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đầu xương từng khung (F,B,3) |
| `ra.cd.the_gioi.duoi` | (32, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đuôi xương từng khung = đầu + cột1(xoay)·dai |
| `ra.cd.the_gioi.xoay` | (32, 53, 3, 3) | float64 | — | gltf | ma trận xoay xương→thế giới 3×3 từng khung (cột = 3 trục xương; = C·R_py) |
| `ra.so_khung` | (1,) | int32 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.fps` | (1,) | float64 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.lap` | (1,) | bool | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.ten` | () | <U5 | — | — | cd.ten (tên clip) |
| `ra.meta_json` | () | <U316 | — | — | toàn bộ cd.meta dạng JSON (nguyên văn Python) |
| `ra.meta.dong_tac` | () | <U5 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.toc_do` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.sai_buoc` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.tai_cho` | (1,) | bool | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.ha_hong` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.ti_le_cham` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.ti_le_phang` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.ti_le_dap_got` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.quang_duong_chu_ky` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.pha` | () | <U106 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |

## di_bo_p1_tai_cho_chot_sau.npz  (0.364 MB, `_truc`=gltf, **TẠM — sẽ sinh lại khi _dong_khop/_dong_thu chốt**)
bo_xuong.dong_tac.di_bo(khung_nguoi_gia(**{'hat_giong': 0, 'co_ngon': True, 'bo': ()}), **{'toc_do': 1.2, 'sai_buoc': 0.65, 'tai_cho': True}); xoay cục bộ (x,y,z,w) không đổi trục; vị trí/hướng thế giới đã đổi glTF; so sánh Rust theo THẾ GIỚI

| khoá | shape | dtype | đơn vị | hệ | nghĩa |
|---|---|---|---|---|---|
| `vao.khung.ten` | (53,) | <U13 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.khung.cha` | (53,) | int32 | — | — | chỉ số cha (−1 = gốc), cha đứng trước con |
| `vao.khung.nghi` | (53, 4, 4) | float64 | m | gltf | ma trận xương→thế giới lúc nghỉ, M[i][j] hàng i cột j; cột 1 = hướng đầu→đuôi, cột 3 = đầu |
| `vao.khung.dai` | (53,) | float64 | m | — | độ dài đầu→đuôi |
| `vao.khung.dau` | (53, 3) | float64 | m | gltf | đầu xương lúc nghỉ |
| `vao.khung.duoi` | (53, 3) | float64 | m | gltf | đuôi xương lúc nghỉ = đầu + cột1·dai |
| `vao.khung.vrm_ten` | (52,) | <U23 | — | — | tên VRM (thứ tự dict Python) |
| `vao.khung.vrm_xuong` | (52,) | int32 | — | — | chỉ số xương ứng vrm_ten |
| `vao.khung.nghi_cuc_bo.t` | (53, 3) | float64 | m | gltf | tịnh tiến nghỉ so với cha (hệ cha; gốc: thế giới) |
| `vao.khung.nghi_cuc_bo.r` | (53, 4) | float64 | — | gltf | quat nghỉ so với cha (x,y,z,w), w ≥ 0 |
| `vao.khung.py.nghi` | (53, 4, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.khung.ten_ca` | () | <U7 | — | — | tên ca khung giả (xem bảng khung) |
| `vao.khung.hat_giong` | (1,) | int32 | — | — | hạt RNG roll của khung_nguoi_gia |
| `vao.khung.co_ngon` | (1,) | bool | — | — | khung có xương ngón tay / kết quả co_ngon |
| `vao.khung.bo` | () | <U1 | — | — | tên VRM đã bỏ, ngăn bởi dấu phẩy (rỗng = không bỏ) |
| `vao.dong_tac` | () | <U5 | — | — | tên hàm động tác / tham số gọi (JSON) |
| `vao.tham_so_json` | () | <U50 | — | — | tên hàm động tác / tham số gọi (JSON) |
| `vao.fps` | (1,) | float64 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.cd.xoay` | (32, 53, 4) | float64 | — | xương | ChuyenDong.xoay SAU khi gọi (quat cục bộ (x,y,z,w), q nhân SAU xoay nghỉ, KHÔNG đổi trục) |
| `ra.cd.tinh_tien` | (32, 53, 3) | float64 | m | gltf* | ChuyenDong.tinh_tien (hệ cha; xương gốc: hệ thế giới glTF) |
| `ra.cd.the_gioi.dau` | (32, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đầu xương từng khung (F,B,3) |
| `ra.cd.the_gioi.duoi` | (32, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đuôi xương từng khung = đầu + cột1(xoay)·dai |
| `ra.cd.the_gioi.xoay` | (32, 53, 3, 3) | float64 | — | gltf | ma trận xoay xương→thế giới 3×3 từng khung (cột = 3 trục xương; = C·R_py) |
| `ra.so_khung` | (1,) | int32 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.fps` | (1,) | float64 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.lap` | (1,) | bool | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.ten` | () | <U5 | — | — | cd.ten (tên clip) |
| `ra.meta_json` | () | <U314 | — | — | toàn bộ cd.meta dạng JSON (nguyên văn Python) |
| `ra.meta.dong_tac` | () | <U5 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.toc_do` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.sai_buoc` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.tai_cho` | (1,) | bool | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.ha_hong` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.ti_le_cham` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.ti_le_phang` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.ti_le_dap_got` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.quang_duong_chu_ky` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.pha` | () | <U106 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |

## di_bo_p1_tien_chot_sau.npz  (0.364 MB, `_truc`=gltf, **TẠM — sẽ sinh lại khi _dong_khop/_dong_thu chốt**)
bo_xuong.dong_tac.di_bo(khung_nguoi_gia(**{'hat_giong': 0, 'co_ngon': True, 'bo': ()}), **{'toc_do': 1.2, 'sai_buoc': 0.65, 'tai_cho': False}); xoay cục bộ (x,y,z,w) không đổi trục; vị trí/hướng thế giới đã đổi glTF; so sánh Rust theo THẾ GIỚI

| khoá | shape | dtype | đơn vị | hệ | nghĩa |
|---|---|---|---|---|---|
| `vao.khung.ten` | (53,) | <U13 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.khung.cha` | (53,) | int32 | — | — | chỉ số cha (−1 = gốc), cha đứng trước con |
| `vao.khung.nghi` | (53, 4, 4) | float64 | m | gltf | ma trận xương→thế giới lúc nghỉ, M[i][j] hàng i cột j; cột 1 = hướng đầu→đuôi, cột 3 = đầu |
| `vao.khung.dai` | (53,) | float64 | m | — | độ dài đầu→đuôi |
| `vao.khung.dau` | (53, 3) | float64 | m | gltf | đầu xương lúc nghỉ |
| `vao.khung.duoi` | (53, 3) | float64 | m | gltf | đuôi xương lúc nghỉ = đầu + cột1·dai |
| `vao.khung.vrm_ten` | (52,) | <U23 | — | — | tên VRM (thứ tự dict Python) |
| `vao.khung.vrm_xuong` | (52,) | int32 | — | — | chỉ số xương ứng vrm_ten |
| `vao.khung.nghi_cuc_bo.t` | (53, 3) | float64 | m | gltf | tịnh tiến nghỉ so với cha (hệ cha; gốc: thế giới) |
| `vao.khung.nghi_cuc_bo.r` | (53, 4) | float64 | — | gltf | quat nghỉ so với cha (x,y,z,w), w ≥ 0 |
| `vao.khung.py.nghi` | (53, 4, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.khung.ten_ca` | () | <U7 | — | — | tên ca khung giả (xem bảng khung) |
| `vao.khung.hat_giong` | (1,) | int32 | — | — | hạt RNG roll của khung_nguoi_gia |
| `vao.khung.co_ngon` | (1,) | bool | — | — | khung có xương ngón tay / kết quả co_ngon |
| `vao.khung.bo` | () | <U1 | — | — | tên VRM đã bỏ, ngăn bởi dấu phẩy (rỗng = không bỏ) |
| `vao.dong_tac` | () | <U5 | — | — | tên hàm động tác / tham số gọi (JSON) |
| `vao.tham_so_json` | () | <U51 | — | — | tên hàm động tác / tham số gọi (JSON) |
| `vao.fps` | (1,) | float64 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.cd.xoay` | (32, 53, 4) | float64 | — | xương | ChuyenDong.xoay SAU khi gọi (quat cục bộ (x,y,z,w), q nhân SAU xoay nghỉ, KHÔNG đổi trục) |
| `ra.cd.tinh_tien` | (32, 53, 3) | float64 | m | gltf* | ChuyenDong.tinh_tien (hệ cha; xương gốc: hệ thế giới glTF) |
| `ra.cd.the_gioi.dau` | (32, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đầu xương từng khung (F,B,3) |
| `ra.cd.the_gioi.duoi` | (32, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đuôi xương từng khung = đầu + cột1(xoay)·dai |
| `ra.cd.the_gioi.xoay` | (32, 53, 3, 3) | float64 | — | gltf | ma trận xoay xương→thế giới 3×3 từng khung (cột = 3 trục xương; = C·R_py) |
| `ra.so_khung` | (1,) | int32 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.fps` | (1,) | float64 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.lap` | (1,) | bool | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.ten` | () | <U5 | — | — | cd.ten (tên clip) |
| `ra.meta_json` | () | <U315 | — | — | toàn bộ cd.meta dạng JSON (nguyên văn Python) |
| `ra.meta.dong_tac` | () | <U5 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.toc_do` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.sai_buoc` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.tai_cho` | (1,) | bool | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.ha_hong` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.ti_le_cham` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.ti_le_phang` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.ti_le_dap_got` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.quang_duong_chu_ky` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.pha` | () | <U106 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |

## di_bo_p2_tai_cho_chot_sau.npz  (0.402 MB, `_truc`=gltf, **TẠM — sẽ sinh lại khi _dong_khop/_dong_thu chốt**)
bo_xuong.dong_tac.di_bo(khung_nguoi_gia(**{'hat_giong': 0, 'co_ngon': True, 'bo': ()}), **{'toc_do': 0.9, 'sai_buoc': 0.55, 'fps': 30, 'tai_cho': True}); xoay cục bộ (x,y,z,w) không đổi trục; vị trí/hướng thế giới đã đổi glTF; so sánh Rust theo THẾ GIỚI

| khoá | shape | dtype | đơn vị | hệ | nghĩa |
|---|---|---|---|---|---|
| `vao.khung.ten` | (53,) | <U13 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.khung.cha` | (53,) | int32 | — | — | chỉ số cha (−1 = gốc), cha đứng trước con |
| `vao.khung.nghi` | (53, 4, 4) | float64 | m | gltf | ma trận xương→thế giới lúc nghỉ, M[i][j] hàng i cột j; cột 1 = hướng đầu→đuôi, cột 3 = đầu |
| `vao.khung.dai` | (53,) | float64 | m | — | độ dài đầu→đuôi |
| `vao.khung.dau` | (53, 3) | float64 | m | gltf | đầu xương lúc nghỉ |
| `vao.khung.duoi` | (53, 3) | float64 | m | gltf | đuôi xương lúc nghỉ = đầu + cột1·dai |
| `vao.khung.vrm_ten` | (52,) | <U23 | — | — | tên VRM (thứ tự dict Python) |
| `vao.khung.vrm_xuong` | (52,) | int32 | — | — | chỉ số xương ứng vrm_ten |
| `vao.khung.nghi_cuc_bo.t` | (53, 3) | float64 | m | gltf | tịnh tiến nghỉ so với cha (hệ cha; gốc: thế giới) |
| `vao.khung.nghi_cuc_bo.r` | (53, 4) | float64 | — | gltf | quat nghỉ so với cha (x,y,z,w), w ≥ 0 |
| `vao.khung.py.nghi` | (53, 4, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.khung.ten_ca` | () | <U7 | — | — | tên ca khung giả (xem bảng khung) |
| `vao.khung.hat_giong` | (1,) | int32 | — | — | hạt RNG roll của khung_nguoi_gia |
| `vao.khung.co_ngon` | (1,) | bool | — | — | khung có xương ngón tay / kết quả co_ngon |
| `vao.khung.bo` | () | <U1 | — | — | tên VRM đã bỏ, ngăn bởi dấu phẩy (rỗng = không bỏ) |
| `vao.dong_tac` | () | <U5 | — | — | tên hàm động tác / tham số gọi (JSON) |
| `vao.tham_so_json` | () | <U61 | — | — | tên hàm động tác / tham số gọi (JSON) |
| `vao.fps` | (1,) | float64 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.cd.xoay` | (36, 53, 4) | float64 | — | xương | ChuyenDong.xoay SAU khi gọi (quat cục bộ (x,y,z,w), q nhân SAU xoay nghỉ, KHÔNG đổi trục) |
| `ra.cd.tinh_tien` | (36, 53, 3) | float64 | m | gltf* | ChuyenDong.tinh_tien (hệ cha; xương gốc: hệ thế giới glTF) |
| `ra.cd.the_gioi.dau` | (36, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đầu xương từng khung (F,B,3) |
| `ra.cd.the_gioi.duoi` | (36, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đuôi xương từng khung = đầu + cột1(xoay)·dai |
| `ra.cd.the_gioi.xoay` | (36, 53, 3, 3) | float64 | — | gltf | ma trận xoay xương→thế giới 3×3 từng khung (cột = 3 trục xương; = C·R_py) |
| `ra.so_khung` | (1,) | int32 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.fps` | (1,) | float64 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.lap` | (1,) | bool | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.ten` | () | <U5 | — | — | cd.ten (tên clip) |
| `ra.meta_json` | () | <U325 | — | — | toàn bộ cd.meta dạng JSON (nguyên văn Python) |
| `ra.meta.dong_tac` | () | <U5 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.toc_do` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.sai_buoc` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.tai_cho` | (1,) | bool | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.ha_hong` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.ti_le_cham` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.ti_le_phang` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.ti_le_dap_got` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.quang_duong_chu_ky` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.pha` | () | <U106 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |

## di_bo_p2_tien_chot_sau.npz  (0.402 MB, `_truc`=gltf, **TẠM — sẽ sinh lại khi _dong_khop/_dong_thu chốt**)
bo_xuong.dong_tac.di_bo(khung_nguoi_gia(**{'hat_giong': 0, 'co_ngon': True, 'bo': ()}), **{'toc_do': 0.9, 'sai_buoc': 0.55, 'fps': 30, 'tai_cho': False}); xoay cục bộ (x,y,z,w) không đổi trục; vị trí/hướng thế giới đã đổi glTF; so sánh Rust theo THẾ GIỚI

| khoá | shape | dtype | đơn vị | hệ | nghĩa |
|---|---|---|---|---|---|
| `vao.khung.ten` | (53,) | <U13 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.khung.cha` | (53,) | int32 | — | — | chỉ số cha (−1 = gốc), cha đứng trước con |
| `vao.khung.nghi` | (53, 4, 4) | float64 | m | gltf | ma trận xương→thế giới lúc nghỉ, M[i][j] hàng i cột j; cột 1 = hướng đầu→đuôi, cột 3 = đầu |
| `vao.khung.dai` | (53,) | float64 | m | — | độ dài đầu→đuôi |
| `vao.khung.dau` | (53, 3) | float64 | m | gltf | đầu xương lúc nghỉ |
| `vao.khung.duoi` | (53, 3) | float64 | m | gltf | đuôi xương lúc nghỉ = đầu + cột1·dai |
| `vao.khung.vrm_ten` | (52,) | <U23 | — | — | tên VRM (thứ tự dict Python) |
| `vao.khung.vrm_xuong` | (52,) | int32 | — | — | chỉ số xương ứng vrm_ten |
| `vao.khung.nghi_cuc_bo.t` | (53, 3) | float64 | m | gltf | tịnh tiến nghỉ so với cha (hệ cha; gốc: thế giới) |
| `vao.khung.nghi_cuc_bo.r` | (53, 4) | float64 | — | gltf | quat nghỉ so với cha (x,y,z,w), w ≥ 0 |
| `vao.khung.py.nghi` | (53, 4, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.khung.ten_ca` | () | <U7 | — | — | tên ca khung giả (xem bảng khung) |
| `vao.khung.hat_giong` | (1,) | int32 | — | — | hạt RNG roll của khung_nguoi_gia |
| `vao.khung.co_ngon` | (1,) | bool | — | — | khung có xương ngón tay / kết quả co_ngon |
| `vao.khung.bo` | () | <U1 | — | — | tên VRM đã bỏ, ngăn bởi dấu phẩy (rỗng = không bỏ) |
| `vao.dong_tac` | () | <U5 | — | — | tên hàm động tác / tham số gọi (JSON) |
| `vao.tham_so_json` | () | <U62 | — | — | tên hàm động tác / tham số gọi (JSON) |
| `vao.fps` | (1,) | float64 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.cd.xoay` | (36, 53, 4) | float64 | — | xương | ChuyenDong.xoay SAU khi gọi (quat cục bộ (x,y,z,w), q nhân SAU xoay nghỉ, KHÔNG đổi trục) |
| `ra.cd.tinh_tien` | (36, 53, 3) | float64 | m | gltf* | ChuyenDong.tinh_tien (hệ cha; xương gốc: hệ thế giới glTF) |
| `ra.cd.the_gioi.dau` | (36, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đầu xương từng khung (F,B,3) |
| `ra.cd.the_gioi.duoi` | (36, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đuôi xương từng khung = đầu + cột1(xoay)·dai |
| `ra.cd.the_gioi.xoay` | (36, 53, 3, 3) | float64 | — | gltf | ma trận xoay xương→thế giới 3×3 từng khung (cột = 3 trục xương; = C·R_py) |
| `ra.so_khung` | (1,) | int32 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.fps` | (1,) | float64 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.lap` | (1,) | bool | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.ten` | () | <U5 | — | — | cd.ten (tên clip) |
| `ra.meta_json` | () | <U326 | — | — | toàn bộ cd.meta dạng JSON (nguyên văn Python) |
| `ra.meta.dong_tac` | () | <U5 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.toc_do` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.sai_buoc` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.tai_cho` | (1,) | bool | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.ha_hong` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.ti_le_cham` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.ti_le_phang` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.ti_le_dap_got` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.quang_duong_chu_ky` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.pha` | () | <U106 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |

## di_bo_p3_tai_cho_chot_sau.npz  (0.271 MB, `_truc`=gltf, **TẠM — sẽ sinh lại khi _dong_khop/_dong_thu chốt**)
bo_xuong.dong_tac.di_bo(khung_nguoi_gia(**{'hat_giong': 0, 'co_ngon': True, 'bo': ()}), **{'toc_do': 1.6, 'sai_buoc': 0.75, 'fps': 24, 'tai_cho': True}); xoay cục bộ (x,y,z,w) không đổi trục; vị trí/hướng thế giới đã đổi glTF; so sánh Rust theo THẾ GIỚI

| khoá | shape | dtype | đơn vị | hệ | nghĩa |
|---|---|---|---|---|---|
| `vao.khung.ten` | (53,) | <U13 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.khung.cha` | (53,) | int32 | — | — | chỉ số cha (−1 = gốc), cha đứng trước con |
| `vao.khung.nghi` | (53, 4, 4) | float64 | m | gltf | ma trận xương→thế giới lúc nghỉ, M[i][j] hàng i cột j; cột 1 = hướng đầu→đuôi, cột 3 = đầu |
| `vao.khung.dai` | (53,) | float64 | m | — | độ dài đầu→đuôi |
| `vao.khung.dau` | (53, 3) | float64 | m | gltf | đầu xương lúc nghỉ |
| `vao.khung.duoi` | (53, 3) | float64 | m | gltf | đuôi xương lúc nghỉ = đầu + cột1·dai |
| `vao.khung.vrm_ten` | (52,) | <U23 | — | — | tên VRM (thứ tự dict Python) |
| `vao.khung.vrm_xuong` | (52,) | int32 | — | — | chỉ số xương ứng vrm_ten |
| `vao.khung.nghi_cuc_bo.t` | (53, 3) | float64 | m | gltf | tịnh tiến nghỉ so với cha (hệ cha; gốc: thế giới) |
| `vao.khung.nghi_cuc_bo.r` | (53, 4) | float64 | — | gltf | quat nghỉ so với cha (x,y,z,w), w ≥ 0 |
| `vao.khung.py.nghi` | (53, 4, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.khung.ten_ca` | () | <U7 | — | — | tên ca khung giả (xem bảng khung) |
| `vao.khung.hat_giong` | (1,) | int32 | — | — | hạt RNG roll của khung_nguoi_gia |
| `vao.khung.co_ngon` | (1,) | bool | — | — | khung có xương ngón tay / kết quả co_ngon |
| `vao.khung.bo` | () | <U1 | — | — | tên VRM đã bỏ, ngăn bởi dấu phẩy (rỗng = không bỏ) |
| `vao.dong_tac` | () | <U5 | — | — | tên hàm động tác / tham số gọi (JSON) |
| `vao.tham_so_json` | () | <U61 | — | — | tên hàm động tác / tham số gọi (JSON) |
| `vao.fps` | (1,) | float64 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.cd.xoay` | (22, 53, 4) | float64 | — | xương | ChuyenDong.xoay SAU khi gọi (quat cục bộ (x,y,z,w), q nhân SAU xoay nghỉ, KHÔNG đổi trục) |
| `ra.cd.tinh_tien` | (22, 53, 3) | float64 | m | gltf* | ChuyenDong.tinh_tien (hệ cha; xương gốc: hệ thế giới glTF) |
| `ra.cd.the_gioi.dau` | (22, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đầu xương từng khung (F,B,3) |
| `ra.cd.the_gioi.duoi` | (22, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đuôi xương từng khung = đầu + cột1(xoay)·dai |
| `ra.cd.the_gioi.xoay` | (22, 53, 3, 3) | float64 | — | gltf | ma trận xoay xương→thế giới 3×3 từng khung (cột = 3 trục xương; = C·R_py) |
| `ra.so_khung` | (1,) | int32 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.fps` | (1,) | float64 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.lap` | (1,) | bool | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.ten` | () | <U5 | — | — | cd.ten (tên clip) |
| `ra.meta_json` | () | <U325 | — | — | toàn bộ cd.meta dạng JSON (nguyên văn Python) |
| `ra.meta.dong_tac` | () | <U5 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.toc_do` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.sai_buoc` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.tai_cho` | (1,) | bool | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.ha_hong` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.ti_le_cham` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.ti_le_phang` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.ti_le_dap_got` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.quang_duong_chu_ky` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.pha` | () | <U106 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |

## di_bo_p3_tien_chot_sau.npz  (0.271 MB, `_truc`=gltf, **TẠM — sẽ sinh lại khi _dong_khop/_dong_thu chốt**)
bo_xuong.dong_tac.di_bo(khung_nguoi_gia(**{'hat_giong': 0, 'co_ngon': True, 'bo': ()}), **{'toc_do': 1.6, 'sai_buoc': 0.75, 'fps': 24, 'tai_cho': False}); xoay cục bộ (x,y,z,w) không đổi trục; vị trí/hướng thế giới đã đổi glTF; so sánh Rust theo THẾ GIỚI

| khoá | shape | dtype | đơn vị | hệ | nghĩa |
|---|---|---|---|---|---|
| `vao.khung.ten` | (53,) | <U13 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.khung.cha` | (53,) | int32 | — | — | chỉ số cha (−1 = gốc), cha đứng trước con |
| `vao.khung.nghi` | (53, 4, 4) | float64 | m | gltf | ma trận xương→thế giới lúc nghỉ, M[i][j] hàng i cột j; cột 1 = hướng đầu→đuôi, cột 3 = đầu |
| `vao.khung.dai` | (53,) | float64 | m | — | độ dài đầu→đuôi |
| `vao.khung.dau` | (53, 3) | float64 | m | gltf | đầu xương lúc nghỉ |
| `vao.khung.duoi` | (53, 3) | float64 | m | gltf | đuôi xương lúc nghỉ = đầu + cột1·dai |
| `vao.khung.vrm_ten` | (52,) | <U23 | — | — | tên VRM (thứ tự dict Python) |
| `vao.khung.vrm_xuong` | (52,) | int32 | — | — | chỉ số xương ứng vrm_ten |
| `vao.khung.nghi_cuc_bo.t` | (53, 3) | float64 | m | gltf | tịnh tiến nghỉ so với cha (hệ cha; gốc: thế giới) |
| `vao.khung.nghi_cuc_bo.r` | (53, 4) | float64 | — | gltf | quat nghỉ so với cha (x,y,z,w), w ≥ 0 |
| `vao.khung.py.nghi` | (53, 4, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.khung.ten_ca` | () | <U7 | — | — | tên ca khung giả (xem bảng khung) |
| `vao.khung.hat_giong` | (1,) | int32 | — | — | hạt RNG roll của khung_nguoi_gia |
| `vao.khung.co_ngon` | (1,) | bool | — | — | khung có xương ngón tay / kết quả co_ngon |
| `vao.khung.bo` | () | <U1 | — | — | tên VRM đã bỏ, ngăn bởi dấu phẩy (rỗng = không bỏ) |
| `vao.dong_tac` | () | <U5 | — | — | tên hàm động tác / tham số gọi (JSON) |
| `vao.tham_so_json` | () | <U62 | — | — | tên hàm động tác / tham số gọi (JSON) |
| `vao.fps` | (1,) | float64 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.cd.xoay` | (22, 53, 4) | float64 | — | xương | ChuyenDong.xoay SAU khi gọi (quat cục bộ (x,y,z,w), q nhân SAU xoay nghỉ, KHÔNG đổi trục) |
| `ra.cd.tinh_tien` | (22, 53, 3) | float64 | m | gltf* | ChuyenDong.tinh_tien (hệ cha; xương gốc: hệ thế giới glTF) |
| `ra.cd.the_gioi.dau` | (22, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đầu xương từng khung (F,B,3) |
| `ra.cd.the_gioi.duoi` | (22, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đuôi xương từng khung = đầu + cột1(xoay)·dai |
| `ra.cd.the_gioi.xoay` | (22, 53, 3, 3) | float64 | — | gltf | ma trận xoay xương→thế giới 3×3 từng khung (cột = 3 trục xương; = C·R_py) |
| `ra.so_khung` | (1,) | int32 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.fps` | (1,) | float64 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.lap` | (1,) | bool | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.ten` | () | <U5 | — | — | cd.ten (tên clip) |
| `ra.meta_json` | () | <U326 | — | — | toàn bộ cd.meta dạng JSON (nguyên văn Python) |
| `ra.meta.dong_tac` | () | <U5 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.toc_do` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.sai_buoc` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.tai_cho` | (1,) | bool | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.ha_hong` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.ti_le_cham` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.ti_le_phang` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.ti_le_dap_got` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.quang_duong_chu_ky` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.pha` | () | <U106 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |

## di_bo_tung_buoc_chot_sau.npz  (1.573 MB, `_truc`=gltf, **TẠM — sẽ sinh lại khi _dong_khop/_dong_thu chốt**)
di_bo P1 tai_cho trên h0_ngon tách theo hàm con của _dong_di: b1 _hong → b2 _than → _dich_chan (dich.*) → b3 _ha_hong → b4 dat_chan hai bên → b5 _tay (= clip di_bo_p1_tai_cho_chot_sau). Mỗi bN: trạng thái ChuyenDong tích luỹ SAU bước đó. hong.xoay/nghieng (rad, theo khung) là giá trị _hong trả về.

| khoá | shape | dtype | đơn vị | hệ | nghĩa |
|---|---|---|---|---|---|
| `vao.khung.ten` | (53,) | <U13 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.khung.cha` | (53,) | int32 | — | — | chỉ số cha (−1 = gốc), cha đứng trước con |
| `vao.khung.nghi` | (53, 4, 4) | float64 | m | gltf | ma trận xương→thế giới lúc nghỉ, M[i][j] hàng i cột j; cột 1 = hướng đầu→đuôi, cột 3 = đầu |
| `vao.khung.dai` | (53,) | float64 | m | — | độ dài đầu→đuôi |
| `vao.khung.dau` | (53, 3) | float64 | m | gltf | đầu xương lúc nghỉ |
| `vao.khung.duoi` | (53, 3) | float64 | m | gltf | đuôi xương lúc nghỉ = đầu + cột1·dai |
| `vao.khung.vrm_ten` | (52,) | <U23 | — | — | tên VRM (thứ tự dict Python) |
| `vao.khung.vrm_xuong` | (52,) | int32 | — | — | chỉ số xương ứng vrm_ten |
| `vao.khung.nghi_cuc_bo.t` | (53, 3) | float64 | m | gltf | tịnh tiến nghỉ so với cha (hệ cha; gốc: thế giới) |
| `vao.khung.nghi_cuc_bo.r` | (53, 4) | float64 | — | gltf | quat nghỉ so với cha (x,y,z,w), w ≥ 0 |
| `vao.khung.py.nghi` | (53, 4, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.khung.ten_ca` | () | <U7 | — | — | tên ca khung giả (xem bảng khung) |
| `vao.khung.hat_giong` | (1,) | int32 | — | — | hạt RNG roll của khung_nguoi_gia |
| `vao.khung.co_ngon` | (1,) | bool | — | — | khung có xương ngón tay / kết quả co_ngon |
| `vao.khung.bo` | () | <U1 | — | — | tên VRM đã bỏ, ngăn bởi dấu phẩy (rỗng = không bỏ) |
| `vao.tham_so_json` | () | <U61 | — | — | tên hàm động tác / tham số gọi (JSON) |
| `vao.t` | (32,) | float64 | — | — | u, mốc, giá trị của noi_muot / pha |
| `vao.PHA_THAN` | (1,) | float64 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.b1_hong.xoay` | (32, 53, 4) | float64 | — | xương | ChuyenDong.xoay SAU khi gọi (quat cục bộ (x,y,z,w), q nhân SAU xoay nghỉ, KHÔNG đổi trục) |
| `ra.b1_hong.tinh_tien` | (32, 53, 3) | float64 | m | gltf* | ChuyenDong.tinh_tien (hệ cha; xương gốc: hệ thế giới glTF) |
| `ra.b1_hong.the_gioi.dau` | (32, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đầu xương từng khung (F,B,3) |
| `ra.b1_hong.the_gioi.duoi` | (32, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đuôi xương từng khung = đầu + cột1(xoay)·dai |
| `ra.b1_hong.the_gioi.xoay` | (32, 53, 3, 3) | float64 | — | gltf | ma trận xoay xương→thế giới 3×3 từng khung (cột = 3 trục xương; = C·R_py) |
| `ra.b2_than.xoay` | (32, 53, 4) | float64 | — | xương | ChuyenDong.xoay SAU khi gọi (quat cục bộ (x,y,z,w), q nhân SAU xoay nghỉ, KHÔNG đổi trục) |
| `ra.b2_than.tinh_tien` | (32, 53, 3) | float64 | m | gltf* | ChuyenDong.tinh_tien (hệ cha; xương gốc: hệ thế giới glTF) |
| `ra.b2_than.the_gioi.dau` | (32, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đầu xương từng khung (F,B,3) |
| `ra.b2_than.the_gioi.duoi` | (32, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đuôi xương từng khung = đầu + cột1(xoay)·dai |
| `ra.b2_than.the_gioi.xoay` | (32, 53, 3, 3) | float64 | — | gltf | ma trận xoay xương→thế giới 3×3 từng khung (cột = 3 trục xương; = C·R_py) |
| `ra.b3_ha_hong.xoay` | (32, 53, 4) | float64 | — | xương | ChuyenDong.xoay SAU khi gọi (quat cục bộ (x,y,z,w), q nhân SAU xoay nghỉ, KHÔNG đổi trục) |
| `ra.b3_ha_hong.tinh_tien` | (32, 53, 3) | float64 | m | gltf* | ChuyenDong.tinh_tien (hệ cha; xương gốc: hệ thế giới glTF) |
| `ra.b3_ha_hong.the_gioi.dau` | (32, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đầu xương từng khung (F,B,3) |
| `ra.b3_ha_hong.the_gioi.duoi` | (32, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đuôi xương từng khung = đầu + cột1(xoay)·dai |
| `ra.b3_ha_hong.the_gioi.xoay` | (32, 53, 3, 3) | float64 | — | gltf | ma trận xoay xương→thế giới 3×3 từng khung (cột = 3 trục xương; = C·R_py) |
| `ra.dich.left.co_chan` | (32, 3) | float64 | m | gltf | điểm/vectơ thế giới |
| `ra.dich.left.D_ban` | (32, 3, 3) | float64 | — | gltf | ma trận xoay THẾ GIỚI 3×3 (độ lệch so với nghỉ) = C·D_py·Cᵀ |
| `ra.dich.left.D_ngon` | (32, 3, 3) | float64 | — | gltf | ma trận xoay THẾ GIỚI 3×3 (độ lệch so với nghỉ) = C·D_py·Cᵀ |
| `ra.dich.right.co_chan` | (32, 3) | float64 | m | gltf | điểm/vectơ thế giới |
| `ra.dich.right.D_ban` | (32, 3, 3) | float64 | — | gltf | ma trận xoay THẾ GIỚI 3×3 (độ lệch so với nghỉ) = C·D_py·Cᵀ |
| `ra.dich.right.D_ngon` | (32, 3, 3) | float64 | — | gltf | ma trận xoay THẾ GIỚI 3×3 (độ lệch so với nghỉ) = C·D_py·Cᵀ |
| `ra.b4_chan.xoay` | (32, 53, 4) | float64 | — | xương | ChuyenDong.xoay SAU khi gọi (quat cục bộ (x,y,z,w), q nhân SAU xoay nghỉ, KHÔNG đổi trục) |
| `ra.b4_chan.tinh_tien` | (32, 53, 3) | float64 | m | gltf* | ChuyenDong.tinh_tien (hệ cha; xương gốc: hệ thế giới glTF) |
| `ra.b4_chan.the_gioi.dau` | (32, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đầu xương từng khung (F,B,3) |
| `ra.b4_chan.the_gioi.duoi` | (32, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đuôi xương từng khung = đầu + cột1(xoay)·dai |
| `ra.b4_chan.the_gioi.xoay` | (32, 53, 3, 3) | float64 | — | gltf | ma trận xoay xương→thế giới 3×3 từng khung (cột = 3 trục xương; = C·R_py) |
| `ra.b5_tay.xoay` | (32, 53, 4) | float64 | — | xương | ChuyenDong.xoay SAU khi gọi (quat cục bộ (x,y,z,w), q nhân SAU xoay nghỉ, KHÔNG đổi trục) |
| `ra.b5_tay.tinh_tien` | (32, 53, 3) | float64 | m | gltf* | ChuyenDong.tinh_tien (hệ cha; xương gốc: hệ thế giới glTF) |
| `ra.b5_tay.the_gioi.dau` | (32, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đầu xương từng khung (F,B,3) |
| `ra.b5_tay.the_gioi.duoi` | (32, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đuôi xương từng khung = đầu + cột1(xoay)·dai |
| `ra.b5_tay.the_gioi.xoay` | (32, 53, 3, 3) | float64 | — | gltf | ma trận xoay xương→thế giới 3×3 từng khung (cột = 3 trục xương; = C·R_py) |
| `ra.hong.xoay` | (32,) | float64 | — | xương | ChuyenDong.xoay SAU khi gọi (quat cục bộ (x,y,z,w), q nhân SAU xoay nghỉ, KHÔNG đổi trục) |
| `ra.hong.nghieng` | (32,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `ra.ha_hong` | (1,) | float64 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.so_khung` | (1,) | int32 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |

## ik_hai_doan.npz  (0.346 MB, `_truc`=gltf)
ik_hai_doan(goc, dich, dai1, dai2, huong_gap) du=1e-6 mặc định, gọi từng ca; cach_dich = ‖mut − dich‖ (suy ra, không phải đầu ra Python); loai = chỉ số vào ten_loai; ca trung_goc dùng nhánh dự phòng −LEN

| khoá | shape | dtype | đơn vị | hệ | nghĩa |
|---|---|---|---|---|---|
| `vao.goc` | (1000, 3) | float64 | m | gltf | ik_hai_doan: khớp gốc / đích / khớp giữa / đầu mút |
| `vao.dich` | (1000, 3) | float64 | m | gltf | ik_hai_doan: khớp gốc / đích / khớp giữa / đầu mút |
| `vao.dai1` | (1000,) | float64 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `vao.dai2` | (1000,) | float64 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `vao.huong_gap` | (1000, 3) | float64 | — | gltf | hướng / vectơ |
| `vao.du` | (1,) | float64 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `vao.loai` | (1000,) | int32 | — | — | loại ca (chỉ số vào ten_loai) |
| `vao.ten_loai` | (8,) | <U13 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.py.goc` | (1000, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.py.dich` | (1000, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.py.huong_gap` | (1000, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.d1` | (1000, 3) | float64 | — | gltf | ik_hai_doan: hướng đơn vị đoạn 1 / đoạn 2 |
| `ra.d2` | (1000, 3) | float64 | — | gltf | ik_hai_doan: hướng đơn vị đoạn 1 / đoạn 2 |
| `ra.giua` | (1000, 3) | float64 | m | gltf | ik_hai_doan: khớp gốc / đích / khớp giữa / đầu mút |
| `ra.mut` | (1000, 3) | float64 | m | gltf | ik_hai_doan: khớp gốc / đích / khớp giữa / đầu mút |
| `ra.cach_dich` | (1000,) | float64 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.py.d1` | (1000, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.py.d2` | (1000, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |

## khop_chot_sau.npz  (0.339 MB, `_truc`=gltf, **TẠM — sẽ sinh lại khi _dong_khop/_dong_thu chốt**)
chuỗi tổng hợp: chỉ dau_tren/dau_giua/dau_duoi quyết định (roll ngẫu nhiên không ảnh hưởng); theta (n,10) = quay_toi_goc ứng goc_tuyet_doi; q_xoan_ve(khung, tren, giua, truc=truc_ban_le, q_tren, toi); quay_toi_goc.sat_bien = ô có |đối số arccos| ≥ 1−1e-9 (θ nhạy √eps: so ngưỡng 1e-7, ô khác 1e-9); la_loi = Python ném ValueError (truc_gap song song) → NaN; khung.<k>.<khuyu|goi>.<ben> = trên khung giả (toi khuỷu TRUOC, gối −TRUOC); goc_dang_nghi (độ) [left, right]

| khoá | shape | dtype | đơn vị | hệ | nghĩa |
|---|---|---|---|---|---|
| `vao.dau_tren` | (600, 3) | float64 | m | gltf | điểm/vectơ thế giới |
| `vao.dau_giua` | (600, 3) | float64 | m | gltf | điểm/vectơ thế giới |
| `vao.dau_duoi` | (600, 3) | float64 | m | gltf | điểm/vectơ thế giới |
| `vao.toi` | (600, 3) | float64 | — | gltf | hướng / vectơ |
| `vao.q_tren` | (600, 4) | float64 | — | gltf | quaternion THẾ GIỚI (x,y,z,w) |
| `vao.goc_tuyet_doi` | (10,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `vao.gap_san_dung` | (600,) | float64 | rad | — | góc gập sẵn dùng để dựng hình (tham khảo; đáp án là goc_gap) |
| `vao.loai` | (600,) | int32 | — | — | loại ca (chỉ số vào ten_loai) |
| `vao.ten_loai` | (5,) | <U10 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.py.dau_tren` | (600, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.py.dau_giua` | (600, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.py.dau_duoi` | (600, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.py.toi` | (600, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.py.q_tren` | (600, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.truc_ban_le.truc` | (600, 3) | float64 | — | gltf | hướng / vectơ |
| `ra.truc_ban_le.goc_san` | (600,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `ra.goc_gap` | (600,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `ra.quay_toi_goc.theta` | (600, 10) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `ra.quay_toi_goc.sat_bien` | (600, 10) | bool | — | — | ô θ nhạy √eps (đối số arccos sát ±1): so ngưỡng 1e-7 thay vì 1e-9 |
| `ra.q_xoan_ve.q` | (600, 4) | float64 | — | gltf | quaternion THẾ GIỚI (x,y,z,w) |
| `ra.la_loi` | (600,) | bool | — | — | Python ném ValueError → kết quả NaN; Rust phải trả lỗi |
| `ra.py.truc_ban_le.truc` | (600, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.py.q_xoan_ve.q` | (600, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.GAP_TIN_TU` | (1,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `ra.GAP_TIN_HAN` | (1,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `ra.goc_dang_nghi.h0_ngon` | (2,) | float64 | độ | — | goc_dang_nghi [left, right] |
| `ra.khung.h0_ngon.khuyu.left.truc` | (3,) | float64 | — | gltf | hướng / vectơ |
| `ra.khung.h0_ngon.khuyu.left.goc_san` | (1,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `ra.khung.h0_ngon.khuyu.left.theta` | (10,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `ra.khung.h0_ngon.khuyu.right.truc` | (3,) | float64 | — | gltf | hướng / vectơ |
| `ra.khung.h0_ngon.khuyu.right.goc_san` | (1,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `ra.khung.h0_ngon.khuyu.right.theta` | (10,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `ra.khung.h0_ngon.goi.left.truc` | (3,) | float64 | — | gltf | hướng / vectơ |
| `ra.khung.h0_ngon.goi.left.goc_san` | (1,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `ra.khung.h0_ngon.goi.left.theta` | (10,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `ra.khung.h0_ngon.goi.right.truc` | (3,) | float64 | — | gltf | hướng / vectơ |
| `ra.khung.h0_ngon.goi.right.goc_san` | (1,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `ra.khung.h0_ngon.goi.right.theta` | (10,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `ra.goc_dang_nghi.h1_ngon` | (2,) | float64 | độ | — | goc_dang_nghi [left, right] |
| `ra.khung.h1_ngon.khuyu.left.truc` | (3,) | float64 | — | gltf | hướng / vectơ |
| `ra.khung.h1_ngon.khuyu.left.goc_san` | (1,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `ra.khung.h1_ngon.khuyu.left.theta` | (10,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `ra.khung.h1_ngon.khuyu.right.truc` | (3,) | float64 | — | gltf | hướng / vectơ |
| `ra.khung.h1_ngon.khuyu.right.goc_san` | (1,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `ra.khung.h1_ngon.khuyu.right.theta` | (10,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `ra.khung.h1_ngon.goi.left.truc` | (3,) | float64 | — | gltf | hướng / vectơ |
| `ra.khung.h1_ngon.goi.left.goc_san` | (1,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `ra.khung.h1_ngon.goi.left.theta` | (10,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `ra.khung.h1_ngon.goi.right.truc` | (3,) | float64 | — | gltf | hướng / vectơ |
| `ra.khung.h1_ngon.goi.right.goc_san` | (1,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `ra.khung.h1_ngon.goi.right.theta` | (10,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `ra.goc_dang_nghi.h0_thieu` | (2,) | float64 | độ | — | goc_dang_nghi [left, right] |
| `ra.khung.h0_thieu.khuyu.left.truc` | (3,) | float64 | — | gltf | hướng / vectơ |
| `ra.khung.h0_thieu.khuyu.left.goc_san` | (1,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `ra.khung.h0_thieu.khuyu.left.theta` | (10,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `ra.khung.h0_thieu.khuyu.right.truc` | (3,) | float64 | — | gltf | hướng / vectơ |
| `ra.khung.h0_thieu.khuyu.right.goc_san` | (1,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `ra.khung.h0_thieu.khuyu.right.theta` | (10,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `ra.khung.h0_thieu.goi.left.truc` | (3,) | float64 | — | gltf | hướng / vectơ |
| `ra.khung.h0_thieu.goi.left.goc_san` | (1,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `ra.khung.h0_thieu.goi.left.theta` | (10,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `ra.khung.h0_thieu.goi.right.truc` | (3,) | float64 | — | gltf | hướng / vectơ |
| `ra.khung.h0_thieu.goi.right.goc_san` | (1,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `ra.khung.h0_thieu.goi.right.theta` | (10,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |

## khung_gia.npz  (0.138 MB, `_truc`=gltf)
khung_nguoi_gia(hat_giong, co_ngon, bo): roll lấy từ numpy default_rng(hat_giong).normal (Rust KHÔNG tái tạo được → nạp nghi từ đây khi cần so cục bộ). Bỏ xương: con nối lên tổ tiên gần nhất còn lại.

| khoá | shape | dtype | đơn vị | hệ | nghĩa |
|---|---|---|---|---|---|
| `vao.ten_ca` | (5,) | <U8 | — | — | tên ca khung giả (xem bảng khung) |
| `vao.h0_ngon.ten_ca` | () | <U7 | — | — | tên ca khung giả (xem bảng khung) |
| `vao.h0_ngon.hat_giong` | (1,) | int32 | — | — | hạt RNG roll của khung_nguoi_gia |
| `vao.h0_ngon.co_ngon` | (1,) | bool | — | — | khung có xương ngón tay / kết quả co_ngon |
| `vao.h0_ngon.bo` | () | <U1 | — | — | tên VRM đã bỏ, ngăn bởi dấu phẩy (rỗng = không bỏ) |
| `vao.h1_ngon.ten_ca` | () | <U7 | — | — | tên ca khung giả (xem bảng khung) |
| `vao.h1_ngon.hat_giong` | (1,) | int32 | — | — | hạt RNG roll của khung_nguoi_gia |
| `vao.h1_ngon.co_ngon` | (1,) | bool | — | — | khung có xương ngón tay / kết quả co_ngon |
| `vao.h1_ngon.bo` | () | <U1 | — | — | tên VRM đã bỏ, ngăn bởi dấu phẩy (rỗng = không bỏ) |
| `vao.h0_khong.ten_ca` | () | <U8 | — | — | tên ca khung giả (xem bảng khung) |
| `vao.h0_khong.hat_giong` | (1,) | int32 | — | — | hạt RNG roll của khung_nguoi_gia |
| `vao.h0_khong.co_ngon` | (1,) | bool | — | — | khung có xương ngón tay / kết quả co_ngon |
| `vao.h0_khong.bo` | () | <U1 | — | — | tên VRM đã bỏ, ngăn bởi dấu phẩy (rỗng = không bỏ) |
| `vao.h1_khong.ten_ca` | () | <U8 | — | — | tên ca khung giả (xem bảng khung) |
| `vao.h1_khong.hat_giong` | (1,) | int32 | — | — | hạt RNG roll của khung_nguoi_gia |
| `vao.h1_khong.co_ngon` | (1,) | bool | — | — | khung có xương ngón tay / kết quả co_ngon |
| `vao.h1_khong.bo` | () | <U1 | — | — | tên VRM đã bỏ, ngăn bởi dấu phẩy (rỗng = không bỏ) |
| `vao.h0_thieu.ten_ca` | () | <U8 | — | — | tên ca khung giả (xem bảng khung) |
| `vao.h0_thieu.hat_giong` | (1,) | int32 | — | — | hạt RNG roll của khung_nguoi_gia |
| `vao.h0_thieu.co_ngon` | (1,) | bool | — | — | khung có xương ngón tay / kết quả co_ngon |
| `vao.h0_thieu.bo` | () | <U45 | — | — | tên VRM đã bỏ, ngăn bởi dấu phẩy (rỗng = không bỏ) |
| `ra.h0_ngon.ten` | (53,) | <U13 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `ra.h0_ngon.cha` | (53,) | int32 | — | — | chỉ số cha (−1 = gốc), cha đứng trước con |
| `ra.h0_ngon.nghi` | (53, 4, 4) | float64 | m | gltf | ma trận xương→thế giới lúc nghỉ, M[i][j] hàng i cột j; cột 1 = hướng đầu→đuôi, cột 3 = đầu |
| `ra.h0_ngon.dai` | (53,) | float64 | m | — | độ dài đầu→đuôi |
| `ra.h0_ngon.dau` | (53, 3) | float64 | m | gltf | đầu xương lúc nghỉ |
| `ra.h0_ngon.duoi` | (53, 3) | float64 | m | gltf | đuôi xương lúc nghỉ = đầu + cột1·dai |
| `ra.h0_ngon.vrm_ten` | (52,) | <U23 | — | — | tên VRM (thứ tự dict Python) |
| `ra.h0_ngon.vrm_xuong` | (52,) | int32 | — | — | chỉ số xương ứng vrm_ten |
| `ra.h0_ngon.nghi_cuc_bo.t` | (53, 3) | float64 | m | gltf | tịnh tiến nghỉ so với cha (hệ cha; gốc: thế giới) |
| `ra.h0_ngon.nghi_cuc_bo.r` | (53, 4) | float64 | — | gltf | quat nghỉ so với cha (x,y,z,w), w ≥ 0 |
| `ra.h0_ngon.py.nghi` | (53, 4, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.h0_ngon.so_xuong` | (1,) | int32 | — | — | số xương |
| `ra.h0_ngon.lop` | (53,) | <U5 | — | — | lớp xương (toàn "chinh") |
| `ra.h1_ngon.ten` | (53,) | <U13 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `ra.h1_ngon.cha` | (53,) | int32 | — | — | chỉ số cha (−1 = gốc), cha đứng trước con |
| `ra.h1_ngon.nghi` | (53, 4, 4) | float64 | m | gltf | ma trận xương→thế giới lúc nghỉ, M[i][j] hàng i cột j; cột 1 = hướng đầu→đuôi, cột 3 = đầu |
| `ra.h1_ngon.dai` | (53,) | float64 | m | — | độ dài đầu→đuôi |
| `ra.h1_ngon.dau` | (53, 3) | float64 | m | gltf | đầu xương lúc nghỉ |
| `ra.h1_ngon.duoi` | (53, 3) | float64 | m | gltf | đuôi xương lúc nghỉ = đầu + cột1·dai |
| `ra.h1_ngon.vrm_ten` | (52,) | <U23 | — | — | tên VRM (thứ tự dict Python) |
| `ra.h1_ngon.vrm_xuong` | (52,) | int32 | — | — | chỉ số xương ứng vrm_ten |
| `ra.h1_ngon.nghi_cuc_bo.t` | (53, 3) | float64 | m | gltf | tịnh tiến nghỉ so với cha (hệ cha; gốc: thế giới) |
| `ra.h1_ngon.nghi_cuc_bo.r` | (53, 4) | float64 | — | gltf | quat nghỉ so với cha (x,y,z,w), w ≥ 0 |
| `ra.h1_ngon.py.nghi` | (53, 4, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.h1_ngon.so_xuong` | (1,) | int32 | — | — | số xương |
| `ra.h1_ngon.lop` | (53,) | <U5 | — | — | lớp xương (toàn "chinh") |
| `ra.h0_khong.ten` | (23,) | <U11 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `ra.h0_khong.cha` | (23,) | int32 | — | — | chỉ số cha (−1 = gốc), cha đứng trước con |
| `ra.h0_khong.nghi` | (23, 4, 4) | float64 | m | gltf | ma trận xương→thế giới lúc nghỉ, M[i][j] hàng i cột j; cột 1 = hướng đầu→đuôi, cột 3 = đầu |
| `ra.h0_khong.dai` | (23,) | float64 | m | — | độ dài đầu→đuôi |
| `ra.h0_khong.dau` | (23, 3) | float64 | m | gltf | đầu xương lúc nghỉ |
| `ra.h0_khong.duoi` | (23, 3) | float64 | m | gltf | đuôi xương lúc nghỉ = đầu + cột1·dai |
| `ra.h0_khong.vrm_ten` | (22,) | <U13 | — | — | tên VRM (thứ tự dict Python) |
| `ra.h0_khong.vrm_xuong` | (22,) | int32 | — | — | chỉ số xương ứng vrm_ten |
| `ra.h0_khong.nghi_cuc_bo.t` | (23, 3) | float64 | m | gltf | tịnh tiến nghỉ so với cha (hệ cha; gốc: thế giới) |
| `ra.h0_khong.nghi_cuc_bo.r` | (23, 4) | float64 | — | gltf | quat nghỉ so với cha (x,y,z,w), w ≥ 0 |
| `ra.h0_khong.py.nghi` | (23, 4, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.h0_khong.so_xuong` | (1,) | int32 | — | — | số xương |
| `ra.h0_khong.lop` | (23,) | <U5 | — | — | lớp xương (toàn "chinh") |
| `ra.h1_khong.ten` | (23,) | <U11 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `ra.h1_khong.cha` | (23,) | int32 | — | — | chỉ số cha (−1 = gốc), cha đứng trước con |
| `ra.h1_khong.nghi` | (23, 4, 4) | float64 | m | gltf | ma trận xương→thế giới lúc nghỉ, M[i][j] hàng i cột j; cột 1 = hướng đầu→đuôi, cột 3 = đầu |
| `ra.h1_khong.dai` | (23,) | float64 | m | — | độ dài đầu→đuôi |
| `ra.h1_khong.dau` | (23, 3) | float64 | m | gltf | đầu xương lúc nghỉ |
| `ra.h1_khong.duoi` | (23, 3) | float64 | m | gltf | đuôi xương lúc nghỉ = đầu + cột1·dai |
| `ra.h1_khong.vrm_ten` | (22,) | <U13 | — | — | tên VRM (thứ tự dict Python) |
| `ra.h1_khong.vrm_xuong` | (22,) | int32 | — | — | chỉ số xương ứng vrm_ten |
| `ra.h1_khong.nghi_cuc_bo.t` | (23, 3) | float64 | m | gltf | tịnh tiến nghỉ so với cha (hệ cha; gốc: thế giới) |
| `ra.h1_khong.nghi_cuc_bo.r` | (23, 4) | float64 | — | gltf | quat nghỉ so với cha (x,y,z,w), w ≥ 0 |
| `ra.h1_khong.py.nghi` | (23, 4, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.h1_khong.so_xuong` | (1,) | int32 | — | — | số xương |
| `ra.h1_khong.lop` | (23,) | <U5 | — | — | lớp xương (toàn "chinh") |
| `ra.h0_thieu.ten` | (19,) | <U10 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `ra.h0_thieu.cha` | (19,) | int32 | — | — | chỉ số cha (−1 = gốc), cha đứng trước con |
| `ra.h0_thieu.nghi` | (19, 4, 4) | float64 | m | gltf | ma trận xương→thế giới lúc nghỉ, M[i][j] hàng i cột j; cột 1 = hướng đầu→đuôi, cột 3 = đầu |
| `ra.h0_thieu.dai` | (19,) | float64 | m | — | độ dài đầu→đuôi |
| `ra.h0_thieu.dau` | (19, 3) | float64 | m | gltf | đầu xương lúc nghỉ |
| `ra.h0_thieu.duoi` | (19, 3) | float64 | m | gltf | đuôi xương lúc nghỉ = đầu + cột1·dai |
| `ra.h0_thieu.vrm_ten` | (18,) | <U13 | — | — | tên VRM (thứ tự dict Python) |
| `ra.h0_thieu.vrm_xuong` | (18,) | int32 | — | — | chỉ số xương ứng vrm_ten |
| `ra.h0_thieu.nghi_cuc_bo.t` | (19, 3) | float64 | m | gltf | tịnh tiến nghỉ so với cha (hệ cha; gốc: thế giới) |
| `ra.h0_thieu.nghi_cuc_bo.r` | (19, 4) | float64 | — | gltf | quat nghỉ so với cha (x,y,z,w), w ≥ 0 |
| `ra.h0_thieu.py.nghi` | (19, 4, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.h0_thieu.so_xuong` | (1,) | int32 | — | — | số xương |
| `ra.h0_thieu.lop` | (19,) | <U5 | — | — | lớp xương (toàn "chinh") |

## tay.npz  (0.913 MB, `_truc`=gltf)
co_ngon, dau_ben, q_giua (quat thế giới, đổi trục), q_ha_tay (5 goc_ngoai + mặc định 8°), nam_tay

| khoá | shape | dtype | đơn vị | hệ | nghĩa |
|---|---|---|---|---|---|
| `vao.q_giua.d0` | (300, 3) | float64 | — | gltf | hướng / vectơ |
| `vao.q_giua.d1` | (300, 3) | float64 | — | gltf | hướng / vectơ |
| `vao.q_giua.py.d0` | (300, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.q_giua.py.d1` | (300, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h0_ngon.khung.ten` | (53,) | <U13 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.h0_ngon.khung.cha` | (53,) | int32 | — | — | chỉ số cha (−1 = gốc), cha đứng trước con |
| `vao.h0_ngon.khung.nghi` | (53, 4, 4) | float64 | m | gltf | ma trận xương→thế giới lúc nghỉ, M[i][j] hàng i cột j; cột 1 = hướng đầu→đuôi, cột 3 = đầu |
| `vao.h0_ngon.khung.dai` | (53,) | float64 | m | — | độ dài đầu→đuôi |
| `vao.h0_ngon.khung.dau` | (53, 3) | float64 | m | gltf | đầu xương lúc nghỉ |
| `vao.h0_ngon.khung.duoi` | (53, 3) | float64 | m | gltf | đuôi xương lúc nghỉ = đầu + cột1·dai |
| `vao.h0_ngon.khung.vrm_ten` | (52,) | <U23 | — | — | tên VRM (thứ tự dict Python) |
| `vao.h0_ngon.khung.vrm_xuong` | (52,) | int32 | — | — | chỉ số xương ứng vrm_ten |
| `vao.h0_ngon.khung.nghi_cuc_bo.t` | (53, 3) | float64 | m | gltf | tịnh tiến nghỉ so với cha (hệ cha; gốc: thế giới) |
| `vao.h0_ngon.khung.nghi_cuc_bo.r` | (53, 4) | float64 | — | gltf | quat nghỉ so với cha (x,y,z,w), w ≥ 0 |
| `vao.h0_ngon.khung.py.nghi` | (53, 4, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h0_ngon.khung.ten_ca` | () | <U7 | — | — | tên ca khung giả (xem bảng khung) |
| `vao.h0_ngon.khung.hat_giong` | (1,) | int32 | — | — | hạt RNG roll của khung_nguoi_gia |
| `vao.h0_ngon.khung.co_ngon` | (1,) | bool | — | — | khung có xương ngón tay / kết quả co_ngon |
| `vao.h0_ngon.khung.bo` | () | <U1 | — | — | tên VRM đã bỏ, ngăn bởi dấu phẩy (rỗng = không bỏ) |
| `vao.h0_ngon.q_ha_tay.goc_ngoai` | (5,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `vao.h0_ngon.nam_tay.muc` | (40,) | float64 | 0..1 | — | độ bám ngón chân / mức nắm tay |
| `vao.h0_ngon.nam_tay.ghi_chu` | () | <U74 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.h1_ngon.khung.ten` | (53,) | <U13 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.h1_ngon.khung.cha` | (53,) | int32 | — | — | chỉ số cha (−1 = gốc), cha đứng trước con |
| `vao.h1_ngon.khung.nghi` | (53, 4, 4) | float64 | m | gltf | ma trận xương→thế giới lúc nghỉ, M[i][j] hàng i cột j; cột 1 = hướng đầu→đuôi, cột 3 = đầu |
| `vao.h1_ngon.khung.dai` | (53,) | float64 | m | — | độ dài đầu→đuôi |
| `vao.h1_ngon.khung.dau` | (53, 3) | float64 | m | gltf | đầu xương lúc nghỉ |
| `vao.h1_ngon.khung.duoi` | (53, 3) | float64 | m | gltf | đuôi xương lúc nghỉ = đầu + cột1·dai |
| `vao.h1_ngon.khung.vrm_ten` | (52,) | <U23 | — | — | tên VRM (thứ tự dict Python) |
| `vao.h1_ngon.khung.vrm_xuong` | (52,) | int32 | — | — | chỉ số xương ứng vrm_ten |
| `vao.h1_ngon.khung.nghi_cuc_bo.t` | (53, 3) | float64 | m | gltf | tịnh tiến nghỉ so với cha (hệ cha; gốc: thế giới) |
| `vao.h1_ngon.khung.nghi_cuc_bo.r` | (53, 4) | float64 | — | gltf | quat nghỉ so với cha (x,y,z,w), w ≥ 0 |
| `vao.h1_ngon.khung.py.nghi` | (53, 4, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h1_ngon.khung.ten_ca` | () | <U7 | — | — | tên ca khung giả (xem bảng khung) |
| `vao.h1_ngon.khung.hat_giong` | (1,) | int32 | — | — | hạt RNG roll của khung_nguoi_gia |
| `vao.h1_ngon.khung.co_ngon` | (1,) | bool | — | — | khung có xương ngón tay / kết quả co_ngon |
| `vao.h1_ngon.khung.bo` | () | <U1 | — | — | tên VRM đã bỏ, ngăn bởi dấu phẩy (rỗng = không bỏ) |
| `vao.h1_ngon.q_ha_tay.goc_ngoai` | (5,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `vao.h1_ngon.nam_tay.muc` | (40,) | float64 | 0..1 | — | độ bám ngón chân / mức nắm tay |
| `vao.h1_ngon.nam_tay.ghi_chu` | () | <U74 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.h0_thieu.khung.ten` | (19,) | <U10 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.h0_thieu.khung.cha` | (19,) | int32 | — | — | chỉ số cha (−1 = gốc), cha đứng trước con |
| `vao.h0_thieu.khung.nghi` | (19, 4, 4) | float64 | m | gltf | ma trận xương→thế giới lúc nghỉ, M[i][j] hàng i cột j; cột 1 = hướng đầu→đuôi, cột 3 = đầu |
| `vao.h0_thieu.khung.dai` | (19,) | float64 | m | — | độ dài đầu→đuôi |
| `vao.h0_thieu.khung.dau` | (19, 3) | float64 | m | gltf | đầu xương lúc nghỉ |
| `vao.h0_thieu.khung.duoi` | (19, 3) | float64 | m | gltf | đuôi xương lúc nghỉ = đầu + cột1·dai |
| `vao.h0_thieu.khung.vrm_ten` | (18,) | <U13 | — | — | tên VRM (thứ tự dict Python) |
| `vao.h0_thieu.khung.vrm_xuong` | (18,) | int32 | — | — | chỉ số xương ứng vrm_ten |
| `vao.h0_thieu.khung.nghi_cuc_bo.t` | (19, 3) | float64 | m | gltf | tịnh tiến nghỉ so với cha (hệ cha; gốc: thế giới) |
| `vao.h0_thieu.khung.nghi_cuc_bo.r` | (19, 4) | float64 | — | gltf | quat nghỉ so với cha (x,y,z,w), w ≥ 0 |
| `vao.h0_thieu.khung.py.nghi` | (19, 4, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h0_thieu.khung.ten_ca` | () | <U8 | — | — | tên ca khung giả (xem bảng khung) |
| `vao.h0_thieu.khung.hat_giong` | (1,) | int32 | — | — | hạt RNG roll của khung_nguoi_gia |
| `vao.h0_thieu.khung.co_ngon` | (1,) | bool | — | — | khung có xương ngón tay / kết quả co_ngon |
| `vao.h0_thieu.khung.bo` | () | <U45 | — | — | tên VRM đã bỏ, ngăn bởi dấu phẩy (rỗng = không bỏ) |
| `vao.h0_thieu.q_ha_tay.goc_ngoai` | (5,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `ra.dau_ben.left` | (1,) | float64 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.dau_ben.right` | (1,) | float64 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.q_giua.q` | (300, 4) | float64 | — | gltf | quaternion THẾ GIỚI (x,y,z,w) |
| `ra.q_giua.py.q` | (300, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.h0_ngon.co_ngon` | (1,) | bool | — | — | khung có xương ngón tay / kết quả co_ngon |
| `ra.h0_ngon.q_ha_tay.left` | (5, 4) | float64 | — | gltf | quaternion THẾ GIỚI (x,y,z,w) |
| `ra.h0_ngon.q_ha_tay.py.left` | (5, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.h0_ngon.q_ha_tay.left.mac_dinh` | (4,) | float64 | — | gltf | quaternion THẾ GIỚI (x,y,z,w) |
| `ra.h0_ngon.q_ha_tay.right` | (5, 4) | float64 | — | gltf | quaternion THẾ GIỚI (x,y,z,w) |
| `ra.h0_ngon.q_ha_tay.py.right` | (5, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.h0_ngon.q_ha_tay.right.mac_dinh` | (4,) | float64 | — | gltf | quaternion THẾ GIỚI (x,y,z,w) |
| `ra.h0_ngon.nam_tay.xoay` | (40, 53, 4) | float64 | — | xương | ChuyenDong.xoay SAU khi gọi (quat cục bộ (x,y,z,w), q nhân SAU xoay nghỉ, KHÔNG đổi trục) |
| `ra.h0_ngon.nam_tay.tinh_tien` | (40, 53, 3) | float64 | m | gltf* | ChuyenDong.tinh_tien (hệ cha; xương gốc: hệ thế giới glTF) |
| `ra.h0_ngon.nam_tay.the_gioi.dau` | (40, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đầu xương từng khung (F,B,3) |
| `ra.h0_ngon.nam_tay.the_gioi.duoi` | (40, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đuôi xương từng khung = đầu + cột1(xoay)·dai |
| `ra.h0_ngon.nam_tay.the_gioi.xoay` | (40, 53, 3, 3) | float64 | — | gltf | ma trận xoay xương→thế giới 3×3 từng khung (cột = 3 trục xương; = C·R_py) |
| `ra.h1_ngon.co_ngon` | (1,) | bool | — | — | khung có xương ngón tay / kết quả co_ngon |
| `ra.h1_ngon.q_ha_tay.left` | (5, 4) | float64 | — | gltf | quaternion THẾ GIỚI (x,y,z,w) |
| `ra.h1_ngon.q_ha_tay.py.left` | (5, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.h1_ngon.q_ha_tay.left.mac_dinh` | (4,) | float64 | — | gltf | quaternion THẾ GIỚI (x,y,z,w) |
| `ra.h1_ngon.q_ha_tay.right` | (5, 4) | float64 | — | gltf | quaternion THẾ GIỚI (x,y,z,w) |
| `ra.h1_ngon.q_ha_tay.py.right` | (5, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.h1_ngon.q_ha_tay.right.mac_dinh` | (4,) | float64 | — | gltf | quaternion THẾ GIỚI (x,y,z,w) |
| `ra.h1_ngon.nam_tay.xoay` | (40, 53, 4) | float64 | — | xương | ChuyenDong.xoay SAU khi gọi (quat cục bộ (x,y,z,w), q nhân SAU xoay nghỉ, KHÔNG đổi trục) |
| `ra.h1_ngon.nam_tay.tinh_tien` | (40, 53, 3) | float64 | m | gltf* | ChuyenDong.tinh_tien (hệ cha; xương gốc: hệ thế giới glTF) |
| `ra.h1_ngon.nam_tay.the_gioi.dau` | (40, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đầu xương từng khung (F,B,3) |
| `ra.h1_ngon.nam_tay.the_gioi.duoi` | (40, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đuôi xương từng khung = đầu + cột1(xoay)·dai |
| `ra.h1_ngon.nam_tay.the_gioi.xoay` | (40, 53, 3, 3) | float64 | — | gltf | ma trận xoay xương→thế giới 3×3 từng khung (cột = 3 trục xương; = C·R_py) |
| `ra.h0_thieu.co_ngon` | (1,) | bool | — | — | khung có xương ngón tay / kết quả co_ngon |
| `ra.h0_thieu.q_ha_tay.left` | (5, 4) | float64 | — | gltf | quaternion THẾ GIỚI (x,y,z,w) |
| `ra.h0_thieu.q_ha_tay.py.left` | (5, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.h0_thieu.q_ha_tay.left.mac_dinh` | (4,) | float64 | — | gltf | quaternion THẾ GIỚI (x,y,z,w) |
| `ra.h0_thieu.q_ha_tay.right` | (5, 4) | float64 | — | gltf | quaternion THẾ GIỚI (x,y,z,w) |
| `ra.h0_thieu.q_ha_tay.py.right` | (5, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.h0_thieu.q_ha_tay.right.mac_dinh` | (4,) | float64 | — | gltf | quaternion THẾ GIỚI (x,y,z,w) |
| `ra.GOC_NAM_CAI` | (3,) | float64 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.GOC_NAM_THUONG` | (3,) | float64 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |

## tho_h0_ngon.npz  (1.180 MB, `_truc`=gltf)
bo_xuong.dong_tac.tho(khung_nguoi_gia(**{'hat_giong': 0, 'co_ngon': True, 'bo': ()}), **{}); xoay cục bộ (x,y,z,w) không đổi trục; vị trí/hướng thế giới đã đổi glTF; so sánh Rust theo THẾ GIỚI

| khoá | shape | dtype | đơn vị | hệ | nghĩa |
|---|---|---|---|---|---|
| `vao.khung.ten` | (53,) | <U13 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.khung.cha` | (53,) | int32 | — | — | chỉ số cha (−1 = gốc), cha đứng trước con |
| `vao.khung.nghi` | (53, 4, 4) | float64 | m | gltf | ma trận xương→thế giới lúc nghỉ, M[i][j] hàng i cột j; cột 1 = hướng đầu→đuôi, cột 3 = đầu |
| `vao.khung.dai` | (53,) | float64 | m | — | độ dài đầu→đuôi |
| `vao.khung.dau` | (53, 3) | float64 | m | gltf | đầu xương lúc nghỉ |
| `vao.khung.duoi` | (53, 3) | float64 | m | gltf | đuôi xương lúc nghỉ = đầu + cột1·dai |
| `vao.khung.vrm_ten` | (52,) | <U23 | — | — | tên VRM (thứ tự dict Python) |
| `vao.khung.vrm_xuong` | (52,) | int32 | — | — | chỉ số xương ứng vrm_ten |
| `vao.khung.nghi_cuc_bo.t` | (53, 3) | float64 | m | gltf | tịnh tiến nghỉ so với cha (hệ cha; gốc: thế giới) |
| `vao.khung.nghi_cuc_bo.r` | (53, 4) | float64 | — | gltf | quat nghỉ so với cha (x,y,z,w), w ≥ 0 |
| `vao.khung.py.nghi` | (53, 4, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.khung.ten_ca` | () | <U7 | — | — | tên ca khung giả (xem bảng khung) |
| `vao.khung.hat_giong` | (1,) | int32 | — | — | hạt RNG roll của khung_nguoi_gia |
| `vao.khung.co_ngon` | (1,) | bool | — | — | khung có xương ngón tay / kết quả co_ngon |
| `vao.khung.bo` | () | <U1 | — | — | tên VRM đã bỏ, ngăn bởi dấu phẩy (rỗng = không bỏ) |
| `vao.dong_tac` | () | <U3 | — | — | tên hàm động tác / tham số gọi (JSON) |
| `vao.tham_so_json` | () | <U2 | — | — | tên hàm động tác / tham số gọi (JSON) |
| `vao.fps` | (1,) | float64 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.cd.xoay` | (120, 53, 4) | float64 | — | xương | ChuyenDong.xoay SAU khi gọi (quat cục bộ (x,y,z,w), q nhân SAU xoay nghỉ, KHÔNG đổi trục) |
| `ra.cd.tinh_tien` | (120, 53, 3) | float64 | m | gltf* | ChuyenDong.tinh_tien (hệ cha; xương gốc: hệ thế giới glTF) |
| `ra.cd.the_gioi.dau` | (120, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đầu xương từng khung (F,B,3) |
| `ra.cd.the_gioi.duoi` | (120, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đuôi xương từng khung = đầu + cột1(xoay)·dai |
| `ra.cd.the_gioi.xoay` | (120, 53, 3, 3) | float64 | — | gltf | ma trận xoay xương→thế giới 3×3 từng khung (cột = 3 trục xương; = C·R_py) |
| `ra.so_khung` | (1,) | int32 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.fps` | (1,) | float64 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.lap` | (1,) | bool | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.ten` | () | <U3 | — | — | cd.ten (tên clip) |
| `ra.meta_json` | () | <U34 | — | — | toàn bộ cd.meta dạng JSON (nguyên văn Python) |
| `ra.meta.dong_tac` | () | <U3 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.chu_ky` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |

## tho_h0_thieu.npz  (0.284 MB, `_truc`=gltf)
bo_xuong.dong_tac.tho(khung_nguoi_gia(**{'hat_giong': 0, 'co_ngon': False, 'bo': ('leftToes', 'rightToes', 'leftShoulder', 'rightShoulder')}), **{'chu_ky': 3.0, 'fps': 24}); xoay cục bộ (x,y,z,w) không đổi trục; vị trí/hướng thế giới đã đổi glTF; so sánh Rust theo THẾ GIỚI

| khoá | shape | dtype | đơn vị | hệ | nghĩa |
|---|---|---|---|---|---|
| `vao.khung.ten` | (19,) | <U10 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.khung.cha` | (19,) | int32 | — | — | chỉ số cha (−1 = gốc), cha đứng trước con |
| `vao.khung.nghi` | (19, 4, 4) | float64 | m | gltf | ma trận xương→thế giới lúc nghỉ, M[i][j] hàng i cột j; cột 1 = hướng đầu→đuôi, cột 3 = đầu |
| `vao.khung.dai` | (19,) | float64 | m | — | độ dài đầu→đuôi |
| `vao.khung.dau` | (19, 3) | float64 | m | gltf | đầu xương lúc nghỉ |
| `vao.khung.duoi` | (19, 3) | float64 | m | gltf | đuôi xương lúc nghỉ = đầu + cột1·dai |
| `vao.khung.vrm_ten` | (18,) | <U13 | — | — | tên VRM (thứ tự dict Python) |
| `vao.khung.vrm_xuong` | (18,) | int32 | — | — | chỉ số xương ứng vrm_ten |
| `vao.khung.nghi_cuc_bo.t` | (19, 3) | float64 | m | gltf | tịnh tiến nghỉ so với cha (hệ cha; gốc: thế giới) |
| `vao.khung.nghi_cuc_bo.r` | (19, 4) | float64 | — | gltf | quat nghỉ so với cha (x,y,z,w), w ≥ 0 |
| `vao.khung.py.nghi` | (19, 4, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.khung.ten_ca` | () | <U8 | — | — | tên ca khung giả (xem bảng khung) |
| `vao.khung.hat_giong` | (1,) | int32 | — | — | hạt RNG roll của khung_nguoi_gia |
| `vao.khung.co_ngon` | (1,) | bool | — | — | khung có xương ngón tay / kết quả co_ngon |
| `vao.khung.bo` | () | <U45 | — | — | tên VRM đã bỏ, ngăn bởi dấu phẩy (rỗng = không bỏ) |
| `vao.dong_tac` | () | <U3 | — | — | tên hàm động tác / tham số gọi (JSON) |
| `vao.tham_so_json` | () | <U26 | — | — | tên hàm động tác / tham số gọi (JSON) |
| `vao.fps` | (1,) | float64 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.cd.xoay` | (72, 19, 4) | float64 | — | xương | ChuyenDong.xoay SAU khi gọi (quat cục bộ (x,y,z,w), q nhân SAU xoay nghỉ, KHÔNG đổi trục) |
| `ra.cd.tinh_tien` | (72, 19, 3) | float64 | m | gltf* | ChuyenDong.tinh_tien (hệ cha; xương gốc: hệ thế giới glTF) |
| `ra.cd.the_gioi.dau` | (72, 19, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đầu xương từng khung (F,B,3) |
| `ra.cd.the_gioi.duoi` | (72, 19, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đuôi xương từng khung = đầu + cột1(xoay)·dai |
| `ra.cd.the_gioi.xoay` | (72, 19, 3, 3) | float64 | — | gltf | ma trận xoay xương→thế giới 3×3 từng khung (cột = 3 trục xương; = C·R_py) |
| `ra.so_khung` | (1,) | int32 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.fps` | (1,) | float64 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.lap` | (1,) | bool | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.ten` | () | <U3 | — | — | cd.ten (tên clip) |
| `ra.meta_json` | () | <U34 | — | — | toàn bộ cd.meta dạng JSON (nguyên văn Python) |
| `ra.meta.dong_tac` | () | <U3 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.chu_ky` | (1,) | float64 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |

## thu_bien_do_h0_ngon_chot_sau.npz  (6.167 MB, `_truc`=gltf, **TẠM — sẽ sinh lại khi _dong_khop/_dong_thu chốt**)
bo_xuong.dong_tac.thu_bien_do(khung_nguoi_gia(**{'hat_giong': 0, 'co_ngon': True, 'bo': ()}), **{}); xoay cục bộ (x,y,z,w) không đổi trục; vị trí/hướng thế giới đã đổi glTF; so sánh Rust theo THẾ GIỚI

| khoá | shape | dtype | đơn vị | hệ | nghĩa |
|---|---|---|---|---|---|
| `vao.khung.ten` | (53,) | <U13 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.khung.cha` | (53,) | int32 | — | — | chỉ số cha (−1 = gốc), cha đứng trước con |
| `vao.khung.nghi` | (53, 4, 4) | float64 | m | gltf | ma trận xương→thế giới lúc nghỉ, M[i][j] hàng i cột j; cột 1 = hướng đầu→đuôi, cột 3 = đầu |
| `vao.khung.dai` | (53,) | float64 | m | — | độ dài đầu→đuôi |
| `vao.khung.dau` | (53, 3) | float64 | m | gltf | đầu xương lúc nghỉ |
| `vao.khung.duoi` | (53, 3) | float64 | m | gltf | đuôi xương lúc nghỉ = đầu + cột1·dai |
| `vao.khung.vrm_ten` | (52,) | <U23 | — | — | tên VRM (thứ tự dict Python) |
| `vao.khung.vrm_xuong` | (52,) | int32 | — | — | chỉ số xương ứng vrm_ten |
| `vao.khung.nghi_cuc_bo.t` | (53, 3) | float64 | m | gltf | tịnh tiến nghỉ so với cha (hệ cha; gốc: thế giới) |
| `vao.khung.nghi_cuc_bo.r` | (53, 4) | float64 | — | gltf | quat nghỉ so với cha (x,y,z,w), w ≥ 0 |
| `vao.khung.py.nghi` | (53, 4, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.khung.ten_ca` | () | <U7 | — | — | tên ca khung giả (xem bảng khung) |
| `vao.khung.hat_giong` | (1,) | int32 | — | — | hạt RNG roll của khung_nguoi_gia |
| `vao.khung.co_ngon` | (1,) | bool | — | — | khung có xương ngón tay / kết quả co_ngon |
| `vao.khung.bo` | () | <U1 | — | — | tên VRM đã bỏ, ngăn bởi dấu phẩy (rỗng = không bỏ) |
| `vao.dong_tac` | () | <U11 | — | — | tên hàm động tác / tham số gọi (JSON) |
| `vao.tham_so_json` | () | <U2 | — | — | tên hàm động tác / tham số gọi (JSON) |
| `vao.fps` | (1,) | float64 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.cd.xoay` | (651, 53, 4) | float64 | — | xương | ChuyenDong.xoay SAU khi gọi (quat cục bộ (x,y,z,w), q nhân SAU xoay nghỉ, KHÔNG đổi trục) |
| `ra.cd.tinh_tien` | (651, 53, 3) | float64 | m | gltf* | ChuyenDong.tinh_tien (hệ cha; xương gốc: hệ thế giới glTF) |
| `ra.cd.the_gioi.dau` | (651, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đầu xương từng khung (F,B,3) |
| `ra.cd.the_gioi.duoi` | (651, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đuôi xương từng khung = đầu + cột1(xoay)·dai |
| `ra.cd.the_gioi.xoay` | (651, 53, 3, 3) | float64 | — | gltf | ma trận xoay xương→thế giới 3×3 từng khung (cột = 3 trục xương; = C·R_py) |
| `ra.so_khung` | (1,) | int32 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.fps` | (1,) | float64 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.lap` | (1,) | bool | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.ten` | () | <U11 | — | — | cd.ten (tên clip) |
| `ra.meta_json` | () | <U6137 | — | — | toàn bộ cd.meta dạng JSON (nguyên văn Python) |
| `ra.meta.dong_tac` | () | <U11 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.doan.ten` | (8,) | <U12 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `ra.meta.doan.dau` | (8,) | int32 | khung/độ | — | cột của meta.doan: tên, khung đầu, khung cuối (tính cả), khớp VRM, góc tối đa |
| `ra.meta.doan.cuoi` | (8,) | int32 | khung/độ | — | cột của meta.doan: tên, khung đầu, khung cuối (tính cả), khớp VRM, góc tối đa |
| `ra.meta.doan.khop` | (8,) | <U17 | khung/độ | — | cột của meta.doan: tên, khung đầu, khung cuối (tính cả), khớp VRM, góc tối đa |
| `ra.meta.doan.goc_max` | (8,) | float64 | khung/độ | — | cột của meta.doan: tên, khung đầu, khung cuối (tính cả), khớp VRM, góc tối đa |
| `ra.meta.goc_do` | (651,) | float64 | độ | — | góc của đoạn đang chạy theo từng khung (đã làm tròn 4 số như Python) |
| `ra.meta.ghi_chu` | () | <U152 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |

## thu_bien_do_h0_thieu_chot_sau.npz  (2.019 MB, `_truc`=gltf, **TẠM — sẽ sinh lại khi _dong_khop/_dong_thu chốt**)
bo_xuong.dong_tac.thu_bien_do(khung_nguoi_gia(**{'hat_giong': 0, 'co_ngon': False, 'bo': ('leftToes', 'rightToes', 'leftShoulder', 'rightShoulder')}), **{}); xoay cục bộ (x,y,z,w) không đổi trục; vị trí/hướng thế giới đã đổi glTF; so sánh Rust theo THẾ GIỚI

| khoá | shape | dtype | đơn vị | hệ | nghĩa |
|---|---|---|---|---|---|
| `vao.khung.ten` | (19,) | <U10 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.khung.cha` | (19,) | int32 | — | — | chỉ số cha (−1 = gốc), cha đứng trước con |
| `vao.khung.nghi` | (19, 4, 4) | float64 | m | gltf | ma trận xương→thế giới lúc nghỉ, M[i][j] hàng i cột j; cột 1 = hướng đầu→đuôi, cột 3 = đầu |
| `vao.khung.dai` | (19,) | float64 | m | — | độ dài đầu→đuôi |
| `vao.khung.dau` | (19, 3) | float64 | m | gltf | đầu xương lúc nghỉ |
| `vao.khung.duoi` | (19, 3) | float64 | m | gltf | đuôi xương lúc nghỉ = đầu + cột1·dai |
| `vao.khung.vrm_ten` | (18,) | <U13 | — | — | tên VRM (thứ tự dict Python) |
| `vao.khung.vrm_xuong` | (18,) | int32 | — | — | chỉ số xương ứng vrm_ten |
| `vao.khung.nghi_cuc_bo.t` | (19, 3) | float64 | m | gltf | tịnh tiến nghỉ so với cha (hệ cha; gốc: thế giới) |
| `vao.khung.nghi_cuc_bo.r` | (19, 4) | float64 | — | gltf | quat nghỉ so với cha (x,y,z,w), w ≥ 0 |
| `vao.khung.py.nghi` | (19, 4, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.khung.ten_ca` | () | <U8 | — | — | tên ca khung giả (xem bảng khung) |
| `vao.khung.hat_giong` | (1,) | int32 | — | — | hạt RNG roll của khung_nguoi_gia |
| `vao.khung.co_ngon` | (1,) | bool | — | — | khung có xương ngón tay / kết quả co_ngon |
| `vao.khung.bo` | () | <U45 | — | — | tên VRM đã bỏ, ngăn bởi dấu phẩy (rỗng = không bỏ) |
| `vao.dong_tac` | () | <U11 | — | — | tên hàm động tác / tham số gọi (JSON) |
| `vao.tham_so_json` | () | <U2 | — | — | tên hàm động tác / tham số gọi (JSON) |
| `vao.fps` | (1,) | float64 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.cd.xoay` | (582, 19, 4) | float64 | — | xương | ChuyenDong.xoay SAU khi gọi (quat cục bộ (x,y,z,w), q nhân SAU xoay nghỉ, KHÔNG đổi trục) |
| `ra.cd.tinh_tien` | (582, 19, 3) | float64 | m | gltf* | ChuyenDong.tinh_tien (hệ cha; xương gốc: hệ thế giới glTF) |
| `ra.cd.the_gioi.dau` | (582, 19, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đầu xương từng khung (F,B,3) |
| `ra.cd.the_gioi.duoi` | (582, 19, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đuôi xương từng khung = đầu + cột1(xoay)·dai |
| `ra.cd.the_gioi.xoay` | (582, 19, 3, 3) | float64 | — | gltf | ma trận xoay xương→thế giới 3×3 từng khung (cột = 3 trục xương; = C·R_py) |
| `ra.so_khung` | (1,) | int32 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.fps` | (1,) | float64 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.lap` | (1,) | bool | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.ten` | () | <U11 | — | — | cd.ten (tên clip) |
| `ra.meta_json` | () | <U5532 | — | — | toàn bộ cd.meta dạng JSON (nguyên văn Python) |
| `ra.meta.dong_tac` | () | <U11 | SI (m, m/s, s) | — | một mục của cd.meta (số/bool/chuỗi) |
| `ra.meta.doan.ten` | (7,) | <U12 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `ra.meta.doan.dau` | (7,) | int32 | khung/độ | — | cột của meta.doan: tên, khung đầu, khung cuối (tính cả), khớp VRM, góc tối đa |
| `ra.meta.doan.cuoi` | (7,) | int32 | khung/độ | — | cột của meta.doan: tên, khung đầu, khung cuối (tính cả), khớp VRM, góc tối đa |
| `ra.meta.doan.khop` | (7,) | <U12 | khung/độ | — | cột của meta.doan: tên, khung đầu, khung cuối (tính cả), khớp VRM, góc tối đa |
| `ra.meta.doan.goc_max` | (7,) | float64 | khung/độ | — | cột của meta.doan: tên, khung đầu, khung cuối (tính cả), khớp VRM, góc tối đa |
| `ra.meta.goc_do` | (582,) | float64 | độ | — | góc của đoạn đang chạy theo từng khung (đã làm tròn 4 số như Python) |
| `ra.meta.ghi_chu` | () | <U152 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |

## vai_chot_sau.npz  (1.503 MB, `_truc`=gltf, **TẠM — sẽ sinh lại khi _dong_khop/_dong_thu chốt**)
goc_don(goc_nang, goc_nang_nghi) rad; dat_canh_tay trên khung giả (h0_thieu không có Shoulder → chỉ xoay_the_gioi cánh tay). q_tg (F,2,4) [left, right] quat THẾ GIỚI.

| khoá | shape | dtype | đơn vị | hệ | nghĩa |
|---|---|---|---|---|---|
| `vao.goc_don.goc_nang` | (1000,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `vao.goc_don.goc_nang_nghi` | (1000,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `vao.h0_ngon.khung.ten` | (53,) | <U13 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.h0_ngon.khung.cha` | (53,) | int32 | — | — | chỉ số cha (−1 = gốc), cha đứng trước con |
| `vao.h0_ngon.khung.nghi` | (53, 4, 4) | float64 | m | gltf | ma trận xương→thế giới lúc nghỉ, M[i][j] hàng i cột j; cột 1 = hướng đầu→đuôi, cột 3 = đầu |
| `vao.h0_ngon.khung.dai` | (53,) | float64 | m | — | độ dài đầu→đuôi |
| `vao.h0_ngon.khung.dau` | (53, 3) | float64 | m | gltf | đầu xương lúc nghỉ |
| `vao.h0_ngon.khung.duoi` | (53, 3) | float64 | m | gltf | đuôi xương lúc nghỉ = đầu + cột1·dai |
| `vao.h0_ngon.khung.vrm_ten` | (52,) | <U23 | — | — | tên VRM (thứ tự dict Python) |
| `vao.h0_ngon.khung.vrm_xuong` | (52,) | int32 | — | — | chỉ số xương ứng vrm_ten |
| `vao.h0_ngon.khung.nghi_cuc_bo.t` | (53, 3) | float64 | m | gltf | tịnh tiến nghỉ so với cha (hệ cha; gốc: thế giới) |
| `vao.h0_ngon.khung.nghi_cuc_bo.r` | (53, 4) | float64 | — | gltf | quat nghỉ so với cha (x,y,z,w), w ≥ 0 |
| `vao.h0_ngon.khung.py.nghi` | (53, 4, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h0_ngon.khung.ten_ca` | () | <U7 | — | — | tên ca khung giả (xem bảng khung) |
| `vao.h0_ngon.khung.hat_giong` | (1,) | int32 | — | — | hạt RNG roll của khung_nguoi_gia |
| `vao.h0_ngon.khung.co_ngon` | (1,) | bool | — | — | khung có xương ngón tay / kết quả co_ngon |
| `vao.h0_ngon.khung.bo` | () | <U1 | — | — | tên VRM đã bỏ, ngăn bởi dấu phẩy (rỗng = không bỏ) |
| `vao.h0_ngon.dat_canh_tay.q_tg` | (61, 2, 4) | float64 | — | gltf | quaternion THẾ GIỚI (x,y,z,w) |
| `vao.h0_ngon.dat_canh_tay.py.q_tg` | (61, 2, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h0_ngon.dat_canh_tay.goc_gio` | (31,) | float64 | độ | — | góc giơ tay mục tiêu (từ buông thẳng) của khung 0..30 |
| `vao.h0_ngon.dat_canh_tay.ben` | (2,) | <U5 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.h1_ngon.khung.ten` | (53,) | <U13 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.h1_ngon.khung.cha` | (53,) | int32 | — | — | chỉ số cha (−1 = gốc), cha đứng trước con |
| `vao.h1_ngon.khung.nghi` | (53, 4, 4) | float64 | m | gltf | ma trận xương→thế giới lúc nghỉ, M[i][j] hàng i cột j; cột 1 = hướng đầu→đuôi, cột 3 = đầu |
| `vao.h1_ngon.khung.dai` | (53,) | float64 | m | — | độ dài đầu→đuôi |
| `vao.h1_ngon.khung.dau` | (53, 3) | float64 | m | gltf | đầu xương lúc nghỉ |
| `vao.h1_ngon.khung.duoi` | (53, 3) | float64 | m | gltf | đuôi xương lúc nghỉ = đầu + cột1·dai |
| `vao.h1_ngon.khung.vrm_ten` | (52,) | <U23 | — | — | tên VRM (thứ tự dict Python) |
| `vao.h1_ngon.khung.vrm_xuong` | (52,) | int32 | — | — | chỉ số xương ứng vrm_ten |
| `vao.h1_ngon.khung.nghi_cuc_bo.t` | (53, 3) | float64 | m | gltf | tịnh tiến nghỉ so với cha (hệ cha; gốc: thế giới) |
| `vao.h1_ngon.khung.nghi_cuc_bo.r` | (53, 4) | float64 | — | gltf | quat nghỉ so với cha (x,y,z,w), w ≥ 0 |
| `vao.h1_ngon.khung.py.nghi` | (53, 4, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h1_ngon.khung.ten_ca` | () | <U7 | — | — | tên ca khung giả (xem bảng khung) |
| `vao.h1_ngon.khung.hat_giong` | (1,) | int32 | — | — | hạt RNG roll của khung_nguoi_gia |
| `vao.h1_ngon.khung.co_ngon` | (1,) | bool | — | — | khung có xương ngón tay / kết quả co_ngon |
| `vao.h1_ngon.khung.bo` | () | <U1 | — | — | tên VRM đã bỏ, ngăn bởi dấu phẩy (rỗng = không bỏ) |
| `vao.h1_ngon.dat_canh_tay.q_tg` | (61, 2, 4) | float64 | — | gltf | quaternion THẾ GIỚI (x,y,z,w) |
| `vao.h1_ngon.dat_canh_tay.py.q_tg` | (61, 2, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h1_ngon.dat_canh_tay.goc_gio` | (31,) | float64 | độ | — | góc giơ tay mục tiêu (từ buông thẳng) của khung 0..30 |
| `vao.h1_ngon.dat_canh_tay.ben` | (2,) | <U5 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.h0_thieu.khung.ten` | (19,) | <U10 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.h0_thieu.khung.cha` | (19,) | int32 | — | — | chỉ số cha (−1 = gốc), cha đứng trước con |
| `vao.h0_thieu.khung.nghi` | (19, 4, 4) | float64 | m | gltf | ma trận xương→thế giới lúc nghỉ, M[i][j] hàng i cột j; cột 1 = hướng đầu→đuôi, cột 3 = đầu |
| `vao.h0_thieu.khung.dai` | (19,) | float64 | m | — | độ dài đầu→đuôi |
| `vao.h0_thieu.khung.dau` | (19, 3) | float64 | m | gltf | đầu xương lúc nghỉ |
| `vao.h0_thieu.khung.duoi` | (19, 3) | float64 | m | gltf | đuôi xương lúc nghỉ = đầu + cột1·dai |
| `vao.h0_thieu.khung.vrm_ten` | (18,) | <U13 | — | — | tên VRM (thứ tự dict Python) |
| `vao.h0_thieu.khung.vrm_xuong` | (18,) | int32 | — | — | chỉ số xương ứng vrm_ten |
| `vao.h0_thieu.khung.nghi_cuc_bo.t` | (19, 3) | float64 | m | gltf | tịnh tiến nghỉ so với cha (hệ cha; gốc: thế giới) |
| `vao.h0_thieu.khung.nghi_cuc_bo.r` | (19, 4) | float64 | — | gltf | quat nghỉ so với cha (x,y,z,w), w ≥ 0 |
| `vao.h0_thieu.khung.py.nghi` | (19, 4, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h0_thieu.khung.ten_ca` | () | <U8 | — | — | tên ca khung giả (xem bảng khung) |
| `vao.h0_thieu.khung.hat_giong` | (1,) | int32 | — | — | hạt RNG roll của khung_nguoi_gia |
| `vao.h0_thieu.khung.co_ngon` | (1,) | bool | — | — | khung có xương ngón tay / kết quả co_ngon |
| `vao.h0_thieu.khung.bo` | () | <U45 | — | — | tên VRM đã bỏ, ngăn bởi dấu phẩy (rỗng = không bỏ) |
| `vao.h0_thieu.dat_canh_tay.q_tg` | (61, 2, 4) | float64 | — | gltf | quaternion THẾ GIỚI (x,y,z,w) |
| `vao.h0_thieu.dat_canh_tay.py.q_tg` | (61, 2, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h0_thieu.dat_canh_tay.goc_gio` | (31,) | float64 | độ | — | góc giơ tay mục tiêu (từ buông thẳng) của khung 0..30 |
| `vao.h0_thieu.dat_canh_tay.ben` | (2,) | <U5 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `ra.goc_don.ket_qua` | (1000,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `ra.NGUONG_VAI` | (1,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `ra.MEM_VAI` | (1,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `ra.PHAN_DON` | (1,) | float64 | SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ) | — | hằng số / vô hướng (xem tên) |
| `ra.h0_ngon.dat_canh_tay.xoay` | (61, 53, 4) | float64 | — | xương | ChuyenDong.xoay SAU khi gọi (quat cục bộ (x,y,z,w), q nhân SAU xoay nghỉ, KHÔNG đổi trục) |
| `ra.h0_ngon.dat_canh_tay.tinh_tien` | (61, 53, 3) | float64 | m | gltf* | ChuyenDong.tinh_tien (hệ cha; xương gốc: hệ thế giới glTF) |
| `ra.h0_ngon.dat_canh_tay.the_gioi.dau` | (61, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đầu xương từng khung (F,B,3) |
| `ra.h0_ngon.dat_canh_tay.the_gioi.duoi` | (61, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đuôi xương từng khung = đầu + cột1(xoay)·dai |
| `ra.h0_ngon.dat_canh_tay.the_gioi.xoay` | (61, 53, 3, 3) | float64 | — | gltf | ma trận xoay xương→thế giới 3×3 từng khung (cột = 3 trục xương; = C·R_py) |
| `ra.h1_ngon.dat_canh_tay.xoay` | (61, 53, 4) | float64 | — | xương | ChuyenDong.xoay SAU khi gọi (quat cục bộ (x,y,z,w), q nhân SAU xoay nghỉ, KHÔNG đổi trục) |
| `ra.h1_ngon.dat_canh_tay.tinh_tien` | (61, 53, 3) | float64 | m | gltf* | ChuyenDong.tinh_tien (hệ cha; xương gốc: hệ thế giới glTF) |
| `ra.h1_ngon.dat_canh_tay.the_gioi.dau` | (61, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đầu xương từng khung (F,B,3) |
| `ra.h1_ngon.dat_canh_tay.the_gioi.duoi` | (61, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đuôi xương từng khung = đầu + cột1(xoay)·dai |
| `ra.h1_ngon.dat_canh_tay.the_gioi.xoay` | (61, 53, 3, 3) | float64 | — | gltf | ma trận xoay xương→thế giới 3×3 từng khung (cột = 3 trục xương; = C·R_py) |
| `ra.h0_thieu.dat_canh_tay.xoay` | (61, 19, 4) | float64 | — | xương | ChuyenDong.xoay SAU khi gọi (quat cục bộ (x,y,z,w), q nhân SAU xoay nghỉ, KHÔNG đổi trục) |
| `ra.h0_thieu.dat_canh_tay.tinh_tien` | (61, 19, 3) | float64 | m | gltf* | ChuyenDong.tinh_tien (hệ cha; xương gốc: hệ thế giới glTF) |
| `ra.h0_thieu.dat_canh_tay.the_gioi.dau` | (61, 19, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đầu xương từng khung (F,B,3) |
| `ra.h0_thieu.dat_canh_tay.the_gioi.duoi` | (61, 19, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đuôi xương từng khung = đầu + cột1(xoay)·dai |
| `ra.h0_thieu.dat_canh_tay.the_gioi.xoay` | (61, 19, 3, 3) | float64 | — | gltf | ma trận xoay xương→thế giới 3×3 từng khung (cột = 3 trục xương; = C·R_py) |

## xoay.npz  (0.897 MB, `_truc`=gltf)
hàm của bo_xuong/_dong_xoay.py; tiền tố <khung>. = khung giả

| khoá | shape | dtype | đơn vị | hệ | nghĩa |
|---|---|---|---|---|---|
| `vao.don_vi.v` | (300, 3) | float64 | m | gltf | điểm/vectơ thế giới |
| `vao.don_vi.py.v` | (300, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.don_vi.du_phong` | (3,) | float64 | — | gltf | hướng / vectơ |
| `vao.don_vi.py.du_phong` | (3,) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.huong.a` | (200, 3) | float64 | — | gltf | hướng / vectơ |
| `vao.huong.b` | (200, 3) | float64 | — | gltf | hướng / vectơ |
| `vao.huong.py.a` | (200, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.huong.py.b` | (200, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.truc_gap.d` | (200, 3) | float64 | — | gltf | hướng xương d của truc_gap |
| `vao.truc_gap.toi` | (200, 3) | float64 | — | gltf | hướng / vectơ |
| `vao.truc_gap.py.d` | (200, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.truc_gap.py.toi` | (200, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.q_truc.truc` | (200, 3) | float64 | — | gltf | hướng / vectơ |
| `vao.q_truc.py.truc` | (200, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.q_truc.goc` | (200,) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `vao.h0_ngon.khung.ten` | (53,) | <U13 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.h0_ngon.khung.cha` | (53,) | int32 | — | — | chỉ số cha (−1 = gốc), cha đứng trước con |
| `vao.h0_ngon.khung.nghi` | (53, 4, 4) | float64 | m | gltf | ma trận xương→thế giới lúc nghỉ, M[i][j] hàng i cột j; cột 1 = hướng đầu→đuôi, cột 3 = đầu |
| `vao.h0_ngon.khung.dai` | (53,) | float64 | m | — | độ dài đầu→đuôi |
| `vao.h0_ngon.khung.dau` | (53, 3) | float64 | m | gltf | đầu xương lúc nghỉ |
| `vao.h0_ngon.khung.duoi` | (53, 3) | float64 | m | gltf | đuôi xương lúc nghỉ = đầu + cột1·dai |
| `vao.h0_ngon.khung.vrm_ten` | (52,) | <U23 | — | — | tên VRM (thứ tự dict Python) |
| `vao.h0_ngon.khung.vrm_xuong` | (52,) | int32 | — | — | chỉ số xương ứng vrm_ten |
| `vao.h0_ngon.khung.nghi_cuc_bo.t` | (53, 3) | float64 | m | gltf | tịnh tiến nghỉ so với cha (hệ cha; gốc: thế giới) |
| `vao.h0_ngon.khung.nghi_cuc_bo.r` | (53, 4) | float64 | — | gltf | quat nghỉ so với cha (x,y,z,w), w ≥ 0 |
| `vao.h0_ngon.khung.py.nghi` | (53, 4, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h0_ngon.khung.ten_ca` | () | <U7 | — | — | tên ca khung giả (xem bảng khung) |
| `vao.h0_ngon.khung.hat_giong` | (1,) | int32 | — | — | hạt RNG roll của khung_nguoi_gia |
| `vao.h0_ngon.khung.co_ngon` | (1,) | bool | — | — | khung có xương ngón tay / kết quả co_ngon |
| `vao.h0_ngon.khung.bo` | () | <U1 | — | — | tên VRM đã bỏ, ngăn bởi dấu phẩy (rỗng = không bỏ) |
| `vao.h0_ngon.chi_so.ten_vrm` | (53,) | <U23 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.h0_ngon.xoay_the_gioi.q_tg` | (6, 53, 4) | float64 | — | gltf | quaternion THẾ GIỚI (x,y,z,w) |
| `vao.h0_ngon.xoay_the_gioi.py.q_tg` | (6, 53, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h0_ngon.dat_delta.cd_truoc.xoay` | (6, 53, 4) | float64 | — | xương | ChuyenDong.xoay TRƯỚC khi gọi hàm (quat cục bộ x,y,z,w, không đổi trục) |
| `vao.h0_ngon.dat_delta.cd_truoc.tinh_tien` | (6, 53, 3) | float64 | m | gltf* | ChuyenDong.tinh_tien TRƯỚC khi gọi hàm (hệ cha; gốc: thế giới glTF) |
| `vao.h0_ngon.dat_delta.xuong` | (8,) | int32 | — | — | chỉ số xương (mang điểm tì / được gọi hàm) |
| `vao.h0_ngon.dat_delta.D` | (6, 8, 3, 3) | float64 | — | gltf | ma trận xoay THẾ GIỚI 3×3 (độ lệch so với nghỉ) = C·D_py·Cᵀ |
| `vao.h0_ngon.dat_delta.py.D` | (6, 8, 3, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h0_ngon.dat_tinh_tien_tg.xuong` | (3,) | int32 | — | — | chỉ số xương (mang điểm tì / được gọi hàm) |
| `vao.h0_ngon.dat_tinh_tien_tg.v` | (6, 3, 3) | float64 | m | gltf | điểm/vectơ thế giới |
| `vao.h0_ngon.dat_tinh_tien_tg.py.v` | (6, 3, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h1_ngon.khung.ten` | (53,) | <U13 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.h1_ngon.khung.cha` | (53,) | int32 | — | — | chỉ số cha (−1 = gốc), cha đứng trước con |
| `vao.h1_ngon.khung.nghi` | (53, 4, 4) | float64 | m | gltf | ma trận xương→thế giới lúc nghỉ, M[i][j] hàng i cột j; cột 1 = hướng đầu→đuôi, cột 3 = đầu |
| `vao.h1_ngon.khung.dai` | (53,) | float64 | m | — | độ dài đầu→đuôi |
| `vao.h1_ngon.khung.dau` | (53, 3) | float64 | m | gltf | đầu xương lúc nghỉ |
| `vao.h1_ngon.khung.duoi` | (53, 3) | float64 | m | gltf | đuôi xương lúc nghỉ = đầu + cột1·dai |
| `vao.h1_ngon.khung.vrm_ten` | (52,) | <U23 | — | — | tên VRM (thứ tự dict Python) |
| `vao.h1_ngon.khung.vrm_xuong` | (52,) | int32 | — | — | chỉ số xương ứng vrm_ten |
| `vao.h1_ngon.khung.nghi_cuc_bo.t` | (53, 3) | float64 | m | gltf | tịnh tiến nghỉ so với cha (hệ cha; gốc: thế giới) |
| `vao.h1_ngon.khung.nghi_cuc_bo.r` | (53, 4) | float64 | — | gltf | quat nghỉ so với cha (x,y,z,w), w ≥ 0 |
| `vao.h1_ngon.khung.py.nghi` | (53, 4, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h1_ngon.khung.ten_ca` | () | <U7 | — | — | tên ca khung giả (xem bảng khung) |
| `vao.h1_ngon.khung.hat_giong` | (1,) | int32 | — | — | hạt RNG roll của khung_nguoi_gia |
| `vao.h1_ngon.khung.co_ngon` | (1,) | bool | — | — | khung có xương ngón tay / kết quả co_ngon |
| `vao.h1_ngon.khung.bo` | () | <U1 | — | — | tên VRM đã bỏ, ngăn bởi dấu phẩy (rỗng = không bỏ) |
| `vao.h1_ngon.chi_so.ten_vrm` | (53,) | <U23 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.h1_ngon.xoay_the_gioi.q_tg` | (6, 53, 4) | float64 | — | gltf | quaternion THẾ GIỚI (x,y,z,w) |
| `vao.h1_ngon.xoay_the_gioi.py.q_tg` | (6, 53, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h1_ngon.dat_delta.cd_truoc.xoay` | (6, 53, 4) | float64 | — | xương | ChuyenDong.xoay TRƯỚC khi gọi hàm (quat cục bộ x,y,z,w, không đổi trục) |
| `vao.h1_ngon.dat_delta.cd_truoc.tinh_tien` | (6, 53, 3) | float64 | m | gltf* | ChuyenDong.tinh_tien TRƯỚC khi gọi hàm (hệ cha; gốc: thế giới glTF) |
| `vao.h1_ngon.dat_delta.xuong` | (8,) | int32 | — | — | chỉ số xương (mang điểm tì / được gọi hàm) |
| `vao.h1_ngon.dat_delta.D` | (6, 8, 3, 3) | float64 | — | gltf | ma trận xoay THẾ GIỚI 3×3 (độ lệch so với nghỉ) = C·D_py·Cᵀ |
| `vao.h1_ngon.dat_delta.py.D` | (6, 8, 3, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h1_ngon.dat_tinh_tien_tg.xuong` | (3,) | int32 | — | — | chỉ số xương (mang điểm tì / được gọi hàm) |
| `vao.h1_ngon.dat_tinh_tien_tg.v` | (6, 3, 3) | float64 | m | gltf | điểm/vectơ thế giới |
| `vao.h1_ngon.dat_tinh_tien_tg.py.v` | (6, 3, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h0_thieu.khung.ten` | (19,) | <U10 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.h0_thieu.khung.cha` | (19,) | int32 | — | — | chỉ số cha (−1 = gốc), cha đứng trước con |
| `vao.h0_thieu.khung.nghi` | (19, 4, 4) | float64 | m | gltf | ma trận xương→thế giới lúc nghỉ, M[i][j] hàng i cột j; cột 1 = hướng đầu→đuôi, cột 3 = đầu |
| `vao.h0_thieu.khung.dai` | (19,) | float64 | m | — | độ dài đầu→đuôi |
| `vao.h0_thieu.khung.dau` | (19, 3) | float64 | m | gltf | đầu xương lúc nghỉ |
| `vao.h0_thieu.khung.duoi` | (19, 3) | float64 | m | gltf | đuôi xương lúc nghỉ = đầu + cột1·dai |
| `vao.h0_thieu.khung.vrm_ten` | (18,) | <U13 | — | — | tên VRM (thứ tự dict Python) |
| `vao.h0_thieu.khung.vrm_xuong` | (18,) | int32 | — | — | chỉ số xương ứng vrm_ten |
| `vao.h0_thieu.khung.nghi_cuc_bo.t` | (19, 3) | float64 | m | gltf | tịnh tiến nghỉ so với cha (hệ cha; gốc: thế giới) |
| `vao.h0_thieu.khung.nghi_cuc_bo.r` | (19, 4) | float64 | — | gltf | quat nghỉ so với cha (x,y,z,w), w ≥ 0 |
| `vao.h0_thieu.khung.py.nghi` | (19, 4, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h0_thieu.khung.ten_ca` | () | <U8 | — | — | tên ca khung giả (xem bảng khung) |
| `vao.h0_thieu.khung.hat_giong` | (1,) | int32 | — | — | hạt RNG roll của khung_nguoi_gia |
| `vao.h0_thieu.khung.co_ngon` | (1,) | bool | — | — | khung có xương ngón tay / kết quả co_ngon |
| `vao.h0_thieu.khung.bo` | () | <U45 | — | — | tên VRM đã bỏ, ngăn bởi dấu phẩy (rỗng = không bỏ) |
| `vao.h0_thieu.chi_so.ten_vrm` | (19,) | <U13 | — | — | tên (xương nguồn / VRM / loại ca / bên / khung) |
| `vao.h0_thieu.xoay_the_gioi.q_tg` | (6, 19, 4) | float64 | — | gltf | quaternion THẾ GIỚI (x,y,z,w) |
| `vao.h0_thieu.xoay_the_gioi.py.q_tg` | (6, 19, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h0_thieu.dat_delta.cd_truoc.xoay` | (6, 19, 4) | float64 | — | xương | ChuyenDong.xoay TRƯỚC khi gọi hàm (quat cục bộ x,y,z,w, không đổi trục) |
| `vao.h0_thieu.dat_delta.cd_truoc.tinh_tien` | (6, 19, 3) | float64 | m | gltf* | ChuyenDong.tinh_tien TRƯỚC khi gọi hàm (hệ cha; gốc: thế giới glTF) |
| `vao.h0_thieu.dat_delta.xuong` | (8,) | int32 | — | — | chỉ số xương (mang điểm tì / được gọi hàm) |
| `vao.h0_thieu.dat_delta.D` | (6, 8, 3, 3) | float64 | — | gltf | ma trận xoay THẾ GIỚI 3×3 (độ lệch so với nghỉ) = C·D_py·Cᵀ |
| `vao.h0_thieu.dat_delta.py.D` | (6, 8, 3, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `vao.h0_thieu.dat_tinh_tien_tg.xuong` | (3,) | int32 | — | — | chỉ số xương (mang điểm tì / được gọi hàm) |
| `vao.h0_thieu.dat_tinh_tien_tg.v` | (6, 3, 3) | float64 | m | gltf | điểm/vectơ thế giới |
| `vao.h0_thieu.dat_tinh_tien_tg.py.v` | (6, 3, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.don_vi.khong_du_phong` | (300, 3) | float64 | — | gltf | hướng / vectơ |
| `ra.don_vi.co_du_phong` | (300, 3) | float64 | — | gltf | hướng / vectơ |
| `ra.don_vi.py.khong_du_phong` | (300, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.don_vi.py.co_du_phong` | (300, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.huong.ket_qua` | (200, 3) | float64 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `ra.huong.py.ket_qua` | (200, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.truc_gap.truc` | (200, 3) | float64 | — | gltf | hướng / vectơ |
| `ra.truc_gap.py.truc` | (200, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.truc_gap.la_loi` | (200,) | bool | — | — | Python ném ValueError → kết quả NaN; Rust phải trả lỗi |
| `ra.q_truc.q` | (200, 4) | float64 | — | gltf | quaternion THẾ GIỚI (x,y,z,w) |
| `ra.q_truc.py.q` | (200, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.q_truc.mang.q` | (50, 4) | float64 | — | gltf | quaternion THẾ GIỚI (x,y,z,w) |
| `ra.q_truc.py.mang.q` | (50, 4) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.TRUOC` | (3,) | float64 | — | gltf | hướng / vectơ |
| `ra.TRAI` | (3,) | float64 | — | gltf | hướng / vectơ |
| `ra.LEN` | (3,) | float64 | — | gltf | hướng / vectơ |
| `ra.py.TRUOC` | (3,) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.py.TRAI` | (3,) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.py.LEN` | (3,) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.h0_ngon.chi_so.ket_qua` | (53,) | int32 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `ra.h0_ngon.dau_nghi` | (52, 3) | float64 | m | gltf | điểm/vectơ thế giới |
| `ra.h0_ngon.xoay_the_gioi.xoay` | (6, 53, 4) | float64 | — | xương | ChuyenDong.xoay SAU khi gọi (quat cục bộ (x,y,z,w), q nhân SAU xoay nghỉ, KHÔNG đổi trục) |
| `ra.h0_ngon.xoay_the_gioi.tinh_tien` | (6, 53, 3) | float64 | m | gltf* | ChuyenDong.tinh_tien (hệ cha; xương gốc: hệ thế giới glTF) |
| `ra.h0_ngon.xoay_the_gioi.the_gioi.dau` | (6, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đầu xương từng khung (F,B,3) |
| `ra.h0_ngon.xoay_the_gioi.the_gioi.duoi` | (6, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đuôi xương từng khung = đầu + cột1(xoay)·dai |
| `ra.h0_ngon.xoay_the_gioi.the_gioi.xoay` | (6, 53, 3, 3) | float64 | — | gltf | ma trận xoay xương→thế giới 3×3 từng khung (cột = 3 trục xương; = C·R_py) |
| `ra.h0_ngon.delta_cha.D` | (6, 53, 3, 3) | float64 | — | gltf | ma trận xoay THẾ GIỚI 3×3 (độ lệch so với nghỉ) = C·D_py·Cᵀ |
| `ra.h0_ngon.delta_cha.py.D` | (6, 53, 3, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.h0_ngon.dat_delta.xoay` | (6, 53, 4) | float64 | — | xương | ChuyenDong.xoay SAU khi gọi (quat cục bộ (x,y,z,w), q nhân SAU xoay nghỉ, KHÔNG đổi trục) |
| `ra.h0_ngon.dat_delta.tinh_tien` | (6, 53, 3) | float64 | m | gltf* | ChuyenDong.tinh_tien (hệ cha; xương gốc: hệ thế giới glTF) |
| `ra.h0_ngon.dat_delta.the_gioi.dau` | (6, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đầu xương từng khung (F,B,3) |
| `ra.h0_ngon.dat_delta.the_gioi.duoi` | (6, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đuôi xương từng khung = đầu + cột1(xoay)·dai |
| `ra.h0_ngon.dat_delta.the_gioi.xoay` | (6, 53, 3, 3) | float64 | — | gltf | ma trận xoay xương→thế giới 3×3 từng khung (cột = 3 trục xương; = C·R_py) |
| `ra.h0_ngon.dat_tinh_tien_tg.xoay` | (6, 53, 4) | float64 | — | xương | ChuyenDong.xoay SAU khi gọi (quat cục bộ (x,y,z,w), q nhân SAU xoay nghỉ, KHÔNG đổi trục) |
| `ra.h0_ngon.dat_tinh_tien_tg.tinh_tien` | (6, 53, 3) | float64 | m | gltf* | ChuyenDong.tinh_tien (hệ cha; xương gốc: hệ thế giới glTF) |
| `ra.h0_ngon.dat_tinh_tien_tg.the_gioi.dau` | (6, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đầu xương từng khung (F,B,3) |
| `ra.h0_ngon.dat_tinh_tien_tg.the_gioi.duoi` | (6, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đuôi xương từng khung = đầu + cột1(xoay)·dai |
| `ra.h0_ngon.dat_tinh_tien_tg.the_gioi.xoay` | (6, 53, 3, 3) | float64 | — | gltf | ma trận xoay xương→thế giới 3×3 từng khung (cột = 3 trục xương; = C·R_py) |
| `ra.h1_ngon.chi_so.ket_qua` | (53,) | int32 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `ra.h1_ngon.dau_nghi` | (52, 3) | float64 | m | gltf | điểm/vectơ thế giới |
| `ra.h1_ngon.xoay_the_gioi.xoay` | (6, 53, 4) | float64 | — | xương | ChuyenDong.xoay SAU khi gọi (quat cục bộ (x,y,z,w), q nhân SAU xoay nghỉ, KHÔNG đổi trục) |
| `ra.h1_ngon.xoay_the_gioi.tinh_tien` | (6, 53, 3) | float64 | m | gltf* | ChuyenDong.tinh_tien (hệ cha; xương gốc: hệ thế giới glTF) |
| `ra.h1_ngon.xoay_the_gioi.the_gioi.dau` | (6, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đầu xương từng khung (F,B,3) |
| `ra.h1_ngon.xoay_the_gioi.the_gioi.duoi` | (6, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đuôi xương từng khung = đầu + cột1(xoay)·dai |
| `ra.h1_ngon.xoay_the_gioi.the_gioi.xoay` | (6, 53, 3, 3) | float64 | — | gltf | ma trận xoay xương→thế giới 3×3 từng khung (cột = 3 trục xương; = C·R_py) |
| `ra.h1_ngon.delta_cha.D` | (6, 53, 3, 3) | float64 | — | gltf | ma trận xoay THẾ GIỚI 3×3 (độ lệch so với nghỉ) = C·D_py·Cᵀ |
| `ra.h1_ngon.delta_cha.py.D` | (6, 53, 3, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.h1_ngon.dat_delta.xoay` | (6, 53, 4) | float64 | — | xương | ChuyenDong.xoay SAU khi gọi (quat cục bộ (x,y,z,w), q nhân SAU xoay nghỉ, KHÔNG đổi trục) |
| `ra.h1_ngon.dat_delta.tinh_tien` | (6, 53, 3) | float64 | m | gltf* | ChuyenDong.tinh_tien (hệ cha; xương gốc: hệ thế giới glTF) |
| `ra.h1_ngon.dat_delta.the_gioi.dau` | (6, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đầu xương từng khung (F,B,3) |
| `ra.h1_ngon.dat_delta.the_gioi.duoi` | (6, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đuôi xương từng khung = đầu + cột1(xoay)·dai |
| `ra.h1_ngon.dat_delta.the_gioi.xoay` | (6, 53, 3, 3) | float64 | — | gltf | ma trận xoay xương→thế giới 3×3 từng khung (cột = 3 trục xương; = C·R_py) |
| `ra.h1_ngon.dat_tinh_tien_tg.xoay` | (6, 53, 4) | float64 | — | xương | ChuyenDong.xoay SAU khi gọi (quat cục bộ (x,y,z,w), q nhân SAU xoay nghỉ, KHÔNG đổi trục) |
| `ra.h1_ngon.dat_tinh_tien_tg.tinh_tien` | (6, 53, 3) | float64 | m | gltf* | ChuyenDong.tinh_tien (hệ cha; xương gốc: hệ thế giới glTF) |
| `ra.h1_ngon.dat_tinh_tien_tg.the_gioi.dau` | (6, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đầu xương từng khung (F,B,3) |
| `ra.h1_ngon.dat_tinh_tien_tg.the_gioi.duoi` | (6, 53, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đuôi xương từng khung = đầu + cột1(xoay)·dai |
| `ra.h1_ngon.dat_tinh_tien_tg.the_gioi.xoay` | (6, 53, 3, 3) | float64 | — | gltf | ma trận xoay xương→thế giới 3×3 từng khung (cột = 3 trục xương; = C·R_py) |
| `ra.h0_thieu.chi_so.ket_qua` | (19,) | int32 | rad (goc_dang_nghi, goc_gio: độ) | — | góc / kết quả vô hướng |
| `ra.h0_thieu.dau_nghi` | (18, 3) | float64 | m | gltf | điểm/vectơ thế giới |
| `ra.h0_thieu.xoay_the_gioi.xoay` | (6, 19, 4) | float64 | — | xương | ChuyenDong.xoay SAU khi gọi (quat cục bộ (x,y,z,w), q nhân SAU xoay nghỉ, KHÔNG đổi trục) |
| `ra.h0_thieu.xoay_the_gioi.tinh_tien` | (6, 19, 3) | float64 | m | gltf* | ChuyenDong.tinh_tien (hệ cha; xương gốc: hệ thế giới glTF) |
| `ra.h0_thieu.xoay_the_gioi.the_gioi.dau` | (6, 19, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đầu xương từng khung (F,B,3) |
| `ra.h0_thieu.xoay_the_gioi.the_gioi.duoi` | (6, 19, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đuôi xương từng khung = đầu + cột1(xoay)·dai |
| `ra.h0_thieu.xoay_the_gioi.the_gioi.xoay` | (6, 19, 3, 3) | float64 | — | gltf | ma trận xoay xương→thế giới 3×3 từng khung (cột = 3 trục xương; = C·R_py) |
| `ra.h0_thieu.delta_cha.D` | (6, 19, 3, 3) | float64 | — | gltf | ma trận xoay THẾ GIỚI 3×3 (độ lệch so với nghỉ) = C·D_py·Cᵀ |
| `ra.h0_thieu.delta_cha.py.D` | (6, 19, 3, 3) | float64 | như bản glTF | py | bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py` |
| `ra.h0_thieu.dat_delta.xoay` | (6, 19, 4) | float64 | — | xương | ChuyenDong.xoay SAU khi gọi (quat cục bộ (x,y,z,w), q nhân SAU xoay nghỉ, KHÔNG đổi trục) |
| `ra.h0_thieu.dat_delta.tinh_tien` | (6, 19, 3) | float64 | m | gltf* | ChuyenDong.tinh_tien (hệ cha; xương gốc: hệ thế giới glTF) |
| `ra.h0_thieu.dat_delta.the_gioi.dau` | (6, 19, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đầu xương từng khung (F,B,3) |
| `ra.h0_thieu.dat_delta.the_gioi.duoi` | (6, 19, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đuôi xương từng khung = đầu + cột1(xoay)·dai |
| `ra.h0_thieu.dat_delta.the_gioi.xoay` | (6, 19, 3, 3) | float64 | — | gltf | ma trận xoay xương→thế giới 3×3 từng khung (cột = 3 trục xương; = C·R_py) |
| `ra.h0_thieu.dat_tinh_tien_tg.xoay` | (6, 19, 4) | float64 | — | xương | ChuyenDong.xoay SAU khi gọi (quat cục bộ (x,y,z,w), q nhân SAU xoay nghỉ, KHÔNG đổi trục) |
| `ra.h0_thieu.dat_tinh_tien_tg.tinh_tien` | (6, 19, 3) | float64 | m | gltf* | ChuyenDong.tinh_tien (hệ cha; xương gốc: hệ thế giới glTF) |
| `ra.h0_thieu.dat_tinh_tien_tg.the_gioi.dau` | (6, 19, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đầu xương từng khung (F,B,3) |
| `ra.h0_thieu.dat_tinh_tien_tg.the_gioi.duoi` | (6, 19, 3) | float64 | m | gltf | VỊ TRÍ THẾ GIỚI đuôi xương từng khung = đầu + cột1(xoay)·dai |
| `ra.h0_thieu.dat_tinh_tien_tg.the_gioi.xoay` | (6, 19, 3, 3) | float64 | — | gltf | ma trận xoay xương→thế giới 3×3 từng khung (cột = 3 trục xương; = C·R_py) |
