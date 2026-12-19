"""Viec 3: so V0..V4 (+ chan doan V0s4) tren 67 kieu, cung thuoc. Ghi ngay tung kieu ra so_sanh_kieu.tsv (chong ngat).
Goi: python -I so_sanh.py <goc_x_V1_do> <V4: goc_x_do,ty_mm,tz_mm>"""
import json
import os
import sys
import time
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from chung import nap, da_truong, Bang, khung_cuc, D, RA  # noqa: E402
from khop import quay, mau_mat  # noqa: E402
import thuoc_hd as TH  # noqa: E402

gx1 = float(sys.argv[1])
gx4, ty4, tz4 = [float(x) for x in sys.argv[2].split(',')]
c, (VA, TA), (VB, TB), mA, mB = nap()
O = c['O']
dB, dA0 = da_truong(VB, TB, O), da_truong(VA, TA, O)
R1 = quay(np.radians([gx1, 0, 0]))
R4, t4 = quay(np.radians([gx4, 0, 0])), np.array([0, ty4, tz4]) / 1000
F3 = khung_cuc([1, 0, 0], [0, 0, 1])
BIEN = {  # ten: (R, t, noi suy, F, ts)
    'V0': (np.eye(3), np.zeros(3), 'lin', None, None),
    'V0s4': (np.eye(3), np.zeros(3), 'lin', None, {'sig': 4.0}),
    'V1': (R1, np.zeros(3), 'lin', None, None),
    'V1b': (R4, np.zeros(3), 'lin', None, None),   # chan doan: goc nghieng theo khop hinh (khong dung moc mat)
    'V2': (R1, np.zeros(3), 'spl', None, None),
    'V3': (R1, np.zeros(3), 'spl', F3, None),
    'V4': (R4, t4, 'spl', F3, None),
}


def doi_cung(P, R, t):
    return O + (P - O) @ R.T + t


t0 = time.time()
bang = {}
for k, (R, t, noi, F, ts) in BIEN.items():
    VAk = doi_cung(VA, R, t)
    bang[k] = Bang(da_truong(VAk, TA, O), dB, O, F=F, noi=noi, ts=ts)
    print(k, 'bang %.1f s hop le %d' % (time.time() - t0, bang[k].hop_le), flush=True)
b0 = bang['V0']
G_ra, G_rb = b0.ra_tho.reshape(61, 120), b0.rb_tho.reshape(61, 120)


def r_ngoai(G):
    def f(H):
        fi = np.clip(np.arccos(np.clip(H[:, 1], -1, 1)) / b0.b, 0, 60)
        i = np.minimum(np.round(fi).astype(int), 60)
        j = np.round(np.mod(np.arctan2(H[:, 2], H[:, 0]), 2 * np.pi) / b0.b).astype(int) % 120
        return G[i, j]
    return f


rB, rA = r_ngoai(G_rb), r_ngoai(G_ra)
# (i) lech da dau + do gay dao ham
SA = mau_mat(VA, TA, 40000, seed=3)
lab0 = TH.vung_dau(SA, O)
SA, lab0 = SA[lab0 < 6], lab0[lab0 < 6]
da_kq, tom = {}, {}
for k, (R, t, *_r) in BIEN.items():
    P = bang[k].ap(doi_cung(SA, R, t))
    d = TH.kc_dau(dB, P, O, rB) * 1000
    da_kq[k] = d
    a = np.abs(d)
    tom[k] = {'da_tv': float(np.median(a)), 'da_p90': float(np.percentile(a, 90)), 'da_max': float(a.max()),
              'da_vung': {TH.TEN_VUNG[v]: [float(np.median(a[lab0 == v])), float(np.percentile(a[lab0 == v], 90)), float(a[lab0 == v].max())] for v in range(6)},
              'gay_dh': TH.gay_dao_ham(bang[k])}
    print(k, 'da tv %.2f p90 %.2f max %.2f' % (tom[k]['da_tv'], tom[k]['da_p90'], tom[k]['da_max']), flush=True)
np.savez(os.path.join(RA, 'da_lech.npz'), SA=SA, lab=lab0, **da_kq)
json.dump(tom, open(os.path.join(RA, 'so_sanh_da.json'), 'w'), indent=1)
# (ii)-(v) tung kieu
COT = ['id', 'bien', 'n_dinh_dau', 'dinh_duoi_B', 'dt_dau_mm2', 'dt_duoi_B', 'dt_san', 'dt_dat', 'dt_dat_tai', 'dt_dat_phang', 'dt_dat_con',
       'sau_tv', 'sau_p90', 'sau_max', 'dat_sau_p90', 'dt_duoi_A_goc', 'dinh_duoi_A_goc', 'lip', 'lat']
f = open(os.path.join(RA, 'so_sanh_kieu.tsv'), 'w')
f.write('\t'.join(COT) + '\n')
sau = {k: [] for k in BIEN}
for sid in D.ds_tat_ca():
    g2, T = D.toc(sid, 'g2'), D.tam(sid + '.t.u32')
    tg, bc, w = TH.mau_tam_giac(g2, T)
    Ps0 = TH.noi(g2, T, tg, bc)
    v = Ps0 - O
    dau = (np.degrees(np.arccos(np.clip(v[:, 1] / np.linalg.norm(v, axis=1), -1, 1))) < 125) & (np.linalg.norm(v, axis=1) < 0.25)
    dA = TH.kc_dau(dA0, Ps0, O, rA)
    duoiA = dau & (dA < 0)
    vv = g2 - O
    dauv = (np.degrees(np.arccos(np.clip(vv[:, 1] / np.linalg.norm(vv, axis=1), -1, 1))) < 125)
    dAv = TH.kc_dau(dA0, g2, O, rA)
    E = TH.canh(T)
    for k, (R, t, *_r) in BIEN.items():
        Pt = doi_cung(g2, R, t)
        P1 = bang[k].ap(Pt)
        dv = TH.kc_dau(dB, P1, O, rB)
        Ps = TH.noi(P1, T, tg, bc)
        ds = TH.kc_dau(dB, Ps, O, rB)
        duoi = dau & (ds < 0)
        tai = (np.abs(Ps[:, 0]) > 0.06) & (Ps[:, 1] > c['mat_y'] - 0.075) & (Ps[:, 1] < c['mat_y'] + 0.04) & (Ps[:, 2] > O[2] - 0.07) & (Ps[:, 2] < O[2] + 0.02)
        phang = (dv[T[tg]] >= 0).all(1)
        dat = duoi & ~duoiA
        dd = -ds[duoi] * 1000
        sau[k].append(-ds[dat] * 1000)
        r = [sid, k, int(dauv.sum()), int((dauv & (dv < 0)).sum()), w[dau].sum() * 1e6, w[duoi].sum() * 1e6, w[duoi & duoiA].sum() * 1e6,
             w[dat].sum() * 1e6, w[dat & tai].sum() * 1e6, w[dat & ~tai & phang].sum() * 1e6, w[dat & ~tai & ~phang].sum() * 1e6,
             np.median(dd) if len(dd) else 0, np.percentile(dd, 90) if len(dd) else 0, dd.max() if len(dd) else 0,
             np.percentile(-ds[dat] * 1000, 90) if dat.any() else 0, w[duoiA].sum() * 1e6, int((dauv & (dAv < 0)).sum()),
             TH.lip(g2, P1, E), TH.lat(g2, P1, T)]
        f.write('\t'.join(x if isinstance(x, str) else ('%d' % x if isinstance(x, int) else '%.4f' % x) for x in r) + '\n')
    f.flush()
    print(sid, '%.0f s' % (time.time() - t0), flush=True)
f.close()
np.savez(os.path.join(RA, 'sau_dat.npz'), **{k: np.concatenate(v) for k, v in sau.items()})
print('XONG')
