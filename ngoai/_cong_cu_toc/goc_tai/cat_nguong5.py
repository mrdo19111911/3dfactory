"""Do nhay: tai = cao hon mat so > 5 mm (thay 3 mm); dem cat dac stage g (A) va s3 (B)."""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import tai
tai.NGUONG = float(sys.argv[1]) / 1e3
import toc_tai as tt, cat_tai as ct, du_lieu as dl
da = tt.da_tai()
tA = tB = nA = nB = 0
for id_ in dl.ds_tat_ca():
    dm = tt.nap(id_)
    a = sum(ct.cat_ben(tt.toc_gd(id_, 'g'), dm, da['A'], 'A', d)['cat_dac'] for d in (1, -1))
    b = sum(ct.cat_ben(tt.toc_gd(id_, 's3'), dm, da['B'], 'B', d)['cat_dac'] for d in (1, -1))
    tA += a; tB += b; nA += a >= 3; nB += b >= 3
print('nguong %s mm: tong cat dac A %d (kieu>=3: %d), B s3 %d (kieu>=3: %d)' % (sys.argv[1], tA, nA, tB, nB))
