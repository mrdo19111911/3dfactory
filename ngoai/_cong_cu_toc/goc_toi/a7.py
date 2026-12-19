"""A7: cong thuc toc.wgsl day du (Deu: khong den) + ACES, so tia doi voi vong quanh. python -I a7.py <id>"""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import co_so as cs, phap as ph, a4
from co_so import tia
DO_SANG = np.array([0.2126, 0.7152, 0.0722])
def aces(x):
    y = np.clip(x, 0, 1e6); return np.clip(y*(2.51*y+0.03)/(y*(2.43*y+0.59)+0.14), 0, 1)
def chay(i):
    z = np.load(os.path.join(cs.RA, 'a1_%s.npz' % i))
    a, s, T, uv = cs.hinh(i); G, H, A, tb = cs.anh(i)
    L = tia.TrucGiao(cs.C['O'], x_ban=0.12, y_tren=1.80, y_duoi=1.52, buoc=0.0005)
    n0, _ = ph.phap_sau(i); ns, _ = ph.phap_khoi(s, n0)
    r = a4.sim(i, s, T, uv, H, ns, L, t_da=a4.cs_tda(L))
    t0 = tb * min(0.42 / max(tb.max(), 1e-12), 1.0)
    soi = 1.0
    sac_do = r['sac']
    mau = t0[None, :] * sac_do
    sm = mau.max(1)
    grey = (mau * DO_SANG).sum(1, keepdims=True)
    inner = (mau*0.75 + 0.25*grey) * (1 + 1.0 * soi * np.maximum(1 - sm, 0)**4)[:, None] + 0.02 * soi * sac_do
    troi = r['Es']; troi = troi*0.4 + 0.6*(troi*DO_SANG).sum(1, keepdims=True)
    S = aces(troi * inner)
    Lm = (S * DO_SANG).sum(1)
    tam = z['tam_nang']; ok = r['ok']
    top = ok & tam[np.maximum(r['TG'], 0)]; doi = ok & (r['TG'] != z['tg_t'])
    ii, jj = np.divmod(np.nonzero(doi)[0], L.nj)
    box = np.zeros((L.ni, L.nj), bool); box[ii.min():ii.max()+1, jj.min():jj.max()+1] = True
    vong = box.ravel() & ok & ~top
    # sau ma hoa sRGB khong can: ti so tuyen tinh
    print('%s  tuyen tinh sau ACES: doi p50 %.4f vong p50 %.4f ti so %.2f ; (tu so lieu app: patch/above ~0.38)' % (i, np.median(Lm[doi]), np.median(Lm[vong]), np.median(Lm[doi])/np.median(Lm[vong])))
chay(sys.argv[1])
