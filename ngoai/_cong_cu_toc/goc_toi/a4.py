"""A4: mo phong do sang (SH9 'Deu' x sac do texel) cua lop tren cung SAU nang. python -I a4.py <id>"""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
from PIL import Image
import co_so as cs, phap as ph
from co_so import dl, tia
SH9 = np.array([[3.44531,3.53793,3.90729],[0.640947,0.611126,0.678208],[0.152187,0.167414,0.207447],[0.863979,0.941778,1.05572],[1.04738,1.04605,1.18144],[1.11014,1.16812,1.27046],[0.119826,0.0982852,0.0834286],[-1.575,-1.63034,-1.82122],[0.106884,0.0272845,0.182649]])
K = np.array([0.282095]+[0.488603*2/3]*3+[1.092548/4]*3+[0.315392/4, 0.546274/4])
HE = SH9 * K[:, None]
def E(n):
    x, y, z = n[..., 0], n[..., 1], n[..., 2]
    p = np.stack([np.ones_like(x), x, y, z, x*y, y*z, x*z, 3*y*y-1, x*x-z*z], -1)
    return np.maximum(p @ HE, 0)
lin = lambda x: np.where(x <= 0.04045, x/12.92, ((x+0.055)/1.055)**2.4)
lum = lambda c: 0.2126*c[..., 0]+0.7152*c[..., 1]+0.0722*c[..., 2]

def sim(id_, V, T, uv, H, nrm, L, e=np.array([0, 0, -1.0]), t_da=None):
    h = cs.tren_cung(L, V, T, uv, H, t_da=t_da)
    TG, TT, RGB = cs.dau_tien(h)
    U, W = cs.dau_tien.uv
    ok = TG >= 0
    tv = T[np.maximum(TG, 0)]
    nn = nrm[tv[:, 0]] * (1-U-W)[:, None] + nrm[tv[:, 1]] * U[:, None] + nrm[tv[:, 2]] * W[:, None]
    nn /= np.maximum(np.linalg.norm(nn, axis=1, keepdims=True), 1e-9)
    nr = ph.phan_toc(nn, e)
    Es = E(nr)
    tb = lin(H[..., :3].astype(float)/255).reshape(-1, 3).mean(0)
    sac = lin(RGB) / np.maximum(tb, 1e-3)
    return dict(TG=TG, ok=ok, Es=Es, sac=sac, nn=nn, nr=nr, RGB=RGB)

def cs_tda(L):
    Vd, Td = dl.da(1)
    hd = tia.giao(L, Vd, Td); t = np.full(len(L.o), np.inf)
    np.minimum.at(t, hd[:, 0].astype(np.int64), hd[:, 1]); return t

def chay(id_, y0=1.52, y1=1.80, x=0.12, b=0.0005):
    z = np.load(os.path.join(cs.RA, 'a1_%s.npz' % id_))
    a, s, T, uv = cs.hinh(id_)
    G, H, A, tb = cs.anh(id_)
    L = tia.TrucGiao(cs.C['O'], x_ban=x, y_tren=y1, y_duoi=y0, buoc=b)
    n0, _ = ph.phap_sau(id_)
    ns, _ = ph.phap_khoi(s, n0)
    r = sim(id_, s, T, uv, H, ns, L, t_da=cs_tda(L))
    tam_nang = z['tam_nang']
    top_nang = r['ok'] & tam_nang[np.maximum(r['TG'], 0)]
    doi = r['ok'] & (r['TG'] != z['tg_t'])
    bright = lum(r['Es'] * r['sac'])
    Ey = lum(r['Es']); Sy = lum(r['sac'])
    print(id_)
    for ten, m in (('top nang', top_nang), ('top doi tam giac', doi), ('khong nang', r['ok'] & ~top_nang)):
        print('%-18s n=%6d  sang=E*sac tb %.3f p10 %.3f p50 %.3f p90 %.3f | E (chieu sang theo phap) tb %.3f p50 %.3f | sac_do tb %.3f p50 %.3f' % (
            ten, m.sum(), bright[m].mean(), *np.percentile(bright[m], [10, 50, 90]), Ey[m].mean(), np.median(Ey[m]), Sy[m].mean(), np.median(Sy[m])))
    # vong quanh: tia trong hop bao cua tia doi, khong phai doi / nang
    ii, jj = np.divmod(np.nonzero(doi)[0], L.nj)
    if len(ii):
        box = np.zeros((L.ni, L.nj), bool); box[ii.min():ii.max()+1, jj.min():jj.max()+1] = True
        vong = box.ravel() & r['ok'] & ~top_nang
        print('vong quanh (cung hop bao, khong nang) n=%d: sang tb %.3f p50 %.3f | E p50 %.3f | sac p50 %.3f' % (vong.sum(), bright[vong].mean(), np.median(bright[vong]), np.median(Ey[vong]), np.median(Sy[vong])))
        print('ti so doi/vong: sang p50 %.2f ; E p50 %.2f ; sac p50 %.2f' % (np.median(bright[doi])/np.median(bright[vong]), np.median(Ey[doi])/np.median(Ey[vong]), np.median(Sy[doi])/np.median(Sy[vong])))
        nrr = r['nn']; rad = (np.stack([L.X.ravel(), L.Y.ravel(), np.zeros(len(L.X.ravel()))],1) - np.array([cs.C['O'][0], cs.C['O'][1], 0]))
        print('phap app cua tia doi: ti le huong VAO (n.n_ra<0 voi ra = huong tu tam dau): %.1f%%' % (100*((r['nn'][doi]*(np.stack([L.X.ravel(), L.Y.ravel(), np.full(len(L.X.ravel()), cs.C['O'][2]-0.08)],1)[doi]-cs.C['O'])/np.linalg.norm(np.stack([L.X.ravel(), L.Y.ravel(), np.full(len(L.X.ravel()), cs.C['O'][2]-0.08)],1)[doi]-cs.C['O'],axis=1,keepdims=True)).sum(1)<0).mean()))
    sh = (L.ni, L.nj)
    for ten, v in (('sang', bright), ('E', Ey), ('sac', Sy)):
        im = np.where(r['ok'], v, np.nan)
        v1 = np.nanpercentile(im, 99)
        g = (np.clip(np.nan_to_num(im, nan=v1) / v1, 0, 1) ** (1/2.2) * 255).astype(np.uint8).reshape(sh)
        Image.fromarray(g).save(os.path.join(cs.RA, 'a4_%s_%s.png' % (id_, ten)))
    both = np.concatenate([np.array(Image.open(os.path.join(cs.RA, 'a4_%s_%s.png' % (id_, t)))) for t in ('sang', 'E', 'sac')], 1)
    Image.fromarray(both).save(os.path.join(cs.RA, 'a4_%s.png' % id_))

if __name__ == '__main__':
    chay(sys.argv[1])
