"""A5: UV cua tam giac nang-top tren anh + do dac texel. python -I a5.py <id>"""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
from PIL import Image, ImageDraw
import co_so as cs
lum = lambda c: 0.2126*c[..., 0]+0.7152*c[..., 1]+0.0722*c[..., 2]
lin = lambda x: np.where(x <= 0.04045, x/12.92, ((x+0.055)/1.055)**2.4)

def chay(id_):
    z = np.load(os.path.join(cs.RA, 'a1_%s.npz' % id_))
    a, s, T, uv = cs.hinh(id_)
    G, H, A, tb = cs.anh(id_)
    h, w = H.shape[:2]
    TGs, TGt, tam_nang = z['tg_s'], z['tg_t'], z['tam_nang']
    top_nang = (TGs >= 0) & tam_nang[np.maximum(TGs, 0)]
    doi = (TGs != TGt) & (TGs >= 0)
    tgs = np.unique(TGs[doi])
    # dien tich 3D vs UV (texel^2) cua cac tam giac doi
    def dt3(tg):
        P = s[T[tg]]; return 0.5*np.linalg.norm(np.cross(P[:,1]-P[:,0], P[:,2]-P[:,0]), axis=1)
    def dtuv(tg):
        Q = uv[T[tg]]*[w,h]; e1=Q[:,1]-Q[:,0]; e2=Q[:,2]-Q[:,0]; return 0.5*np.abs(e1[:,0]*e2[:,1]-e1[:,1]*e2[:,0])
    toan = np.unique(TGs[TGs >= 0]); khac = np.setdiff1d(toan, tgs)
    for ten, tg in (('tam giac top doi', tgs), ('tam giac top khac', khac)):
        d3 = dt3(tg)*1e6; du = dtuv(tg)
        print('%-18s n=%4d  S3D mm2 tb %.1f | S_uv texel2 tb %.0f | mat do texel/mm (sqrt) tv %.2f p10 %.2f p90 %.2f' % (ten, len(tg), d3.mean(), du.mean(), np.median(np.sqrt(du/np.maximum(d3,1e-9))), *np.percentile(np.sqrt(du/np.maximum(d3,1e-9)), [10, 90])))
    # mau texel trung binh cua cac tam giac (lay mau tai cac diem trong tam giac)
    rng = np.random.default_rng(1)
    def mau_tg(tg, k=40):
        r1, r2 = rng.random((2, len(tg), k)); sw = r1+r2 > 1; r1 = np.where(sw, 1-r1, r1); r2 = np.where(sw, 1-r2, r2)
        Q = uv[T[tg]]
        q = Q[:,0,None,:]*(1-r1-r2)[...,None] + Q[:,1,None,:]*r1[...,None] + Q[:,2,None,:]*r2[...,None]
        px = np.floor(q[...,0]*w).astype(int) % w; py = np.floor(q[...,1]*h).astype(int) % h
        c = lin(H[py, px, :3].astype(float)/255); al = H[py, px, 3]/255
        return c, al, py, px
    c, al, py, px = mau_tg(tgs)
    cl, all_, _, _ = mau_tg(khac)
    print('texel trong tam giac top doi: alpha>=.5 %.0f%%, lum tb %.3f (alpha>=.5: %.3f), do lech chuan trong moi tam giac %.4f' % (100*(al>=.5).mean(), lum(c).mean(), lum(c)[al>=.5].mean(), lum(c).std(1).mean()))
    print('texel trong tam giac top khac: alpha>=.5 %.0f%%, lum tb %.3f (alpha>=.5: %.3f), do lech chuan trong moi tam giac %.4f' % (100*(all_>=.5).mean(), lum(cl).mean(), lum(cl)[all_>=.5].mean(), lum(cl).std(1).mean()))
    tbl = lin(H[..., :3].astype(float)/255).reshape(-1,3).mean(0)
    print('tb anh (tuyen tinh) lum %.3f' % lum(tbl))
    # ve UV
    im = Image.fromarray(H[..., :3]).convert('RGB'); a_ = H[..., 3:4]/255.
    base = (np.asarray(im)*a_ + 40*(1-a_)).astype(np.uint8)
    im = Image.fromarray(base); d = ImageDraw.Draw(im)
    for tg in khac[::3]:
        d.polygon([tuple(p) for p in (uv[T[tg]]*[w, h])], outline=(90, 90, 255))
    for tg in tgs:
        d.polygon([tuple(p) for p in (uv[T[tg]]*[w, h])], outline=(255, 0, 0))
    im.resize((768, 768)).save(os.path.join(cs.RA, 'a5_%s.png' % id_))
    Image.fromarray(base).resize((768, 768)).save(os.path.join(cs.RA, 'a5_%s_anh.png' % id_))

if __name__ == '__main__':
    chay(sys.argv[1])
