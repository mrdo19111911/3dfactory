# Golden miền NGUỒN (khung) — `xuong/vang/nguon/` (sinh bởi `python xuong/vang_py/sinh_nguon_khung.py`, NGUON-6.2)
File xuong.vang (`ten_vrm`, `khung`, `da`, `dung`, `bx_ky_vong`, `tu_the_doi`): `_dinh_dang`="xuong.vang", `_phien_ban`=1, `_truc`,
`_mo_ta` (JSON: lệnh, NGÀY, seed, numpy, sha256/md5 mọi module bo_xuong/newcharmorph/vang_py đã nạp + antonia_e.npz
+ ghep.py (chỉ băm, không import) + tham_so_*.json; `tep_nguon[].duong_dan` TƯƠNG ĐỐI so với gốc dự án SP4_GOC,
vd `bo_xuong/tu_ncm.py`). Ghi `np.savez` không nén → cùng ngày + cùng nguồn = trùng byte.
`bx_nhan_vat`/`bx_chuyen_dong` do `bo_xuong.kieu.luu_*` ghi (`np.savez_compressed`, deflate, KHÔNG có khoá `_*`).
Chuỗi = `<U`; số/bool vô hướng trong vao/ra lưu shape (1,) (đọc phần tử 0). Ma trận (…,4,4) hàng-cột như numpy
(`M[i][j]` hàng i cột j; glam cột-chính → CHUYỂN VỊ). Cột 0 = X (trục gập), cột 1 = Y (đầu→đuôi), cột 2 = Z, cột 3 = đầu.
Quat (x,y,z,w). Mét, độ (ha_tay_do), radian.
**Hệ trục.** `_truc="py"`: z lên, mặt −y, +x = trái nhân vật (TRUOC = (0,−1,0), LEN = (0,0,1) trong luật).
`_truc="gltf"`: y lên, mặt +z; điểm (x,y,z) → (x, z, −y); nghi' = C4·nghi; quat cục bộ (xoay) KHÔNG đổi;
tinh_tien chỉ đổi ở xương gốc. Đổi trục chỉ hoán vị + đổi dấu → `doi_truc_nguoc_diem` khứ hồi đúng từng bit.
**Nguồn.** Chỉ `newcharmorph/du_lieu/antonia_e.npz` (mặc định `bo_xuong.ghep.nap_nguon`; KHÔNG phải antonia_d):
36 030 đỉnh, 54 xương (đã cha-trước-con), 250 khớp, ≤ 6 xương/đỉnh. Xương `goc` không có khớp đầu (tâm xoay nguồn
= gốc toạ độ ≠ đầu xương). LƯU Ý: kế hoạch 01_loi_nguon.md §1/§4, NGUON-2.2 ghi antonia_d; golden `dung` và
`tu_the_doi` dùng antonia_e → test NGUON-4.5/4.6 phải nạp antonia_e (người kiểm đo: với 385 thanh của makima/
nv_giap_tim_canh, d và e cho cùng kết quả — 324 thanh thêm của e mặc định 0).
**Đối xứng (Python, khung.npz):** X_trái = −G·X_phải (G = diag(−1,1,1)): h0 lệch 0 (đúng từng bit); h45 lệch tới
1.01e-4 (shoulder/upper_arm; đầu xương lệch 1.9e-5) vì hạ tay bằng LBS nguồn không gương tuyệt đối → ngưỡng 1e-6
của NGUON-4.3 chỉ áp được ở hạ tay 0°; ở 45° Python tự lệch 1,01e-4.
**Báo cáo dung:** `BaoCaoDung.thanh_da_kep` của Rust (giá trị thanh SAU kẹp) ứng với khoá golden `thanh_da_ap`;
khoá golden `thanh_da_kep` là CỜ bool (True = giá trị bị kẹp).
**CSR da (bx_ky_vong):** bỏ ô theo điều kiện w ≤ 0 (giữ w > 0, như `_sinh_loi_fk._csr`): bx_nhan_vat có 12 ô
w = −5,55e-17 (đỉnh 228–239) → 408 ô; bỏ theo w ≠ 0 sẽ ra 420 ô (SAI).
**Rust dựng lại đầu vào.** ten_vrm/khung/da: mọi đầu vào nằm trong `vao.*`. dung: Rust tự nạp antonia_e.npz
(`doc_ncm::nap`) + `newcharmorph/du_lieu/<vao.<p>.tep>` (chỉ dùng `ThamSo.gia_tri`; `vao.<p>.thanh_*` để đối chiếu),
rồi `dung::tu_newcharmorph(nv, P, TuyChonDung{ha_tay_do, so_xuong_moi_dinh})`. bx: `doc_bo_xuong::nap_nhan_vat`
(`bx_nhan_vat.npz`), `nap_chuyen_dong` (`bx_chuyen_dong.npz`) rồi so `bx_ky_vong.npz`. tu_the_doi: Rust dựng
`dung::tu_newcharmorph(antonia_e, makima, {ha_tay_do: 0, so_xuong_moi_dinh: 0})`, mỗi tư thế t<i> dựng
BTreeMap{vao.t<i>.ten[j] → vao.t<i>.goc_py[j]} rồi `tu_the_doi::sang_chuyen_dong`, so ra.t<i>.xoay/tinh_tien, và
`xuong_kieu::lbs` tại đỉnh `vao.mau` so ra.t<i>.dinh_dat_tu_the ≤ 2e-5 m.

## ten_vrm.npz — `bo_xuong.ten_vrm` + `tu_ncm._sai_cay_vrm`, `_truc=py` (không có toạ độ). <ca>: antonia (54 xương nguồn), rigify_goc (65, có mắt/hàm, có xương không tên VRM: root/palm/heel/breast/pelvis), thieu_chest (rigify_goc bỏ spine.002/.003), thieu_mat (bỏ eye.L/R), thieu_bat_buoc (antonia bỏ head, foot.L; con nối lên ông), sai_cay (antonia, shoulder.L/R gắn vào goc)
| khoá | shape | dtype | ý nghĩa |
|---|---|---|---|
| `vao.<ca>.ten` | (54,) / (65,) / (63,) / (52,) | <U14/<U13 | tên xương (cha trước con) |
| `vao.<ca>.cha` | (54,) / (65,) / (63,) / (52,) | int32 | chỉ số cha, gốc −1 |
| `ra.bang.ten_vrm` | (55,) | <U23 | TEN_VRM: 55 tên VRM 1.0 theo thứ tự bảng |
| `ra.bang.bat_buoc` | (15,) | <U13 | BAT_BUOC: 15 tên |
| `ra.<ca>.vrm_ten` | (52,) / (55,) / (53,) / (50,) | <U23 | khoá của anh_xa(ten) THEO THỨ TỰ TEN_VRM |
| `ra.<ca>.vrm_nguon` | (52,) / (55,) / (53,) / (50,) | <U13 | tên nguồn tương ứng |
| `ra.<ca>.vrm_xuong` | (52,) / (55,) / (53,) / (50,) | int32 | chỉ số xương nguồn tương ứng |
| `ra.<ca>.thieu_bat_buoc` | (0,) / (2,) | <U1/<U8 | thieu_bat_buoc (thứ tự BAT_BUOC) |
| `ra.<ca>.thieu_tuy_chon` | (3,) / (0,) / (2,) | <U8/<U1/<U10 | thieu_tuy_chon (thứ tự TEN_VRM) |
| `ra.<ca>.sai_cay` | (0,) / (2,) | <U1/<U34 | chuỗi "<con> không nằm dưới <trên>", xét theo cặp (hips,spine),(hips,leftUpperLeg),(hips,rightUpperLeg),(spine,head),(spine,leftUpperArm),(spine,rightUpperArm) |

## khung.npz — `bo_xuong._tu_ncm_khung` (hệ Python, f64; so ≤ 1e-9). SAT = 1e-5, SIN_GAP = sin 15°, COS_SONG_SONG = 0.7
| khoá | shape | dtype | ý nghĩa |
|---|---|---|---|
| `vao.thu_tu.<ca>.cha` | (54,) / (8,) / (3,) / (4,) | int32 | <ca>: dung (Antonia, đã đúng → giữ), cha_sau_con (tay), tron (Antonia xáo, gốc ở đầu), vong_2, vong_3 (vòng lặp) |
| `vao.antonia_h<h>.ten` | (54,) | <U14 | 54 tên xương |
| `vao.antonia_h<h>.cha` | (54,) | int32 | cha (đã cha-trước-con, thu_tu = đơn vị) |
| `vao.antonia_h<h>.khop_dau` | (54,) | int32 | chỉ số khớp đầu, −1 = không có |
| `vao.antonia_h<h>.khop_duoi` | (54,) | int32 | chỉ số khớp đuôi, −1 |
| `vao.antonia_h<h>.c` | (250, 3) | float64 | khớp (J,3) = khop_tu_luoi(xuong, lưới tham số MẶC ĐỊNH đã hạ tay h° bằng LBS nguồn) |
| `vao.antonia_h<h>.ha_tay_do` | (1,) | float64 | 0 hoặc 45 (độ) |
| `vao.suy_bien.<ca>.cha` | (4,) / (6,) / (5,) | int32 | <ca>: thang (xích thẳng hàng → luật 3), song_song (3 ngón ∥ → luật 2), khong_cha (4 gốc, xương 1 dọc −y → trục phụ trùng, nhánh dự phòng), truc_trung (gập trong mặt xz → Z ⟂ trước → ngả lên; X cha ∥ Y → luật 4 + dự phòng) |
| `vao.suy_bien.<ca>.dau` | (4, 3) / (6, 3) / (5, 3) | float64 | đầu (m) |
| `vao.suy_bien.<ca>.duoi` | (4, 3) / (6, 3) / (5, 3) | float64 | đuôi (m) |
| `ra.thu_tu.<ca>.ket_qua` | (54,) / (8,) | int32 | thu_tu_cha_truoc: chỉ số CŨ xếp cha trước (từng tầng, giữ thứ tự gốc); không có khi lỗi |
| `ra.thu_tu.<ca>.loi` | (1,) | bool | True = Python ném ValueError (vòng lặp) → Rust trả lỗi |
| `ra.antonia_h<h>.dau` | (54, 3) | float64 | dau_duoi → đầu |
| `ra.antonia_h<h>.duoi` | (54, 3) | float64 | đuôi |
| `ra.antonia_h<h>.tam` | (54, 3) | float64 | tâm xoay nguồn |
| `ra.antonia_h<h>.nghi` | (54, 4, 4) | float64 | dung_nghi (= tu_newcharmorph(nguon, None, ha_tay_do=h).khung.nghi, đã tự kiểm bằng tuyệt đối) |
| `ra.antonia_h<h>.dai` | (54,) | float64 | ‖duoi − dau‖ |
| `ra.antonia_h<h>.luat` | (54,) | int32 | luật trục gập đã áp: 1 khớp gập (≥ 15°), 2 dải song song, 3 thừa hưởng X cha, 4 mặc định (Z = −y) |
| `ra.antonia_h<h>.x_gap` | (54, 3) | float64 | X do luật 1–3 trả (trước khi tính Z); NaN nếu luật 4 |
| `ra.antonia_h<h>.dau_z` | (54,) | int32 | −1 = _chon_dau đã đảo Z = X×Y, +1 = giữ, 0 = luật 4 (không chọn dấu) |
| `ra.suy_bien.<ca>.nghi` | (4, 4, 4) / (6, 4, 4) / (5, 4, 4) | float64 | dung_nghi |
| `ra.suy_bien.<ca>.dai` | (4,) / (6,) / (5,) | float64 |  |
| `ra.suy_bien.<ca>.luat` | (4,) / (6,) / (5,) | int32 | như trên |
| `ra.suy_bien.<ca>.x_gap` | (4, 3) / (6, 3) / (5, 3) | float64 |  |
| `ra.suy_bien.<ca>.dau_z` | (4,) / (6,) / (5,) | int32 |  |

## da.npz — `bo_xuong.tu_ncm.da_tu_csr`. <ca>: antonia (CSR da nguồn, doi_chi_so = None), hoa (300 hàng tự dựng, 1..10 xương, 1/3 hàng bằng nhau hết, 1/3 trùng một phần; doi_chi_so = hoán vị 30). `_truc=py`
| khoá | shape | dtype | ý nghĩa |
|---|---|---|---|
| `vao.<ca>.con_tro` | (36031,) / (301,) | int64 | CSR theo đỉnh |
| `vao.<ca>.xuong` | (56600,) / (1658,) | int32 | chỉ số xương (thứ tự CSR quyết định hoà) |
| `vao.<ca>.trong_so` | (56600,) / (1658,) | float64 | trọng số f64 (> 0) |
| `vao.<ca>.doi_chi_so` | (30,) | int32 | doi[cũ] = mới (chỉ ca hoa) |
| `ra.<ca>.k<K>.chi_so` | (36030, 6) / (36030, 4) / (36030, 8) / (300, 10) … | int32 | Da.chi_so: sắp giảm ỔN ĐỊNH (argsort(−w, stable)), giữ K; ô có trọng số 0 → 0. K=0: rộng = max xương/đỉnh (antonia 6, hoa 10) |
| `ra.<ca>.k<K>.trong_so` | (36030, 6) / (36030, 4) / (36030, 8) / (300, 10) … | float32 | Da.trong_so f32: chuẩn hoá Σ=1 trước cắt, cắt, chuẩn hoá lại (f64) rồi ép f32 |
| `ra.<ca>.k<K>.cat_k4` | (1,) | float64 | max theo đỉnh phần trọng số (đã chuẩn hoá) bị cắt khi giữ 4 |
| `ra.<ca>.k<K>.cat_k8` | (1,) | float64 | giữ 8 |
| `ra.<ca>.k<K>.cat` | (1,) | float64 | cat[K] (K=0 → 0) |

## dung.npz — `tu_newcharmorph(antonia_e, ThamSo.gia_tri, ha_tay_do=h, so_xuong_moi_dinh=K)` (= ghep.dung_nguoi bỏ phu/mat/động tác), `_truc=gltf`. <p>: makima (tham_so_makima.json), nv_giap_tim_canh (tham_so_nv_giap_tim_canh.json); <h> ∈ {0,45}; <K> ∈ {0,8}. Mảng lớn KHÔNG lặp (xem dưới)
| khoá | shape | dtype | ý nghĩa |
|---|---|---|---|
| `vao.<p>.tep` | () | <U19/<U29 | tên file tham số trong newcharmorph/du_lieu/ |
| `vao.<p>.thanh_ten` | (385,) | <U29 | 385 tên thanh (thứ tự json) |
| `vao.<p>.thanh_gia_tri` | (385,) | float64 | giá trị json (chưa kẹp) |
| `ra.<p>.h<h>.dinh` | (36030, 3) | float64 | đỉnh nghỉ (glTF, f64) — CHUNG cho mọi K (tự kiểm bằng tuyệt đối) |
| `ra.da.k<K>.chi_so` | (36030, 6) / (36030, 8) | int32 | Da (N,K') — CHUNG cho mọi (p,h) (da không phụ thuộc tham số/hạ tay; tự kiểm). K=0 → K'=6 |
| `ra.da.k<K>.trong_so` | (36030, 6) / (36030, 8) | float32 | f32 |
| `ra.khung.ten` | (54,) | <U14 | 54 tên xương — chung mọi ca |
| `ra.khung.cha` | (54,) | int32 | cha — chung mọi ca |
| `ra.<p>.h<h>.k<K>.nghi` | (54, 4, 4) | float64 | khung.nghi glTF = C4·nghi_py |
| `ra.<p>.h<h>.k<K>.nghi_py` | (54, 4, 4) | float64 | khung.nghi hệ Python |
| `ra.<p>.h<h>.k<K>.dai` | (54,) | float64 | khung.dai |
| `ra.<p>.h<h>.k<K>.vrm_ten` | (52,) | <U23 | khung.ten_vrm khoá (thứ tự TEN_VRM) |
| `ra.<p>.h<h>.k<K>.vrm_nguon` | (52,) | <U13 | tên xương tương ứng |
| `ra.<p>.h<h>.k<K>.tam_xoay.co` | (54,) | bool | True = xương có tâm xoay nguồn ≠ đầu (meta tam_xoay_nguon; antonia: chỉ goc) |
| `ra.<p>.h<h>.k<K>.tam_xoay.diem` | (54, 3) | float64 | tâm xoay (glTF); 0 khi co = False |
| `ra.<p>.h<h>.k<K>.bao_cao.ha_tay_do` | (1,) | float64 | BaoCaoDung |
| `ra.<p>.h<h>.k<K>.bao_cao.so_xuong` | (1,) | int64 |  |
| `ra.<p>.h<h>.k<K>.bao_cao.so_xuong_moi_dinh` | (1,) | int64 | = K |
| `ra.<p>.h<h>.k<K>.bao_cao.so_xuong_moi_dinh_nguon` | (1,) | int64 | 6 |
| `ra.<p>.h<h>.k<K>.bao_cao.cat_k4` | (1,) | float64 |  |
| `ra.<p>.h<h>.k<K>.bao_cao.cat_k8` | (1,) | float64 |  |
| `ra.<p>.h<h>.k<K>.bao_cao.cat` | (1,) | float64 | cat[K] |
| `ra.<p>.h<h>.k<K>.bao_cao.vrm_thieu_bat_buoc` | (0,) | <U1 |  |
| `ra.<p>.h<h>.k<K>.bao_cao.vrm_sai_cay` | (0,) | <U1 |  |
| `ra.<p>.thanh_da_ap` | (385,) | float64 | giá trị sau kẹp [nho_nhat, lon_nhat] (meta.thanh) |
| `ra.<p>.thanh_da_kep` | (385,) | bool | True = bị kẹp |

## bx_nhan_vat.npz — `bo_xuong.kieu.luu_nhan_vat(gia.nhan_vat_gia())`, hệ PYTHON (Rust đổi trục khi nạp)
| khoá | shape | dtype | ý nghĩa |
|---|---|---|---|
| `dinh` | (300, 3) | float64 |  |
| `tam` | (576, 3) | int32 |  |
| `cha` | (4,) | int32 |  |
| `nghi` | (4, 4, 4) | float64 |  |
| `dai` | (4,) | float64 |  |
| `da_chi_so` | (300, 4) | int32 | Da (N,K) có ô đệm (0, 0.0) |
| `da_trong_so` | (300, 4) | float32 | f32 |
| `json` | () | <U207 | {ten, lop, ten_vrm, hinh} (chuỗi JSON) |
| `meta_khung` | () | <U2 | JSON |
| `meta` | () | <U16 | JSON |
| `hinh_0_chi_so` | (72,) | int32 | nút gạt thứ 0 theo json.hinh |
| `hinh_0_delta` | (72, 3) | float32 | f32, hệ Python |

`json` = `{"ten": ["goc", "canh_tay", "cang_tay", "ban_tay"], "lop": ["chinh", "chinh", "chinh", "chinh"], "ten_vrm": {"leftUpperArm": "canh_tay", "leftLowerArm": "cang_tay", "leftHand": "ban_tay"}, "hinh": ["phinh"]}`

## bx_chuyen_dong.npz — `bo_xuong.kieu.luu_chuyen_dong(cd)`: cd = gia.chuyen_dong_gia(nv,16) + tinh_tien goc (0.1 sin t, 0.05 t/2π, 0.02 cos t) + tinh_tien cang_tay sin t·(0.01, 0, 0.005); hệ Python
| khoá | shape | dtype | ý nghĩa |
|---|---|---|---|
| `xoay` | (16, 4, 4) | float64 | (F,B,4) hệ xương |
| `tinh_tien` | (16, 4, 3) | float64 | (F,B,3) hệ cha; gốc: thế giới Python |
| `json` | () | <U59 | {ten, fps, lap, hinh} |
| `meta` | () | <U74 | JSON |
| `hinh_0` | (16,) | float64 | giá trị nút gạt json.hinh[0] (F,) |

`json` = `{"ten": "gia", "fps": 30.0, "lap": true, "hinh": ["phinh"]}`

## bx_ky_vong.npz — giá trị `doc_bo_xuong` phải trả, `_truc=gltf` (≤ 1e-6; tên/chỉ số tuyệt đối). Đổi trục = `_sinh_loi_fk.doi_truc_nv/doi_truc_cd`
| khoá | shape | dtype | ý nghĩa |
|---|---|---|---|
| `vao.tep_nhan_vat` | () | <U15 | file vào |
| `vao.tep_chuyen_dong` | () | <U18 | file vào |
| `ra.nv.dinh` | (300, 3) | float64 | glTF |
| `ra.nv.tam` | (576, 3) | int32 | tam giác |
| `ra.nv.khung.ten` | (4,) | <U8 |  |
| `ra.nv.khung.cha` | (4,) | int32 |  |
| `ra.nv.khung.nghi` | (4, 4, 4) | float64 | C4·nghi |
| `ra.nv.khung.dai` | (4,) | float64 |  |
| `ra.nv.khung.lop` | (4,) | <U5 | toàn "chinh" |
| `ra.nv.khung.vrm_ten` | (3,) | <U12 |  |
| `ra.nv.khung.vrm_nguon` | (3,) | <U8 |  |
| `ra.nv.khung.vrm_xuong` | (3,) | int32 | chỉ số xương của vrm_nguon |
| `ra.nv.da.chi_so` | (300, 4) | int32 | Da (N,K) y nguyên file |
| `ra.nv.da.trong_so` | (300, 4) | float32 |  |
| `ra.nv.da.con_tro` | (301,) | int32 | CSR bỏ ô w ≤ 0 (giữ w > 0; 12 ô −5,55e-17 bị bỏ → 408 ô), giữ thứ tự giảm dần |
| `ra.nv.da.xuong` | (408,) | int32 |  |
| `ra.nv.da.trong_so_csr` | (408,) | float32 | f32 |
| `ra.nv.meta` | () | <U16 | JSON |
| `ra.nv.meta_khung` | () | <U2 | JSON (bỏ khoá `_*`) |
| `ra.cd.ten` | () | <U3 |  |
| `ra.cd.fps` | (1,) | float64 |  |
| `ra.cd.lap` | (1,) | bool |  |
| `ra.cd.xoay` | (16, 4, 4) | float64 | KHÔNG đổi |
| `ra.cd.tinh_tien` | (16, 4, 3) | float64 | chỉ xương gốc (goc) đổi trục; cang_tay giữ nguyên |
| `ra.cd.meta` | () | <U74 |  |
| `ra.fk.the_gioi` | (16, 4, 4, 4) | float64 | dong_hoc.the_gioi trên bản glTF (F,B,4,4); = C4·the_gioi_py ≤ 1e-15 |
| `ra.fk.dinh` | (16, 300, 3) | float64 | LBS (có nút gạt) mỗi khung, glTF |
| `ra.nv.hinh.phinh.chi_so` | (72,) | int32 |  |
| `ra.nv.hinh.phinh.delta` | (72, 3) | float32 | delta glTF (f32 = f32(đổi trục(f32 Python)), đúng từng bit) |
| `ra.cd.hinh.phinh` | (16,) | float64 |  |
| `ra.nv.hinh_ten` | (1,) | <U5 |  |
| `ra.cd.hinh_ten` | (1,) | <U5 |  |

## tu_the_doi.npz — NGUON-4.6, `_truc=gltf`, < 2 MB. Nhân vật: tu_newcharmorph(antonia_e, makima.gia_tri, ha_tay_do=0, K=0). Tư thế t0..t4 (trục-góc THẾ GIỚI Python, rad, quanh khớp đầu nguồn; `goc` quanh gốc toạ độ): t0 chỉ goc 35° (lệch tâm → tịnh tiến gốc); t1 mọi xương ≤ 40°; t2 tay/chân/cột sống chọn tay; t3 nửa số xương ≤ 40°; t4 mọi xương ≤ 10° + goc 40°. Kỳ vọng = tu_ncm.tu_the_sang_chuyen_dong rồi đổi trục (`doi_truc_cd`)
| khoá | shape | dtype | ý nghĩa |
|---|---|---|---|
| `vao.tep` | () | <U19 | file tham số |
| `vao.ha_tay_do` | (1,) | float64 | 0 |
| `vao.so_xuong_moi_dinh` | (1,) | int64 | 0 (không cắt da) |
| `vao.mau` | (4000,) | int32 | chỉ số đỉnh lấy mẫu (4000, tăng dần, seed 606) |
| `vao.t<i>.ten` | (1,) / (54,) / (9,) / (27,) | <U3/<U14/<U11 | tên xương trong tư thế (sắp tăng = thứ tự BTreeMap) |
| `vao.t<i>.goc_py` | (1, 3) / (54, 3) / (9, 3) / (27, 3) | float64 | trục-góc hệ Python (đầu vào `sang_chuyen_dong`) |
| `vao.t<i>.goc_gltf` | (1, 3) / (54, 3) / (9, 3) / (27, 3) | float64 | = C·goc_py (tham khảo) |
| `ra.khung.ten` | (54,) | <U14 | 54 tên (thứ tự xương của ChuyenDong) |
| `ra.khung.cha` | (54,) | int32 |  |
| `ra.khung.nghi` | (54, 4, 4) | float64 | nghi glTF |
| `ra.tam_xoay.co` | (54,) | bool | chỉ goc |
| `ra.tam_xoay.diem` | (54, 3) | float64 | tâm xoay glTF (goc: gốc toạ độ) |
| `ra.dinh_nghi_mau` | (4000, 3) | float64 | đỉnh nghỉ glTF tại vao.mau |
| `ra.t<i>.xoay` | (1, 54, 4) | float64 | ChuyenDong.xoay (1,B,4) (x,y,z,w) hệ xương — đổi trục không làm đổi |
| `ra.t<i>.tinh_tien` | (1, 54, 3) | float64 | (1,B,3); chỉ xương có tâm lệch (goc) ≠ 0; gốc ở hệ thế giới glTF |
| `ra.t<i>.dinh_dat_tu_the` | (4000, 3) | float64 | newcharmorph.tu_the.dat_tu_the(xuong nguồn, đỉnh nghỉ, tư thế) glTF tại vao.mau |
| `ra.t<i>.dinh_lbs` | (4000, 3) | float64 | bo_xuong.dong_hoc.lbs(nv, ChuyenDong kỳ vọng) glTF tại vao.mau |
| `ra.t<i>.lech_lbs_max` | (1,) | float64 | max‖dinh_lbs − dinh_dat_tu_the‖ trên MỌI đỉnh (Python, tự kiểm ≤ 2e-5) |

## Băm (sinh cùng lần chạy; khác ngày chỉ `_mo_ta` đổi)
| file | byte | md5 |
|---|---|---|
| ten_vrm.npz | 101538 | 0aca64921dbeb7617caba8bdda728e4e |
| khung.npz | 90373 | 4d8c2d4e6b7fc88df5721d45a034fc41 |
| da.npz | 6255204 | e3aa9346c395ccff5fcaf23997ea5666 |
| dung.npz | 7852350 | c20d090df1f0dbf4f6823abb63a46dbf |
| bx_nhan_vat.npz | 5591 | 1fab65e32f59be1b67c221cc15b4ae3c |
| bx_chuyen_dong.npz | 2016 | a2847865a51f639c8c00a07aadbcf528 |
| bx_ky_vong.npz | 179939 | c120e73ff1bf22391f03858dc905a43c |
| tu_the_doi.npz | 1150208 | 95eca90fc6346b034f525e2ffee35a51 |
