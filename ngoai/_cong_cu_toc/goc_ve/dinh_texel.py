"""Texel cua giao truoc nhat moi tia (truc giao tu sau) tu lt_<id>_<gd>.npz: phan bo alpha goc va mau o vung dinh
(hang tren cung co toc, day dinh_mm) so voi than toc. Goi: python -I dinh_texel.py <npz> <glb> [dinh_mm=30]"""
import sys, os
import numpy as np
D = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, D)
import glb_io, tu_tep as tt
z = np.load(sys.argv[1]); js, b = glb_io.doc(sys.argv[2])
A = tt.anh_tu_tep(glb_io.doc_anh(js, b)[0])[0]
dmm = float(sys.argv[3]) if len(sys.argv) > 3 else 30.0
ni, nj = int(z['ni']), int(z['nj']); r, t, q = z['r'].astype(np.int64), z['t'], z['q']
h, w = A.shape[:2]
px = np.floor(q[:, 0] * w).astype(int) % w; py = np.floor(q[:, 1] * h).astype(int) % h
a = A[py, px, 3]
ok = a >= 128  # giao co mat (alpha >= 0,5)
thu = np.lexsort((t, r)); r2, ok2 = r[thu], ok[thu]
dau = np.full(ni * nj, -1); idx = np.arange(len(r2))[ok2]
first = np.full(ni * nj, len(r2)); np.minimum.at(first, r2[ok2], idx)
co = first < len(r2); g = thu[first[co]]
ri = np.nonzero(co)[0]; I = ri // nj
top = np.array([I[(ri % nj) == j].min() if np.any((ri % nj) == j) else 10**9 for j in range(nj)])
dinh = I < top[ri % nj] + dmm / 0.6
for ten, m in (('dinh', dinh), ('than', ~dinh)):
    gg = g[m]; aa = A[py[gg], px[gg], 3]; rgb = A[py[gg], px[gg], :3].astype(float)
    print('%s so_tia=%d a255=%.1f%% a223=%.1f%% a166=%.1f%% khac=%.1f%% RGB_tb=%s G/R=%.3f B/R=%.3f den(<10)=%.2f%% v_tb=%.3f' % (
        ten, m.sum(), 100 * np.mean(aa == 255), 100 * np.mean(aa == 223), 100 * np.mean(aa == 166),
        100 * np.mean((aa != 255) & (aa != 223) & (aa != 166)), np.round(rgb.mean(0), 1),
        rgb[:, 1].mean() / rgb[:, 0].mean(), rgb[:, 2].mean() / rgb[:, 0].mean(), 100 * np.mean(rgb.max(1) < 10), q[gg, 1].mean()))
