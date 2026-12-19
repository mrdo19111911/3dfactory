"""Do tia tren luoi tam giac, chia o theo phep chieu 2D (xuyen tam theo kinh-vi, hoac truc giao nhin tu sau).
Moi tia nam tron trong mot o; tam giac duoc xep vao cac o ma tam o nam trong hop bao hinh chieu cua no (+ le nho).
Giao Moller-Trumbore hai mat (khong bo mat sau)."""
import numpy as np


class XuyenTam:
    """Tia tu ngoai (ban kinh r0) vao tam O; luoi (theta tu dinh, psi tu chinh giua sau, psi > 0 = ben phai nguoi nhin
    tu sau = phia -x). Nhan vat nhin +z."""

    def __init__(self, O, buoc_do=1.0, th_max=125.0, psi_max=90.0, r0=0.40):
        self.O, self.b = np.asarray(O, float), np.radians(buoc_do)
        self.ni = int(round(th_max / buoc_do))
        self.psi0 = np.radians(psi_max)
        self.nj = int(round(2 * psi_max / buoc_do))
        th = (np.arange(self.ni) + 0.5) * self.b
        ps = -self.psi0 + (np.arange(self.nj) + 0.5) * self.b
        TH, PS = np.meshgrid(th, ps, indexing='ij')
        self.th, self.ps = TH, PS
        h = np.stack([-np.sin(TH) * np.sin(PS), np.cos(TH), -np.sin(TH) * np.cos(PS)], -1).reshape(-1, 3)
        self.huong = h
        self.o = self.O + h * r0
        self.d = -h
        self.tmax = np.full(len(h), r0)

    def chieu(self, p):
        v = p - self.O
        r = np.linalg.norm(v, axis=-1)
        th = np.arccos(np.clip(v[..., 1] / np.maximum(r, 1e-12), -1, 1))
        ps = np.arctan2(-v[..., 0], -v[..., 2])
        return th / self.b, (ps + self.psi0) / self.b, th

    def o_cua(self, P):
        """(i0, i1, j0, j1) nguyen cho moi tam giac P (m,3,3); i1 < i0 = bo."""
        a, c, th = self.chieu(P)
        lo_a, hi_a = a.min(1), a.max(1)
        lo_c, hi_c = c.min(1), c.max(1)
        # canh thang chieu xuyen tam = cung tron lon, phong ve phia cuc: theta nho nhat ~ atan(tan(theta_min)*cos(dpsi/2))
        dps = np.minimum((hi_c - lo_c) * self.b, np.pi * 0.999)
        thm = th.min(1)
        cung = np.arctan(np.tan(np.minimum(thm, np.radians(89.9))) * np.cos(dps / 2)) / self.b
        lo_a = np.where(thm < np.radians(89.9), np.minimum(lo_a, cung), lo_a)
        thM = np.pi - th.max(1)
        cung2 = (np.pi - np.arctan(np.tan(np.minimum(thM, np.radians(89.9))) * np.cos(dps / 2))) / self.b
        hi_a = np.where(thM < np.radians(89.9), np.maximum(hi_a, cung2), hi_a)
        cuc = th.min(1) < np.radians(15.0)
        lo_c = np.where(cuc, -1e9, lo_c)
        hi_c = np.where(cuc, 1e9, hi_c)
        bo = (~cuc) & ((hi_c - lo_c) * self.b > np.pi)  # cat qua duong noi phia truoc
        return _hop(lo_a, hi_a, lo_c, hi_c, self.ni, self.nj, bo)


class TrucGiao:
    """Tia song song +z tu phia sau (z = O.z - 0.3) toi z = O.z + z_qua; o 1 mm; cot tang = sang phai nguoi nhin (-x)."""

    def __init__(self, O, x_ban=0.13, y_tren=1.77, y_duoi=1.40, buoc=0.001, z_qua=0.03):
        self.O, self.b = np.asarray(O, float), buoc
        self.x0, self.y0 = x_ban, y_tren
        self.ni = int(round((y_tren - y_duoi) / buoc))
        self.nj = int(round(2 * x_ban / buoc))
        y = y_tren - (np.arange(self.ni) + 0.5) * buoc
        x = x_ban - (np.arange(self.nj) + 0.5) * buoc
        Y, X = np.meshgrid(y, x, indexing='ij')
        self.X, self.Y = X, Y
        z0 = self.O[2] - 0.3
        self.o = np.stack([X, Y, np.full_like(X, z0)], -1).reshape(-1, 3)
        self.d = np.tile([0.0, 0.0, 1.0], (len(self.o), 1))
        self.tmax = np.full(len(self.o), 0.3 + z_qua)

    def o_cua(self, P):
        a = (self.y0 - P[..., 1]) / self.b
        c = (self.x0 - P[..., 0]) / self.b
        return _hop(a.min(1), a.max(1), c.min(1), c.max(1), self.ni, self.nj, np.zeros(len(P), bool))


def _hop(lo_a, hi_a, lo_c, hi_c, ni, nj, bo, le=0.3):
    i0 = np.clip(np.ceil(lo_a - 0.5 - le), 0, ni).astype(np.int64)
    i1 = np.clip(np.floor(hi_a - 0.5 + le), -1, ni - 1).astype(np.int64)
    j0 = np.clip(np.ceil(lo_c - 0.5 - le), 0, nj).astype(np.int64)
    j1 = np.clip(np.floor(hi_c - 0.5 + le), -1, nj - 1).astype(np.int64)
    i1 = np.where(bo, -1, i1)
    return i0, i1, j0, j1


def _cap(i0, i1, j0, j1, nj):
    """Mo rong (tam giac, o) cho cac tam giac."""
    na = np.maximum(i1 - i0 + 1, 0)
    nc = np.maximum(j1 - j0 + 1, 0)
    n = na * nc
    tg = np.repeat(np.arange(len(n)), n)
    if len(tg) == 0:
        return tg, tg
    bat_dau = np.repeat(np.cumsum(n) - n, n)
    k = np.arange(len(tg)) - bat_dau
    ncr = nc[tg]
    ii = i0[tg] + k // np.maximum(ncr, 1)
    jj = j0[tg] + k % np.maximum(ncr, 1)
    return tg, ii * nj + jj


def giao(luoi, V, T, khoi=200000):
    """Moi giao (tia, t, tam giac, u, v) cua luoi tam giac (V, T) voi cac tia cua `luoi` (XuyenTam/TrucGiao)."""
    P = V[T]
    i0, i1, j0, j1 = luoi.o_cua(P)
    co = np.nonzero(i1 >= i0)[0]
    kq = []
    for s in range(0, len(co), khoi // 4):
        idx = co[s:s + khoi // 4]
        tg, r = _cap(i0[idx], i1[idx], j0[idx], j1[idx], luoi.nj)
        if len(tg) == 0:
            continue
        tg = idx[tg]
        v0, e1, e2 = P[tg, 0], P[tg, 1] - P[tg, 0], P[tg, 2] - P[tg, 0]
        o, d = luoi.o[r], luoi.d[r]
        p = np.cross(d, e2)
        det = np.einsum('ij,ij->i', e1, p)
        ok = np.abs(det) > 1e-14
        inv = np.where(ok, 1.0 / np.where(ok, det, 1.0), 0.0)
        s_ = o - v0
        u = np.einsum('ij,ij->i', s_, p) * inv
        q = np.cross(s_, e1)
        v = np.einsum('ij,ij->i', d, q) * inv
        t = np.einsum('ij,ij->i', e2, q) * inv
        ok &= (u >= 0) & (v >= 0) & (u + v <= 1) & (t > 0) & (t < luoi.tmax[r])
        kq.append(np.stack([r[ok], t[ok], tg[ok], u[ok], v[ok]], 1))
    if not kq:
        return np.zeros((0, 5))
    return np.concatenate(kq)
