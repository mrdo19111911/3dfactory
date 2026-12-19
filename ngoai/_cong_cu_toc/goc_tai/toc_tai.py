"""Nap toc 1 kieu + da dau (A, B) + vanh tai; dung chung cho cat_tai / mat_nhin."""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import ben, tai, du_lieu as dl

GD = ['g', 'g2', 'pre', 's2', 's3', 's1']
_CACHE = {}


def da_tai():
    """{'A': (V_khung_chua_dy, T_dau), 'B': (V, T_dau)} + anh tai (tai.tai_hai_dau) ; T_dau = tam giac dau, chi so goc -> map."""
    if 'da' not in _CACHE:
        r = tai.tai_hai_dau()
        out = {}
        for ten, gd in (('A', 0), ('B', 3)):
            V, T = dl.da(gd)
            out[ten] = dict(V=V, T=T, Th=ben.cat_dau(V, T), tai={d: r[(ten, d)] for d in (1, -1)})
        _CACHE['da'] = out
    return _CACHE['da']


def opaque_tam_giac(T, uv, a):
    """Tam giac dac: trung binh alpha (sau lam sac G-6) tai 6 diem trong >= 0.5; khong anh => dac het."""
    if a is None:
        return np.ones(len(T), bool)
    bar = np.array([[.2, .2], [.6, .2], [.2, .6], [.45, .1], [.1, .45], [.45, .45]])
    h, w = a.shape
    s = np.zeros(len(T))
    for u, v in bar:
        q = (1 - u - v) * uv[T[:, 0]] + u * uv[T[:, 1]] + v * uv[T[:, 2]]
        px = np.floor(q[:, 0] * w).astype(np.int64) % w
        py = np.floor(q[:, 1] * h).astype(np.int64) % h
        s += dl.lam_sac(a[py, px])
    return s / len(bar) >= 0.5


def nap(id_):
    T, uv, a, m = dl.toc_chung(id_)
    return dict(id=id_, T=T, uv=uv, a=a, dac=opaque_tam_giac(T, uv, a))


def toc_gd(id_, g):
    return dl.toc(id_, g)
