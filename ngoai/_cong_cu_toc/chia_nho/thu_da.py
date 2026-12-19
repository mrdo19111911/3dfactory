import os, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'goc_lo'))
import du_lieu as dl, da_kc
Vd, Td = dl.da(3)
C = dl.chung()
t0 = time.time(); da = da_kc.Da(Vd, Td, C['O']); print('xay', time.time() - t0, len(da.T))
V = dl.toc('mh_culturalibre_hair_18', 's3')
t0 = time.time(); d, n, xa = da.truy(V); print('truy', len(V), time.time() - t0, xa, np.percentile(d, [0, 1, 50, 99, 100]))
# kiem: diem tren da + 2 mm theo phap tuyen => 2 mm
rng = np.random.default_rng(0)
Vh = Vd[(Vd[:, 1] > 1.55)]; Vh = Vh[rng.choice(len(Vh), 3000)]
nn = da.N[np.where(np.isin(np.arange(len(Vd)), np.flatnonzero(Vd[:, 1] > 1.55)))[0][:0]] if False else None
d0, n0, _ = da.truy(Vh)
d1, _, _ = da.truy(Vh + n0 * 0.002); d2, _, _ = da.truy(Vh - n0 * 0.002)
print('tren da', np.abs(d0).max(), 'ngoai2', np.percentile(d1, [1, 50, 99]), 'trong2', np.percentile(d2, [1, 50, 99]))
