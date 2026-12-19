"""Luot 3: bang vung x loai SAU khi nang (chan_doan_sau.tsv), mảnh xuyen de nguyen, vung non duoi so, kieu truot. Ghi sau_nang_tong.txt. Goi: python -I sau_nang.py"""
import os, collections
import numpy as np
D = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '..', '_log', 'dot_1812i', 'day_mat'))
VUNG = ['dinh_sau', 'tai', 'tran_mat', 'gay_co', 'vai']
out = []


def P(s=''):
    out.append(s)
    print(s)


def doc(n):
    L = [l.rstrip('\n').split('\t') for l in open(os.path.join(D, n), encoding='utf8')]
    R = []
    for r in L[1:]:
        d = dict(zip(L[0], r))
        for k in L[0]:
            if k not in ('id', 'vung'):
                d[k] = float(d[k])
        d['hq'] = 1 - d['thieu_sau_thu_mm'] / d['thieu_mm']
        d['loai'] = 'xuyen' if d['thieu_mm'] > d['L_mm'] ** 2 / 0.3 or d['hq'] < 0.3 else ('vong' if d['hq'] >= 0.7 else 'giua')
        R.append(d)
    return R


T, S = doc('chan_doan.tsv'), doc('chan_doan_sau.tsv')
P('Truoc: %d tam giac thieu (%d kieu); sau: %d (%d kieu)' % (len(T), len({r['id'] for r in T}), len(S), len({r['id'] for r in S})))
P('\nvung x loai TRUOC (n) -> SAU (n), thieu>0.1mm SAU:')
for v in VUNG:
    s = '%-9s' % v
    for l in ('vong', 'giua', 'xuyen'):
        a = sum(1 for r in T if r['vung'] == v and r['loai'] == l)
        b = sum(1 for r in S if r['vung'] == v and r['loai'] == l)
        c = sum(1 for r in S if r['vung'] == v and r['loai'] == l and r['thieu_mm'] > 0.1)
        s += '  %s %5d -> %5d (>0.1mm: %5d)' % (l, a, b, c)
    P(s)
P('\nSAU nang, vong con thieu > 0.1 mm: %d tam giac, %d kieu; theo vung %s' % (sum(1 for r in S if r['loai'] == 'vong' and r['thieu_mm'] > 0.1), len({r['id'] for r in S if r['loai'] == 'vong' and r['thieu_mm'] > 0.1}), dict(collections.Counter(r['vung'] for r in S if r['loai'] == 'vong' and r['thieu_mm'] > 0.1))))
P('SAU nang, vong thieu > 0.1 mm: thieu tv %.2f max %.2f mm' % (np.median([r['thieu_mm'] for r in S if r['loai'] == 'vong' and r['thieu_mm'] > 0.1] or [0]), max([r['thieu_mm'] for r in S if r['loai'] == 'vong'] or [0])))
P('\nManh xuyen/giua de nguyen SAU (thieu>0.1mm) theo vung: %s' % dict(collections.Counter(r['vung'] for r in S if r['loai'] != 'vong' and r['thieu_mm'] > 0.1)))
non = [r for r in T if r['vi_do'] >= 148.2]
P('\nVung non duoi so (vi_do >= 148.2, -h.y >= 0.85), TRUOC nang: %d tam giac thieu, %d kieu; loai %s; thieu max %.2f mm; vung %s' % (len(non), len({r['id'] for r in non}), dict(collections.Counter(r['loai'] for r in non)), max([r['thieu_mm'] for r in non] or [0]), dict(collections.Counter(r['vung'] for r in non))))
nons = [r for r in S if r['vi_do'] >= 148.2]
P('  SAU nang: %d con thieu; loai %s' % (len(nons), dict(collections.Counter(r['loai'] for r in nons))))
B = [l.rstrip('\n').split('\t') for l in open(os.path.join(D, 'bang2.tsv'), encoding='utf8')]
H = B[0]
ix = {k: i for i, k in enumerate(H)}
nn = [(r[0], int(r[ix['non_dinh_nang']]), float(r[ix['non_nang_max_mm']])) for r in B[1:] if int(r[ix['non_dinh_nang']]) > 0]
P('  dinh duoc nang trong non: %d kieu co; tong %d dinh; nang lon nhat %.2f mm (%s)' % (len(nn), sum(x[1] for x in nn), max([x[2] for x in nn] or [0]), max(nn, key=lambda x: x[2])[0] if nn else '-'))
open(os.path.join(D, 'sau_nang_tong.txt'), 'w', encoding='utf8').write('\n'.join(out) + '\n')
