"""Giao tam giac - tam giac CHINH XAC (khong suy bien): hai tam giac cat nhau neu mot canh nao do cua tam giac nay
xuyen qua tam giac kia (Moller-Trumbore tren doan [0,1]). Hai tam giac dong phang chong nhau: KHONG tinh (bo qua).
Tim cap ung vien bang hop bao (chia khoi)."""
import numpy as np

EPS = 1e-12


def canh_xuyen(p, q, tri):
    """Doan p->q (n,3) cat tam giac tri (n,3,3)? (n,) bool."""
    v0, e1, e2 = tri[:, 0], tri[:, 1] - tri[:, 0], tri[:, 2] - tri[:, 0]
    d = q - p
    pv = np.cross(d, e2)
    det = np.einsum('ij,ij->i', e1, pv)
    ok = np.abs(det) > EPS * (np.linalg.norm(e1, axis=1) * np.linalg.norm(d, axis=1) * np.linalg.norm(e2, axis=1) + 1e-30)
    inv = np.where(ok, 1.0 / np.where(ok, det, 1.0), 0.0)
    s = p - v0
    u = np.einsum('ij,ij->i', s, pv) * inv
    qv = np.cross(s, e1)
    v = np.einsum('ij,ij->i', d, qv) * inv
    t = np.einsum('ij,ij->i', e2, qv) * inv
    return ok & (u >= 0) & (v >= 0) & (u + v <= 1) & (t >= 0) & (t <= 1)


def cat_cap(A, B):
    """A, B: (n,3,3) cap tam giac tuong ung -> (n,) bool giao nhau."""
    r = np.zeros(len(A), bool)
    for X, Y in ((A, B), (B, A)):
        for k in range(3):
            r |= canh_xuyen(X[:, k], X[:, (k + 1) % 3], Y)
    return r


def cap_ung_vien(S, H, le=0.0, khoi=300):
    """(si, hi) cac cap co hop bao chong nhau (le m); S (ns,3,3), H (nh,3,3)."""
    slo, shi = S.min(1) - le, S.max(1) + le
    hlo, hhi = H.min(1), H.max(1)
    si, hi = [], []
    for a in range(0, len(S), khoi):
        ok = np.all((slo[a:a + khoi, None, :] <= hhi[None]) & (shi[a:a + khoi, None, :] >= hlo[None]), -1)
        i, j = np.nonzero(ok)
        si.append(i + a); hi.append(j)
    if not si:
        return np.zeros(0, int), np.zeros(0, int)
    return np.concatenate(si), np.concatenate(hi)


def giao_nhau(S, H, khoi=300):
    """Tat ca cap (si, hi) giao nhau that su giua tap S va tap H."""
    si, hi = cap_ung_vien(S, H, 0.0, khoi)
    if len(si) == 0:
        return si, hi
    ok = cat_cap(S[si], H[hi])
    return si[ok], hi[ok]
