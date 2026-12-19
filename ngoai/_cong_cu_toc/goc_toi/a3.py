"""A3: phap tuyen app tinh cho cac tam giac nang nam tren cung. python -I a3.py <id>"""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import co_so as cs, phap as ph
from co_so import dl

def chay(id_):
    z = np.load(os.path.join(cs.RA, 'a1_%s.npz' % id_))
    a, s, T, uv = cs.hinh(id_)
    n0, Nraw = ph.phap_sau(id_)
    ns, ras = ph.phap_khoi(s, n0)
    na, raa = ph.phap_khoi(a, n0)
    TGs, TGt, tam_nang = z['tg_s'], z['tg_t'], z['tam_nang']
    top_nang = (TGs >= 0) & tam_nang[np.maximum(TGs, 0)]
    doi = (TGs != TGt) & (TGs >= 0)
    O = cs.C['O']
    e = np.array([0, 0, -1.0])
    rad = lambda V: (V - O) / np.linalg.norm(V - O, axis=1, keepdims=True)
    R = rad(s)
    def tom(ten, m):
        tg = TGs[m]
        vi = T[tg]                      # (k,3)
        # lay trung binh 3 dinh cua tam giac (xap xi noi suy)
        nf = ns[vi].mean(1); nf /= np.linalg.norm(nf, axis=1, keepdims=True)
        n_asset = n0[vi].mean(1); n_asset /= np.linalg.norm(n_asset, axis=1, keepdims=True)
        nr = ph.phan_toc(nf, e)
        r = R[vi].mean(1); r /= np.linalg.norm(r, axis=1, keepdims=True)
        # phap mat (hinh hoc)
        P = s[vi]; fn = np.cross(P[:,1]-P[:,0], P[:,2]-P[:,0]); fn /= np.maximum(np.linalg.norm(fn,axis=1,keepdims=True),1e-15)
        print('%-22s n=%6d | n_app.y tb %.2f p10 %.2f | n_asset.y tb %.2f | n_app.n_radial tb %.2f p10 %.2f | n_asset.radial tb %.2f p10 %.2f | n_app sau phan chieu: y tb %.2f z tb %.2f | |n.fn| tb %.2f' % (
            ten, m.sum(), nf[:,1].mean(), np.percentile(nf[:,1],10), n_asset[:,1].mean(), (nf*r).sum(1).mean(), np.percentile((nf*r).sum(1),10),
            (n_asset*r).sum(1).mean(), np.percentile((n_asset*r).sum(1),10), nr[:,1].mean(), nr[:,2].mean(), np.abs((nf*fn).sum(1)).mean()))
    print(id_)
    tom('top nang', top_nang); tom('top doi tam giac', doi); tom('top nang & doi', top_nang & doi)
    tom('khong nang', (TGs >= 0) & ~top_nang)
    # dinh nang: khac biet phap truoc / sau nang (do phap_khoi doi vi tri)
    dn = np.linalg.norm(s - a, axis=1) > 0
    ang = np.degrees(np.arccos(np.clip((ns * na).sum(1), -1, 1)))
    print('phap_khoi truoc vs sau nang: dinh nang goc lech tb %.1f max %.1f deg ; dinh khong nang tb %.2f max %.1f' % (ang[dn].mean(), ang[dn].max(), ang[~dn].mean(), ang[~dn].max()))
    print('phap tai tai san (goc GLB sau xoay) vs phap_khoi: goc tb %.1f deg (dinh nang) / %.1f (khac)' % (
        np.degrees(np.arccos(np.clip((ns*n0).sum(1),-1,1)))[dn].mean(), np.degrees(np.arccos(np.clip((ns*n0).sum(1),-1,1)))[~dn].mean()))
    np.savez_compressed(os.path.join(cs.RA, 'a3_%s.npz' % id_), ns=ns, na=na, n0=n0, ra=ras)

if __name__ == '__main__':
    chay(sys.argv[1])
