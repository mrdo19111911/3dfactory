"""Phan loai tung tia: mat dac dau tien gap la da hay toc; da lo thi K1 / K2 / K3.
Ma: 0 = khong trung gi, 1 = toc dac che, 2 = K1 (khong co tam giac toc tren tia), 3 = K2 (co toc dac nhung nam DUOI da),
4 = K3 (chi co toc trong suot (alpha sau lam sac < 0.5) tren tia)."""
import numpy as np
from PIL import Image

import sys as _s, os as _o
_s.path.insert(0, _o.path.dirname(_o.path.abspath(__file__)))
import tia

MAU = np.array([[255, 255, 255], [150, 150, 150], [220, 30, 30], [30, 80, 230], [240, 200, 0]], np.uint8)


def alpha_tai(hits, T, uv, a, dung_sac=True):
    """Alpha (sau lam sac G-6 neu dung_sac) tai diem cat cua cac giao toc; khong anh => 1."""
    if a is None or len(hits) == 0:
        return np.ones(len(hits))
    tg = hits[:, 2].astype(np.int64)
    u, v = hits[:, 3:4], hits[:, 4:5]
    q = (1 - u - v) * uv[T[tg, 0]] + u * uv[T[tg, 1]] + v * uv[T[tg, 2]]
    h, w = a.shape
    px = np.floor(q[:, 0] * w).astype(np.int64) % w
    py = np.floor(q[:, 1] * h).astype(np.int64) % h
    x = a[py, px]
    if dung_sac:
        x = np.clip((x - 0.35) * 8.0 + 0.5, 0.0, 1.0)
    return x


def phan_loai(luoi, Vt, T, uv, a, Vd, Td, dung_sac=True):
    """Tra dict: ma (n_tia,), t_da, t_toc_dac, tg_dac (tam giac toc dac gan nhat), co_toc, t_toc_bat_ky, alpha giao."""
    n = len(luoi.o)
    ht = tia.giao(luoi, Vt, T)
    hd = tia.giao(luoi, Vd, Td)
    INF = np.inf
    t_da = np.full(n, INF)
    if len(hd):
        np.minimum.at(t_da, hd[:, 0].astype(np.int64), hd[:, 1])
    al = alpha_tai(ht, T, uv, a, dung_sac)
    dac = al >= 0.5
    r = ht[:, 0].astype(np.int64)
    t_dac = np.full(n, INF)
    if dac.any():
        np.minimum.at(t_dac, r[dac], ht[dac, 1])
    co_toc = np.zeros(n, bool)
    co_toc[r] = True
    # tam giac toc dac gan nhat moi tia
    tg_dac = np.full(n, -1)
    if dac.any():
        hh = ht[dac]
        thu_tu = np.lexsort((hh[:, 1], hh[:, 0]))
        hh = hh[thu_tu]
        dau = np.ones(len(hh), bool)
        dau[1:] = hh[1:, 0] != hh[:-1, 0]
        tg_dac[hh[dau, 0].astype(np.int64)] = hh[dau, 2].astype(np.int64)
    # toc (bat ky alpha) truoc da
    t_bk = np.full(n, INF)
    if len(ht):
        np.minimum.at(t_bk, r, ht[:, 1])
    ma = np.zeros(n, np.int8)
    ma[t_dac < INF] = 1
    lo = (t_da < INF) & (t_da < t_dac)
    ma[lo] = 4
    ma[lo & ~co_toc] = 2
    ma[lo & (t_dac < INF)] = 3
    return {'ma': ma, 't_da': t_da, 't_dac': t_dac, 'tg_dac': tg_dac, 'co_toc': co_toc, 't_bk': t_bk, 'al': al, 'ht': ht}


def anh_ban_do(ma, ni, nj, duong, phong=3, nen=None):
    """Ban do truu tuong (hang = theta / y, cot = psi / x nguoi nhin), phong to `phong` lan."""
    m = MAU[ma.reshape(ni, nj)]
    if nen is not None:
        m[nen.reshape(ni, nj)] = [235, 235, 235]
    im = Image.fromarray(m).resize((nj * phong, ni * phong), Image.NEAREST)
    im.save(duong)


def thong_ke(ma, mien):
    """% tia trong `mien` (bool) theo ma 2/3/4 va tong lo da."""
    n = max(int(mien.sum()), 1)
    k = [100.0 * np.count_nonzero(mien & (ma == c)) / n for c in (2, 3, 4)]
    return {'n': n, 'K1': k[0], 'K2': k[1], 'K3': k[2], 'lo': sum(k)}
