import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import ben, du_lieu as dl, tai
C = dl.chung()
for ng in (0.002, 0.003, 0.005):
    tai.NGUONG = ng
    for ten, gd, sh in (('A', 0, C['dy']), ('B', 3, 0.0)):
        V, T = dl.da(gd); V = V + np.array([0, sh, 0])
        r = tai.phan_tich(V, T, 1); g = tai.hinh_hoc(r)
        print('nguong %.0f mm %s: dien tich %d mm2, cao %.0f, sau %.0f, z_sau %.1f, y_duoi %.1f, n_tam_giac %d' % (ng * 1e3, ten, g['dien_tich_mm2'], g['cao'], g['sau'], g['z_sau'], g['y_duoi'], g['n_tam_giac']))
