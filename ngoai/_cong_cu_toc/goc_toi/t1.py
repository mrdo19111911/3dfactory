import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np, co_so as cs, glb_nrm as g
i='mh_culturalibre_hair_18'
P,N,U=g.doc(i)
a,s,T,uv=cs.hinh(i,'g')
print(P.shape,a.shape, np.abs(U-uv).max(), np.abs(U[:,1]-uv[:,1]).max())
X=np.c_[P,np.ones(len(P))]
M,res,_,_=np.linalg.lstsq(X,a,rcond=None)
print(np.abs(X@M-a).max()*1e3,'mm'); print(M)
