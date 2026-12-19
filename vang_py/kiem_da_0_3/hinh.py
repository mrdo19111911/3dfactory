"""Kiểm độc lập DA-0.3 — hàm hình học viết lại từ đầu (KHÔNG import code tác giả hay bo_xuong).
Mọi hàm nhận mảng glTF đọc từ golden (vao.*)."""
from __future__ import annotations

import numpy as np


def lbs_csr(p, con_tro, xuong, w, M):
    """x_i = Σ_k w_k · M[b_k] · [p_i, 1] với da CSR."""
    hang = np.repeat(np.arange(len(p)), np.diff(con_tro))
    ph = np.concatenate([p, np.ones((len(p), 1))], 1)
    dong = np.einsum("kij,kj->ki", M[xuong][:, :3, :], ph[hang]) * w[:, None].astype(np.float64)
    x = np.zeros_like(p)
    np.add.at(x, hang, dong)
    return x


def xoay_dinh(n, con_tro, xuong, w, M):
    """(N,3,3) Σ w·R của mỗi đỉnh."""
    hang = np.repeat(np.arange(n), np.diff(con_tro))
    R = np.zeros((n, 3, 3))
    np.add.at(R, hang, M[xuong][:, :3, :3] * w[:, None, None].astype(np.float64))
    return R


def phap(x, t):
    return np.cross(x[t[:, 1]] - x[t[:, 0]], x[t[:, 2]] - x[t[:, 0]])


def lat_gian(x0, x, t, R):
    """lật = <R̄·n0, n1> < 0 (R̄ = trung bình R 3 đỉnh); tỉ lệ diện tích; tỉ lệ cạnh."""
    n0, n1 = phap(x0, t), phap(x, t)
    kv = np.einsum("tij,tj->ti", R[t].mean(1), n0)
    lat = (kv * n1).sum(1) < 0
    dt = np.linalg.norm(n1, axis=1) / np.linalg.norm(n0, axis=1)
    canh = lambda y: np.linalg.norm(y[t[:, [1, 2, 0]]] - y[t], axis=2)  # noqa: E731  cạnh (0→1, 1→2, 2→0)
    return lat, dt, canh(x) / canh(x0)


def _cung_phia(a, b, c, d, p, q):
    """Dấu thể tích có hướng (a,b,c,p) và (a,b,c,q) ngược nhau hẳn."""
    n = np.cross(b - a, c - a)
    s1, s2 = ((p - a) * n).sum(1), ((q - a) * n).sum(1)
    return s1 * s2 < 0


def _canh_xuyen(p, q, A, B, C):
    """Đoạn pq xuyên tam giác ABC (bên trong ngặt): p,q khác phía mặt phẳng và 3 thể tích (p,q,cạnh) cùng dấu."""
    n = np.cross(B - A, C - A)
    s1, s2 = ((p - A) * n).sum(1), ((q - A) * n).sum(1)
    khac = s1 * s2 < 0
    d = q - p
    v = [((np.cross(U - p, V - p)) * d).sum(1) for U, V in ((A, B), (B, C), (C, A))]
    cung = ((v[0] > 0) & (v[1] > 0) & (v[2] > 0)) | ((v[0] < 0) & (v[1] < 0) & (v[2] < 0))
    return khac & cung


def cap_xuyen(x, t, khoi=300):
    """Cặp (i<j, chỉ số trong t) không chung đỉnh và cắt nhau. Lọc hộp vét cạn theo khối hàng."""
    P = x[t]
    lo, hi = P.min(1), P.max(1)
    T = len(t)
    ra = []
    for s in range(0, T, khoi):
        e = min(T, s + khoi)
        ov = ((lo[s:e, None] <= hi[None]) & (hi[s:e, None] >= lo[None])).all(-1)
        i, j = np.nonzero(ov)
        i = i + s
        m = j > i
        i, j = i[m], j[m]
        chung = (t[i][:, :, None] == t[j][:, None, :]).any((1, 2))
        i, j = i[~chung], j[~chung]
        cat = np.zeros(len(i), bool)
        for a, b in ((i, j), (j, i)):
            for k in range(3):
                cat |= _canh_xuyen(P[a, k], P[a, (k + 1) % 3], P[b, 0], P[b, 1], P[b, 2])
        ra.append(np.stack([i[cat], j[cat]], 1))
    return np.concatenate(ra) if ra else np.zeros((0, 2), int)


def nhi_dien(x, t):
    """{cạnh (a<b): góc độ} cho cạnh có ĐÚNG 2 tam giác; trả thêm số cạnh có >2 tam giác."""
    n = phap(x, t)
    n = n / np.linalg.norm(n, axis=1, keepdims=True)
    mat = {}
    for f, tr in enumerate(t):
        for a, b in ((tr[0], tr[1]), (tr[1], tr[2]), (tr[2], tr[0])):
            mat.setdefault((min(a, b), max(a, b)), []).append(f)
    goc, nhieu = {}, 0
    for k, fs in mat.items():
        if len(fs) == 2:
            goc[k] = np.degrees(np.arccos(np.clip(n[fs[0]] @ n[fs[1]], -1, 1)))
        elif len(fs) > 2:
            nhieu += 1
    return goc, nhieu


def the_tich(x, t):
    """Thể tích kín: phân kỳ + nắp quạt cho từng vòng biên (vòng = đi theo cạnh biên có hướng)."""
    o = x[np.unique(t)].mean(0)
    v = sum(np.dot(x[a] - o, np.cross(x[b] - o, x[c] - o)) for a, b, c in t)
    co = set()
    for a, b, c in t:
        co |= {(a, b), (b, c), (c, a)}
    bien = [e for e in co if (e[1], e[0]) not in co]
    ke = {}
    for a, b in bien:
        ke.setdefault(a, []).append(b)
    dung, so_vong = set(), 0
    for a0, b0 in bien:
        if (a0, b0) in dung:
            continue
        vong, a, b = [], a0, b0
        while (a, b) not in dung:
            dung.add((a, b)); vong.append((a, b))
            nxt = [c for c in ke.get(b, []) if (b, c) not in dung]
            if not nxt:
                break
            a, b = b, nxt[0]
        so_vong += 1
        m = x[[e[0] for e in vong]].mean(0)
        for a, b in vong:                     # nắp (b, a, m): đóng mặt theo chiều ngược cạnh biên
            v += np.dot(x[b] - o, np.cross(x[a] - o, m - o))
    return abs(v) / 6.0, so_vong
