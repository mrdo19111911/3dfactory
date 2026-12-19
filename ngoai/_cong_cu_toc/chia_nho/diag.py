"""Chan doan V4: tia con dao lop / con lo da. python -I diag.py <id>"""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import thuoc as th, da_kc, nang as ng, chay
from thuoc import dl, tia

id_ = sys.argv[1]
ch_ = th.Chung(); k = th.Kieu(id_, ch_)
Vd, Td = dl.da(3); da = da_kc.Da(Vd, Td, th.C['O'])
z = np.load(os.path.join(chay.NPZ, id_ + '.V4.npz'))
V, V1, T, uv, cha, y = z['V'].astype(float), z['V1'].astype(float), z['T'], z['uv'].astype(float), z['cha'], z['y'].astype(float)
nvo = len(k.V0)
kc1, n1, _ = da.truy(V1)
want = np.clip(ng.KHE - kc1, 0, ng.NANG_TRAN)
doi = (y > 1e-9)[T].any(1)
print('dinh', len(V), 'moi', len(V) - nvo, 'cu nang', int(((y[:nvo] > 1e-9)).sum()), 'dinh bi chan', int((y < want - 5e-5).sum()), 'con duoi khe (kc sau < 0.45mm)', end=' ')
kc2, _, _ = da.truy(V)
print(int((kc2 < 0.00045).sum()), ' trong do cu', int((kc2[:nvo] < 0.00045).sum()))
for kk in 'ST':
    L = ch_.L[kk]
    TGt, Tt, kb, tb = k.truoc[kk]
    TGs, Ts, r, t, tg = th._dau(L, V, T, k._al(uv), ch_.tda[kk])
    nt0 = k.nt0
    pS = np.where(TGs >= 0, cha[np.maximum(TGs, 0)], -1)
    X = (TGs >= 0) & doi[np.maximum(TGs, 0)] & (pS != TGt)
    rr = np.flatnonzero(X); Bm = rr[TGt[rr] >= 0]
    kx = Bm * nt0 + pS[Bm]; i = np.minimum(np.searchsorted(kb, kx), len(kb) - 1); tx = np.where(kb[i] == kx, tb[i], np.nan)
    ks = r * nt0 + cha[tg]; o = np.argsort(ks, kind='stable'); ks2, ts2 = ks[o], t[o]
    ky = Bm * nt0 + TGt[Bm]; j = np.minimum(np.searchsorted(ks2, ky), len(ks2) - 1); tys = np.where(ks2[j] == ky, ts2[j], np.nan)
    inv = (tx > Tt[Bm] + 1e-6) & (Ts[Bm] < tys - 1e-6)
    ib = Bm[inv]
    print('\n%s: %d tia dao' % (kk, len(ib)))
    if not len(ib):
        continue
    Xt = TGs[ib]
    vx = T[Xt]
    moi = (vx >= nvo).any(1)
    cap = (y[vx] < want[vx] - 5e-5).any(1)
    print(' X co dinh moi %.0f%%, X co dinh bi chan %.0f%%' % (100 * moi.mean(), 100 * cap.mean()))
    vi = (Tt[ib] - Ts[ib]) * 1e3
    print(' Y nam tren X truoc nang: Ts-Tt (mm): ', np.round(np.percentile(vi, [10, 50, 90]), 2), '; vuot sau nang: tys-Ts', np.round(np.percentile((tys[inv] - Ts[ib]) * 1e3, [10, 50, 90]), 3))
    Yt = TGt[ib]
    ydoi = np.isin(np.arange(len(T)), np.flatnonzero(doi))[np.flatnonzero(np.isin(cha, Yt))].any() if False else None
    # Y co duoc nang khong? (cac tam giac con cua Y)
    yc = doi.copy()
    print(' Y la tam giac duoc nang: %.0f%%' % (100 * np.mean([doi[cha == a].any() for a in np.unique(Yt)[:2000]])))
    # kc cua diem X tai tia sau nang (khoang cach da) - X nam dau tren da
    print(' y cua 3 dinh X: median %.2f mm; want median %.2f mm' % (np.median(y[vx]) * 1e3, np.median(want[vx]) * 1e3))
    n = len(L.o)
    mx = np.zeros(n, bool); mx[ib] = True
    ii, jj = np.nonzero(mx.reshape(L.ni, L.nj))
    print(' vung dao: i %d-%d j %d-%d (mm tu goc luoi), so tia %d, tam giac X khac nhau %d' % (ii.min(), ii.max(), jj.min(), jj.max(), len(ib), len(np.unique(Xt))))
