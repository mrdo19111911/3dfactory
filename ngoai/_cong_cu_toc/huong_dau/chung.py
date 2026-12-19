"""Du lieu chung + bang xuyen tam G-9 dung lai bang numpy (khung truc va noi suy tuy chon).
Ban mau Rust: crates/xuong-toc/src/xuyen_tam.rs. Moi toa do o khung B (m), y len, mat +z."""
import json
import os
import sys
import numpy as np

DAY = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(DAY, '..', 'goc_lo'))
sys.path.insert(0, os.path.join(DAY, '..', 'chia_nho'))
import du_lieu as D  # noqa: E402
from da_kc import Da  # noqa: E402

RA = os.path.normpath(os.path.join(D.THU_MUC, '..', 'huong_dau'))
TS = dict(buoc=3.0, sig=8.0, sig_tho=12.0, gan=0.040, xa=0.080, kep=0.025, y_tat=(0.60, 0.85), r_xa=0.25, loc=0.005)


def nap():
    """c (meta), A = da dau mau sau m + dy (khung B), B = than, mat A / B (trai +x, phai -x)."""
    c = D.chung()
    VA, TA = D.da(0)
    VA = VA + np.array([0, c['dy'], 0])
    VB, TB = D.da(1)
    mt = json.load(open(os.path.join(RA, 'mat_tho.json')))
    mA = np.array([mt['A']['mat_l'], mt['A']['mat_r']]) + np.array([0, c['dy'], 0])
    uv = sorted(mt['ung_vien'], key=lambda u: -u[0])[:2]          # hai cau mat 514 dinh
    mB = np.array(sorted([u[1] for u in uv], key=lambda p: -p[0]))
    return c, (VA, TA), (VB, TB), mA, mB


def tron(a, b, x):
    t = np.clip((x - a) / (b - a), 0.0, 1.0)
    r = 1.0 - t * t * (3 - 2 * t)
    return np.where(np.isnan(x), 0.0, r)


def do_tia(da, O, H, r0):
    """Ban mau `tia` Rust: di tu r0 vao trong theo buoc = |kc| (kc khong dau). NaN = khong trung."""
    t = np.full(len(H), r0)
    ra = np.full(len(H), np.nan)
    song = np.ones(len(H), bool)
    for _ in range(300):
        idx = np.flatnonzero(song)
        if not len(idx):
            break
        d = np.abs(da.truy(O + H[idx] * t[idx, None])[0])
        trung = d < 1e-4
        ra[idx[trung]] = t[idx[trung]]
        t[idx] -= np.where(trung, 0, d)
        het = (~trung) & (t[idx] < 0.01)
        song[idx[trung | het]] = False
    return ra


def tron_cau(hg, dt, sig, vs, khoi=600):
    """Gauss tren mat cau (trong so G = exp((c-1)/sig^2) * dt), cat c >= cos(3 sig). vs: mang co NaN = khong co.
    Tra moi mang (trung binh, ty le trong so co gia tri)."""
    cat = np.cos(3 * sig)
    ra = [(np.zeros(len(hg)), np.zeros(len(hg))) for _ in vs]
    co = [~np.isnan(v) for v in vs]
    v0 = [np.where(k, v, 0.0) for v, k in zip(vs, co)]
    for s in range(0, len(hg), khoi):
        C = hg[s:s + khoi] @ hg.T
        G = np.where(C >= cat, np.exp((C - 1) / (sig * sig)), 0.0) * dt[None, :]
        sg = G.sum(1)
        for j in range(len(vs)):
            sv = G @ co[j]
            sd = G @ v0[j]
            ra[j][0][s:s + khoi] = np.where(sv > 0, sd / np.maximum(sv, 1e-300), 0.0)
            ra[j][1][s:s + khoi] = np.where(sg > 0, sv / np.maximum(sg, 1e-300), 0.0)
    return ra


def khung_cuc(truc_cuc, truc_phu):
    """F (3x3): hang = truc cuc bo (x, y = cuc, z) theo the gioi; local = F @ world."""
    y = np.asarray(truc_cuc, float); y /= np.linalg.norm(y)
    x = np.asarray(truc_phu, float); x = x - y * (x @ y); x /= np.linalg.norm(x)
    return np.array([x, y, np.cross(x, y)])


class Bang:
    def __init__(self, daA, daB, O, F=None, noi='lin', ts=None):
        ts = dict(TS, **(ts or {}))
        self.ts, self.O, self.noi = ts, np.asarray(O, float), noi
        self.F = np.eye(3) if F is None else F
        n = int(round(180 / ts['buoc']))
        b, m = np.pi / n, 2 * n
        self.n, self.b, self.m = n, b, m
        q = np.arange((n + 1) * m)
        th, ph = (q // m) * b, (q % m) * b
        hl = np.stack([np.sin(th) * np.cos(ph), np.cos(th), np.sin(th) * np.sin(ph)], 1)
        hg = hl @ self.F                                   # the gioi
        dt = np.maximum(np.sin(np.arange(n + 1) * b), b * 0.25)[q // m]
        coA = -hg[:, 1] < ts['y_tat'][1]
        ra = np.full(len(q), np.nan)
        ra[coA] = do_tia(daA, self.O, hg[coA], ts['r_xa'])
        rb = np.full(len(q), np.nan)
        cb = ~np.isnan(ra)
        rb[cb] = do_tia(daB, self.O, hg[cb], ts['r_xa'])
        tho = rb - ra
        tho[~(np.abs(tho) <= ts['kep'])] = np.nan
        self.ra_tho, self.rb_tho, self.hop_le = ra, rb, int((~np.isnan(tho)).sum())
        s8, s12 = np.radians(ts['sig']), np.radians(ts['sig_tho'])
        (rA, _), (_, tin) = tron_cau(hg, dt, s8, [ra, tho])
        (rong, _), = tron_cau(hg, dt, s12, [tho])
        trong = np.where(np.abs(tho - rong) <= ts['loc'], tho, np.nan)
        (de, _), = tron_cau(hg, dt, s8, [trong])
        self.luoi = np.stack([rA, de, tin], 1).reshape(n + 1, m, 3)
        if noi == 'spl':
            self.he = _he_spline(self.luoi, n)

    def tra(self, H):
        """(r_A, de, c) theo huong don vi H (k,3) the gioi."""
        L = H @ self.F.T
        fi = np.arccos(np.clip(L[:, 1], -1, 1)) / self.b
        fj = np.mod(np.arctan2(L[:, 2], L[:, 0]), 2 * np.pi) / self.b
        if self.noi == 'spl':
            return _tra_spline(self.he, fi, fj)
        fi = np.clip(fi, 0, self.n)
        i0 = np.minimum(np.floor(fi).astype(int), self.n - 1); ti = (fi - i0)[:, None]
        j0 = np.floor(fj).astype(int) % self.m; tj = (fj - np.floor(fj))[:, None]; j1 = (j0 + 1) % self.m
        g = self.luoi
        a = g[i0, j0] * (1 - tj) + g[i0, j1] * tj
        bb = g[i0 + 1, j0] * (1 - tj) + g[i0 + 1, j1] * tj
        return a * (1 - ti) + bb * ti

    def doi(self, P):
        v = P - self.O
        r = np.linalg.norm(v, axis=1)
        h = v / np.maximum(r, 1e-12)[:, None]
        g = tron(self.ts['y_tat'][0], self.ts['y_tat'][1], -h[:, 1])
        t = self.tra(h)
        ra, de, c = t[:, 0], t[:, 1], t[:, 2]
        trong = np.where(r < ra, r / np.maximum(ra, 1e-12), 1.0)
        u = tron(self.ts['gan'], self.ts['xa'], r - ra) * g * c * de * trong
        u = np.where((r > 1e-6) & (g > 0) & np.isfinite(u), u, 0.0)
        return u, h

    def ap(self, P):
        u, h = self.doi(P)
        return P + h * u[:, None]


def _he_spline(g, n):
    """He so B-spline bac ba noi suy tren xuyen (torus) theta in [-pi, pi) x phi, dong nhat (th, ph) ~ (-th, ph + pi)."""
    m = 2 * n
    E = np.empty((2 * n, m, g.shape[2]))
    E[:n + 1] = g
    k = np.arange(1, n)
    E[n + 1:] = g[n - k][:, (np.arange(m) + n) % m]          # hang 2n-k = theta -k*b, cot phi + pi
    K = (4 + 2 * np.cos(2 * np.pi * np.fft.fftfreq(2 * n))) / 6
    Kp = (4 + 2 * np.cos(2 * np.pi * np.fft.fftfreq(m))) / 6
    return np.real(np.fft.ifft2(np.fft.fft2(E, axes=(0, 1)) / (K[:, None, None] * Kp[None, :, None]), axes=(0, 1)))


def _bsp(t):
    return np.stack([(1 - t) ** 3, 3 * t ** 3 - 6 * t ** 2 + 4, -3 * t ** 3 + 3 * t ** 2 + 3 * t + 1, t ** 3], 1) / 6


def _tra_spline(C, fi, fj):
    N, M = C.shape[0], C.shape[1]
    i0, j0 = np.floor(fi).astype(int), np.floor(fj).astype(int)
    wi, wj = _bsp(fi - i0), _bsp(fj - j0)
    out = np.zeros((len(fi), C.shape[2]))
    for a in range(4):
        ii = (i0 - 1 + a) % N
        for bb in range(4):
            jj = (j0 - 1 + bb) % M
            out += (wi[:, a] * wj[:, bb])[:, None] * C[ii, jj]
    return out


def da_truong(V, T, O):
    """Truong kc nhu KcHop: han dinh + va lo truoc (Rust kc_hop.rs)."""
    from luoi import kin
    V2, T2 = kin(V, T)
    return Da(V2, T2, O, y_min=1.30)
