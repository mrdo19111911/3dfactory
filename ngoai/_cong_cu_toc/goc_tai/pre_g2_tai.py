"""So P_pre - P_g2 (that) o dinh toc nam tren dau vet tai (anh ben, dilate 3 px) voi do doi bang va voi do doi can (xB-xA)."""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import ben, du_lieu as dl, toc_tai as tt, cat_tai as ct
C = dl.chung(); O = C['O']
da = tt.da_tai()
od = os.path.join(dl.THU_MUC, '..', 'goc_tai')
out = []
dx_tb = []
for id_ in ('mh_culturalibre_hair_14', 'mh_culturalibre_hair_05', 'mh_elvs_short_side_do', 'mh_elvs_keylth_hair', 'mh_faydaen_hair_1', 'mh_elvs_grump_hair', 'mh_short04'):
    g2, pre, s2 = dl.toc(id_, 'g2'), dl.toc(id_, 'pre'), dl.toc(id_, 's2')
    for dau in (1, -1):
        r = da['B']['tai'][dau]; L = r['L']
        m = ct._dilate(r['mask'], 3)
        i = np.floor((L.y0 - g2[:, 1]) / L.b).astype(int); j = np.floor((g2[:, 2] - L.z0) / L.b).astype(int)
        ok = (dau * g2[:, 0] > 0.03) & (i >= 0) & (i < L.ni) & (j >= 0) & (j < L.nj)
        ok[ok] = m[i[ok], j[ok]]
        if ok.sum() == 0:
            continue
        h = (g2[ok] - O); h /= np.linalg.norm(h, axis=1)[:, None]
        dr = ((pre[ok] - g2[ok]) * h).sum(1) * 1e3
        dxr = (pre[ok] - g2[ok])[:, 0] * dau * 1e3
        ds = (s2[ok] - pre[ok])[:, 0] * dau * 1e3
        out.append('%-28s %s n=%4d: doi doc tia (pre-g2) tb %.2f p10 %.2f p50 %.2f p90 %.2f mm | theo x tb %.2f | day dinh (s2-pre) theo x tb %.2f p90 %.2f max %.2f' % (id_, '+x' if dau == 1 else '-x', ok.sum(), dr.mean(), *np.percentile(dr, [10, 50, 90]), dxr.mean(), ds.mean(), np.percentile(ds, 90), ds.max()))
open(os.path.join(od, 'pre_g2_tai.txt'), 'w', encoding='utf-8').write('\n'.join(out))
print('\n'.join(out))
