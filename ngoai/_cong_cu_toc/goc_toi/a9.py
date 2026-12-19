import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import co_so as cs, phap as ph, a4
for i in ('mh_culturalibre_hair_18', 'mh_elvs_witchy_lil_bob', 'mh_grinsegold_wig_bow_tie'):
    R = np.load(os.path.join(cs.RA, 'a6_%s.npz' % i))['R']
    r, x, y, hxb, hxs, hxa, hyb, hys, hya = R.T
    m = (y >= 0) & np.isfinite(hxs) & np.isfinite(hys)
    d = (hxs - hys)[m]
    print(i, 'inversion rays X-Y sau nang: p10 %.2f p50 %.2f p90 %.2f ; |X-Y|<0.3mm: %.1f%% ; <0.1mm %.1f%%' % (*np.percentile(d, [10, 50, 90]), 100*(np.abs(d) < 0.3).mean(), 100*(np.abs(d) < 0.1).mean()))
    a, s, T, uv = cs.hinh(i)
    n0, _ = ph.phap_sau(i); ns, _ = ph.phap_khoi(s, n0); na, _ = ph.phap_khoi(a, n0)
    dn = np.linalg.norm(s-a, axis=1) > 0
    Es = a4.lum(a4.E(ph.phan_toc(ns, np.array([0, 0, -1.0])))); Ea = a4.lum(a4.E(ph.phan_toc(na, np.array([0, 0, -1.0]))))
    print('   dinh nang: |dE|/E tb %.1f%% max %.1f%% ; goc lech phap tb %.1f' % (100*np.mean(np.abs(Es-Ea)[dn]/Ea[dn]), 100*np.max(np.abs(Es-Ea)[dn]/Ea[dn]), np.degrees(np.arccos(np.clip((ns*na).sum(1), -1, 1)))[dn].mean()))
