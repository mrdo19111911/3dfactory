"""Số đo trước–sau: lún da, cặp lớp bị đảo so với tệp gốc, độ giãn cạnh."""
from __future__ import annotations

import numpy as np
from scipy.spatial import cKDTree

from hinh import gan_nhat, lun, phap_mat


def cap_lop(do: list[dict], xa=0.02, nho=3e-4):
    """Cặp (đỉnh mảnh i, điểm trên mảnh j) gần nhau trong tệp gốc và bên nào nằm ngoài."""
    ra = []
    for i, a in enumerate(do):
        for j, b in enumerate(do):
            if i == j:
                continue
            t, u, q = gan_nhat(a["dinh"], b["dinh"], b["tam"])
            n = phap_mat(b["dinh"], b["tam"])[t]
            n /= np.linalg.norm(n, axis=1, keepdims=True) + 1e-20
            d = a["dinh"] - q
            h = (d * n).sum(1)
            k = np.linalg.norm(d, axis=1)
            ok = (k < xa) & (np.abs(h) > nho) & (np.abs(h) > 0.7 * k)
            ra.append((i, j, np.flatnonzero(ok), t[ok], u[ok], np.sign(h[ok])))
    return ra


def do_dao(do, cap, X: list[np.ndarray], nho=3e-4):
    """(số cặp bị đảo thứ tự trong ngoài, số cặp xét)."""
    dao = tong = 0
    for i, j, v, t, u, dau in cap:
        F = do[j]["tam"][t]
        n = np.cross(X[j][F[:, 1]] - X[j][F[:, 0]], X[j][F[:, 2]] - X[j][F[:, 0]])
        n /= np.linalg.norm(n, axis=1, keepdims=True) + 1e-20
        h = ((X[i][v] - np.einsum("nk,nkj->nj", u, X[j][F])) * n).sum(1)
        ok = np.isfinite(h)
        dao += int((ok & (h * dau < -nho)).sum())
        tong += int(ok.sum())
    return dao, tong


def do_gian(do, X):
    """p99 của max(r, 1/r), r = cạnh mới / cạnh gốc, chia trung vị từng mảnh."""
    ra = []
    for m, x in zip(do, X):
        c = lambda V: np.linalg.norm(V[m["tam"]] - V[np.roll(m["tam"], 1, 1)], axis=2).ravel()
        a, b = c(m["dinh"]), c(x)
        ok = (a > 1e-4) & np.isfinite(b)
        r = np.maximum(b[ok], 1e-6) / a[ok]
        r /= np.median(r)
        ra.append(np.maximum(r, 1 / r))
    return float(np.percentile(np.concatenate(ra), 99))


def do_lun(V, T, N, X, ho, nguong=1e-3):
    """(số đỉnh đồ chìm trong da quá 1 mm, % đỉnh, chìm sâu nhất mm, số đỉnh chìm dưới phần da còn HIỆN); ho = đỉnh da còn vẽ."""
    P = np.concatenate(X)
    P = P[np.isfinite(P).all(1)]
    d, q, _ = lun(P, V, T, N)
    k = d < -nguong
    thay = ho[cKDTree(V).query(q[k], workers=-1)[1]] if k.any() else k[:0]
    return int(k.sum()), round(100 * float(k.mean()), 2), round(-1000 * float(d.min()), 1), int(thay.sum())


def bang(do, cap, X, V, T, N, ho):
    s, pt, sau, thay = do_lun(V, T, N, X, ho)
    d, t = do_dao(do, cap, X)
    return dict(lun=s, lun_thay=thay, lun_pt=pt, lun_sau_mm=sau, dao=d, cap=t, dao_pt=round(100 * d / max(t, 1), 2), gian_p99=round(do_gian(do, X), 2))

