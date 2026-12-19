"""Lop 67 kieu: ty le texel co phu (a>0) co alpha trong [0,5; 0,9) (1812g ve bang A2C cham o co; G-6 day len 1)
va trong [0,35; 0,5) (G-6 day len >= 0,5). Ghi _log/dot_1812i/goc_ve/lop_nua.tsv. Goi: python -I lop_nua.py"""
import os, sys, glob
import numpy as np
D = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, D)
import glb_io
G = os.path.normpath(os.path.join(D, '..', '..', 'makehuman_toc', 'glb_khop_v2'))
RA = os.path.normpath(os.path.join(D, '..', '..', '..', '_log', 'dot_1812i', 'goc_ve', 'lop_nua.tsv'))
with open(RA, 'w', encoding='utf-8') as f:
    f.write('id\tnua_tren_co\tD_tren_co\tmuc_chinh\tmuc_chinh_tren_co\n')
    for p in sorted(glob.glob(os.path.join(G, 'mh_*.glb'))):
        js, b = glb_io.doc(p)
        try:
            a = glb_io.doc_anh(js, b)[0][..., 3].ravel()
        except Exception:
            continue
        co = a > 0
        n = max(co.sum(), 1)
        h = np.bincount(a[co], minlength=256)
        k = int(np.argmax(h[128:230])) + 128
        f.write('%s\t%.2f\t%.2f\t%d\t%.2f\n' % (os.path.basename(p)[:-4], 100 * ((a >= 128) & (a < 230)).sum() / n,
                                               100 * ((a >= 90) & (a < 128)).sum() / n, k, 100 * h[k] / n))
