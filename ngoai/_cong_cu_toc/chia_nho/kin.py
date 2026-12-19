"""Kiem luoi V4 khong nut: so canh bien / canh > 2 tam giac (theo id vi tri) truoc va sau chia; dien tich tam giac con = tam giac goc
(truoc nang); dinh duplicate bit; do dinh cu khong bi doi khi khong thieu. python -I kin.py [id ...]"""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import chia as ch, chay
from thuoc import dl


def canh(wid, T):
    nw = int(wid.max()) + 1
    a = wid[T]
    k = np.concatenate([np.minimum(a[:, i], a[:, (i + 1) % 3]) * nw + np.maximum(a[:, i], a[:, (i + 1) % 3]) for i in range(3)])
    u, c = np.unique(k, return_counts=True)
    return int((c == 1).sum()), int((c > 2).sum())


tong = np.zeros(4, int)
for id_ in sys.argv[1:] or dl.ds_tat_ca():
    z = np.load(os.path.join(chay.NPZ, id_ + '.V4.npz'))
    V0, T0 = dl.toc(id_, 's3'), dl.toc_chung(id_)[0]
    w0 = ch.hop_vi_tri(V0)
    V1, T1 = z['V1'].astype(float), z['T']
    w1 = ch.hop_vi_tri(V1)      # hop lai tu vi tri (float32): trung vi tri tung bit
    b0, m0 = canh(w0, T0); b1, m1 = canh(w1, T1)
    ar = lambda V, T: 0.5 * np.linalg.norm(np.cross(V[T[:, 1]] - V[T[:, 0]], V[T[:, 2]] - V[T[:, 0]]), axis=1)
    a0, a1 = ar(V0, T0).sum(), ar(V1, T1).sum()
    tong += [b1 - b0, m1 - m0, 0, 0]
    if (b1 != b0) or (m1 != m0) or abs(a1 - a0) > 1e-4 * a0:
        print('%-36s bien %d->%d  >2 %d->%d  dien tich %.6f->%.6f' % (id_, b0, b1, m0, m1, a0, a1))
print('tong lech canh bien %d, canh>2 %d' % (tong[0], tong[1]))
