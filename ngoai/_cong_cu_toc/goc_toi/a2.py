"""A2: thong ke lop tren cung, doi thu tu lop, mau texel. python -I a2.py <id>"""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import co_so as cs
from co_so import dl, tia
from PIL import Image

def lum(c): return 0.2126*c[...,0]+0.7152*c[...,1]+0.0722*c[...,2]
def lin(x): return np.where(x<=0.04045, x/12.92, ((x+0.055)/1.055)**2.4)

def chay(id_):
    z = np.load(os.path.join(cs.RA, 'a1_%s.npz' % id_))
    a, s, T, uv = cs.hinh(id_)
    G, H, A, tb = cs.anh(id_)
    TGs, TGt, tam_nang = z['tg_s'], z['tg_t'], z['tam_nang']
    ni, nj = int(z['ni']), int(z['nj'])
    n = ni*nj
    top_nang = (TGs >= 0) & tam_nang[np.maximum(TGs, 0)]
    doi = (TGs != TGt) & (TGs >= 0)
    rgb = z['rgb_s']; rgbt = z['rgb_t']
    # sac do app = rgb/tb (tb: tb tuyen tinh trung binh cua anh_tu_tep ket qua?); dung ti le so voi trung vi toan anh
    L_s = lum(lin(rgb)); L_t = lum(lin(rgbt))
    med = np.median(L_s[(TGs >= 0) & ~top_nang])
    print('lum tuyen tinh: trung vi tia KHONG nang-top = %.4f' % med)
    for ten, m in (('top la tam nang', top_nang), ('top doi tam giac', doi), ('top nang & doi', top_nang & doi), ('top nang & KHONG doi', top_nang & ~doi), ('khong nang', (TGs >= 0) & ~top_nang)):
        if m.sum():
            print('%-24s n=%6d  lum tb %.4f  p10 %.4f p50 %.4f p90 %.4f  ti so/trung vi %.2f' % (ten, m.sum(), L_s[m].mean(), *np.percentile(L_s[m], [10, 50, 90]), np.median(L_s[m]) / med))
    # tam giac nang nam tren cung: thong ke
    tgs = np.unique(TGs[top_nang])
    P = s[T[tgs]]; Pa = a[T[tgs]]
    canh = np.maximum.reduce([np.linalg.norm(P[:,0]-P[:,1],axis=1), np.linalg.norm(P[:,1]-P[:,2],axis=1), np.linalg.norm(P[:,2]-P[:,0],axis=1)])
    d = np.linalg.norm(s[T[tgs]] - a[T[tgs]], axis=2)
    print('so tam giac nang nam top: %d ; canh dai mm tv/p90/max %.1f/%.1f/%.1f ; nang dinh mm tv/max %.2f/%.2f (trung vi cua cac dinh nang>0 %.2f)' % (len(tgs), canh.mean()*1e3, np.percentile(canh,90)*1e3, canh.max()*1e3, d.mean()*1e3, d.max()*1e3, np.median(d[d>0])*1e3))
    # dien tich nhin thay tu sau (1 tia = (0.5mm)^2): theo tam giac nang
    print('dien tich thay duoc (mm2): top nang %.0f ; doi tam giac %.0f' % (top_nang.sum()*0.25, doi.sum()*0.25))
    # UV: tam giac nang-top -> texel; so voi toan anh
    q = uv[T[tgs]].mean(1)
    print('uv tam giac nang-top: u %.3f..%.3f v %.3f..%.3f' % (q[:,0].min(), q[:,0].max(), q[:,1].min(), q[:,1].max()))
    h, w = H.shape[:2]
    op = H[..., 3] >= 128
    tex = lin(H[..., :3].astype(float)/255.0)
    Lt = lum(tex)
    print('texel dac toan anh: lum tb %.4f p10 %.4f p50 %.4f p90 %.4f' % (Lt[op].mean(), *np.percentile(Lt[op], [10, 50, 90])))
    return TGs, tgs

if __name__ == '__main__':
    chay(sys.argv[1])
