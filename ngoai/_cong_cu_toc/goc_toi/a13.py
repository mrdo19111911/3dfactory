import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np, co_so as cs
for i in ('mh_culturalibre_hair_18', 'mh_elvs_witchy_lil_bob', 'mh_grinsegold_wig_bow_tie'):
    z = np.load(os.path.join(cs.RA, 'a1_%s.npz' % i)); a, s, T, uv = cs.hinh(i)
    TGs, TGt, tn = z['tg_s'], z['tg_t'], z['tam_nang']; nj = int(z['nj'])
    doi = (TGs >= 0) & (TGs != TGt)
    ii, jj = np.divmod(np.nonzero(doi)[0], nj)
    box = np.zeros((int(z['ni']), nj), bool); box[ii.min():ii.max()+1, jj.min():jj.max()+1] = True
    topbox = np.unique(TGs[box.ravel() & (TGs >= 0)])
    X = np.unique(TGs[doi]); nangX = X[tn[X]]
    topdoi_lift = tn[X].mean()
    dich = np.linalg.norm(s - a, axis=1)
    P = s[T[X]]; L = np.maximum.reduce([np.linalg.norm(P[:,0]-P[:,1],axis=1), np.linalg.norm(P[:,1]-P[:,2],axis=1), np.linalg.norm(P[:,2]-P[:,0],axis=1)])
    d3 = dich[T[X]]
    # nang trung binh moi tam giac (max dinh)
    print(i, 'tam giac tren cung trong vung doi: %d (%.0f%% la tam giac nang); trong hop bao vung (%dx%d px): %d tam giac top, %d la nang (%.0f%%)' % (len(X), 100*topdoi_lift, jj.max()-jj.min(), ii.max()-ii.min(), len(topbox), tn[topbox].sum(), 100*tn[topbox].mean()))
    print('   X: canh dai mm tb %.0f p90 %.0f max %.0f ; nang dinh max/tam giac tb %.2f p90 %.2f max %.2f mm ; tam giac co nang >=2mm: %.0f%%' % (L.mean()*1e3, np.percentile(L,90)*1e3, L.max()*1e3, d3.max(1).mean()*1e3, np.percentile(d3.max(1),90)*1e3, d3.max()*1e3, 100*(d3.max(1)>=0.002).mean()))
