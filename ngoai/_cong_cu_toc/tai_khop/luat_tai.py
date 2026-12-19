"""VIEC 1: so do tai theo luat goc_tai/tai.py: dien tich anh, tam, hop (anh va 3D), hai ben, A (g2 / pre) va B."""
import os, sys, json
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import chung as c, tai, toc_tai as tt

da = tt.da_tai()
out = {}
for ten in ('A', 'B'):
    for dau in (1, -1):
        r = da[ten]['tai'][dau]; g = tai.hinh_hoc(r)
        for gd in (('g2', 'pre') if ten == 'A' else ('g2',)):
            S = c.tai_tri(ten, dau, gd).reshape(-1, 3)
            lo, hi = S.min(0) * 1e3, S.max(0) * 1e3
            out['%s%+d_%s' % (ten, dau, gd)] = dict(dien_tich_anh=g['dien_tich_mm2'], tam_yz=[round(g['tam_y'], 1), round(g['tam_z'], 1)], hop3d_lo=lo.round(1).tolist(), hop3d_hi=hi.round(1).tolist(), n_tam_giac=g['n_tam_giac'], venh_max=round(g['venh_max'], 1))
for k, v in out.items():
    print(k, v)
json.dump(out, open(os.path.join(c.OD, 'luat_tai.json'), 'w'), indent=1)
