"""Gop cat.tsv + mat.tsv thanh bang 67 kieu, xep R1 / R2 / ca hai / khong cat. Ghi tong_hop.txt + tong_hop.tsv."""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import ben, du_lieu as dl

od = os.path.join(dl.THU_MUC, '..', 'goc_tai')
NV = 40  # nguong 'thay': >= 40 diem anh (~40 mm2, hai ben) tai thuc te co toc dac sau da <= 8 mm
NG = 3  # nguong "co cat": >= 3 tam giac toc DAC cat da vanh tai (hai ben cong lai)


def doc(p):
    L = [l.rstrip('\n').split('\t') for l in open(os.path.join(od, p), encoding='utf-8')]
    return L[0], L[1:]


h, rows = doc('cat.tsv')
cat = {}
for r in rows:
    d = dict(zip(h, r))
    cat[(d['id'], d['gd'], d['ben'])] = {k: float(v) for k, v in d.items() if k not in ('id', 'gd', 'ben')}
h2, rows2 = doc('mat.tsv')
mat = {}
for r in rows2:
    d = dict(zip(h2, r))
    mat[(d['id'], d['gd'], d['ben'])] = {k: int(d[k]) for k in h2[3:]}
ids = dl.ds_tat_ca()
GD = ['g', 'g2', 'pre', 's2', 's3', 's1']
S = lambda i, g, k: cat[(i, g, '+x')][k] + cat[(i, g, '-x')][k]
M = lambda i, g, k: (mat[(i, g, '+x')][k] + mat[(i, g, '-x')][k])
pc = lambda i, g, k: 100.0 * M(i, g, k) / max(M(i, g, 'n_tai'), 1)
tab = []
for i in ids:
    c = {g: S(i, g, 'cat_dac') for g in GD}
    ct = {g: S(i, g, 'cat') for g in GD}
    bc = [('g->g2 (dy + A->B)', c['g2'] - c['g']), ('g2->pre (xuyen tam)', c['pre'] - c['g2']), ('pre->s2 (day dinh)', c['s2'] - c['pre']), ('s2->s3 (muc nen)', c['s3'] - c['s2'])]
    buoc = max(bc, key=lambda x: x[1])
    buoc_ten = buoc[0] if buoc[1] > 0 else '-'
    a, b = c['g'] >= NG, c['s3'] >= NG
    if not a and not b: lop = 'khong_cat'
    elif a and not b: lop = 'R1'
    elif a and b: lop = 'ca_hai' if c['s3'] >= 2 * c['g'] else 'R1'
    else: lop = 'R2'
    pxA, pxB = M(i, 'g', 'tho_nong'), M(i, 's3', 'tho_nong')
    va, vb = pxA >= NV, pxB >= NV
    lopv = 'khong' if not (va or vb) else ('R1' if va and not vb else ('R2' if vb and not va else ('ca_hai' if pxB >= 2 * pxA else 'R1')))
    tab.append(dict(id=i, pxA=pxA, pxB=pxB, lopv=lopv, cA=c['g'], cB=c['s3'], c=c, ct=ct, buoc=buoc_ten, inc=buoc[1], lop=lop,
                    thoA=pc(i, 'g', 'tho_nong'), thoB=pc(i, 's3', 'tho_nong'), thosB=pc(i, 's3', 'tho_sau'), sauA=pc(i, 'g', 'tho_sau'),
                    cheA=pc(i, 'g', 'che'), cheB=pc(i, 's3', 'che'), tranA=pc(i, 'g', 'tran'), tranB=pc(i, 's3', 'tran'),
                    chimB2=S(i, 'g2', 'chim_n'), chimA=S(i, 'g', 'chim_n'), chimMaxA=max(cat[(i, 'g', b_)]['chim_max_mm'] for b_ in ('+x', '-x')),
                    chimMaxG2=max(cat[(i, 'g2', b_)]['chim_max_mm'] for b_ in ('+x', '-x'))))
out = []
P = lambda *a: out.append(' '.join(str(x) for x in a))
P('Bang 67 kieu: cat = tong tam giac toc DAC cat da vanh tai, hai ben; tho%% = %% dien tich tai co toc dac sau da <= 8 mm (mat nhin); che%% = tai bi toc che')
P('%-34s %5s %5s %-22s %5s %5s %5s %5s %5s %5s  %s' % ('id', 'catA', 'catB', 'buoc sinh nhieu nhat', 'thoA', 'thoB', 'cheA', 'cheB', 'tranA', 'tranB', 'lop'))
for t in tab:
    P('%-34s %5d %5d %-22s %5.1f %5.1f %5.1f %5.1f %5.1f %5.1f  %s / %s' % (t['id'], t['cA'], t['cB'], t['buoc'], t['thoA'], t['thoB'], t['cheA'], t['cheB'], t['tranA'], t['tranB'], t['lop'], t['lopv']))
open(os.path.join(od, 'tong_hop_bang.txt'), 'w', encoding='utf-8').write('\n'.join(out))
out.clear()
from collections import Counter
cn = Counter(t['lop'] for t in tab)
P('TONG THEO LOP (nguong co cat = %d tam giac dac, hai ben cong lai): %s' % (NG, dict(cn)))
P('Tong tam giac toc dac cat tai (67 kieu, hai ben) theo giai doan:')
for g in GD:
    P('  %-4s tong dac %6d  tong (ca trong suot) %6d  so kieu co cat>=%d: %2d  dinh chim tong %d  chim max %.2f mm' % (g, sum(t['c'][g] for t in tab), sum(t['ct'][g] for t in tab), NG, sum(t['c'][g] >= NG for t in tab),
          sum(S(t['id'], g, 'chim_n') for t in tab), max(max(cat[(t['id'], g, b_)]['chim_max_mm'] for b_ in ('+x', '-x')) for t in tab)))
bs = Counter(t['buoc'] for t in tab if t['lop'] != 'khong_cat')
P('Buoc sinh them nhieu cat nhat (chi cac kieu co cat): %s' % dict(bs))
tongA = sum(t['cA'] for t in tab); tongB = sum(t['cB'] for t in tab)
P('TONG THEO LOP "THAY DUOC" (tai thuc te co toc dac sau da <= 8 mm >= %d diem anh hai ben): %s' % (NV, dict(Counter(t['lopv'] for t in tab))))
P('Tong cat dac: tren A = %d, tren B s3 = %d (x%.1f)' % (tongA, tongB, tongB / max(tongA, 1)))
for lop in ('R1', 'R2', 'ca_hai', 'khong_cat'):
    sub = [t for t in tab if t['lop'] == lop]
    if sub:
        P('  %-9s %2d kieu; cat A tb %.1f, cat B tb %.1f; tho%% A tb %.1f, tho%% B tb %.1f' % (lop, len(sub), np.mean([t['cA'] for t in sub]), np.mean([t['cB'] for t in sub]), np.mean([t['thoA'] for t in sub]), np.mean([t['thoB'] for t in sub])))
P('Tai thuc te de tran (khong tam giac toc nao tren tia), tb %% dien tich tai: A %.1f, B %.1f ; bi che: A %.1f, B %.1f ; tho nong: A %.2f, B %.2f ; tho sau: A %.2f, B %.2f' % tuple(np.mean([t[k] for t in tab]) for k in ('tranA', 'tranB', 'cheA', 'cheB', 'thoA', 'thoB', 'sauA', 'thosB')))
# tuong quan hang cat vs tho_nong (kiem cheo 2 phep do doc lap)
def hang(x): return np.argsort(np.argsort(x))
for nm, ca, th in (('A', [t['cA'] for t in tab], [t['thoA'] for t in tab]), ('B s3', [t['cB'] for t in tab], [t['thoB'] for t in tab])):
    P('Tuong quan hang (Spearman) giua so cat va %%tho_nong, %s: %.2f' % (nm, np.corrcoef(hang(ca), hang(th))[0, 1]))
P('Cat >=3 nhung khong thay (tho_nong < 0.5%% tai): A %d, B %d kieu' % (sum(t['cA'] >= NG and t['thoA'] < .5 for t in tab), sum(t['cB'] >= NG and t['thoB'] < .5 for t in tab)))
P('10 KIEU NANG NHAT (theo cat dac tren B s3):')
P('%-34s %5s %5s %5s %5s %-22s %-9s %6s' % ('id', 'catA', 'catB', 'thoA%', 'thoB%', 'buoc', 'lop', 'cheB%'))
for t in sorted(tab, key=lambda t: -t['cB'])[:10]:
    P('%-34s %5d %5d %5.1f %5.1f %-22s %-9s %6.1f' % (t['id'], t['cA'], t['cB'], t['thoA'], t['thoB'], t['buoc'], t['lop'], t['cheB']))
P('10 KIEU NANG NHAT THEO "THAY DUOC" (tho_nong % tai tren B s3):')
for t in sorted(tab, key=lambda t: -t['thoB'])[:10]:
    P('%-34s catA %3d catB %3d thoA%% %5.1f thoB%% %5.1f cheB%% %5.1f tranB%% %5.1f buoc %-22s lop %s / thay %s' % (t['id'], t['cA'], t['cB'], t['thoA'], t['thoB'], t['cheB'], t['tranB'], t['buoc'], t['lop'], t['lopv']))
for lv in ('R1', 'R2', 'ca_hai'):
    P('Thay duoc, lop %s: %s' % (lv, ', '.join(t['id'].replace('mh_', '') for t in tab if t['lopv'] == lv)))
P('7 KIEU CO ANH DA BIET:')
BIET = {'mh_culturalibre_hair_14': 'xuyen ro', 'mh_culturalibre_hair_05': 'xuyen ro', 'mh_elvs_short_side_do': 'vua', 'mh_afro01': 'sach (tai ngoai toc)',
        'mh_o4saken_curly01': 'toc che kin', 'mh_punkduck_alpha7_curly2': 'toc che kin', 'mh_o4saken_chinesebob01': 'toc che kin'}
for k, v in BIET.items():
    t = next(t for t in tab if t['id'] == k)
    P('  %-30s anh: %-20s | cat A %3d B %3d, ben(+x,-x) B cat %d/%d, tho%% B %.1f, che%% B %.1f, tran%% B %.1f, lop %s' % (k, v, t['cA'], t['cB'], cat[(k, 's3', '+x')]['cat_dac'], cat[(k, 's3', '-x')]['cat_dac'], t['thoB'], t['cheB'], t['tranB'], t['lop']))
open(os.path.join(od, 'tong_hop.txt'), 'w', encoding='utf-8').write('\n'.join(out))
print('\n'.join(out))
