"""Dao UV cua toc dai bang: nhan dao moi tam giac, truc soi (huong doc dai trong anh), ti le mm/diem anh, toa do doc/ngang.
Ham thuan, khong ngau nhien."""
import numpy as np

MM = 106.6  # 1 don vi GLB MakeHuman = 106,6 mm sau khi app can dau (xem do_tai_san.py)


def nhan_dao(nd, I):
    """Nhan dao (0..k-1) cho moi tam giac, noi theo chi so dinh (dinh da tach theo cap v/vt => dao UV)."""
    par = np.arange(nd)

    def goc(x):
        while par[x] != x:
            par[x] = par[par[x]]
            x = par[x]
        return x

    for a, b, c in I.tolist():
        ra, rb, rc = goc(a), goc(b), goc(c)
        par[rb] = ra
        par[goc(rc)] = ra
    g = np.array([goc(x) for x in range(nd)])
    _, lab = np.unique(g[I[:, 0]], return_inverse=True)
    return lab.ravel()


def truc_dao(P, UVpx, I, lab):
    """-> truc (k,2) don vi trong anh (huong doc soi, chieu GOC -> NGON), mmpx (k,) mm tren 1 diem anh.
    Truc = truc chinh PCA cua UV neu dao dai (ti so >= 1,8), khac thi huong UV ma toa do y 3D giam nhanh nhat."""
    k = lab.max() + 1
    truc = np.zeros((k, 2))
    mmpx = np.zeros(k)
    A3 = 0.5 * np.linalg.norm(np.cross(P[I[:, 1]] - P[I[:, 0]], P[I[:, 2]] - P[I[:, 0]]), axis=1)
    U = UVpx[I]
    Auv = 0.5 * np.abs((U[:, 1, 0] - U[:, 0, 0]) * (U[:, 2, 1] - U[:, 0, 1]) - (U[:, 2, 0] - U[:, 0, 0]) * (U[:, 1, 1] - U[:, 0, 1]))
    for d in range(k):
        t = np.where(lab == d)[0]
        mmpx[d] = np.sqrt(A3[t].sum() / max(Auv[t].sum(), 1e-9)) * MM
        v = np.unique(I[t].ravel())
        uv = UVpx[v]
        y = P[v, 1]
        c = uv - uv.mean(0)
        if len(v) >= 3:
            _, s, vt = np.linalg.svd(c, full_matrices=False)
            ax = vt[0] if s[0] >= 1.8 * max(s[1], 1e-9) else None
        else:
            ax = None
        g, *_ = np.linalg.lstsq(np.column_stack([c, np.ones(len(v))]), y - y.mean(), rcond=None) if len(v) >= 3 else (np.zeros(3),)
        gy = -g[:2]  # huong UV lam y 3D giam (xuong ngon)
        if ax is None:
            ax = gy if np.linalg.norm(gy) > 1e-12 else np.array([0.0, 1.0])
        ax = ax / np.linalg.norm(ax)
        if ax @ gy < 0 or (abs(ax @ gy) < 1e-12 and ax[1] < 0):
            ax = -ax
        truc[d] = ax
    return truc, mmpx


def toa_do(UVpx, ax):
    """(doc, ngang) theo truc ax (n,2) tung diem: doc = <uv, ax>, ngang = <uv, ax vuong goc>."""
    doc = (UVpx * ax).sum(1)
    ngang = UVpx[:, 0] * -ax[:, 1] + UVpx[:, 1] * ax[:, 0]
    return doc, ngang


def phap_ra_ngoai(P, I, tam):
    """Phap tuyen dinh theo dien tich, quay ra phia xa `tam` (tam dau)."""
    fn = np.cross(P[I[:, 1]] - P[I[:, 0]], P[I[:, 2]] - P[I[:, 0]])
    fn = np.where(((fn * (P[I].mean(1) - tam)).sum(1) < 0)[:, None], -fn, fn)  # moi mat quay ra ngoai truoc khi cong
    N = np.zeros_like(P)
    for j in range(3):
        np.add.at(N, I[:, j], fn)
    r = P - tam
    N = np.where(((N * r).sum(1) < 0)[:, None], -N, N)
    dai = np.linalg.norm(N, axis=1)
    N = np.where(dai[:, None] > 1e-12, N / np.maximum(dai, 1e-12)[:, None], r / np.maximum(np.linalg.norm(r, axis=1), 1e-12)[:, None])
    return N
