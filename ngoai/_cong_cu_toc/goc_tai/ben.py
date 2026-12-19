"""Tia truc giao tu ben (+x hoac -x) nhin vao dau, luoi 1 mm theo (y, z). Dung lai tia.giao (cot = z tang)."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'goc_lo'))
import numpy as np
import tia, du_lieu as dl

X_BAT_DAU = 0.20


class Ben:
    def __init__(self, dau, y_tren=1.76, y_duoi=1.50, z_lo=-0.14, z_hi=0.10, buoc=0.001):
        self.b, self.y0, self.z0, self.dau = buoc, y_tren, z_lo, dau
        self.ni = int(round((y_tren - y_duoi) / buoc)); self.nj = int(round((z_hi - z_lo) / buoc))
        y = y_tren - (np.arange(self.ni) + 0.5) * buoc
        z = z_lo + (np.arange(self.nj) + 0.5) * buoc
        self.Y, self.Z = np.meshgrid(y, z, indexing='ij')
        self.o = np.stack([np.full(self.Y.size, dau * X_BAT_DAU), self.Y.ravel(), self.Z.ravel()], -1)
        self.d = np.tile([-dau * 1.0, 0.0, 0.0], (self.o.shape[0], 1))
        self.tmax = np.full(self.o.shape[0], 2 * X_BAT_DAU)

    def o_cua(self, P):
        a = (self.y0 - P[..., 1]) / self.b
        c = (P[..., 2] - self.z0) / self.b
        return tia._hop(a.min(1), a.max(1), c.min(1), c.max(1), self.ni, self.nj, np.zeros(len(P), bool))


def cat_dau(V, T, y_duoi=1.30, x_max=0.16):
    """Giu tam giac cua dau (da B la ca than)."""
    ok = (V[T][:, :, 1].min(1) > y_duoi) & (np.abs(V[T][:, :, 0]).max(1) < x_max)
    return T[ok]


def x_ngoai(V, T, dau):
    """Anh (ni, nj): |x| cua mat NGOAI CUNG tai moi o (y, z); nan = khong trung."""
    L = Ben(dau)
    h = tia.giao(L, V, T)
    tt = np.full(L.o.shape[0], np.inf)
    if len(h):
        np.minimum.at(tt, h[:, 0].astype(np.int64), h[:, 1])
    x = X_BAT_DAU - tt
    x[~np.isfinite(tt)] = np.nan
    return L, x.reshape(L.ni, L.nj)
