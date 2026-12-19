"""Thuoc do dung chung cho so_sanh.py (ten khac thuoc.py cua chia_nho): diem mau tren tam giac, kc co dau toi da (ca diem xa), vung dau, Lip, lat, gay dao ham."""
import numpy as np

BUOC_MAU = 0.004   # m: canh / k <= 4 mm
K_MAX = 12


def mau_tam_giac(V, T):
    """(tam giac, bary (n,3), dien tich moi mau) — tam cac tam giac con cua luoi chia k (k = ceil(L / 4 mm))."""
    P = V[T]
    L = np.max(np.linalg.norm(P - np.roll(P, 1, axis=1), axis=2), axis=1)
    S = 0.5 * np.linalg.norm(np.cross(P[:, 1] - P[:, 0], P[:, 2] - P[:, 0]), axis=1)
    k = np.clip(np.ceil(L / BUOC_MAU), 1, K_MAX).astype(int)
    tg, bc, w = [], [], []
    for kk in np.unique(k):
        idx = np.flatnonzero(k == kk)
        b = [((i + 1 / 3) / kk, (j + 1 / 3) / kk) for i in range(kk) for j in range(kk - i)]
        b += [((i + 2 / 3) / kk, (j + 2 / 3) / kk) for i in range(kk) for j in range(kk - 1 - i)]
        b = np.array(b)
        b = np.stack([1 - b[:, 0] - b[:, 1], b[:, 0], b[:, 1]], 1)
        tg.append(np.repeat(idx, len(b))); bc.append(np.tile(b, (len(idx), 1)))
        w.append(np.repeat(S[idx] / len(b), len(b)))
    return np.concatenate(tg), np.concatenate(bc), np.concatenate(w)


def noi(V, T, tg, bc):
    return (V[T[tg]] * bc[:, :, None]).sum(1)


def kc_dau(da, P, O, r_ngoai):
    """kc co dau toi da; diem khong co tam giac trong 10 mm: so ban kinh voi mat ngoai cung theo huong (r_ngoai(h)) de biet trong / ngoai."""
    d, _, _ = da.truy(P)
    v = P - O
    r = np.linalg.norm(v, axis=1)
    xa = d == 0.010
    if xa.any():
        rn = r_ngoai(v[xa] / r[xa, None])
        d[xa] = np.where(np.isfinite(rn) & (r[xa] < rn), -np.maximum(rn - r[xa], 0.010), 0.010)
    return d


def vung_dau(P, O):
    """Nhan vung theo huong tu O: 0 dinh, 1 tran, 2 thai duong, 3 sau tai, 4 sau dau (cham), 5 gay, 6 mat/duoi (bo)."""
    v = P - O
    r = np.linalg.norm(v, axis=1)
    th = np.degrees(np.arccos(np.clip(v[:, 1] / r, -1, 1)))
    ps = np.degrees(np.abs(np.arctan2(v[:, 0], v[:, 2])))      # 0 = truoc (+z), 180 = sau
    lab = np.full(len(P), 6)
    lab[(th < 125) & (ps >= 130) & (th >= 95)] = 5
    lab[(th >= 40) & (th < 95) & (ps >= 110)] = 4
    lab[(th >= 80) & (th < 125) & (ps >= 60) & (ps < 130)] = 3
    lab[(th >= 40) & (th < 80) & (ps >= 40) & (ps < 110)] = 2
    lab[(th >= 40) & (th < 95) & (ps < 40)] = 1
    lab[th < 40] = 0
    return lab


TEN_VUNG = ['dinh', 'tran', 'thai_duong', 'sau_tai', 'cham', 'gay']


def canh(T):
    e = np.concatenate([T[:, [0, 1]], T[:, [1, 2]], T[:, [2, 0]]])
    e = np.sort(e, 1)
    return np.unique(e, axis=0)


def lip(P0, P1, E):
    """max |u_a - u_b| / |a - b| tren canh (canh >= 0,1 mm)."""
    u = P1 - P0
    l = np.linalg.norm(P0[E[:, 0]] - P0[E[:, 1]], axis=1)
    ok = l > 1e-4
    if not ok.any():
        return 0.0
    return float((np.linalg.norm(u[E[ok, 0]] - u[E[ok, 1]], axis=1) / l[ok]).max())


def lat(P0, P1, T):
    def n(P):
        return np.cross(P[T[:, 1]] - P[T[:, 0]], P[T[:, 2]] - P[T[:, 0]])
    a, b = n(P0), n(P1)
    ok = np.linalg.norm(a, axis=1) > 1e-10
    return int(((a * b).sum(1) < 0)[ok].sum())


def gay_dao_ham(bang, th_max=125.0, h=0.02):
    """Do gay dao ham cua de (mm / do) khi cat qua bien o, theo phi (hang giua cac nut) va theo theta. Tra (trung vi, lon nhat)."""
    b = np.degrees(bang.b)
    out = []
    for th in np.arange(b * 0.5, th_max, b):              # cat bien phi
        ph = np.arange(0, 360, b)
        out.append(_nhay(bang, np.full_like(ph, th), ph, 0, 1, h))
    for ph in np.arange(b * 0.5, 360, b):                 # cat bien theta
        th = np.arange(b, th_max, b)
        out.append(_nhay(bang, th, np.full_like(th, ph), 1, 0, h))
    j = np.concatenate(out)
    return float(np.median(j)), float(j.max())


def _nhay(bang, th, ph, dth, dph, h):
    def f(t, p):
        t, p = np.radians(t), np.radians(p)
        L = np.stack([np.sin(t) * np.cos(p), np.cos(t), np.sin(t) * np.sin(p)], 1)
        return bang.tra(L @ bang.F)[:, 1] * 1000
    f0 = f(th, ph)
    fl = f(th - dth * h, ph - dph * h)
    fr = f(th + dth * h, ph + dph * h)
    return np.abs((fr - f0) - (f0 - fl)) / h
