"""Đọc THÔ dữ liệu mặt nguồn (chỉ đọc) — mục NGUON-7.1. Viết lại bằng numpy thuần đúng cách Rust `doc_mat` phải đọc,
rồi đối chiếu với bộ đọc của newcharmorph (`doc_goi`, `doc_goi_nhom`) để chắc hai bên hiểu file giống nhau.

    TEP: dict tên → Path của mọi file dữ liệu dùng (antonia_e, l3, w_rigify, k_rigify, faces, cau_hinh, mau_moc)
    doc_ten_nul(mang) -> list[str]           # names: uint8 (n,) hoặc |S n vô hướng, tên nối bằng byte NUL
    doc_goi_tho(tep, khoa_gt) -> (ten, con_tro int64, chi_so int32, gia_tri)   # gói CharMorph names/cnt/idx/<khoa_gt>
    doi_chieu_newcharmorph() -> list[str]    # danh sách lỗi (rỗng = khớp)
"""
from __future__ import annotations

import os
from pathlib import Path

import numpy as np

GOC = Path(os.environ.get("SP4_GOC") or Path(__file__).resolve().parents[2])
TM_ANTONIA = GOC / "nhan_vat_A" / "charmorph" / "tai" / "CharMorph" / "data" / "characters" / "Antonia"
TEP = {
    "antonia_e": GOC / "newcharmorph" / "du_lieu" / "antonia_e.npz",      # nguồn mặc định (bo_xuong.ghep)
    "l3": TM_ANTONIA / "morphs" / "L3.npz",
    "w_rigify": TM_ANTONIA / "weights" / "rigify.npz",
    "k_rigify": TM_ANTONIA / "joints" / "rigify.npz",
    "faces": TM_ANTONIA / "faces.npy",
    "l1_default": TM_ANTONIA / "morphs" / "L1" / "Default.npy",     # chỉ để kiểm chặn trong doi_chieu_newcharmorph
    "cau_hinh": TM_ANTONIA / "config.yaml",
    "mau_moc": GOC / "thu_vien_net" / "ra" / "truot1" / "mau.npz",
}
N_DINH = 36030
# Tên gốc (phần trước dấu chấm đầu, sau tiền tố DEF-/MCH-/ORG-) của nhóm rigify thuộc đầu — giống
# newcharmorph/nap/bang_rigify.GOC_DAU và bo_xuong/_arkit_nguon.GOC_MAT.
GOC_MAT = ("brow", "cheek", "chin", "ear", "forehead", "jaw", "lid", "lip", "nose", "pupil", "temple", "tongue",
           "eye", "teeth")


def goc_ten(ten: str) -> str:
    """"DEF-lid.T.L.001" → "lid"; "MCH-lip-handle.B.L" → "lip-handle"; "jaw.L" → "jaw"."""
    than = ten.split("-", 1)[1] if ten[:4] in ("DEF-", "MCH-", "ORG-") else ten
    return than.split(".")[0]


def la_nhom_mat(ten: str) -> bool:
    """Nhóm trọng số thuộc đầu: có tiền tố DEF-/MCH-/ORG- và gốc ∈ GOC_MAT (y hệt bo_xuong._arkit_nguon)."""
    return ten[:4] in ("DEF-", "MCH-", "ORG-") and goc_ten(ten) in GOC_MAT


def doc_ten_nul(mang: np.ndarray) -> list[str]:
    """`names` của gói CharMorph: uint8 (n,) hoặc |S n vô hướng; các tên UTF-8 nối bằng NUL (bỏ chuỗi rỗng cuối)."""
    b = mang.tobytes() if mang.dtype.kind == "u" else bytes(mang.item() if mang.ndim == 0 else mang.tobytes())
    ten = [t.decode("utf-8") for t in b.split(b"\0")]
    while ten and ten[-1] == "":
        ten.pop()
    return ten


def doc_goi_tho(tep: Path, khoa_gt: str):
    """Gói CharMorph (names, cnt, idx, <khoa_gt>) → (tên, con_tro int64 (G+1,), chi_so int32 (K,), giá trị gốc dtype).
    cnt phải ≥ 0 (không có morph đầy/separator trong các file mặt Antonia) — sai thì ValueError."""
    with np.load(tep, allow_pickle=False) as z:
        ten, cnt, idx, gt = doc_ten_nul(z["names"]), z["cnt"].astype(np.int64), z["idx"], z[khoa_gt]
    if len(ten) != len(cnt) or (cnt < 0).any():
        raise ValueError(f"{tep}: {len(ten)} tên ≠ {len(cnt)} cnt, hoặc cnt âm (morph đầy) — chưa hỗ trợ")
    con_tro = np.concatenate([[0], np.cumsum(cnt)]).astype(np.int64)
    if con_tro[-1] != len(idx) or len(gt) != len(idx):
        raise ValueError(f"{tep}: tổng cnt {con_tro[-1]} ≠ idx {len(idx)} / {khoa_gt} {len(gt)}")
    if len(idx) and int(idx.max()) >= N_DINH:
        raise ValueError(f"{tep}: chỉ số đỉnh {int(idx.max())} ≥ {N_DINH}")
    return ten, con_tro, idx.astype(np.int32), gt


def doc_tam_tu_faces() -> tuple[np.ndarray, np.ndarray]:
    """faces.npy (F,4) tứ giác → tam giác [0,1,2],[0,2,3] (như newcharmorph doc_mat) + mặt gốc của từng tam giác."""
    f = np.load(TEP["faces"], allow_pickle=False).astype(np.int64)
    tam = np.stack([f[:, [0, 1, 2]], f[:, [0, 2, 3]]], axis=1).reshape(-1, 3)
    mat = np.repeat(np.arange(len(f)), 2)
    hong = (tam[:, 0] == tam[:, 1]) | (tam[:, 1] == tam[:, 2]) | (tam[:, 0] == tam[:, 2])
    return tam[~hong].astype(np.int32), mat[~hong].astype(np.int32)


def doi_chieu_newcharmorph() -> list[str]:
    """So bộ đọc thô ở đây với bộ đọc của newcharmorph + gói antonia_e.npz. Trả danh sách lỗi."""
    from newcharmorph.nap.doc_tho import doc_goi, doc_l1
    from newcharmorph.nap.xuong import doc_goi_nhom
    loi = []
    ten, ct, cs, dl = doc_goi_tho(TEP["l3"], "delta")
    ncm = doc_goi(str(TEP["l3"]))
    if list(ncm) != ten or any(not (np.array_equal(ncm[t][0], cs[ct[i]:ct[i + 1]])
                                    and np.array_equal(ncm[t][1], dl[ct[i]:ct[i + 1]])) for i, t in enumerate(ten)):
        loi.append("L3: bộ đọc thô lệch newcharmorph.doc_goi")
    for k, kgt in (("w_rigify", "weights"), ("k_rigify", "weights")):
        a, b = doc_goi_tho(TEP[k], kgt), doc_goi_nhom(str(TEP[k]))
        if a[0] != b[0] or not all(np.array_equal(x, y) for x, y in zip(a[1:], b[1:])):
            loi.append(f"{k}: bộ đọc thô lệch newcharmorph.doc_goi_nhom")
    with np.load(TEP["antonia_e"], allow_pickle=False) as z:
        nen, tam = z["nen"][int(z["kieu_mac_dinh"])], z["tam"]
        kt = list(z["xuong.khop_ten"])
        kcs = z["xuong.k_chi_so"]
    if np.abs(doc_l1(str(TEP["l1_default"].parent.parent))["Default"] - nen).max() != 0:
        loi.append("lưới nền antonia_e ≠ morphs/L1/Default.npy → chỉ số đỉnh L3/rigify không dùng thẳng được")
    if not np.array_equal(doc_tam_tu_faces()[0], tam):
        loi.append("tam antonia_e ≠ faces.npy tách tứ giác → không suy được mặt gốc của tam giác")
    kr = doc_goi_tho(TEP["k_rigify"], "weights")
    if kr[0] != kt or not np.array_equal(kr[2], kcs):
        loi.append("khớp antonia_e.npz ≠ joints/rigify.npz (tên/chỉ số đỉnh)")
    return loi
