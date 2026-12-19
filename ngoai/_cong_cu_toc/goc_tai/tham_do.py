import sys,os
sys.path.insert(0,os.path.join(os.path.dirname(os.path.abspath(__file__)),'..','goc_lo'))
import numpy as np, du_lieu as dl
C=dl.chung(); print(C)
for g in (0,3):
    V,T=dl.da(g); print(g,V.shape,T.shape,V.min(0),V.max(0))
V,T=dl.da(3)
O=C['O']
print('B verts within r<0.3 of O', (np.linalg.norm(V-O,axis=1)<0.3).sum())
