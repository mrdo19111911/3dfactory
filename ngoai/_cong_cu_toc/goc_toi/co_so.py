"""Co so cho tra goc mang toi: nap hinh hoc TRUOC nang (goc_lo) va SAU nang (day_mat/xuat5), anh tu GLB, do tia truc giao tu sau."""
import os, sys
import numpy as np
D = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(D, '..', 'goc_lo'))
sys.path.insert(0, os.path.join(D, '..', 'goc_ve'))
import du_lieu as dl, tia, glb_io, tu_tep as tt
GOC = os.path.normpath(os.path.join(D, '..', '..', 'makehuman_toc', 'glb_khop_v2'))
XUAT5 = os.path.normpath(os.path.join(D, '..', '..', '..', '_log', 'dot_1812i', 'day_mat', 'xuat5'))
RA = os.path.normpath(os.path.join(D, '..', '..', '..', '_log', 'dot_1812i', 'goc_toi'))
C = dl.chung()


def hinh(id_, gd='s3'):
    """(truoc, sau, T, uv) — truoc = goc_lo, sau = xuat5 (da nang)."""
    a = dl.toc(id_, gd)
    b = np.fromfile(os.path.join(XUAT5, '%s.%s.f32' % (id_, gd)), '<f4').reshape(-1, 3).astype(np.float64)
    T, uv, al, m = dl.toc_chung(id_)
    return a, b, T, uv


def anh(id_):
    """(G, H, A) uint8 RGBA: G = anh_tu_tep, H = lam_sac(G) (cai app dua len GPU), A = anh goc."""
    js, b = glb_io.doc(os.path.join(GOC, id_ + '.glb'))
    A = glb_io.doc_anh(js, b)[0]
    G, tb, mg, tang = tt.anh_tu_tep(A)
    return G, tt.lam_sac(G), A, tb


def tren_cung(L, V, T, uv, H, ngay_alpha=0.5, t_da=None):
    """Moi tia: tam giac DAC (alpha>=0.5 sau lam_sac) gan nhat + t + (u,v); -1 neu khong. Va t_da khong tinh (chi toc)."""
    ht = tia.giao(L, V, T)
    n = len(L.o)
    r = ht[:, 0].astype(np.int64); tg = ht[:, 2].astype(np.int64)
    u, v = ht[:, 3:4], ht[:, 4:5]
    q = (1 - u - v) * uv[T[tg, 0]] + u * uv[T[tg, 1]] + v * uv[T[tg, 2]]
    h, w = H.shape[:2]
    px = np.floor(q[:, 0] * w).astype(np.int64) % w
    py = np.floor(q[:, 1] * h).astype(np.int64) % h
    al = H[py, px, 3] / 255.0
    rgb = H[py, px, :3].astype(np.float64) / 255.0
    ok = al >= ngay_alpha
    if t_da is not None:
        ok &= ht[:, 1] < t_da[r]   # chi lop nam TREN da (nhin thay)
    return dict(r=r[ok], t=ht[ok, 1], tg=tg[ok], q=q[ok], rgb=rgb[ok], u=ht[ok, 3], v=ht[ok, 4], all_r=r, all_t=ht[:, 1], all_tg=tg, n=n)


def dau_tien(h):
    """Tu dict tren_cung: (tg_top[n], t_top[n], rgb_top[n,3])."""
    n = h['n']
    o = np.lexsort((h['t'], h['r']))
    r, t, tg, rgb = h['r'][o], h['t'][o], h['tg'][o], h['rgb'][o]
    u, v = h['u'][o], h['v'][o]
    dau = np.ones(len(r), bool); dau[1:] = r[1:] != r[:-1]
    TG = np.full(n, -1); TT = np.full(n, np.inf); RGB = np.zeros((n, 3))
    TG[r[dau]] = tg[dau]; TT[r[dau]] = t[dau]; RGB[r[dau]] = rgb[dau]
    U = np.zeros(n); V = np.zeros(n); U[r[dau]] = u[dau]; V[r[dau]] = v[dau]
    dau_tien.uv = (U, V)
    return TG, TT, RGB
