"""VIEC 2: bon mo hinh S (A->B) moi ben; S(p) = M p + t. Fit tren mau diem be mat tai (A: khung pre | g2)."""
import os, sys, json
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import chung as c, toc_tai as tt

TEN = ['i_tinh_tien', 'ii_co_deu', 'iii_co_3_truc', 'iv_afin_ICP', 'v_co_yz_x_tinh_tien']


def fit(PA, PB, dau=1, n_icp=10):
    """Tra {ten: (M, t, ghi_chu)}."""
    cA, cB = PA.mean(0), PB.mean(0)
    out = {}
    out[TEN[0]] = (np.eye(3), cB - cA, '')
    s = np.sqrt(((PB - cB) ** 2).sum(1).mean() / ((PA - cA) ** 2).sum(1).mean())
    out[TEN[1]] = (s * np.eye(3), cB - s * cA, 's=%.3f' % s)
    a = np.percentile(PA, [2, 98], axis=0); b = np.percentile(PB, [2, 98], axis=0)
    sc = (b[1] - b[0]) / (a[1] - a[0])
    M3 = np.diag(sc); t3 = b[0] - sc * a[0]
    out[TEN[2]] = (M3, t3, 'sx,sy,sz=%.3f,%.3f,%.3f' % tuple(sc))
    M, t = M3.copy(), t3.copy()
    rng = np.random.default_rng(3)
    sa = PA[rng.choice(len(PA), 6000, replace=False)]
    ghi = ''
    for it in range(n_icp):
        q = sa @ M.T + t
        _, ix = c.gan_nhat(q, PB)
        Y = PB[ix]
        X = np.hstack([sa, np.ones((len(sa), 1))])
        W = np.linalg.lstsq(X, Y, rcond=None)[0]   # (4,3)
        M, t = W[:3].T, W[3]
    sv = np.linalg.svd(M, compute_uv=False)
    if np.linalg.det(M) <= 0 or sv.min() < 0.5 or sv.max() > 2.5:
        ghi = 'HONG det=%.3f sv=%s' % (np.linalg.det(M), np.round(sv, 3))
    else:
        ghi = 'det=%.3f sv=%s' % (np.linalg.det(M), np.round(sv, 3))
    out[TEN[3]] = (M, t, ghi)
    # v (them): chi co y, z theo [p2,p98]; x chi tinh tien sao cho mep ngoai (p98 cua |x|) trung nhau
    Mv = np.diag([1.0, sc[1], sc[2]]); tv = np.array([0.0, t3[1], t3[2]])
    xa, xb = np.percentile(np.abs(PA[:, 0]), 98), np.percentile(np.abs(PB[:, 0]), 98)
    tv[0] = dau * (xb - xa)
    out[TEN[4]] = (Mv, tv, 'sy,sz=%.3f,%.3f' % (sc[1], sc[2]))
    return out


def phu(S_pts, L, maskB, dil=1):
    """% pixel mask B (anh ben) duoc dau vet S(A) (chieu y,z) phu."""
    i = np.floor((L.y0 - S_pts[:, 1]) / L.b).astype(int); j = np.floor((S_pts[:, 2] - L.z0) / L.b).astype(int)
    ok = (i >= 0) & (i < L.ni) & (j >= 0) & (j < L.nj)
    m = np.zeros((L.ni, L.nj), bool); m[i[ok], j[ok]] = True
    for _ in range(dil):
        n = m.copy(); n[1:] |= m[:-1]; n[:-1] |= m[1:]; n[:, 1:] |= m[:, :-1]; n[:, :-1] |= m[:, 1:]; m = n
    return 100.0 * (m & maskB).sum() / maskB.sum()


def qt(x):
    return '%.2f/%.2f/%.2f' % (np.median(x), np.percentile(x, 90), x.max())


if __name__ == '__main__':
    da = tt.da_tai()
    res = {}
    lines = []
    for dau in (1, -1):
        for gd in ('pre', 'g2'):
            SA = c.tai_tri('A', dau, gd); SB = c.tai_tri('B', dau)
            PA, _ = c.mau(SA, 15000, 1); PB, _ = c.mau(SB, 15000, 2)
            PA_d, _ = c.mau(SA, 60000, 5)
            L, mB = da['B']['tai'][dau]['L'], da['B']['tai'][dau]['mask']
            f = fit(PA, PB, dau)
            ident = (np.eye(3), np.zeros(3), 'dong nhat')
            for nm, (M, t, gc) in [('0_dong_nhat', ident)] + list(f.items()):
                q = PA @ M.T + t
                d1, _ = c.gan_nhat(q, PB); d2, _ = c.gan_nhat(PB, q)
                cov = phu(PA_d @ M.T + t, L, mB)
                lines.append('%s %s %-14s A->B tv/p90/max %s | B->A %s | phu %.1f%% | %s | t=%s mm' % ('+x' if dau == 1 else '-x', gd, nm, qt(d1 * 1e3), qt(d2 * 1e3), cov, gc, np.round(t * 1e3, 1).tolist() if nm != '0_dong_nhat' else '-'))
                res['%s_%s_%s' % ('+x' if dau == 1 else '-x', gd, nm)] = dict(M=M.tolist(), t=t.tolist(), note=gc, ab=[float(np.median(d1)), float(np.percentile(d1, 90)), float(d1.max())], ba=[float(np.median(d2)), float(np.percentile(d2, 90)), float(d2.max())], phu=cov)
    json.dump(res, open(os.path.join(c.OD, 'mo_hinh.json'), 'w'), indent=1)
    open(os.path.join(c.OD, 'mo_hinh.txt'), 'w', encoding='utf-8').write('\n'.join(lines))
    print('\n'.join(lines))
