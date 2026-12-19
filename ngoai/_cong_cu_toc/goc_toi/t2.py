import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np, co_so as cs
i='mh_culturalibre_hair_18'
z=np.load(os.path.join(cs.RA,'a3_%s.npz'%i))
d=(z['ns']*z['n0']).sum(1)
print(np.percentile(d,[1,10,50,90,99]), np.isnan(d).sum(), np.linalg.norm(z['ns'],axis=1)[:5], np.linalg.norm(z['n0'],axis=1)[:5])
