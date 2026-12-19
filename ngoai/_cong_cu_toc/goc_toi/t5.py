import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import co_so as cs, phap as ph, a4
from co_so import tia
i = sys.argv[1]
z = np.load(os.path.join(cs.RA, 'a1_%s.npz' % i))
a, s, T, uv = cs.hinh(i)
G, H, A, tb = cs.anh(i)
L = tia.TrucGiao(cs.C['O'], x_ban=0.12, y_tren=1.80, y_duoi=1.52, buoc=0.0005)
n0, _ = ph.phap_sau(i)
ns, _ = ph.phap_khoi(s, n0)
# phap hinh hoc cua dinh (trung binh phap mat) huong ra ngoai tam dau
P = s[T]; fn = np.cross(P[:,1]-P[:,0], P[:,2]-P[:,0])
vn = np.zeros_like(s)
for k in range(3): np.add.at(vn, T[:,k], fn)
vn /= np.maximum(np.linalg.norm(vn,axis=1,keepdims=True),1e-12)
rad = (s - cs.C['O']); rad/=np.linalg.norm(rad,axis=1,keepdims=True)
vn_out = np.where(((vn*rad).sum(1)<0)[:,None], -vn, vn)
tam = z['tam_nang']
for ten, nr in (('phap_khoi (app)', ns), ('asset n0', n0), ('vn hinh hoc (lat ra ngoai)', vn_out), ('vn hinh hoc (khong lat)', vn), ('ra thuan tuy', rad)):
    r = a4.sim(i, s, T, uv, H, nr, L)
    top = r['ok'] & tam[np.maximum(r['TG'], 0)]
    E_ = a4.lum(r['Es'])
    doi = r['ok'] & (r['TG'] != z['tg_t'])
    print('%-28s E: doi tb %.3f  top-nang tb %.3f  khac tb %.3f   ti so doi/khac %.2f | nr.y doi tb %.2f' % (ten, E_[doi].mean(), E_[top].mean(), E_[r['ok'] & ~top].mean(), E_[doi].mean()/E_[r['ok'] & ~top].mean(), r['nr'][doi][:,1].mean()))
# E theo huong
for nm, n in (('len',[0,1,0]),('xuong',[0,-1,0]),('sau(-z)',[0,0,-1]),('truoc(+z)',[0,0,1]),('trai',[1,0,0]),('phai',[-1,0,0]),('sau-len',[0,.7,-.7]),('sau-xuong',[0,-.7,-.7])):
    n=np.array(n,float); n/=np.linalg.norm(n); print(nm, a4.lum(a4.E(n)))
