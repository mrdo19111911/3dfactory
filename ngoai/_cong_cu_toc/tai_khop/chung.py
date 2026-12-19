"""Du lieu chung: tai A (g2 va pre = qua bang R dung lai), tai B, mau diem tren tam giac, tien ich khoang cach."""
import os, sys
G = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'goc_tai')
sys.path.insert(0, G)
import numpy as np
import ben, du_lieu as dl, toc_tai as tt, bang_xt as bx

C = dl.chung(); O = C['O']; DY = C['dy']
OD = os.path.join(dl.THU_MUC, '..', 'tai_khop'); os.makedirs(OD, exist_ok=True)
_B = None


def bang():
    global _B
    if _B is None:
        _B = dict(np.load(os.path.join(dl.THU_MUC, '..', 'goc_tai', 'bang.npz')))
        _B['h'] = bx.luoi()[3]
    return _B


def R(P):
    """Qua phep chieu xuyen tam (bang dung lai): P -> P + h*dv."""
    dv, h = bx.doi(bang(), P, O)
    return P + h * dv[:, None]


def tai_tri(ten, dau, gd='g2'):
    """(n,3,3) tam giac da vanh tai. ten 'A'|'B'; gd 'g2' (khung B) | 'pre' (A qua R) | 'g' (A chua cong dy)."""
    d = tt.da_tai()[ten]
    V = d['V'].copy()
    if ten == 'A' and gd != 'g':
        V = V + np.array([0, DY, 0])
    if ten == 'A' and gd == 'pre':
        V = R(V)
    return V[d['T'][d['tai'][dau]['tg']]]


def mau(S, n=10000, seed=1):
    """Diem ngau nhien theo dien tich tren cac tam giac S (m,3,3)."""
    a = 0.5 * np.linalg.norm(np.cross(S[:, 1] - S[:, 0], S[:, 2] - S[:, 0]), axis=1)
    rng = np.random.default_rng(seed)
    k = rng.choice(len(S), n, p=a / a.sum())
    u, v = rng.random(n), rng.random(n)
    f = u + v > 1
    u[f], v[f] = 1 - u[f], 1 - v[f]
    T = S[k]
    return T[:, 0] + u[:, None] * (T[:, 1] - T[:, 0]) + v[:, None] * (T[:, 2] - T[:, 0]), a.sum()


def gan_nhat(Q, P, khoi=500):
    """Khoang cach tu moi Q toi diem gan nhat trong P va chi so."""
    d = np.empty(len(Q)); ix = np.empty(len(Q), int)
    P2 = (P * P).sum(1)
    for a in range(0, len(Q), khoi):
        q = Q[a:a + khoi]
        m = (q * q).sum(1)[:, None] - 2 * q @ P.T + P2[None]
        ix[a:a + khoi] = m.argmin(1)
        d[a:a + khoi] = np.sqrt(np.maximum(m[np.arange(len(q)), ix[a:a + khoi]], 0))
    return d, ix
