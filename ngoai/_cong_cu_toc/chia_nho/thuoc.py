"""Thuoc do: (1) lo da K2 nua sau dau (cach lop.py); (2) dao lop tu sau (S) / tu tren (T), 1 mm (cach a10.py), co ho tro luoi da chia nho
(cha = tam giac goc cua moi tam giac; doi = tam giac co dinh bi doi). V0 = s3 la moc 'khong dao'."""
import os, sys
D = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(D, '..', 'goc_lo'))
sys.path.insert(0, os.path.join(D, '..', 'goc_toi'))
import numpy as np
import du_lieu as dl, tia, phan_loai as pl

C = dl.chung()
LX = tia.XuyenTam(C['O'])
SO = (LX.th.ravel() <= np.radians(85)) & (np.abs(LX.ps.ravel()) <= np.radians(70))


class TrucTren:
    def __init__(self, O, x_ban=0.14, z_lo=-0.14, z_hi=0.16, buoc=0.001, y0=1.95, y_qua=0.35):
        self.O, self.b = np.asarray(O, float), buoc
        self.ni = int(round((z_hi - z_lo) / buoc)); self.nj = int(round(2 * x_ban / buoc))
        self.x0, self.z0 = x_ban, z_hi
        z = z_hi - (np.arange(self.ni) + 0.5) * buoc; x = x_ban - (np.arange(self.nj) + 0.5) * buoc
        Z, X = np.meshgrid(z, x, indexing='ij'); self.X, self.Z = X, Z
        self.o = np.stack([X, np.full_like(X, y0), Z], -1).reshape(-1, 3)
        self.d = np.tile([0.0, -1.0, 0.0], (len(self.o), 1))
        self.tmax = np.full(len(self.o), y0 - 1.2)

    def o_cua(self, P):
        a = (self.z0 - P[..., 2]) / self.b; c = (self.x0 - P[..., 0]) / self.b
        return tia._hop(a.min(1), a.max(1), c.min(1), c.max(1), self.ni, self.nj, np.zeros(len(P), bool))


def _tda(L, Vd, Td):
    hd = tia.giao(L, Vd, Td); t = np.full(len(L.o), np.inf)
    np.minimum.at(t, hd[:, 0].astype(np.int64), hd[:, 1]); return t


class Chung:
    """Cai dung chung moi kieu: da B, tia, t_da."""
    def __init__(self):
        self.Vd, self.Td = dl.da(3)
        self.L = {'S': tia.TrucGiao(C['O'], x_ban=0.13, y_tren=1.80, y_duoi=1.30, buoc=0.001), 'T': TrucTren(C['O'])}
        self.tda = {k: _tda(L, self.Vd, self.Td) for k, L in self.L.items()}


def _dau(L, V, T, alpha, tda):
    """Tia -> (tam giac dac tren cung, t, hits_tat_ca) - tam giac dac (alpha sau lam sac >= 0.5), chi lop tren da."""
    ht = tia.giao(L, V, T)
    n = len(L.o)
    r = ht[:, 0].astype(np.int64); tg = ht[:, 2].astype(np.int64)
    if alpha is None:
        ok = np.ones(len(ht), bool)
    else:
        q = (1 - ht[:, 3:4] - ht[:, 4:5]) * alpha['uv'][T[tg, 0]] + ht[:, 3:4] * alpha['uv'][T[tg, 1]] + ht[:, 4:5] * alpha['uv'][T[tg, 2]]
        h, w = alpha['a'].shape
        ok = alpha['a'][np.floor(q[:, 1] * h).astype(np.int64) % h, np.floor(q[:, 0] * w).astype(np.int64) % w] >= 0.5
    ok &= ht[:, 1] < tda[r]
    o = np.lexsort((ht[ok, 1], r[ok]))
    rr, tt, gg = r[ok][o], ht[ok, 1][o], tg[ok][o]
    dau = np.ones(len(rr), bool); dau[1:] = rr[1:] != rr[:-1]
    TG = np.full(n, -1); TT = np.full(n, np.inf)
    TG[rr[dau]] = gg[dau]; TT[rr[dau]] = tt[dau]
    return TG, TT, r, ht[:, 1], tg


class Kieu:
    def __init__(self, id_, ch):
        self.id, self.ch = id_, ch
        self.T0, uv, a, m = dl.toc_chung(id_)
        self.uv0 = uv
        self.a = None if a is None else np.clip((a - 0.35) * 8.0 + 0.5, 0.0, 1.0)
        self.V0 = dl.toc(id_, 's3')
        self.nt0 = len(self.T0)
        self.truoc = {}
        for k, L in ch.L.items():
            TG, TT, r, t, tg = _dau(L, self.V0, self.T0, self._al(uv), ch.tda[k])
            key = r * self.nt0 + tg; o = np.argsort(key)
            self.truoc[k] = (TG, TT, key[o], t[o])

    def _al(self, uv):
        return None if self.a is None else {'a': self.a, 'uv': uv}

    def k2(self, V, T, uv):
        ma = pl.phan_loai(LX, V, T, uv, self.a, self.ch.Vd, self.ch.Td)['ma']
        return pl.thong_ke(ma, SO)['K2']

    def dao(self, V, T, uv, cha, doi_tam):
        """Dien tich (mm2) dao lop tu sau (S) va tu tren (T). doi_tam (m,) bool: tam giac co dinh bi doi."""
        kq = {}
        for k, L in self.ch.L.items():
            TGt, Tt, kb, tb = self.truoc[k]
            TGs, Ts, r, t, tg = _dau(L, V, T, self._al(uv), self.ch.tda[k])
            pS = np.where(TGs >= 0, cha[np.maximum(TGs, 0)], -1)
            X = (TGs >= 0) & doi_tam[np.maximum(TGs, 0)] & (pS != TGt)
            rr = np.flatnonzero(X)
            Bm = rr[TGt[rr] >= 0]
            kx = Bm * self.nt0 + pS[Bm]
            i = np.minimum(np.searchsorted(kb, kx), len(kb) - 1)
            tx = np.where(kb[i] == kx, tb[i], np.nan)
            ty = Tt[Bm]
            # t sau nang cua Y (tam giac goc TGt[Bm]) = min t cac tam giac con cua Y
            ks = r * self.nt0 + cha[tg]
            o = np.argsort(ks, kind='stable'); ks2, ts2 = ks[o], t[o]
            ky = Bm * self.nt0 + TGt[Bm]
            j = np.minimum(np.searchsorted(ks2, ky), len(ks2) - 1)
            tys = np.where(ks2[j] == ky, ts2[j], np.nan)
            inv = (tx > ty + 1e-6) & (Ts[Bm] < tys - 1e-6)
            kq[k] = float(inv.sum())          # 1 mm2 moi tia
            kq[k + '05'] = float(((tx > ty + 1e-6) & (Ts[Bm] < tys - 5e-5)).sum())   # dao THUC: X vuot Y > 0,05 mm
        return kq
