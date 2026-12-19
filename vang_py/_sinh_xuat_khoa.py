"""Viết xuong/vang/xuat/KHOA.md: quy ước + bảng mọi khoá (mẫu tên, dtype THẬT đọc từ file, shape, ý nghĩa) + bảng ca."""
from __future__ import annotations

import re
from pathlib import Path

import numpy as np

DAU = """# Golden miền XUAT — `xuong/vang/xuat/` (sinh bởi `python xuong/vang_py/sinh_xuat.py`; bảng tự sinh)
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
"""

Y = {
    "vao.dinh": ("(N,3)", "đỉnh nghỉ, = C·đỉnh_py"), "vao.tam": ("(T,3)", "tam giác"),
    "vao.khung.ten": ("(B,)", "tên xương, cha trước con"), "vao.khung.cha": ("(B,)", "cha, gốc = −1"),
    "vao.khung.nghi": ("(B,4,4)", "xương→thế giới lúc nghỉ = C4·nghi_py (cột 1 = hướng đầu→đuôi)"),
    "vao.khung.dai": ("(B,)", "dài xương"), "vao.khung.lop": ("(B,)", "lớp xương (toàn \"chinh\")"),
    "vao.khung.vrm_ten": ("(V,)", "tên VRM (thứ tự dict Python) — chỉ gia, nguoi_k8"),
    "vao.khung.vrm_xuong": ("(V,)", "chỉ số xương ứng vrm_ten"),
    "vao.da.con_tro": ("(N+1,)", "da CSR (bỏ ô trọng số 0, giữ thứ tự hàng của Da Python = giảm dần)"),
    "vao.da.xuong": ("(nnz,)", "chỉ số xương"), "vao.da.trong_so": ("(nnz,)", "trọng số f32 của Da Python"),
    "vao.tham_so.so_xuong_moi_dinh": ("(1,)", "K truyền cho bộ ghi (0 = đủ dùng = max(4, bội 4 ≥ số xương/đỉnh))"),
    "vao.tham_so.hinh": ("(1,)", "ghi nút gạt (luôn True)"), "vao.tham_so.ten": ("()", "tên lưới/nút lưới"),
    "vao.cd.so": ("(1,)", "số chuyển động"),
    "vao.hinh.ten": ("(H,)", "tên nút gạt theo thứ tự (= thứ tự morph target); không có khi H = 0"),
    "vao.hinh.<t>.chi_so": ("(m,)", "đỉnh của nút gạt thưa, tăng dần"),
    "vao.hinh.<t>.delta": ("(m,3)", "delta = C·delta_py"),
    "vao.cd<i>.ten": ("()", "tên chuyển động (= tên animation)"), "vao.cd<i>.fps": ("(1,)", "khung/giây"),
    "vao.cd<i>.lap": ("(1,)", "cờ lặp"), "vao.cd<i>.xoay": ("(F,B,4)", "xoay lệch hệ xương, KHÔNG đổi trục (có thể w<0)"),
    "vao.cd<i>.tinh_tien": ("(F,B,3)", "tịnh tiến lệch; chỉ xương gốc đã đổi trục"),
    "vao.cd<i>.hinh_ten": ("(h,)", "tên nút gạt có giá trị trong chuyển động"),
    "vao.cd<i>.hinh.<t>": ("(F,)", "giá trị nút gạt theo khung"),
    "ra.nut.ten": ("(Nn,)", "tên nút: 0..B−1 xương, [B = goc_chung nếu nhiều gốc], cuối = lưới"),
    "ra.nut.t": ("(Nn,3)", "translation cục bộ lúc nghỉ, quy ước Rust (goc_chung/lưới = 0)"),
    "ra.nut.r": ("(Nn,4)", "rotation cục bộ (x,y,z,w), w ≥ 0 (ma_tran_thanh_q), q ≡ −q; scale luôn 1 (không ghi)"),
    "ra.nut.con_tro": ("(Nn+1,)", "CSR children"), "ra.nut.con": ("(Nn−1,)", "children theo đúng thứ tự Python"),
    "ra.nut.goc_scene": ("(s,)", "scenes[0].nodes"), "ra.nut.goc_chung": ("(1,)", "có nút goc_chung"),
    "ra.nut.luoi": ("(1,)", "chỉ số nút lưới (mesh 0, skin 0, không TRS)"),
    "ra.skin.skeleton": ("(1,)", "skin.skeleton"), "ra.skin.khop_nut": ("(B,)", "skin.joints = 0..B−1"),
    "ra.ibm": ("(B,4,4)", "inverseBind quy ước Rust = nghi_r⁻¹, hàng cuối (0,0,0,1); f64 (GLB ghi f32)"),
    "ra.phap_tuyen": ("(N,3)", "pháp tuyến đỉnh theo diện tích trên vao.dinh, đỉnh lẻ → (0,1,0); f64"),
    "ra.luoi.nghi": ("(N,3)", "POSITION (f32) = lưới nghỉ"),
    "ra.luoi.ha<i>": ("(F,N,3)", "lưới mọi khung = C·dong_hoc.lbs(da GỐC, chưa cắt), f32"),
    "ra.luoi_cat.ha<i>": ("(F,N,3)", "chỉ ca da bị cắt: lbs với bảng K đã cắt (= cái GLB thật sự cho), f32"),
    "ra.da.khop": ("(N,K)", "JOINTS_0..n ghép (đọc từ GLB): sắp ổn định giảm, ô trọng số 0 → khớp 0"),
    "ra.da.trong_so": ("(N,K)", "WEIGHTS ghép (f32 từ GLB), Σ = 1 sau khi cắt"),
    "ra.da.K": ("(1,)", "K thực ghi (bội 4)"), "ra.da.cat": ("(1,)", "phần trọng số bị cắt lớn nhất (0 = không cắt)"),
    "ra.da.kieu_khop": ("()", "\"ubyte\" (≤255 xương) hoặc \"ushort\""),
    "ra.hinh.<t>.dac": ("(N,3)", "morph target POSITION đặc (f32, đọc từ GLB)"),
    "ra.ha<i>.ten": ("()", "tên animation"), "ra.ha<i>.t": ("(F,)", "trục thời gian chung = khung/fps (f32)"),
    "ra.ha<i>.xoay.xuong": ("(nx,)", "xương có kênh rotation (tăng dần; max ‖xoay.xyz‖∞ > 1e-7; animation rỗng → [0])"),
    "ra.ha<i>.xoay.gia_tri": ("(nx,F,4)", "rotation tuyệt đối quy ước Rust, chuẩn hoá, cùng bán cầu giữa các khung"),
    "ra.ha<i>.tinh_tien.xuong": ("(nt,)", "xương có kênh translation (‖tinh_tien‖∞ > 1e-9)"),
    "ra.ha<i>.tinh_tien.gia_tri": ("(nt,F,3)", "translation tuyệt đối quy ước Rust"),
    "ra.ha<i>.hinh.gia_tri": ("(F,H)", "kênh weights (chỉ khi so_kenh_hinh = 1); GLB ghi phẳng F·H"),
    "ra.ha<i>.so_kenh_xoay": ("(1,)", ""), "ra.ha<i>.so_kenh_tinh_tien": ("(1,)", ""),
    "ra.ha<i>.so_kenh_hinh": ("(1,)", "0/1"),
    "ra.ha<i>.kenh.loai": ("(nk,)", "thứ tự kênh trong GLB Python: rotation (xương tăng) → translation → weights"),
    "ra.ha<i>.kenh.nut": ("(nk,)", "nút đích từng kênh"),
    "ra.thong_ke.<k>": ("(1,)/()", "thống kê ghi_glb: so_nut, so_xuong, so_dinh, so_tam, so_hinh, so_hoat_anh, "
                        "so_khung, trong_so_cat_lon_nhat, kieu_khop"),
    "ra.thong_ke.co_tep_tham_khao": ("(1,)", "cỡ GLB Python (byte) — CHỈ THAM KHẢO, không so"),
    "ra.thong_ke.ha<i>.<k>": ("(1,)", "so_khung, kenh_xoay, kenh_tinh_tien, kenh_hinh, so_hinh_bo_qua"),
}
_TK = {"so_nut", "so_xuong", "so_dinh", "so_tam", "so_hinh", "so_hoat_anh", "so_khung", "trong_so_cat_lon_nhat",
       "kieu_khop"}


def _mau(k, hinh):
    k = re.sub(r"\b(ha|cd)\d+\b", r"\1<i>", k)
    for t in hinh:
        k = re.sub(rf"hinh\.{re.escape(t)}(\.|$)", r"hinh.<t>\1", k)
    m = re.match(r"ra\.thong_ke\.ha<i>\.(\w+)$", k)
    if m:
        return "ra.thong_ke.ha<i>.<k>"
    m = re.match(r"ra\.thong_ke\.(\w+)$", k)
    return "ra.thong_ke.<k>" if m and m.group(1) in _TK else k


def viet(thu_muc: Path, CA: dict) -> int:
    dtype, hang_ca = {}, []
    for ca in CA:
        with np.load(thu_muc / f"{ca}.npz", allow_pickle=False) as z:
            hinh = list(z["vao.hinh.ten"]) if "vao.hinh.ten" in z.files else []
            for k in z.files:
                if not k.startswith("_"):
                    dtype.setdefault(_mau(k, hinh), set()).add(str(z[k].dtype))
            F = [int(z[f"ra.luoi.ha{i}"].shape[0]) for i in range(int(z["vao.cd.so"][0]))]
            hang_ca.append(f"| `{ca}` | {int(z['ra.thong_ke.so_xuong'][0])} | {int((z['vao.khung.cha'] < 0).sum())}"
                           f" | {int(z['ra.thong_ke.so_dinh'][0])} | {int(z['vao.tham_so.so_xuong_moi_dinh'][0])} → "
                           f"{int(z['ra.da.K'][0])} | {float(z['ra.da.cat'][0]):.4g} | {str(z['ra.da.kieu_khop'])} | "
                           f"{len(hinh)} | {F} | {CA[ca]} |")
    dong = [DAU.rstrip("\n")]
    for k in sorted(dtype, key=lambda s: (not s.startswith("vao"), s)):
        shape, y = Y.get(k, ("?", "?"))
        dong.append(f"| `{k}` | {' / '.join(sorted(dtype[k]))} | {shape} | {y} |")
    dong += ["", "## Ca", "Gốc: số xương gốc (cha −1). K: tham số → K thực. cắt: `ra.da.cat`. F: số khung từng chuyển động.",
             "| ca | B | gốc | N | K | cắt | khớp | H | F | tham số |", "|---|---|---|---|---|---|---|---|---|---|"]
    dong += hang_ca
    dong += ["", "Ca `nguoi_k8` dùng CHỈ nguồn mặc định `newcharmorph/du_lieu/antonia_e.npz` (đường dẫn mặc định của "
             "`ghep.nap_nguon`), `tu_newcharmorph(…, ha_tay_do=50, so_xuong_moi_dinh=8)`, `di_bo(fps=15)`, "
             "không xương phụ/nút gạt mặt. Ca `nguoi_phu`: cùng nguồn mặc định qua `ghep.nap_nguon(None)` + "
             "`ghep.k_nguon(8)`, thêm xương phụ `phu.them_sua_khop(phu.them_xoan(nv))` và `phu.nuong` (như "
             "`ghep.dung_nguoi(phu=True, mat=False)`, di_bo fps 15); số xương thực ở cột B; băm `phu.py`/`_phu_*.py` "
             "trong `_mo_ta`. Ca `ng_*` từ `_glb_thu` (`hat` cố định)."]
    dong += ["", "## Sinh lại 2026-12-11 (chỉ `nguoi_k8`, `nguoi_phu`)",
             "Lý do: Python động tác đi bộ (`di_bo`, miền khác) đổi sau lần sinh 2026-12-10 nên hai ca người thật không còn "
             "tái lập (KIEM-2.2 đỏ); 9 ca còn lại không đổi. Bản cũ giữ nguyên ở `xuat/_cu_2026-12-10/` "
             "(`nguoi_k8.*`, `nguoi_phu.*`, `KHOA.md`). Sinh bằng `sinh_xuat.py --ca nguoi_k8 --ca nguoi_phu`.",
             "| ca | glb sha256 cũ → mới | npz sha256 mới (byte đổi mỗi lần vì `_mo_ta` có ngày/đường dẫn; so MẢNG, không so byte) |",
             "|---|---|---|",
             "| `nguoi_k8` | `4e3beb80…` → `0ea877f8978c0b816944231633d33ecce538f35a21e2ed4a1ebe1d9c187ca315` | `5a9f3ce9…` |",
             "| `nguoi_phu` | `e1d43b6a…` → `4867535c7b3cb5d19013837076e72a8c381f735ed89e0a3e422cf25ec16daebc` | `9ab4d476…` |"]
    (thu_muc / "KHOA.md").write_text("\n".join(dong) + "\n", encoding="utf-8")
    return len(dong)
