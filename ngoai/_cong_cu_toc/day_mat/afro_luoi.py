"""Gate (c), kiem mh_afro01 (hoac kieu nao do): dem tia va do lai gay + nua sau dau o luoi min. Goi: python -I afro_luoi.py <id> <buoc_gay_m> <buoc_do> (xuat truoc = goc_lo/, sau = day_mat/xuat3)."""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import du_lieu as dl, tia, phan_loai as pl
id_, bg, bd = sys.argv[1], float(sys.argv[2]), float(sys.argv[3])
C = dl.chung()
LX = tia.XuyenTam(C['O'], buoc_do=bd)
SO = (LX.th.ravel() <= np.radians(85)) & (np.abs(LX.ps.ravel()) <= np.radians(70))
LT = tia.TrucGiao(C['O'], y_duoi=1.45, buoc=bg)
GAY = (np.abs(LT.X.ravel()) <= 0.04) & (LT.Y.ravel() >= C['O'][1] - 0.110) & (LT.Y.ravel() <= C['O'][1] - 0.040)
print(id_, 'tia gay', int(GAY.sum()), 'tia nua sau', int(SO.sum()))
T, uv, a, m = dl.toc_chung(id_)
for gd, ten in ((3, os.environ['DAY_MAT_XUAT'].split('/')[-1]),):
    V = dl.toc(id_, gd)
    Vd, Td = dl.da(gd)
    mg = pl.phan_loai(LT, V, T, uv, a, Vd, Td)['ma'][GAY] if False else pl.phan_loai(LT, V, T, uv, a, Vd, Td)['ma']
    ms = pl.phan_loai(LX, V, T, uv, a, Vd, Td)['ma']
    n = lambda ma, mien, c: int(np.count_nonzero(mien & (ma == c)))
    print(ten, 'gay K1/K2/K3 (so tia)', [n(mg, GAY, c) for c in (2, 3, 4)], ' %', [round(100 * n(mg, GAY, c) / GAY.sum(), 3) for c in (2, 3, 4)],
          '| nua sau K1/K2/K3 (so tia)', [n(ms, SO, c) for c in (2, 3, 4)], ' %', [round(100 * n(ms, SO, c) / SO.sum(), 3) for c in (2, 3, 4)])
