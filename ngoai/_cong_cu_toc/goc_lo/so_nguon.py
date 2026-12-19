"""Gd 0 (toc tren dau mau A) cho cac ban tep: glb (luoi tac gia), glb_khop (mhclo v1), glb_khop_v2 (dang dung)."""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import du_lieu as dl, tia, phan_loai as pl, do_them as dt
C = dl.chung()
Vd, Td = dl.da(0)
BK = dt.BanKinhDa(C['O'], Vd, Td)
L = tia.XuyenTam(C['O'])
so = (L.th.ravel() <= np.radians(85)) & (np.abs(L.ps.ravel()) <= np.radians(70))
for id_ in sys.argv[1:]:
    T, uv, a, m = dl.toc_chung(id_)
    V2 = dl.toc(id_, 0)
    for ban in ('glb', 'glb_khop', 'v2'):
        V = V2 if ban == 'v2' else dl.v3('%s@%s.g.f32' % (id_, ban))
        r = pl.phan_loai(L, V, T, uv, a, Vd, Td)
        s = pl.thong_ke(r['ma'], so)
        ho = BK.ho(V) * 1e3
        sau = (BK.L.chieu(V)[2] < np.radians(100)) & ((V - C['O'])[:, 2] < 0)
        print('%s %-9s SO lo %.2f%% (K1 %.2f K2 %.2f K3 %.2f); dinh nua sau tren so: %d, duoi da %d (%.1f%%), ho p1 %.2f p5 %.2f tv %.2f mm; lech so v2 tv %.2f max %.2f mm' % (
            id_, ban, s['lo'], s['K1'], s['K2'], s['K3'], sau.sum(), (ho[sau] < 0).sum(), 100.0 * (ho[sau] < 0).mean(), np.percentile(ho[sau], 1), np.percentile(ho[sau], 5), np.median(ho[sau]),
            np.median(np.linalg.norm(V - V2, axis=1)) * 1e3, np.linalg.norm(V - V2, axis=1).max() * 1e3))
