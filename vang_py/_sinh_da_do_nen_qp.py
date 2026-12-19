"""DA-3.15 — bản Python của `xuong/crates/xuong-da/src/cat_k/qp.rs` (chọn tập giữ ≤ k + khớp trọng số KKT, lặp trọng
số nhân, minimax trên các mẫu). CHÉP ĐÚNG DÃY PHÉP TÍNH của Rust (cùng thứ tự cộng, cùng chọn trụ Gauss "trụ lớn nhất,
hoà → hàng SAU", cùng thứ tự duyệt tập con) để ra cùng số tới làm tròn — phép cộng dồn theo mẫu dùng
`np.add.accumulate` (cộng tuần tự trái → phải, như vòng lặp Rust), không dùng `np.sum` (cộng theo cặp).
"""
from __future__ import annotations

from itertools import combinations

import numpy as np

CHINH_QUY = 1e-6
VONG = 40


def _tong(a, truc):
    """Tổng tuần tự (trái → phải) dọc trục `truc` — như `iter().sum()` / vòng `+=` của Rust."""
    return np.add.accumulate(a, axis=truc).take(-1, axis=truc)


def minimax(qs, ws, k, duoc):
    """qs (S, m, m) float64, ws (m,) → (x theo vị trí trong hàng, max_s E_s). Như `qp::minimax`."""
    m = len(ws)
    lam = np.ones(len(qs))
    tot = ([ws[t] if t < k else 0.0 for t in range(m)], float("inf"))
    for _ in range(VONG):
        q = _tong(lam[:, None, None] * qs, 0).copy()
        vet = 0.0
        for i in range(m):
            vet += q[i, i]
        vet = vet / float(max(m, 1))
        for i in range(m):
            q[i, i] += CHINH_QUY * vet + 1e-12
        x, gia = giai_hang(q.tolist(), ws, k, duoc)
        if not np.isfinite(gia):
            break
        d = np.asarray(x) - np.asarray(ws)
        trong = _tong(qs * d[None, None, :], 2)            # (S, m): Σ_j q_ij d_j
        e = np.maximum(_tong(d[None, :] * trong, 1), 0.0)   # (S,)
        lon = 0.0
        for v in e.tolist():
            lon = max(lon, v)
        if lon < tot[1]:
            tot = (x, lon)
        tong = float(_tong(lam * e, 0))
        if tong <= 0.0:
            break
        lam = np.maximum(lam * e / tong, 1e-9)
    return tot


def giai_hang(q, ws, k, duoc):
    """Như `qp::giai_hang` (q: list m×m)."""
    m = len(ws)
    qw = []
    for i in range(m):
        s = 0.0
        for j in range(m):
            s += q[i][j] * ws[j]
        qw.append(s)
    wqw = 0.0
    for i in range(m):
        wqw += ws[i] * qw[i]
    cho = list(duoc) if len(duoc) else list(range(m))
    tot = ([], float("inf"))
    for t in range(1, min(k, len(cho)) + 1):
        for c in combinations(range(len(cho)), t):
            tap = [cho[i] for i in c]
            r = giai_tap(q, qw, wqw, tap)
            if r is not None and r[1] < tot[1]:
                day = [0.0] * m
                for i, v in zip(tap, r[0]):
                    day[i] = v
                tot = (day, r[1])
    return tot


def giai_tap(q, qw, wqw, tap):
    t = len(tap)
    a = [[0.0] * (t + 1) for _ in range(t + 1)]
    b = [0.0] * (t + 1)
    for r, i in enumerate(tap):
        for s, j in enumerate(tap):
            a[r][s] = q[i][j]
        a[r][t] = 0.5
        a[t][r] = 1.0
        b[r] = qw[i]
    b[t] = 1.0
    x = giai(a, b)
    if x is None:
        return None
    x = x[:t]
    if any(v < 0.0 or not np.isfinite(v) for v in x):
        return None
    gia = wqw
    for r, i in enumerate(tap):
        gia -= 2.0 * x[r] * qw[i]
        for s, j in enumerate(tap):
            gia += x[r] * q[i][j] * x[s]
    return x, gia


def giai(a, b):
    """Gauss chọn trụ như Rust `qp::giai` (max_by: hoà → phần tử SAU); None nếu suy biến."""
    n = len(b)
    thang = 0.0
    for r in a:
        for v in r:
            thang = max(thang, abs(v))
    for c in range(n):
        p = c
        for i in range(c + 1, n):
            if abs(a[i][c]) >= abs(a[p][c]):
                p = i
        if abs(a[p][c]) <= 1e-14 * thang:
            return None
        a[c], a[p] = a[p], a[c]
        b[c], b[p] = b[p], b[c]
        for r in range(c + 1, n):
            f = a[r][c] / a[c][c]
            for kk in range(c, n):
                a[r][kk] -= f * a[c][kk]
            b[r] -= f * b[c]
    x = [0.0] * n
    for c in range(n - 1, -1, -1):
        s = 0.0
        for kk in range(c + 1, n):
            s += a[c][kk] * x[kk]
        x[c] = (b[c] - s) / a[c][c]
    return x


def so_tap(m, k):
    s = 0
    for t in range(1, min(k, m) + 1):
        c = 1
        for i in range(t):
            c = c * (m - i) // (i + 1)
        s += c
    return s
