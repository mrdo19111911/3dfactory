"""Bảng đầu vào `vao.*` cho golden miền MẶT (MAT-0.3): công thức 37 núm, hình L3, nhóm trọng số, khớp rigify.

Chỉ đọc `bo_xuong.arkit` (đáp án) và DuLieuMat; không tính lại gì khác. Mọi bảng thưa lưu dạng CSR:
hàng i = [con_tro[i], con_tro[i+1]) trên các mảng phẳng đi kèm. Chỉ giữ hình/nhóm/khớp mà 37 núm thực sự dùng.
"""
from __future__ import annotations

import numpy as np


def _csr(ds: list):
    """[[...], ...] → (con_tro int64 (n+1,), phần tử nối liền)."""
    con_tro = np.zeros(len(ds) + 1, np.int64)
    con_tro[1:] = np.cumsum([len(x) for x in ds])
    return con_tro, [y for x in ds for y in x]


def bang_cong_thuc(A, ten_lai: list) -> tuple[dict, dict]:
    """Công thức từng núm (thứ tự `ten_lai`) → (khoá vao.ct.*, {"hinh"|"nhom"|"khop": tập tên được dùng})."""
    loai, xuong, ds_hinh, ds_nhom, ds_tam, do, tt = [], [], [], [], [], [], []
    for ten in ten_lai:
        lo, x = A._cong_thuc(ten)
        loai.append(lo)
        if lo == "hinh":
            xuong.append(""), ds_hinh.append(list(x.items())), ds_nhom.append([]), ds_tam.append([])
            do.append((0.0, 0.0, 0.0)), tt.append((0.0, 0.0, 0.0))
        else:
            xuong.append(x["xuong"]), ds_hinh.append([]), ds_nhom.append(list(x["nhom"].items()))
            ds_tam.append(list(x["tam"])), do.append(x["do"]), tt.append(x["tinh_tien"])
    ra, dung = {"loai": loai, "xuong": xuong, "do": np.array(do, np.float64),
                "tinh_tien": np.array(tt, np.float64)}, {}
    for ten_bang, ds in (("hinh", ds_hinh), ("nhom", ds_nhom), ("tam", ds_tam)):
        con_tro, phang = _csr(ds)
        ra[f"{ten_bang}_con_tro"] = con_tro
        ra[f"{ten_bang}_ten"] = [t for t, _ in phang] or np.zeros(0, np.str_)
        ra[f"{ten_bang}_he_so"] = np.array([float(w) for _, w in phang], np.float64)
        dung[ten_bang] = sorted({t for t, _ in phang})
    return ra, dung


def bang_hinh(mat, ten: list) -> dict:
    """Hình L3 (vao.l3.*): chỉ số int32, delta float32 — đúng kiểu DuLieuMat giữ trong bộ nhớ."""
    cs = [mat.hinh[t][0] for t in ten]
    con_tro, _ = _csr([list(range(len(c))) for c in cs])
    return {"ten": ten, "con_tro": con_tro,
            "chi_so": np.concatenate(cs).astype(np.int32),
            "delta": np.concatenate([np.asarray(mat.hinh[t][1], np.float32) for t in ten]).reshape(-1, 3)}


def bang_nhom(mat, ten: list) -> dict:
    """Nhóm trọng số rigify (vao.nhom.*): chỉ số int32, trọng số float32 (như DuLieuMat.nhom)."""
    cs = [mat.nhom[t][0] for t in ten]
    con_tro, _ = _csr([list(range(len(c))) for c in cs])
    return {"ten": ten, "con_tro": con_tro, "chi_so": np.concatenate(cs).astype(np.int32),
            "trong_so": np.concatenate([np.asarray(mat.nhom[t][1], np.float32) for t in ten])}


def bang_khop(mat, ten: list) -> dict:
    """Khớp rigify (vao.khop.*): vị trí = Σ w·đỉnh / Σ w trên lưới nền từng dáng; trọng số float64."""
    vt = {t: j for j, t in enumerate(mat.k_ten)}
    cs, w = [], []
    for t in ten:
        a, b = int(mat.k_con_tro[vt[t]]), int(mat.k_con_tro[vt[t] + 1])
        cs.append(mat.k_chi_so[a:b]), w.append(mat.k_trong_so[a:b])
    con_tro, _ = _csr([list(range(len(c))) for c in cs])
    return {"ten": ten, "con_tro": con_tro, "chi_so": np.concatenate(cs).astype(np.int32),
            "trong_so": np.concatenate(w).astype(np.float64)}


def gom_vao(A, mat, ten_lai: list) -> dict:
    """Mọi bảng công thức + dữ liệu nguồn, khoá phẳng sẵn cho chung.ghi_vang (chưa có lưới nền / dáng)."""
    ct, dung = bang_cong_thuc(A, ten_lai)
    vao = {f"ct.{k}": v for k, v in ct.items()}
    for tien_to, bang in (("l3", bang_hinh(mat, dung["hinh"])), ("nhom", bang_nhom(mat, dung["nhom"])),
                          ("khop", bang_khop(mat, dung["tam"]))):
        vao.update({f"{tien_to}.{k}": v for k, v in bang.items()})
    return vao
