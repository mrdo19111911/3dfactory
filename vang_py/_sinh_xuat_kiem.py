"""Tự kiểm golden XUAT chỉ từ chính `vao.*`/`ra.*` (quy ước Rust), viết lại bằng numpy thuần:
TRS nút (+ kênh hoạt ảnh ở khung f) → ma trận thế giới theo `nut.con` → · IBM → gắn da bằng bảng K của `ra.da` trên
đỉnh `vao.dinh` + Σ giá trị · delta thưa `vao.hinh.*` → phải trùng `ra.luoi.*` (hoặc `ra.luoi_cat.*` khi da bị cắt).

    dung_lai(vao, ra, ha=None, f=0) -> (N,3) float64
    tu_kiem(vao, ra) -> lệch lớn nhất (m) trên tư thế nghỉ + mọi khung mọi hoạt ảnh
    kiem_thong_ke(ra, du) -> None   số kênh/khung trong ra khớp GLB Python
"""
from __future__ import annotations

import numpy as np


def _q_mt(q):
    q = q / np.linalg.norm(q, axis=-1, keepdims=True)
    x, y, z, w = np.moveaxis(q, -1, 0)
    return np.stack([np.stack([1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)], -1),
                     np.stack([2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)], -1),
                     np.stack([2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)], -1)], -2)


def _the_gioi(con_tro, con, T, R):
    n = len(T)
    L = np.zeros((n, 4, 4))
    L[:, :3, :3], L[:, :3, 3], L[:, 3, 3] = _q_mt(R), T, 1.0
    cha = np.full(n, -1)
    for i in range(n):
        cha[con[con_tro[i]:con_tro[i + 1]]] = i
    G, xong = np.empty_like(L), np.zeros(n, bool)
    for goc in np.flatnonzero(cha < 0):                 # duyệt theo chiều rộng từ mỗi gốc
        hang = [goc]
        G[goc], xong[goc] = L[goc], True
        while hang:
            i = hang.pop()
            for c in con[con_tro[i]:con_tro[i + 1]]:
                G[c], xong[c] = G[i] @ L[c], True
                hang.append(c)
    if not xong.all():
        raise RuntimeError("cây nút có nút không tới được từ gốc")
    return G


def dung_lai(vao, ra, ha=None, f=0):
    T, R = ra["nut.t"].copy(), ra["nut.r"].copy()
    ten_hinh = list(vao["hinh.ten"]) if "hinh.ten" in vao else []
    w_hinh = np.zeros(len(ten_hinh))
    if ha is not None:
        p = f"ha{ha}."
        T[ra[p + "tinh_tien.xuong"]] = ra[p + "tinh_tien.gia_tri"][:, f]
        R[ra[p + "xoay.xuong"]] = ra[p + "xoay.gia_tri"][:, f]
        if p + "hinh.gia_tri" in ra:
            w_hinh = ra[p + "hinh.gia_tri"][f]
    G = _the_gioi(ra["nut.con_tro"], ra["nut.con"], T, R)
    M = G[ra["skin.khop_nut"]] @ ra["ibm"]
    x = vao["dinh"].astype(np.float64).copy()
    for w, t in zip(w_hinh, ten_hinh):
        x[vao[f"hinh.{t}.chi_so"]] += w * vao[f"hinh.{t}.delta"].astype(np.float64)
    out = np.zeros_like(x)
    for k in range(ra["da.khop"].shape[1]):
        Mk = M[ra["da.khop"][:, k]]
        out += ra["da.trong_so"][:, k:k + 1].astype(np.float64) * (np.einsum("nij,nj->ni", Mk[:, :3, :3], x)
                                                                    + Mk[:, :3, 3])
    return out


def tu_kiem(vao, ra):
    goc = "luoi_cat" if "luoi_cat.ha0" in ra else "luoi"
    lech = float(np.abs(dung_lai(vao, ra) - ra["luoi.nghi"]).max())
    for i in range(int(vao["cd.so"][0])):
        dich = ra[f"{goc}.ha{i}"]
        for f in range(dich.shape[0]):
            lech = max(lech, float(np.abs(dung_lai(vao, ra, i, f) - dich[f]).max()))
    return lech, goc


def kiem_thong_ke(ra, du):
    for i, ha in enumerate(du["hoat_anh"]):
        p, dem = f"ha{i}.", {"rotation": 0, "translation": 0, "weights": 0}
        for k in ha["kenh"]:
            dem[k["loai"]] += 1
        if (dem["rotation"], dem["translation"], dem["weights"]) != tuple(
                int(np.ravel(ra[p + k])[0]) for k in ("so_kenh_xoay", "so_kenh_tinh_tien", "so_kenh_hinh")):
            raise RuntimeError(f"{p}: số kênh trong ra khác GLB Python {dem}")
