import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np, co_so as cs
rows = [l.rstrip('\n').split('\t') for l in open(os.path.join(cs.RA, 'lop67.tsv'), encoding='utf-8')]
h = rows[0]; D = [dict(zip(h, r)) for r in rows[1:]]
for v in 'ST':
    doi = sum(float(d['doi_mm2_' + v]) for d in D); lap = sum(float(d['lap_lo_mm2_' + v]) for d in D); dao = sum(float(d['dao_mm2_' + v]) for d in D)
    print('cai nhin %s: tong doi %.0f mm2 = lap lo that %.0f (%.0f%%) + co lop che truoc do %.0f (%.0f%%), trong do dao thu tu %.0f (%.0f%% cua doi)' % (v, doi, lap, 100*lap/doi, doi-lap, 100*(doi-lap)/doi, dao, 100*dao/doi))
for i in ('mh_culturalibre_hair_18', 'mh_elvs_witchy_lil_bob', 'mh_grinsegold_wig_bow_tie'):
    R = np.load(os.path.join(cs.RA, 'a6_%s.npz' % i))['R']
    r, x, y, hxb, hxs, hxa, hyb, hys, hya = R.T
    m = (y >= 0) & np.isfinite(hxs) & np.isfinite(hys) & (hxs > hys + 1e-6)
    ex = (hxs - hys)[m] + 0.2
    ok = m & np.isfinite(hxa) & np.isfinite(hya)
    print(i, 'dao: so tia %d ; Y can nang them (de giu X thap hon Y 0.2 mm) p50 %.2f p90 %.2f max %.2f mm' % (m.sum(), *np.percentile(ex, [50, 90]), ex.max()))
    print('   X sau nang cao tren da p50 %.2f p90 %.2f ; Y(truoc) cao p10 %.2f p50 %.2f ; Neu X chi cao 1.6 mm (bam da): con dao %.0f%% (Y truoc < 1.6)' % (*np.percentile(hxs[m], [50, 90]), *np.percentile(hyb[m & np.isfinite(hyb)], [10, 50]), 100*np.mean(hyb[m & np.isfinite(hyb)] < 1.6)))
    xa = hxa[ok]; ya = hya[ok]
    print('   tren dau A: X cao tren da A p10 %.2f p50 %.2f p90 %.2f ; X chim duoi da A: %.0f%% ; Y cao p50 %.2f' % (*np.percentile(xa, [10, 50, 90]), 100*np.mean(xa < 0), np.median(ya)))
    a, s, T, uv = cs.hinh(i)
    dich = np.linalg.norm(s - a, axis=1); nt = (dich[T] > 0).any(1)
    P = a[T[nt]]
    L = np.maximum.reduce([np.linalg.norm(P[:,0]-P[:,1],axis=1), np.linalg.norm(P[:,1]-P[:,2],axis=1), np.linalg.norm(P[:,2]-P[:,0],axis=1)])
    lift = dich[T[nt]].mean(1)
    sag = L**2 / (8*0.09)
    print('   tam giac nang: n=%d, canh dai tv %.0f mm ; nang dinh tb %.2f mm ; vong cung L^2/8R(R=90) tb %.2f mm ; tuong quan(L^2, nang) %.2f ; nang/vong cung p50 %.2f ; sau chia canh<=8mm vong cung %.2f mm' % (nt.sum(), L.mean()*1e3, lift.mean()*1e3, sag.mean()*1e3, np.corrcoef(L**2, lift)[0,1], np.median(lift/sag), (0.008**2/(8*0.09))*1e3))
