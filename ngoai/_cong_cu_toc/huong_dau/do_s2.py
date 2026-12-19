"""Phu: tuong tu thuoc (ii) nhung tren KET QUA CUOI cua kho that (giai doan s2 = sau day_va_do + day_mat, ban xuat 19/12 11:00).
Ghi do_s2.tsv + do_s2.txt: dien tich mat toc duoi da B theo vung (tai / con lai), so voi pre."""
import os
import sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from chung import nap, da_truong, D, RA  # noqa: E402
import thuoc_hd as TH  # noqa: E402

c, A, (VB, TB), mA, mB = nap()
O = c['O']
dB = da_truong(VB, TB, O)
z = np.load(os.path.join(RA, 'bang_v0.npz'))
G = z['rb'].reshape(61, 120)


def rB(H):
    i = np.minimum(np.round(np.arccos(np.clip(H[:, 1], -1, 1)) / (np.pi / 60)).astype(int), 60)
    j = np.round(np.mod(np.arctan2(H[:, 2], H[:, 0]), 2 * np.pi) / (np.pi / 60)).astype(int) % 120
    return G[i, j]


f = open(os.path.join(RA, 'do_s2.tsv'), 'w')
f.write('id\tgd\tdt_dau\tdt_duoi\tdt_duoi_tai\tdt_duoi_sau_0.5mm\tdinh_duoi\n')
tong = {}
for sid in D.ds_tat_ca():
    T = D.tam(sid + '.t.u32')
    for gd in ('pre', 's2'):
        V = D.toc(sid, gd)
        if len(V) != len(D.toc(sid, 'g2')):
            print(sid, gd, 'so dinh khac g2 -> bo'); continue
        tg, bc, w = TH.mau_tam_giac(V, T)
        P = TH.noi(V, T, tg, bc)
        v = P - O
        r = np.linalg.norm(v, axis=1)
        dau = (np.degrees(np.arccos(np.clip(v[:, 1] / r, -1, 1))) < 125) & (r < 0.25)
        d = TH.kc_dau(dB, P, O, rB)
        tai = (np.abs(P[:, 0]) > 0.06) & (P[:, 1] > c['mat_y'] - 0.075) & (P[:, 1] < c['mat_y'] + 0.04) & (P[:, 2] > O[2] - 0.07) & (P[:, 2] < O[2] + 0.02)
        du = dau & (d < 0)
        dv = TH.kc_dau(dB, V, O, rB)
        x = [w[dau].sum() * 1e6, w[du].sum() * 1e6, w[du & tai].sum() * 1e6, w[dau & (d < -0.0005)].sum() * 1e6, int((dv < 0).sum())]
        f.write('%s\t%s\t%.1f\t%.1f\t%.1f\t%.1f\t%d\n' % (sid, gd, *x))
        tong[gd] = [a + b for a, b in zip(tong.get(gd, [0] * 5), x)]
    f.flush()
f.close()
dong = ['%s: dt dau %.0f mm2, duoi da %.0f (%.3f %%), o vung tai %.0f, sau hon 0,5 mm %.0f, dinh duoi da %d' % (gd, t[0], t[1], 100 * t[1] / t[0], t[2], t[3], t[4]) for gd, t in tong.items()]
open(os.path.join(RA, 'do_s2.txt'), 'w').write('\n'.join(dong) + '\n')
print('\n'.join(dong))
