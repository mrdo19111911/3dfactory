"""Thu nhanh: ban do truc giao (nhin tu sau) cho 4 kieu x 4 giai doan."""
import os, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import du_lieu as dl, tia, phan_loai as pl
c = dl.chung()
ra = os.path.join(dl.THU_MUC, 'ban_do')
os.makedirs(ra, exist_ok=True)
for id_ in sys.argv[1:]:
    T, uv, a, m = dl.toc_chung(id_)
    for gd in range(4):
        Vd, Td = dl.da(gd)
        L = tia.TrucGiao(c['O'])
        t0 = time.time()
        r = pl.phan_loai(L, dl.toc(id_, gd), T, uv, a, Vd, Td)
        mien = (r['t_da'] < np.inf) & (L.Y.ravel() > c['O'][1] - 0.02)
        s = pl.thong_ke(r['ma'], mien)
        print(id_, gd, 'n %d lo %.2f K1 %.2f K2 %.2f K3 %.2f  %.1fs' % (s['n'], s['lo'], s['K1'], s['K2'], s['K3'], time.time() - t0))
        pl.anh_ban_do(r['ma'], L.ni, L.nj, os.path.join(ra, 'tg_%s_%d.png' % (id_, gd)), 2)
