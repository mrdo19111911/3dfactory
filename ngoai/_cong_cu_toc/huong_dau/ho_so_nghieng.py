"""Ho so rms(goc nghieng truoc-sau) khi toi uu doi y, z o moi goc: do do phang (bat dinh) cua khop hinh hop so. Ghi ho_so_nghieng.txt."""
import os, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from chung import nap, da_truong, RA
from khop import khop, mau_mat, quay
c, (VA, TA), (VB, TB), mA, mB = nap()
O, ym = c['O'], c['mat_y']
dB = da_truong(VB, TB, O)
SA = mau_mat(VA, TA, 12000)
tai = (np.abs(SA[:, 0]) > 0.055) & (SA[:, 1] < ym + 0.045) & (SA[:, 1] > ym - 0.07)
vung = {'so_tren_mat': (SA[:, 1] > ym + 0.015) & ~tai, 'cao': SA[:, 1] > ym + 0.045}
dong = []
for ten, k in vung.items():
    for g in np.arange(-15, 15.1, 2.5):
        P = O + (SA[k] - O) @ quay(np.radians([g, 0, 0])).T
        x, rms, nd = khop(P, dB, O, [4, 5], kep=0.015)
        d = dB.truy(P + x[3:6])[0]
        dong.append('%s\tnghieng %.1f\tdoi_y %.2f\tdoi_z %.2f mm\trms_tat_ca %.3f mm\ttrung_vi_|d| %.3f mm' % (ten, g, x[4] * 1000, x[5] * 1000, np.sqrt((d ** 2).mean()) * 1000, np.median(np.abs(d)) * 1000))
        print(dong[-1], flush=True)
open(os.path.join(RA, 'ho_so_nghieng.txt'), 'w').write('\n'.join(dong) + '\n')
