"""Ba dang E tren giai doan pre. u_S(q) = M q + t - q.
E1: p + w((d-r0)/D) u_S(p);  E2: p + w(...) u_S(pi(p));  E3: nhu E2, D(p) = max(Dmin, 1,5 |u_S(pi(p))| / lam).
pi(p) = diem mau gan nhat tren tai A_pre (sai <= ~0,4 mm). w(t) = 1 - smoothstep(clip(t, 0, 1))."""
import numpy as np


def w_mem(t):
    t = np.clip(t, 0, 1)
    return 1 - t * t * (3 - 2 * t)


def dich(pre, idx, d, ix, cs, phep):
    """Tra (dp (len(idx),3), w, D). cs = dict(M, t, DEN, US); phep = (ten, r0_mm, D_mm, lam)."""
    ten, r0, D, lam = phep
    r0, D = r0 * 1e-3, D * 1e-3
    if ten in ('E1', 'E1G'):
        u = pre[idx] @ (cs['M'] - np.eye(3)).T + cs['t']; Dp = np.full(len(idx), D)
        if ten == 'E1G':   # them (ngoai yeu cau): cong z, giu nguyen den z <= mat_z-60 mm, tat hang o z >= mat_z-30 mm (smoothstep)
            u = u * w_mem((pre[idx, 2] - (cs['mat_z'] - 0.060)) / 0.030)[:, None]
    else:
        u = cs['US'][ix]
        Dp = np.full(len(idx), D) if ten == 'E2' else np.maximum(D, 1.5 * np.linalg.norm(u, axis=1) / lam)
    w = w_mem((d - r0) / Dp)
    return w[:, None] * u, w, Dp


def tam_voi_toi_da(cs, phep, bien=0.0):
    """Can tren tam voi (m) de chon hop tim kiem."""
    ten, r0, D, lam = phep
    if ten != 'E3':
        return (r0 + D) * 1e-3
    return r0 * 1e-3 + max(D * 1e-3, 1.5 * np.linalg.norm(cs['US'], axis=1).max() / lam)
