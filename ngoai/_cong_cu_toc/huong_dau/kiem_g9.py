"""Viec 2: dung lai G-9 (V0) bang numpy, so voi giai doan pre cua Rust. Ghi bang V0 ra bang_v0.npz."""
import os, sys, time
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from chung import nap, Bang, da_truong, D, RA

t0 = time.time()
c, (VA, TA), (VB, TB), mA, mB = nap()
dA, dB = da_truong(VA, TA, c['O']), da_truong(VB, TB, c['O'])
bg = Bang(dA, dB, c['O'])
print('dung bang %.1f s, hop le %d (Rust %s)' % (time.time() - t0, bg.hop_le, D.meta('chung.meta.txt')['hop_le']))
np.savez(os.path.join(RA, 'bang_v0.npz'), luoi=bg.luoi, ra=bg.ra_tho, rb=bg.rb_tho)
ds = D.ds_tat_ca()
dong = []
for i in ds:
    g2, pre = D.toc(i, 'g2'), D.toc(i, 'pre')
    p = bg.ap(g2)
    e = np.linalg.norm(p - pre, axis=1) * 1000
    xt = D.xt(i)
    u, _ = bg.doi(g2)
    eu = np.abs(u - xt[:, 0]) * 1000
    dong.append((i, len(g2), e.max(), np.median(e), eu.max()))
open(os.path.join(RA, 'kiem_g9.tsv'), 'w').write('id\tn\tlech_max_mm\tlech_tv_mm\tu_max_mm\n' + ''.join('%s\t%d\t%.5f\t%.6f\t%.5f\n' % d for d in dong))
E = np.array([d[2] for d in dong])
print('so kieu', len(E), 'lech max cac kieu: tv %.4f p90 %.4f max %.4f mm; kieu < 0.05: %d' % (np.median(E), np.percentile(E, 90), E.max(), (E < 0.05).sum()))
