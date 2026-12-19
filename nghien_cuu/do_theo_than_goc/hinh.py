"""Hình học dùng chung (numba): pháp tuyến, điểm gần nhất trên lưới, trường trơn Gauss, tia, lấy mẫu mặt."""
from __future__ import annotations

import numba as nb
import numpy as np
from scipy.spatial import cKDTree


def phap_mat(V, T):
    return np.cross(V[T[:, 1]] - V[T[:, 0]], V[T[:, 2]] - V[T[:, 0]])


def phap_dinh(V, T):
    """Pháp tuyến đỉnh theo diện tích; đỉnh trùng vị trí (đường nối UV) dùng chung pháp tuyến."""
    n = phap_mat(V, T)
    N = np.stack([np.bincount(T.ravel(), np.repeat(n[:, k], 3), len(V)) for k in range(3)], 1)
    _, g = np.unique(np.round(V, 6), axis=0, return_inverse=True)
    N = np.stack([np.bincount(g.ravel(), N[:, k]) for k in range(3)], 1)[g.ravel()]
    return N / np.maximum(np.linalg.norm(N, axis=1, keepdims=True), 1e-20)


@nb.njit(cache=True)
def _gan_tam(p, a, b, c):
    """Trọng tâm (u,v,w) của điểm gần p nhất trên tam giác abc (Ericson)."""
    ab, ac, ap = b - a, c - a, p - a
    d1, d2 = ab @ ap, ac @ ap
    if d1 <= 0 and d2 <= 0:
        return 1.0, 0.0, 0.0
    bp = p - b
    d3, d4 = ab @ bp, ac @ bp
    if d3 >= 0 and d4 <= d3:
        return 0.0, 1.0, 0.0
    vc = d1 * d4 - d3 * d2
    if vc <= 0 and d1 >= 0 and d3 <= 0:
        v = d1 / (d1 - d3)
        return 1 - v, v, 0.0
    cp = p - c
    d5, d6 = ab @ cp, ac @ cp
    if d6 >= 0 and d5 <= d6:
        return 0.0, 0.0, 1.0
    vb = d5 * d2 - d1 * d6
    if vb <= 0 and d2 >= 0 and d6 <= 0:
        w = d2 / (d2 - d6)
        return 1 - w, 0.0, w
    va = d3 * d6 - d5 * d4
    if va <= 0 and d4 - d3 >= 0 and d5 - d6 >= 0:
        w = (d4 - d3) / (d4 - d3 + d5 - d6)
        return 0.0, 1 - w, w
    s = va + vb + vc
    if s == 0:
        return 1.0, 0.0, 0.0
    return va / s, vb / s, vc / s


@nb.njit(parallel=True, cache=True)
def _chieu(P, V, T, uv):
    ra_t, ra_b = np.zeros(len(P), np.int64), np.zeros((len(P), 3))
    for i in nb.prange(len(P)):
        tot = 1e30
        for t in uv[i]:
            a, b, c = V[T[t, 0]], V[T[t, 1]], V[T[t, 2]]
            u, v, w = _gan_tam(P[i], a, b, c)
            d = P[i] - (u * a + v * b + w * c)
            r = d @ d
            if r < tot:
                tot, ra_t[i] = r, t
                ra_b[i, 0], ra_b[i, 1], ra_b[i, 2] = u, v, w
    return ra_t, ra_b


def gan_nhat(P, V, T, k=24):
    """Điểm gần nhất của P trên lưới: (tam giác, trọng tâm, điểm)."""
    uv = np.atleast_2d(cKDTree(V[T].mean(1)).query(P, k=min(k, len(T)), workers=-1)[1])
    t, b = _chieu(P, V, T, uv)
    return t, b, np.einsum("nk,nkj->nj", b, V[T[t]])


def lun(P, V, T, N):
    """Khoảng cách có dấu của P tới da (âm = chìm trong da), điểm gần nhất, pháp tuyến da ở đó."""
    t, b, q = gan_nhat(P, V, T)
    n = np.einsum("nk,nkj->nj", b, N[T[t]])
    n /= np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-20)
    d = P - q
    return np.copysign(np.linalg.norm(d, axis=1), (d * n).sum(1)), q, n


@nb.njit(parallel=True, cache=True, fastmath=True)
def _tron(P, S, gt, sig, GP, GS, ts):
    n, m, c = len(P), len(S), gt.shape[1]
    ra = np.zeros((n, c), np.float32)
    for i in nb.prange(n):
        k2 = -0.5 / (sig[i] * sig[i])
        cat = 12.5 * sig[i] * sig[i]
        tong = np.float32(0)
        for j in range(m):
            d = (P[i, 0] - S[j, 0]) ** 2 + (P[i, 1] - S[j, 1]) ** 2 + (P[i, 2] - S[j, 2]) ** 2
            if d > cat:
                continue
            g = np.float32(1e-4)
            for q in range(GP.shape[1]):
                g += GP[i, q] * GS[j, q]
            w = np.float32(np.exp(d * k2)) * g * ts[j]
            tong += w
            for q in range(c):
                ra[i, q] += w * gt[j, q]
        if tong > 0:
            for q in range(c):
                ra[i, q] /= tong
    return ra


def tron(P, S, gt, sig, GP, GS, ts=None):
    """Trung bình Gauss chuẩn hoá của giá trị `gt` đặt tại S, lấy ở P; `sig` riêng từng điểm P; G* là nhóm chi."""
    f = lambda x: np.ascontiguousarray(x, np.float32)
    return _tron(f(P), f(S), f(gt), f(np.broadcast_to(sig, len(P))), f(GP), f(GS), f(np.ones(len(S)) if ts is None else ts)).astype(float)


@nb.njit(parallel=True, cache=True, fastmath=True)
def tia(P, N, A, E1, E2, tam, r2, t0, t1):
    """Tia P + t·N với t trong [t0, t1] có trúng tam giác nào không (tam, r2: cầu bao từng tam giác)."""
    ra = np.zeros(len(P), nb.boolean)
    giua, nua = 0.5 * (t0 + t1), 0.5 * (t1 - t0)
    for i in nb.prange(len(P)):
        n = N[i]
        m = P[i] + giua * n
        for k in range(len(A)):
            d = (m[0] - tam[k, 0]) ** 2 + (m[1] - tam[k, 1]) ** 2 + (m[2] - tam[k, 2]) ** 2
            if d > (nua + r2[k]) ** 2:
                continue
            h = np.cross(n, E2[k])
            a = E1[k] @ h
            if abs(a) < 1e-14:
                continue
            s = P[i] - A[k]
            u = (s @ h) / a
            if u < 0 or u > 1:
                continue
            q = np.cross(s, E1[k])
            v = (n @ q) / a
            if v < 0 or u + v > 1:
                continue
            t = (E2[k] @ q) / a
            if t0 <= t <= t1:
                ra[i] = True
                break
    return ra


def bi_che(P, N, V, T, t0=-0.015, t1=0.03):
    X = V[T]
    c = X.mean(1)
    f = np.ascontiguousarray
    return tia(f(P), f(N), f(X[:, 0]), f(X[:, 1] - X[:, 0]), f(X[:, 2] - X[:, 0]), c, np.linalg.norm(X - c[:, None], axis=2).max(1), t0, t1)


def lay_mau(V, T, so, hat=0):
    """Rải đều `so` điểm theo diện tích: (tam giác, trọng tâm)."""
    rng = np.random.default_rng(hat)
    s = np.linalg.norm(phap_mat(V, T), axis=1)
    t = np.searchsorted(np.cumsum(s) / s.sum(), (np.arange(so) + rng.random(so)) / so).clip(0, len(T) - 1)
    r, q = np.sqrt(rng.random(so)), rng.random(so)
    return t, np.stack([1 - r, r * (1 - q), r * q], 1)


def canh_bien(V, T):
    """Đỉnh nằm trên mép hở (sau khi hàn đỉnh trùng vị trí)."""
    _, g = np.unique(np.round(V, 6), axis=0, return_inverse=True)
    t = g.ravel()[T]
    e = np.sort(np.concatenate([t[:, [0, 1]], t[:, [1, 2]], t[:, [2, 0]]]), 1)
    u, n = np.unique(e, axis=0, return_counts=True)
    b = np.zeros(g.max() + 1, bool)
    b[u[n == 1].ravel()] = True
    return b[g.ravel()]
