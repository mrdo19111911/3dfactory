"""Quet lop anh toc danh muc (chi thong ke anh). Dung: python -I lop_vien.py <danh_muc.toml> > lop.tsv
Moi kieu mh_*: anh len GPU = anh_tu_tep(anh GLB) (1812g) va lam_sac cua no (1812h).
Dai D = texel co alpha goc trong [0,35; 0,5) = byte [90, 128): duoi 0,5 nen 1812g CAT bo (o muc mip 0), G-6 dua len
>= 0,5 nen 1812h VE ra. So voi vung dac (alpha >= 0,9): do sang tuyen tinh (Y) va lech sac (khoang cach rg chuan hoa)."""
import os, re, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import glb_io, tu_tep as tt

SP4 = 'D:/single-person-v4/'
W = np.array([0.2126, 0.7152, 0.0722])


def mot(p):
    js, b = glb_io.doc(p)
    A = glb_io.doc_anh(js, b)[0]
    G = tt.anh_tu_tep(A)[0]
    a = A[..., 3]
    D = (a >= 90) & (a < 128)
    dac = a >= 230
    co = a > 0
    lin = tt.TU_SRGB[G[..., :3]].astype(np.float64)
    Y = lin @ W
    s = lin.sum(-1, keepdims=True) + 1e-6
    rg = (lin / s)[..., :2]
    Yd, Yb = np.median(Y[dac]) if dac.any() else np.nan, np.median(Y[D]) if D.any() else np.nan
    cd = rg[dac].mean(0) if dac.any() else np.array([np.nan, np.nan])
    lech_sac = np.linalg.norm(rg[D] - cd, axis=1) if D.any() else np.array([np.nan])
    toi = (Y[D] < 0.5 * Yd).mean() * 100 if D.any() else 0.0
    # anh tho (truoc anh_tu_tep) de biet tac gia de mau gi o dai do
    linr = tt.TU_SRGB[A[..., :3]].astype(np.float64)
    Yr = linr @ W
    Ybr = np.median(Yr[D]) if D.any() else np.nan
    Ydr = np.median(Yr[dac]) if dac.any() else np.nan
    return dict(w=A.shape[1], co=co.mean() * 100, D=D.mean() * 100, D_tren_co=D.sum() / max(co.sum(), 1) * 100,
                dac=dac.mean() * 100, Yb_Yd=Yb / Yd, toi=toi, lech_sac=np.nanmedian(lech_sac),
                lech_p90=np.nanpercentile(lech_sac, 90), Ytho_b_d=Ybr / Ydr)


if __name__ == '__main__':
    s = open(sys.argv[1], encoding='utf-8').read()
    ds = re.findall(r'id = "(mh_[a-z0-9_]+)"\s*\nten = "[^"]*"\s*\ntep = "([^"]+)"', s)
    k = ['w', 'co', 'D', 'D_tren_co', 'dac', 'Yb_Yd', 'Ytho_b_d', 'toi', 'lech_sac', 'lech_p90']
    print('id\t' + '\t'.join(k))
    for i, t in ds:
        r = mot(SP4 + t)
        print(i + '\t' + '\t'.join('%.4g' % r[x] for x in k), flush=True)
