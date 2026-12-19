"""VIEC 1: luat tim tai bang noi suy DIEU HOA (Laplace, SOR do-den) thay thin-plate; hop tinh theo moc mat * (R_so/0,09).
mode 'x': Laplace tren |x| (thuan); mode 'r': Laplace tren r = |p - O| (khoang cach toi tam so) roi doi lai x (khu xu huong cau).
Dung: import luat_dh as L; r = L.phan_tich(V, T, dau, mode, s)  (cung dang dict voi tai.phan_tich: L, x, ref, h, mask, tg)."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
import numpy as np
import chung as c, ben, tai

O = c.O; C = c.C
# hop theo moc mat (m), s = 1: y theo mat_y, z theo mat_z (sua so voi bao cao vong 1: y0 = mat_y - 0,0743; y1 = mat_y + 0,0557)
OFF = dict(y0=-0.085 + (O[1] - C['mat_y']), y1=0.045 + (O[1] - C['mat_y']), z0=-0.075 + (O[2] - C['mat_z']), z1=0.010 + (O[2] - C['mat_z']))
NGUONG = 0.003


def ban_kinh_so(V, Th):
    """R_so = trung vi |p - O| cua dinh da dau cao hon moc mat 3 cm (nua tren so)."""
    P = V[np.unique(Th)]
    P = P[P[:, 1] > C['mat_y'] + 0.03]
    return float(np.median(np.linalg.norm(P - O, axis=1)))


def hop(s):
    return {k: (C['mat_y'] if k[0] == 'y' else C['mat_z']) + s * v for k, v in OFF.items()}


def trong_hop(H, y, z):
    return (y >= H['y0']) & (y <= H['y1']) & (z >= H['z0']) & (z <= H['z1'])


def sor(u, m, tol=1e-8, maxit=30000):
    """Giai Laplace u=0 trong m (khung ngoai m giu nguyen); tra so vong."""
    I, J = np.indices(u.shape)
    w = 2.0 / (1 + np.sin(np.pi / max(u.shape)))
    mau = [m & ((I + J) % 2 == 0), m & ((I + J) % 2 == 1)]
    for it in range(maxit):
        dm = 0.0
        for col in mau:
            nb = np.zeros_like(u)
            nb[1:-1, 1:-1] = u[:-2, 1:-1] + u[2:, 1:-1] + u[1:-1, :-2] + u[1:-1, 2:]
            new = (1 - w) * u[col] + w * 0.25 * nb[col]
            dm = max(dm, np.abs(new - u[col]).max()); u[col] = new
        if dm < tol:
            return it + 1
    return maxit


def mat_so(L, x, H, mode):
    hp = trong_hop(H, L.Y, L.Z)
    ii, jj = np.nonzero(hp)
    i0, i1, j0, j1 = ii.min() - 2, ii.max() + 2, jj.min() - 2, jj.max() + 2
    Yb, Zb = L.Y[i0:i1 + 1, j0:j1 + 1], L.Z[i0:i1 + 1, j0:j1 + 1]
    q = x[i0:i1 + 1, j0:j1 + 1].copy()
    if mode == 'r':
        q = np.sqrt(q ** 2 + (Yb - O[1]) ** 2 + (Zb - O[2]) ** 2)
    m = hp[i0:i1 + 1, j0:j1 + 1]
    fr = np.argwhere(~m); ok = np.isfinite(q[fr[:, 0], fr[:, 1]])
    if mode in ('q', 'c'):   # khu xu huong: da thuc bac 2 theo (y, z) khop tren khung, Laplace chi cho phan du
        yy, zz = (Yb - O[1]) * 10, (Zb - O[2]) * 10
        Bm = np.stack([np.ones_like(yy), yy, zz, yy * yy, yy * zz, zz * zz] + ([yy ** 3, yy * yy * zz, yy * zz * zz, zz ** 3] if mode == 'c' else []), -1)
        f = fr[ok]; co = np.linalg.lstsq(Bm[f[:, 0], f[:, 1]], q[f[:, 0], f[:, 1]], rcond=None)[0]
        base = Bm @ co; q = q - base
    for p in fr[~ok]:
        d = ((fr[ok] - p) ** 2).sum(1); q[p[0], p[1]] = q[tuple(fr[ok][d.argmin()])]
    q[m] = np.mean(q[~m])
    it = sor(q, m)
    if mode in ('q', 'c'):
        q = q + base
    if mode == 'r':
        q = np.sqrt(np.maximum(q ** 2 - (Yb - O[1]) ** 2 - (Zb - O[2]) ** 2, 0.0))
    ref = x.copy(); blk = ref[i0:i1 + 1, j0:j1 + 1]; ref[i0:i1 + 1, j0:j1 + 1] = np.where(m, q, blk)
    return ref, it


def phan_tich(V, T, dau, mode, s, xmap=None):
    H = hop(s)
    Th = ben.cat_dau(V, T)
    L, x = xmap if xmap is not None else ben.x_ngoai(V, Th, dau)
    refi, it = mat_so(L, x, H, mode)
    h = x - refi
    mask = tai._lon_nhat(trong_hop(H, L.Y, L.Z) & np.isfinite(x) & (h > NGUONG))
    ref = lambda y, z: refi[np.clip(((L.y0 - y) / L.b).astype(int), 0, L.ni - 1), np.clip(((z - L.z0) / L.b).astype(int), 0, L.nj - 1)]
    cen = V[T].mean(1)
    hc = dau * cen[:, 0] - ref(cen[:, 1], cen[:, 2])
    tg = np.nonzero((dau * cen[:, 0] > 0) & trong_hop(H, cen[:, 1], cen[:, 2]) & (hc > NGUONG))[0]
    return dict(L=L, x=x, ref=ref, h=h, mask=mask, tg=tg, it=it, H=H)
