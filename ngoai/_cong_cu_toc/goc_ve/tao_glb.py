"""Tao GLB thu cho thi nghiem 2x2 (P)x(A). Dung: python -I tao_glb.py <thu muc ra> id1 id2 ...
  <id>_sac.glb : cho exe 1812g -> anh len GPU = anh 1812h ve voi GLB goc (alpha G-6, RGB nhu 1812h).
  <id>_mem.glb : cho exe 1812h -> anh len GPU = anh 1812g ve voi GLB goc (alpha goc, RGB nhu 1812g).
In bang sai so mo phong (chay lai dung chuoi buoc cua app tren GLB thu va so voi dich)."""
import os, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import glb_io, tu_tep as tt

GOC = 'D:/single-person-v4/xuong/ngoai/makehuman_toc/glb_khop_v2/'


def sai(x, dich):
    a = dich[..., 3] > 0
    da = np.abs(x[..., 3].astype(int) - dich[..., 3])
    dr = np.abs(x[..., :3].astype(int) - dich[..., :3]).max(-1)
    return da.max(), da.mean(), dr[a].max(), dr[a].mean(), (dr[a] > 2).mean() * 100, (dr[~a] > 2).mean() * 100, dr[~a].mean()


def mot(id_, ra):
    js, b = glb_io.doc(GOC + id_ + '.glb')
    A, mode, _ = glb_io.doc_anh(js, b)
    Tg, tb, mg, tang = tt.anh_tu_tep(A)
    Th = tt.lam_sac(Tg)
    # bien the sac cho 1812g
    Xs = tt.nguoc_rgb(Th, tt.BANG[A[..., 3]])
    Ys = tt.anh_tu_tep(Xs)[0]
    # bien the mem cho 1812h
    Xm = tt.nguoc_rgb(Tg, tt.nguoc_alpha_g6(A[..., 3]))
    Ym = tt.lam_sac(tt.anh_tu_tep(Xm)[0])
    dong = []
    for ten, X, Y, D in (('sac', Xs, Ys, Th), ('mem', Xm, Ym, Tg)):
        p = os.path.join(ra, '%s_%s.glb' % (id_, ten))
        glb_io.ghi(p, js, b, X)
        js2, b2 = glb_io.doc(p)
        n = glb_io.kiem_giu_luoi(js, b, js2, b2)
        X2 = glb_io.doc_anh(js2, b2)[0]
        assert (X2 == X).all()
        s = sai(Y, D)
        dong.append('%s\t%s\t%dx%d\t%s\tbv_giu=%d\tdA_max=%d\tdA_tb=%.3f\tdRGB_max(a>0)=%d\tdRGB_tb=%.3f\t%%>2(a>0)=%.3f\t%%>2(a=0)=%.2f\tdRGB_tb(a=0)=%.2f'
                    % (id_, ten, A.shape[1], A.shape[0], mode, n, *s))
    dong.append('%s\tthong_so\ttang=%.3f\ttb=%s\tmau_goc=%s' % (id_, tang, np.round(tb, 4).tolist(), np.round(mg, 4).tolist()))
    return dong


if __name__ == '__main__':
    ra = sys.argv[1]
    os.makedirs(ra, exist_ok=True)
    for i in sys.argv[2:]:
        for d in mot(i, ra):
            print(d, flush=True)
