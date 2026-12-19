"""Do cat that: tam giac toc cat tam giac da vanh tai + dinh toc chim duoi da vung tai, moi kieu x giai doan x ben.
Goi: python -I cat_tai.py [id ...]  -> _log/dot_1812i/goc_tai/cat.tsv (hoac cat_thu.tsv)."""
import os, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import toc_tai as tt, giao_tt as gt, tai, du_lieu as dl

LE = 0.004


def _vung(r, dau):
    """Hop (lo, hi) quanh tai theo (y, z) + le."""
    L, m = r['L'], r['mask']
    y, z = L.Y[m], L.Z[m]
    return np.array([y.min() - LE, z.min() - LE]), np.array([y.max() + LE, z.max() + LE])


def cat_ben(P, dacM, da, ten, dau):
    """P: dinh toc (n,3) cua giai doan; tra dict so do cho 1 ben."""
    r = da['tai'][dau]
    V, Tg = da['V'], da['T'][r['tg']]
    S = V[Tg]
    lo, hi = _vung(r, dau)
    H = P[dacM['T']]
    ok = (dau * H[:, :, 0].max(1) > 0.03) & (H[:, :, 1].max(1) >= lo[0]) & (H[:, :, 1].min(1) <= hi[0]) & (H[:, :, 2].max(1) >= lo[1]) & (H[:, :, 2].min(1) <= hi[1])
    hid = np.nonzero(ok)[0]
    si, hi_ = gt.giao_nhau(S, H[hid]) if len(hid) and len(S) else (np.zeros(0, int), np.zeros(0, int))
    th = np.unique(hid[hi_]) if len(hi_) else np.zeros(0, int)
    dac = dacM['dac'][th]
    d = dict(cat=len(th), cat_dac=int(dac.sum()), cat_trong=int((~dac).sum()), da_bi_cat=len(np.unique(si)))
    d.update(chim(P, da, r, dau))
    return d


def _dilate(m, k):
    o = m.copy()
    for _ in range(k):
        n = o.copy()
        n[1:] |= o[:-1]; n[:-1] |= o[1:]; n[:, 1:] |= o[:, :-1]; n[:, :-1] |= o[:, 1:]
        o = n
    return o


def chim(P, da, r, dau):
    """Dinh toc nam trong dau (chan le tia ngang ra ngoai) va nam tren dau tai (dilate 3 px); do sau = khoang cach toi da gan nhat."""
    L, m = r['L'], _dilate(r['mask'], 3)
    i = np.floor((L.y0 - P[:, 1]) / L.b).astype(int); j = np.floor((P[:, 2] - L.z0) / L.b).astype(int)
    ok = (dau * P[:, 0] > 0.03) & (i >= 0) & (i < L.ni) & (j >= 0) & (j < L.nj)
    ok[ok] = m[i[ok], j[ok]]
    vi = np.nonzero(ok)[0]
    out = dict(chim_n=0, chim_max_mm=0.0, chim_ge1=0, chim_ge3=0, trongtai_n=0)
    if len(vi) == 0:
        return out
    V, Th = da['V'], da['Th']
    Q = P[vi]
    A = V[Th]
    ylo, yhi = Q[:, 1].min() - 0.002, Q[:, 1].max() + 0.002
    zlo, zhi = Q[:, 2].min() - 0.002, Q[:, 2].max() + 0.002
    kk = (A[:, :, 1].max(1) >= ylo) & (A[:, :, 1].min(1) <= yhi) & (A[:, :, 2].max(1) >= zlo) & (A[:, :, 2].min(1) <= zhi)
    A = A[kk]
    cnt = np.zeros(len(Q), int)
    dmin = np.full(len(Q), np.inf)
    for a in range(0, len(Q), 400):
        q = Q[a:a + 400]
        cnt[a:a + 400] = _chan_le(q, A, dau)
        dmin[a:a + 400] = _kc(q, A)
    ins = cnt % 2 == 1
    ref = r['ref'](Q[:, 1], Q[:, 2])
    out.update(chim_n=int(ins.sum()), chim_max_mm=float(dmin[ins].max() * 1e3) if ins.any() else 0.0,
               chim_ge1=int((ins & (dmin > 1e-3)).sum()), chim_ge3=int((ins & (dmin > 3e-3)).sum()),
               trongtai_n=int((ins & (dau * Q[:, 0] > ref + 0.0005)).sum()))
    return out


def _chan_le(q, A, dau):
    """So tam giac A ma tia tu q theo +dau*x cat (chieu tren mat phang y, z)."""
    y, z = q[:, None, 1], q[:, None, 2]
    a, b, c = A[None, :, 0], A[None, :, 1], A[None, :, 2]
    d = (b[..., 1] - a[..., 1]) * (c[..., 2] - a[..., 2]) - (c[..., 1] - a[..., 1]) * (b[..., 2] - a[..., 2])
    ok = np.abs(d) > 1e-14
    d = np.where(ok, d, 1.0)
    u = ((y - a[..., 1]) * (c[..., 2] - a[..., 2]) - (c[..., 1] - a[..., 1]) * (z - a[..., 2])) / d
    v = ((b[..., 1] - a[..., 1]) * (z - a[..., 2]) - (y - a[..., 1]) * (b[..., 2] - a[..., 2])) / d
    tr = ok & (u >= 0) & (v >= 0) & (u + v < 1)
    x = a[..., 0] + u * (b[..., 0] - a[..., 0]) + v * (c[..., 0] - a[..., 0])
    return (tr & (dau * (x - q[:, None, 0]) > 0)).sum(1)


def _kc(q, A):
    """Khoang cach nho nhat tu moi q toi tap tam giac A, (nq,): neu hinh chieu nam trong -> khoang cach mat phang, khong thi toi 3 canh."""
    out = np.full(len(q), np.inf)
    p = q[:, None, :]
    for s in range(0, len(A), 1500):
        t = A[s:s + 1500]
        a, b, c = t[None, :, 0], t[None, :, 1], t[None, :, 2]
        n = np.cross(b - a, c - a)
        nn = np.linalg.norm(n, axis=-1)
        n = n / np.maximum(nn, 1e-30)[..., None]
        dp = ((p - a) * n).sum(-1)
        pr = p - dp[..., None] * n
        v0, v1, v2 = c - a, b - a, pr - a
        d00, d01, d11 = (v0 * v0).sum(-1), (v0 * v1).sum(-1), (v1 * v1).sum(-1)
        d20, d21 = (v2 * v0).sum(-1), (v2 * v1).sum(-1)
        den = np.where(np.abs(d00 * d11 - d01 * d01) < 1e-30, 1.0, d00 * d11 - d01 * d01)
        u, w = (d11 * d20 - d01 * d21) / den, (d00 * d21 - d01 * d20) / den
        dd = np.where((u >= 0) & (w >= 0) & (u + w <= 1), np.abs(dp), np.inf)
        for e0, e1 in ((a, b), (b, c), (c, a)):
            ed = e1 - e0
            tt = np.clip(((p - e0) * ed).sum(-1) / np.maximum((ed * ed).sum(-1), 1e-30), 0, 1)
            dd = np.minimum(dd, np.linalg.norm(p - (e0 + ed * tt[..., None]), axis=-1))
        out = np.minimum(out, dd.min(1))
    return out


def mot_kieu(id_):
    da = tt.da_tai()
    dm = tt.nap(id_)
    hang = []
    for g in tt.GD:
        P = tt.toc_gd(id_, g)
        ten = 'A' if g == 'g' else 'B'
        for dau in (1, -1):
            d = cat_ben(P, dm, da[ten], ten, dau)
            hang.append((id_, g, '+x' if dau == 1 else '-x', d))
    return hang


KEYS = ['cat', 'cat_dac', 'cat_trong', 'da_bi_cat', 'chim_n', 'chim_max_mm', 'chim_ge1', 'chim_ge3', 'trongtai_n']

if __name__ == '__main__':
    ids = sys.argv[1:] or dl.ds_tat_ca()
    out = os.path.join(dl.THU_MUC, '..', 'goc_tai', 'cat.tsv' if not sys.argv[1:] else 'cat_thu.tsv')
    with open(out, 'w', encoding='utf-8') as f:
        f.write('id\tgd\tben\t' + '\t'.join(KEYS) + '\n')
        for i, id_ in enumerate(ids):
            t0 = time.time()
            for (id2, g, b, d) in mot_kieu(id_):
                f.write('\t'.join([id2, g, b] + [('%.2f' % d[k]) if isinstance(d[k], float) else str(d[k]) for k in KEYS]) + '\n')
            f.flush()
            print(i + 1, id_, '%.1fs' % (time.time() - t0), flush=True)
