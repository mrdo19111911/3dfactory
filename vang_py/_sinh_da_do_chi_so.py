"""DA-0.3 — các chỉ số đo da trên một tập tam giác. Chép logic từ bản lưu chỉ đọc `bo_xuong/_thu/soi_py/soi/`:
  - `phap_mat`, `xoay_tron`, `lat_va_gian` (thêm mặt nạ theo tam giác), `_doan_cat_tam`  ← soi_do.py (md5 2d5d0542…)
  - `cap_tu_xuyen`: CÙNG phép thử hẹp như soi_do.cap_tu_xuyen; pha rộng đổi từ "khối 400 × toàn bộ" (O(T²)) sang
    quét-sắp-xếp theo một trục rồi lọc hộp bao 3 trục (bao gồm biên, như bản gốc) → cùng tập cặp (đã kiểm trùng 100 %).
  - `nhi_dien`, nếp gắt mới, lồi/lõm (mm), lệch trái/phải                                 ← khuyu.py (md5 483cc40f…)
Mọi hàm thuần numpy, tất định; cặp/cạnh trả về đã sắp xếp từ điển.
"""
from __future__ import annotations

import numpy as np


def phap_mat(x, tam):
    a, b, c = x[tam[:, 0]], x[tam[:, 1]], x[tam[:, 2]]
    return np.cross(b - a, c - a)


def xoay_tron(nv, M):
    """(N,3,3) phần xoay da trộn theo trọng số của mỗi đỉnh."""
    R = np.zeros((len(nv.dinh), 3, 3))
    for k in range(nv.da.chi_so.shape[1]):
        R += nv.da.trong_so[:, k].astype(np.float64)[:, None, None] * M[nv.da.chi_so[:, k], :3, :3]
    return R


def lat_va_gian(nv, M, x, tam):
    """Tam giác lật (pháp mới ngược pháp nghỉ đã xoay theo da), tỉ lệ diện tích mới/nghỉ, tỉ lệ cạnh. Kèm mặt nạ."""
    n0, n1 = phap_mat(nv.dinh, tam), phap_mat(x, tam)
    R = xoay_tron(nv, M)[tam].mean(1)
    ky_vong = np.einsum("tij,tj->ti", R, n0)
    m_lat = np.einsum("ti,ti->t", ky_vong, n1) < 0
    a0, a1 = np.linalg.norm(n0, axis=1), np.linalg.norm(n1, axis=1)
    tl = a1 / np.maximum(a0, 1e-18)
    e = lambda y: np.linalg.norm(y[tam] - y[tam[:, [1, 2, 0]]], axis=2)  # noqa: E731
    canh = e(x) / np.maximum(e(nv.dinh), 1e-12)
    so = {"lat": int(m_lat.sum()), "dt_min": float(tl.min()), "dt_p1": float(np.percentile(tl, 1)),
          "dt_p99": float(np.percentile(tl, 99)), "dt_max": float(tl.max()),
          "bep_duoi_0.5": int((tl < 0.5).sum()), "gian_tren_2": int((tl > 2).sum()),
          "canh_min": float(canh.min()), "canh_max": float(canh.max())}
    return so, {"lat": m_lat, "bep": tl < 0.5, "gian": tl > 2, "ti_le_dt": tl, "ti_le_canh": canh}


def _doan_cat_tam(p, q, T, eps=1e-9):
    """Đoạn p→q (n,3) có cắt tam giác T (n,3,3) không (Möller–Trumbore)."""
    d = q - p
    e1, e2 = T[:, 1] - T[:, 0], T[:, 2] - T[:, 0]
    h = np.cross(d, e2)
    a = np.einsum("ni,ni->n", e1, h)
    ok = np.abs(a) > 1e-18
    f = 1.0 / np.where(ok, a, 1.0)
    s = p - T[:, 0]
    u = f * np.einsum("ni,ni->n", s, h)
    qq = np.cross(s, e1)
    v = f * np.einsum("ni,ni->n", d, qq)
    t = f * np.einsum("ni,ni->n", e2, qq)
    return ok & (u > eps) & (v > eps) & (u + v < 1 - eps) & (t > eps) & (t < 1 - eps)


def _cap_hop_chong(lo, hi, khoi=4_000_000):
    """(i, j) i < j: mọi cặp hộp bao chồng nhau (so sánh bao gồm biên) — quét theo trục trải rộng nhất."""
    T = len(lo)
    a = int(np.argmax(hi.max(0) - lo.min(0)))
    o = np.argsort(lo[:, a], kind="stable")
    los = lo[o, a]
    het = np.searchsorted(los, hi[o, a], side="right")
    dem = np.maximum(het - np.arange(T) - 1, 0)
    ci, cj = [], []
    dau = 0
    while dau < T:
        cuoi = dau + max(1, int(np.searchsorted(np.cumsum(dem[dau:]), khoi, side="right")))
        p = np.repeat(np.arange(dau, cuoi), dem[dau:cuoi])
        bu = np.concatenate([[0], np.cumsum(dem[dau:cuoi])[:-1]])
        q = p + 1 + (np.arange(len(p)) - np.repeat(bu, dem[dau:cuoi]))
        i, j = o[p], o[q]
        giu = ((lo[i] <= hi[j]) & (hi[i] >= lo[j])).all(1)
        i, j = i[giu], j[giu]
        ci.append(np.minimum(i, j)), cj.append(np.maximum(i, j))
        dau = cuoi
    return np.concatenate(ci).astype(np.int64), np.concatenate(cj).astype(np.int64)


def cap_tu_xuyen(x, tam):
    """(k,2) chỉ số (trong `tam`) các cặp tam giác KHÔNG chung đỉnh mà cắt nhau; sắp xếp từ điển."""
    P = x[tam]
    i, j = _cap_hop_chong(P.min(1), P.max(1))
    chung = (tam[i][:, :, None] == tam[j][:, None, :]).any((1, 2))
    i, j = i[~chung], j[~chung]
    cat = np.zeros(len(i), bool)
    for a, b in ((i, j), (j, i)):
        for k in range(3):
            cat |= _doan_cat_tam(P[a, k], P[a, (k + 1) % 3], P[b])
    c = np.stack([i[cat], j[cat]], 1)
    return c[np.lexsort((c[:, 1], c[:, 0]))]


def nhi_dien(x, tam):
    """Góc gập (độ) giữa hai mặt kề qua mỗi cạnh trong; trả (cạnh (E,2) đỉnh nhỏ–lớn, góc (E,)). Chép khuyu.py."""
    n = phap_mat(x, tam)
    n /= np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-20)
    N = int(tam.max()) + 1
    e = np.concatenate([tam[:, [0, 1]], tam[:, [1, 2]], tam[:, [2, 0]]]).astype(np.int64)
    f = np.tile(np.arange(len(tam)), 3)
    khoa = np.minimum(e[:, 0], e[:, 1]) * N + np.maximum(e[:, 0], e[:, 1])
    tt = np.argsort(khoa)
    khoa, f = khoa[tt], f[tt]
    doi = np.where(khoa[1:] == khoa[:-1])[0]
    goc = np.degrees(np.arccos(np.clip((n[f[doi]] * n[f[doi + 1]]).sum(1), -1, 1)))
    return np.stack([khoa[doi] // N, khoa[doi] % N], 1), goc


def nep_gat(x_nghi, x, tam, nguong_moi=60.0, nguong_nghi=30.0):
    """Nếp gắt mới: cạnh có nhị diện > 60° mà lúc nghỉ < 30°. Trả (số, cạnh (k,2), nhị diện lớn nhất)."""
    canh, g_nghi = nhi_dien(x_nghi, tam)
    _, g = nhi_dien(x, tam)
    m = (g > nguong_moi) & (g_nghi < nguong_nghi)
    return int(m.sum()), canh[m], float(g.max())


def loi_lom(x_nghi, x, dv, tam_nghi, tam_moi, ban_kinh=0.07):
    """Đỉnh `dv` cách tâm khớp nghỉ < 7 cm: xa/gần tâm khớp thêm bao nhiêu (mm) và tỉ lệ khoảng cách max/min."""
    r0 = np.linalg.norm(x_nghi[dv] - tam_nghi, axis=1)
    r1 = np.linalg.norm(x[dv] - tam_moi, axis=1)
    gan = r0 < ban_kinh
    if not gan.any():                                  # vùng cắt không chứa đỉnh nào gần tâm khớp (vd hộp háng lệch)
        return dict.fromkeys(("kc_tam_max", "kc_tam_min", "loi_xa_nhat_mm", "lom_nhat_mm"), float("nan"))
    return {"kc_tam_max": float((r1[gan] / r0[gan]).max()), "kc_tam_min": float((r1[gan] / r0[gan]).min()),
            "loi_xa_nhat_mm": float((r1[gan] - r0[gan]).max() * 1000),
            "lom_nhat_mm": float((r1[gan] - r0[gan]).min() * 1000)}


def lech_trai_phai(x, dv, doi):
    """mm: |đối xứng(x[doi[dv]]) − x[dv]| lớn nhất (mặt đối xứng x = 0, đúng cho cả hệ Python lẫn glTF)."""
    return float(np.linalg.norm(x[doi[dv]] * [-1, 1, 1] - x[dv], axis=1).max() * 1000)
