"""Khoang cach CO DAU toi da B (kc > 0 ben ngoai) + phap tuyen da ngoai huong, chinh xac (diem - tam giac), luoi tam giac.
Hai tang: tam 4 mm (kc chinh xac khi |kc| <= 4 mm), roi tam 10 mm cho diem con lai. Khong tim thay => kc = +10 mm, n = huong tu tam dau."""
import numpy as np

TANG = ((0.004, 0.006), (0.010, 0.015))   # (tam, o)


def _phap_dinh(V, T):
    fn = np.cross(V[T[:, 1]] - V[T[:, 0]], V[T[:, 2]] - V[T[:, 0]])
    n = np.zeros_like(V)
    for k in range(3):
        np.add.at(n, T[:, k], fn)
    l = np.linalg.norm(n, axis=1, keepdims=True)
    return n / np.maximum(l, 1e-18)


def gan_tam_giac(P, A, B, C):
    """Diem gan nhat tren tam giac (Ericson). Tra (bary (k,3), cp (k,3))."""
    ab, ac, ap = B - A, C - A, P - A
    d1, d2 = (ab * ap).sum(1), (ac * ap).sum(1)
    bp = P - B
    d3, d4 = (ab * bp).sum(1), (ac * bp).sum(1)
    cq = P - C
    d5, d6 = (ab * cq).sum(1), (ac * cq).sum(1)
    vc, vb, va = d1 * d4 - d3 * d2, d5 * d2 - d1 * d6, d3 * d6 - d5 * d4
    sd = lambda a, b: a / np.where(np.abs(b) < 1e-30, 1e-30, b)
    den = sd(1.0, va + vb + vc)
    v_in, w_in = vb * den, vc * den
    z, o = np.zeros_like(d1), np.ones_like(d1)
    cA = (d1 <= 0) & (d2 <= 0)
    cB = (d3 >= 0) & (d4 <= d3)
    cAB = (vc <= 0) & (d1 >= 0) & (d3 <= 0)
    cC = (d6 >= 0) & (d5 <= d6)
    cAC = (vb <= 0) & (d2 >= 0) & (d6 <= 0)
    cBC = (va <= 0) & ((d4 - d3) >= 0) & ((d5 - d6) >= 0)
    t_ab, t_ac = sd(d1, d1 - d3), sd(d2, d2 - d6)
    t_bc = sd(d4 - d3, (d4 - d3) + (d5 - d6))
    u = np.select([cA, cB, cAB, cC, cAC, cBC], [o, z, 1 - t_ab, z, 1 - t_ac, z], 1 - v_in - w_in)
    v = np.select([cA, cB, cAB, cC, cAC, cBC], [z, o, t_ab, z, z, 1 - t_bc], v_in)
    w = 1 - u - v
    bary = np.stack([u, v, w], 1)
    cp = bary[:, 0:1] * A + bary[:, 1:2] * B + bary[:, 2:3] * C
    return bary, cp


class Da:
    def __init__(self, V, T, O, y_min=1.0):
        keep = (V[T][:, :, 1] > y_min).any(1)
        self.V, self.T, self.O = V, T[keep], np.asarray(O, float)
        self.N = _phap_dinh(V, T)
        self.lo = V.min(0) - 0.05
        self.hi = V.max(0) + 0.05
        self.luoi = [self._xay(r, o) for r, o in TANG]

    def _xay(self, reach, cell):
        P = self.V[self.T]
        lo = np.floor((P.min(1) - reach - self.lo) / cell).astype(np.int64)
        hi = np.floor((P.max(1) + reach - self.lo) / cell).astype(np.int64)
        dim = np.floor((self.hi - self.lo) / cell).astype(np.int64) + 2
        lo, hi = np.clip(lo, 0, dim - 1), np.clip(hi, 0, dim - 1)
        n = hi - lo + 1
        tot = n.prod(1)
        tg = np.repeat(np.arange(len(P)), tot)
        k = np.arange(len(tg)) - np.repeat(np.cumsum(tot) - tot, tot)
        nz, ny = n[tg, 2], n[tg, 1]
        iz, iy, ix = k % nz, (k // nz) % ny, k // (nz * ny)
        c = lo[tg] + np.stack([ix, iy, iz], 1)
        key = (c[:, 0] * dim[1] + c[:, 1]) * dim[2] + c[:, 2]
        o = np.argsort(key, kind='stable')
        return dict(reach=reach, cell=cell, dim=dim, key=key[o], tri=tg[o])

    def _tang(self, Q, g, chunk=12000):
        """Tra (d, n, bary, tri, thay) cho Q; thay = co tam giac trong tam g."""
        m = len(Q)
        d, thay = np.full(m, np.inf), np.zeros(m, bool)
        n = np.zeros((m, 3)); tri = np.full(m, -1)
        for s in range(0, m, chunk):
            q = Q[s:s + chunk]
            c = np.floor((q - self.lo) / g['cell']).astype(np.int64)
            ok = ((c >= 0) & (c < g['dim'])).all(1)
            key = (np.clip(c[:, 0], 0, g['dim'][0] - 1) * g['dim'][1] + np.clip(c[:, 1], 0, g['dim'][1] - 1)) * g['dim'][2] + np.clip(c[:, 2], 0, g['dim'][2] - 1)
            a = np.searchsorted(g['key'], key, 'left')
            b = np.searchsorted(g['key'], key, 'right')
            cnt = np.where(ok, b - a, 0)
            tot = int(cnt.sum())
            if tot == 0:
                continue
            qi = np.repeat(np.arange(len(q)), cnt)
            k = np.arange(tot) - np.repeat(np.cumsum(cnt) - cnt, cnt)
            tj = g['tri'][np.repeat(a, cnt) + k]
            Pq = q[qi]
            P = self.V[self.T[tj]]
            bary, cp = gan_tam_giac(Pq, P[:, 0], P[:, 1], P[:, 2])
            d2 = ((Pq - cp) ** 2).sum(1)
            st = np.cumsum(cnt) - cnt
            has = cnt > 0
            mn = np.full(len(q), np.inf)
            mn[has] = np.minimum.reduceat(d2, st[has])
            la = d2 == mn[qi]
            first = np.full(len(q), -1)
            idx = np.flatnonzero(la)
            first[qi[idx[::-1]]] = idx[::-1]
            f = first >= 0
            fi = first[f]
            tv = self.T[tj[fi]]
            nn = (bary[fi][:, :, None] * self.N[tv]).sum(1)
            nn /= np.maximum(np.linalg.norm(nn, axis=1, keepdims=True), 1e-18)
            dist = np.sqrt(d2[fi])
            sg = np.where(((Pq[fi] - cp[fi]) * nn).sum(1) < 0, -1.0, 1.0)
            sel = np.flatnonzero(f) + s
            d[sel], n[sel], tri[sel] = dist * sg, nn, tj[fi]
            thay[sel] = dist <= g['reach']
        return d, n, tri, thay

    def truy(self, Q):
        """(kc, n, xa): xa = so diem khong tim thay tam giac trong 10 mm (kc dat +10 mm)."""
        Q = np.asarray(Q, float)
        d, n, tri, thay = self._tang(Q, self.luoi[0])
        con = np.flatnonzero(~thay)
        if len(con):
            d2, n2, _, th2 = self._tang(Q[con], self.luoi[1])
            d[con[th2]], n[con[th2]] = d2[th2], n2[th2]
            thay[con[th2]] = True
        xa = int((~thay).sum())
        if xa:
            r = Q[~thay] - self.O
            n[~thay] = r / np.maximum(np.linalg.norm(r, axis=1, keepdims=True), 1e-9)
            d[~thay] = 0.010
        return d, n, xa
