"""Dung bang (A + dy vs B), luu bang.npz, kiem lai bang cach so P_pre - P_g2 cua vai kieu toc."""
import os, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import ben, du_lieu as dl, bang_xt as bx

C = dl.chung(); O = C['O']
VA, TA = dl.da(0); VA = VA + np.array([0, C['dy'], 0])
VB, TB = dl.da(3)
TB = TB[(VB[TB][:, :, 1].min(1) > 1.30) & (np.abs(VB[TB][:, :, 0]).max(1) < 0.30)]
od = os.path.join(dl.THU_MUC, '..', 'goc_tai')
t0 = time.time()
B = bx.dung(VA, TA, VB, TB, O)
print('dung bang %.1fs' % (time.time() - t0), 'hop_le', int(np.isfinite(B['tho']).sum()), '/', len(B['h']))
np.savez(os.path.join(od, 'bang.npz'), **{k: v for k, v in B.items() if k != 'h'})
for id_ in sys.argv[1:] or ['mh_culturalibre_hair_14', 'mh_afro01']:
    g2 = dl.toc(id_, 'g2'); pre = dl.toc(id_, 'pre')
    d, h = bx.doi(B, g2, O)
    real = np.linalg.norm(pre - g2, axis=1)
    my = np.abs(d)
    err = np.abs(((pre - g2) * h).sum(1) - d)
    print(id_, 'n dinh doi that', int((real > 0).sum()), 'dung lai', int((my > 0).sum()), 'sai so doc tia max %.3f mm, p99 %.3f mm' % (err.max() * 1e3, np.percentile(err, 99) * 1e3), 'dich lon nhat that %.2f mm dung lai %.2f' % (real.max() * 1e3, my.max() * 1e3))
