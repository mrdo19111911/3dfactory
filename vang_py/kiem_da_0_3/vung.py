"""Kiểm độc lập DA-0.3 — chọn vùng (họ xương, đoạn), bán kính lát, viết lại từ định nghĩa trong do_da.py docstring."""
from __future__ import annotations

import numpy as np


def ho(cha, lop, i):
    """Họ của xương i: i + con cháu, cha c của i, và xương không 'chinh' có cha là c."""
    B, c = len(cha), int(cha[i])
    m = np.zeros(B, bool)
    m[i] = True
    doi = True
    while doi:                                    # lặp tới điểm bất động, không dựa vào thứ tự cha < con
        doi = False
        for j in range(B):
            p = cha[j]
            if not m[j] and p >= 0 and (m[p] and p != c or (p == c and lop[j] != "chinh")):
                m[j] = doi = True
    if c >= 0:
        m[c] = True
    return m


def dinh_ho(con_tro, xuong, w, mat_na):
    hang = np.repeat(np.arange(len(con_tro) - 1), np.diff(con_tro))
    s = np.zeros(len(con_tro) - 1)
    np.add.at(s, hang, w.astype(np.float64) * mat_na[xuong])
    return s >= 0.5


def doc_truc(nghi, dai, i, p):
    return (p - nghi[i, :3, 3]) @ nghi[i, :3, 1] / dai[i]


def tam_doan(p, tam, kh, da, i, tu, den):
    t = doc_truc(kh["nghi"], kh["dai"], i, p)
    ok = (t >= tu) & (t <= den) & dinh_ho(*da, ho(kh["cha"], kh["lop"], i))
    return np.where(ok[tam].all(1))[0]


def ban_kinh_min(p, x, kh, da, i, so_lat=16):
    t = doc_truc(kh["nghi"], kh["dai"], i, p)
    dv = np.where((t >= 0) & (t <= 1) & dinh_ho(*da, ho(kh["cha"], kh["lop"], i)))[0]
    lat = np.minimum(np.floor(t[dv] * so_lat).astype(int), so_lat - 1)
    nhom = [dv[lat == k] for k in range(so_lat) if (lat == k).sum() >= 3]
    tam = np.array([x[g].mean(0) for g in nhom])
    r = []
    for k, g in enumerate(nhom):
        d = x[g] - tam[k]
        h = tam[min(k + 1, len(nhom) - 1)] - tam[max(k - 1, 0)]
        if len(nhom) > 1 and np.linalg.norm(h) > 1e-9:
            h = h / np.linalg.norm(h)
            d = d - np.outer(d @ h, h)
        r.append(np.linalg.norm(d, axis=1).mean())
    return min(r), dv, lat
