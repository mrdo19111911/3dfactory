"""T4: hai mat trung nhau / lop sat nhau tren cung tia (tu lt_<id>_<gd>.npz). In: so giao/tia (trong va ngoai bong da),
ty le cap giao lien tiep cach < 0,2 mm va < 1 mm, ty le giao |n_z| < 0,25. Goi: python -I trung_mat.py <npz>..."""
import sys
import numpy as np
for p in sys.argv[1:]:
    z = np.load(p)
    r, t, nz, tda = z['r'].astype(np.int64), z['t'], z['nz'], z['t_da']
    thu = np.lexsort((t, r)); r, t, nz = r[thu], t[thu], nz[thu]
    ngoai = ~np.isfinite(tda[r])
    cung = r[1:] == r[:-1]; dt = np.diff(t)
    for ten, m in (('trong_bong', ~ngoai), ('ngoai_bong', ngoai)):
        mm = cung & m[1:]
        nt = len(np.unique(r[m]))
        print('%s %s giao/tia=%.2f cap<0.2mm=%.2f%% cap<1mm=%.2f%% nz<0.25=%.1f%%' % (
            p.split('/')[-1], ten, m.sum() / max(nt, 1), 100 * np.mean(dt[mm] < 2e-4), 100 * np.mean(dt[mm] < 1e-3), 100 * np.mean(nz[m] < 0.25)))
