"""Dung lai bang xuyen tam G-9 (crates/xuong-toc/src/xuyen_tam.rs) tren du lieu da xuat; tham so mac dinh ThamSoXt::default().
r_A, r_B = ban kinh mat NGOAI CUNG (giao diem dau tien tu ngoai r_xa vao tam) -- giong `tia` (do tia bang khoang cach, dung o be mat dau tien)."""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import ben, du_lieu as dl

TS = dict(buoc=3.0, sig=8.0, gan=0.040, xa=0.080, kep=0.025, y_tat=(0.60, 0.85), r_xa=0.25, sig_tho=12.0, loc=0.005)


def luoi(buoc=TS['buoc']):
    n = int(round(180.0 / buoc)); b = np.pi / n; m = 2 * n
    q = np.arange((n + 1) * m)
    th, ph = (q // m) * b, (q % m) * b
    h = np.stack([np.sin(th) * np.cos(ph), np.cos(th), np.sin(th) * np.sin(ph)], -1)
    return n, b, m, h


def ban_kinh_ngoai(V, T, O, h, r0, khoi=250):
    """Tia tu O + r0*h vao O: t nho nhat cat tam giac -> ban kinh r0 - t; nan neu khong trung."""
    P = V[T]
    lo, hi = P.min(1), P.max(1)
    out = np.full(len(h), np.nan)
    for a in range(0, len(h), khoi):
        hh = h[a:a + khoi]
        o = O + hh * r0
        d = -hh
        # loc tam giac theo hop bao cua doan tia
        seg_lo = np.minimum(o, O).min(0) - 1e-3; seg_hi = np.maximum(o, O).max(0) + 1e-3
        k = np.all((hi >= seg_lo) & (lo <= seg_hi), 1)
        Pk = P[k]
        v0, e1, e2 = Pk[:, 0], Pk[:, 1] - Pk[:, 0], Pk[:, 2] - Pk[:, 0]
        pv = np.cross(d[:, None, :], e2[None])
        det = np.einsum('kj,rkj->rk', e1, pv)
        ok = np.abs(det) > 1e-14
        inv = np.where(ok, 1 / np.where(ok, det, 1), 0)
        s = o[:, None, :] - v0[None]
        u = np.einsum('rkj,rkj->rk', s, pv) * inv
        qv = np.cross(s, e1[None])
        v = np.einsum('rj,rkj->rk', d, qv) * inv
        t = np.einsum('kj,rkj->rk', e2, qv) * inv
        good = ok & (u >= 0) & (v >= 0) & (u + v <= 1) & (t > 0) & (t < r0)
        t = np.where(good, t, np.inf).min(1)
        out[a:a + khoi] = np.where(np.isfinite(t), r0 - t, np.nan)
    return out


def tron_cau(h, n, b, sig_deg, vs, khoi=400):
    """Trung binh Gauss tren cau (trong so sin theta); vs: list mang (nut, nan = khong co). Tra list (trung binh, do tin)."""
    sig = np.radians(sig_deg); cat = np.cos(3 * sig)
    m = 2 * n; N = len(h)
    dt = np.maximum(np.sin((np.arange(N) // m) * b), b * 0.25)
    res = [(np.zeros(N), np.zeros(N)) for _ in vs]
    for a in range(0, N, khoi):
        c = h[a:a + khoi] @ h.T
        g = np.where(c >= cat, np.exp((c - 1.0) / sig ** 2) * dt[None], 0.0)
        sg = g.sum(1)
        for k, v in enumerate(vs):
            co = np.isfinite(v)
            sv = g[:, co].sum(1)
            sd = g[:, co] @ v[co]
            res[k][0][a:a + khoi] = np.where(sv > 0, sd / np.maximum(sv, 1e-300), 0.0)
            res[k][1][a:a + khoi] = np.where(sg > 0, sv / np.maximum(sg, 1e-300), 0.0)
    return res


def dung(VA, TA, VB, TB, O, ts=TS):
    n, b, m, h = luoi(ts['buoc'])
    co_a = -h[:, 1] < ts['y_tat'][1]
    ra_tho = np.full(len(h), np.nan); rb = np.full(len(h), np.nan)
    ra_tho[co_a] = ban_kinh_ngoai(VA, TA, O, h[co_a], ts['r_xa'])
    co_b = np.isfinite(ra_tho)
    rb[co_b] = ban_kinh_ngoai(VB, TB, O, h[co_b], ts['r_xa'])
    d = rb - ra_tho
    tho = np.where(np.isfinite(d) & (np.abs(d) <= ts['kep']), d, np.nan)
    (ra, _), (de_tho, tin) = tron_cau(h, n, b, ts['sig'], [ra_tho, tho])
    rong = tron_cau(h, n, b, ts['sig_tho'], [tho])[0][0]
    trong = np.where(np.isfinite(tho) & (np.abs(tho - rong) <= ts['loc']), tho, np.nan)
    de = tron_cau(h, n, b, ts['sig'], [trong])[0][0]
    return dict(n=n, b=b, m=m, h=h, ra_tho=ra_tho, rb=rb, tho=tho, trong=trong, rong=rong, ra=ra, de=de, tin=tin, de_tho=de_tho)


def tron(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return 1 - t * t * (3 - 2 * t)


def tra(B, h):
    n, m, b = B['n'], B['m'], B['b']
    fi = np.clip(np.arccos(np.clip(h[:, 1], -1, 1)) / b, 0, n)
    i0 = np.minimum(np.floor(fi).astype(int), n - 1); ti = fi - i0
    fj = np.mod(np.arctan2(h[:, 2], h[:, 0]), 2 * np.pi) / b
    j0 = np.floor(fj).astype(int) % m; tj = fj - np.floor(fj); j1 = (j0 + 1) % m
    def lay(v):
        a = v[i0 * m + j0] * (1 - tj) + v[i0 * m + j1] * tj
        c = v[(i0 + 1) * m + j0] * (1 - tj) + v[(i0 + 1) * m + j1] * tj
        return a * (1 - ti) + c * ti
    return lay(B['ra']), lay(B['de']), lay(B['tin'])


def doi(B, P, O, ts=TS):
    """Do doi doc tia (m, co dau) va huong cho moi diem P; 0 khi ngoai vung."""
    v = P - O
    r = np.linalg.norm(v, axis=1)
    h = v / np.maximum(r, 1e-9)[:, None]
    g = tron(ts['y_tat'][0], ts['y_tat'][1], -h[:, 1])
    ra, de, c = tra(B, h)
    tr = np.where(r < ra, r / ra, 1.0)
    return tron(ts['gan'], ts['xa'], r - ra) * g * c * de * tr, h
