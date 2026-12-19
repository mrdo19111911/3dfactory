"""Viết xuong/vang/nguon/KHOA_MAT.md: phần cách đọc nguồn (tĩnh, `_sinh_nguon_mat_khoa_doc.DAU`) + bảng khoá
tự sinh từ file golden (shape/dtype đọc thật) với ý nghĩa ở `Y_NGHIA`.  viet(thu_muc, ghi) -> số dòng.
"""
from __future__ import annotations

import hashlib
from pathlib import Path

import numpy as np

from _sinh_nguon_mat_khoa_doc import DAU

Y_NGHIA = {
    "mat_l3": {
        "vao.tep": "tệp nguồn (tính từ gốc dự án)", "vao.khoa": "khoá đọc trong tệp nguồn",
        "ra.ten": "tên hình, thứ tự tệp (giữ nguyên tên L3, vd `UprLidDnLeft`)",
        "ra.con_tro": "CSR theo hình: hình i = [con_tro[i], con_tro[i+1])", "ra.chi_so": "chỉ số đỉnh (= idx tệp)",
        "ra.so_dinh": "số đỉnh mỗi hình (= cnt tệp)", "ra.delta": "delta glTF (dx, dz, −dy) — `Hinh.delta`",
        "ra.delta_py": "delta hệ Python (= delta tệp, bit-bit)", "ra.o_mat": "false cho ToeCurl, ToeSpread",
        "ra.max_mm": "max ‖delta‖ mỗi hình (mm), để kiểm nhanh"},
    "mat_nhom": {
        "vao.tep": "tệp nguồn", "vao.khoa": "khoá đọc", "vao.so_nhom_tep": "số nhóm trong tệp (183)",
        "ra.ten": "tên nhóm (thứ tự tệp) — `NhomTrongSo.ten`", "ra.chi_so_tep": "vị trí nhóm trong 183 nhóm của tệp",
        "ra.vung": "gốc tên (brow, lid, lip, …) — tiện lọc", "ra.con_tro": "CSR theo nhóm — `NhomTrongSo.con_tro` (u32)",
        "ra.chi_so": "đỉnh, tăng ngặt trong mỗi nhóm — `NhomTrongSo.dinh`",
        "ra.trong_so": "trọng số f32 = tệp (bit-bit) — `NhomTrongSo.trong_so`",
        "ra.so_o_khong": "số ô trọng số = 0 vẫn giữ (Rust KHÔNG được bỏ, để so đúng độ dài)"},
    "mat_khop": {
        "vao.tep": "tệp nguồn", "vao.khoa": "khoá đọc",
        "ra.ten": "tên khớp `joint_<xương>_head|_tail` — `KhopRigify.ten`",
        "ra.chi_so_tep": "vị trí khớp trong 250 khớp của antonia_e", "ra.xuong": "tên xương của khớp",
        "ra.la_duoi": "true = _tail", "ra.con_tro": "CSR theo khớp", "ra.chi_so": "đỉnh — `KhopDinh.chi_so`",
        "ra.trong_so": "f32(k_trong_so) — `KhopDinh.trong_so`", "ra.trong_so_f64": "k_trong_so gốc (Σ = 1 mỗi khớp)",
        "ra.lech": "k_lech glTF — `KhopDinh.lech` (toàn 0 ở Antonia)", "ra.lech_py": "k_lech hệ Python",
        "ra.vi_tri": "Σ w·nen + lech (glTF, f64) — so `KhopDinh::vi_tri` ≤ 1e-6", "ra.vi_tri_py": "như trên, hệ Python",
        "ra.ds_xuong.ten": "xương mặt (thứ tự xuất hiện)",
        "ra.ds_xuong.khop_dau": "chỉ số vào ra.ten của khớp đầu, −1 = tệp không có",
        "ra.ds_xuong.khop_duoi": "như trên cho đuôi",
        "ra.ds_xuong.dau_suy": "khớp đầu: khop_dau nếu có, không thì ĐUÔI của X.00(k−1) cho X.00k (X.001 ← X); −1 = chưa suy được", "ra.ds_xuong.co_nhom": "xương có nhóm trọng số (gốc ∈ GOC_MAT)"},
    "mat_vat_lieu": {
        "vao.tep_tam": "tệp chứa `tam`", "vao.tep_nhom": "tệp trọng số", "vao.tep_mat": "faces.npy (tứ giác gốc)",
        "vao.nguong": "ngưỡng tổng trọng số răng/lưỡi",
        "ra.nguon": "\"suy\" = suy ra, KHÔNG phải material_index thật", "ra.manh.ten": "8 mảnh",
        "ra.manh.loai": "mã LoaiBe (Da 0, Mat 1, Rang 2, Luoi 3, Loi 4)",
        "ra.manh.vat_lieu": "ô vật liệu đề nghị (chỉ số vào ra.o_vat_lieu)",
        "ra.manh_dinh": "mảnh của từng đỉnh", "ra.manh_tam": "mảnh của từng tam giác (thứ tự `tam` gốc)",
        "ra.tam_tron": "số tam giác có đỉnh khác mảnh", "ra.thu_tu": "hoán vị: tam mới k = tam cũ thu_tu[k]",
        "ra.nhom.bat_dau": "`NhomLuoi.tam.start` (theo thứ tự SAU hoán vị)", "ra.nhom.ket_thuc": "`NhomLuoi.tam.end`",
        "ra.nhom.loai": "`NhomLuoi.loai` (mã LoaiBe)", "ra.nhom.vat_lieu": "`NhomLuoi.vat_lieu`",
        "ra.mat_goc": "tứ giác gốc của tam giác (= k // 2) — để gắn material_index thật sau này",
        "ra.o_vat_lieu": "16 ô vật liệu của config.yaml `materials`", "ra.so_thanh_phan": "số thành phần liên thông"},
    "mat_moc": {
        "vao.tep": "tệp nguồn", "vao.khoa": "khoá đọc", "vao.moc_chi_so_mau": "moc_chi_so (chỉ số đỉnh MẪU)",
        "ra.ten": "48 tên mốc (thứ tự tệp)", "ra.chi_so": "đỉnh Antonia = dinh_goc[moc_chi_so]",
        "ra.trong_so": "1.0 — KhopDinh một đỉnh", "ra.lech": "0", "ra.vi_tri": "nen[chi_so] glTF",
        "ra.vi_tri_py": "nen[chi_so] Python", "ra.lech_bat_m": "khoảng cách mốc thật → đỉnh đã bắt (meta.moc_lech_m)",
        "ra.nguon_moc": "\"moc_anh\" | \"cu\" (meta.nguon_moc)", "ra.lech_mau_m": "kiểm: đỉnh Antonia ↔ đỉnh mẫu (m)",
        "ra.uoc.ten": "8 mốc ước lượng (mày, má) — ngoài 48", "ra.uoc.chi_so": "đỉnh Antonia",
        "ra.uoc.vi_tri": "glTF", "ra.uoc.tan_man_m": "độ tản mạn ước lượng (m)"},
}


def _bang(p: Path, y: dict) -> list[str]:
    dong = ["| khoá | shape | dtype | ý nghĩa |", "|---|---|---|---|"]
    with np.load(p, allow_pickle=False) as z:
        for k in z.files:
            if not k.startswith("_"):
                dong.append(f"| `{k}` | {z[k].shape} | {z[k].dtype} | {y.get(k, '')} |")
    return dong


def viet(thu_muc: Path, ghi: dict) -> int:
    dong = DAU.strip("\n").split("\n")
    for ten, (p, ghi_chu) in ghi.items():
        md5 = hashlib.md5(p.read_bytes()).hexdigest()
        dong += ["", f"## {ten}.npz — {p.stat().st_size / 1e6:.3f} MB, md5 `{md5}` (đổi theo ngày sinh)", ghi_chu,
                 ""] + _bang(p, Y_NGHIA.get(ten, {}))
    (thu_muc / "KHOA_MAT.md").write_text("\n".join(dong) + "\n", encoding="utf-8")
    return len(dong)
