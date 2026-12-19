"""Tong hop chan doan G-10 tu _log/dot_1812i/day_mat/chan_doan*.tsv -> chan_doan_tong.txt + ban_do_<id>.png. Goi: python -I chan_doan_tong.py"""
import os, sys, collections
import numpy as np
from PIL import Image, ImageDraw
D = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '..', '_log', 'dot_1812i', 'day_mat'))
VUNG = ['dinh_sau', 'tai', 'tran_mat', 'gay_co', 'vai']
LOAI = ['vong', 'giua', 'xuyen']
out = []


def P(s=''):
    out.append(s)
    print(s.encode('ascii', 'replace').decode())


def doc(ten):
    L = [l.rstrip('\n').split('\t') for l in open(os.path.join(D, ten), encoding='utf8')]
    h = L[0]
    R = []
    for r in L[1:]:
        d = dict(zip(h, r))
        for k in h:
            if k not in ('id', 'vung'):
                d[k] = float(d[k])
        d['hq'] = 1 - d['thieu_sau_thu_mm'] / d['thieu_mm']
        d['loai'] = 'vong' if d['hq'] >= 0.7 else ('xuyen' if d['hq'] < 0.3 else 'giua')
        d['R'] = d['L_mm'] ** 2 / (6 * d['thieu_mm'])
        R.append(d)
    return R


def tk(v):
    v = np.array(v)
    return 'tv %.2f p90 %.2f max %.2f' % (np.median(v), np.percentile(v, 90), v.max()) if len(v) else '-'


T = doc('chan_doan.tsv')
S = doc('chan_doan_sau.tsv')
P('Tong so tam giac thieu khe (truoc day_mat): %d, %d kieu' % (len(T), len({r['id'] for r in T})))
P('\n== a. theo vung')
for v in VUNG:
    r = [x for x in T if x['vung'] == v]
    P('%-9s n=%5d kieu=%2d | thieu_mm %s | L_mm %s | hq %s | R_mm %s' % (v, len(r), len({x['id'] for x in r}), tk([x['thieu_mm'] for x in r]), tk([x['L_mm'] for x in r]), tk([x['hq'] for x in r]), tk([x['R'] for x in r])))
P('\n== b. vung x loai (vong hq>=0.7, xuyen hq<0.3, giua con lai): so tam giac / so kieu')
P('%-9s' % '' + ''.join('%16s' % l for l in LOAI))
for v in VUNG:
    s = '%-9s' % v
    for l in LOAI:
        r = [x for x in T if x['vung'] == v and x['loai'] == l]
        s += '%10d /%3d  ' % (len(r), len({x['id'] for x in r}))
    P(s)
P('\n== c. loai vong o dinh_sau')
r = [x for x in T if x['vung'] == 'dinh_sau' and x['loai'] == 'vong']
th = np.array([x['thieu_mm'] for x in r])
P('n=%d' % len(r))
for a, b in [(0, 1), (1, 2), (2, 4), (4, 8), (8, 12), (12, 16), (16, 1e9)]:
    P('  thieu %s-%s mm: %d' % (a, 'inf' if b > 1e8 else b, int(((th >= a) & (th < b)).sum())))
for c in (8, 10, 12, 14, 16, 20):
    if len(th) and (th <= c).mean() >= 0.99:
        P('tran nho nhat phu >= 99%%: %d mm' % c)
        break
else:
    P('khong tran nao trong {8..20} phu >= 99%')
for c in (8, 10, 12, 14, 16, 20):
    P('  phu boi %d mm: %.2f%%' % (c, 100 * (th <= c).mean() if len(th) else 0))
Rv = np.array([x['R'] for x in r])
if len(Rv):
    P('R_mm nho nhat %.1f p1 %.1f p5 %.1f (BK_CONG hien tai 50 mm)' % (Rv.min(), np.percentile(Rv, 1), np.percentile(Rv, 5)))
P('\n== d. kieu thieu_con>0.1mm (day_mat that, 3 luot): tam giac con thieu SAU day_mat')
kieu = {l.split('\t')[0]: l.rstrip('\n').split('\t') for l in open(os.path.join(D, 'chan_doan_kieu.tsv'), encoding='utf8')}
xau = [i for i, v in kieu.items() if i != 'id' and float(v[7]) > 0.1]
P('%d kieu: %s' % (len(xau), ' '.join(i[3:] for i in xau)))
rs = [x for x in S if x['id'] in xau]
P('con thieu (>1e-5): %d tam giac; trong do thieu>0.1mm: %d' % (len(rs), sum(x['thieu_mm'] > 0.1 for x in rs)))
P('%-9s' % '' + ''.join('%14s' % l for l in LOAI))
for v in VUNG:
    s = '%-9s' % v
    for l in LOAI:
        s += '%14d' % sum(1 for x in rs if x['vung'] == v and x['loai'] == l and x['thieu_mm'] > 0.1)
    P(s + '   (thieu>0.1mm)')
P('moi kieu (n con thieu>0.1mm theo vung): ')
for i in xau:
    c = collections.Counter(x['vung'] for x in rs if x['id'] == i and x['thieu_mm'] > 0.1)
    P('  %-34s thieu_con %.2f  %s' % (i, float(kieu[i][7]), dict(c)))
P('\n== e. w_g9 = 0 (va con_tac_dung = true) / w_g9 < 0.01')
for nguong, ten in ((1e-9, 'w_g9 == 0'), (0.01, 'w_g9 < 0.01')):
    r = [x for x in T if x['w_g9'] < nguong]
    c = collections.Counter(x['vung'] for x in r)
    P('%s: %d / %d tam giac thieu; theo vung %s' % (ten, len(r), len(T), dict(c)))
P('\n== (i)-(iii) so lieu kiem nghi van')
for v in VUNG:
    r = [x for x in T if x['vung'] == v]
    P('%-9s cao_mm %s | w_g9 tv %.3f | cos_min tv %.3f | thieu>8mm: %d | L>=60mm: %d' % (v, tk([x['cao_mm'] for x in r]), np.median([x['w_g9'] for x in r]) if r else 0, np.median([x['cos_min'] for x in r]) if r else 0, sum(x['thieu_mm'] > 8 for x in r), sum(x['L_mm'] >= 60 for x in r)))
r = [x for x in T if x['L_mm'] >= 60]
P('manh L>=60mm: %d; thieu tv %.2f max %.2f; vung %s' % (len(r), np.median([x['thieu_mm'] for x in r]) if r else 0, max([x['thieu_mm'] for x in r] or [0]), dict(collections.Counter(x['vung'] for x in r))))
open(os.path.join(D, 'chan_doan_tong.txt'), 'w', encoding='utf8').write('\n'.join(out) + '\n')
# f. ban do kinh-vi
MAU = {'dinh_sau': (230, 60, 60), 'tai': (40, 160, 40), 'tran_mat': (60, 90, 230), 'gay_co': (230, 160, 20), 'vai': (150, 40, 190)}
for id_ in ['mh_culturalibre_hair_18', 'mh_elvs_witchy_lil_bob', 'mh_grinsegold_wig_bow_tie', 'mh_punkduck_alpha7_long2', 'mh_o4saken_long01', 'mh_bob02']:
    W, H = 720, 360
    im = Image.new('RGB', (W, H), 'white')
    d = ImageDraw.Draw(im)
    for k in range(0, 361, 30):
        d.line([(k * 2, 0), (k * 2, H)], fill=(225, 225, 225))
    for k in range(0, 181, 30):
        d.line([(0, k * 2), (W, k * 2)], fill=(225, 225, 225))
    for x in T:
        if x['id'] != id_:
            continue
        px, py = (x['kinh_do'] + 180) * 2, x['vi_do'] * 2
        c = MAU[x['vung']]
        if x['loai'] == 'vong':
            d.ellipse([px - 3, py - 3, px + 3, py + 3], outline=c, width=2)
        elif x['loai'] == 'xuyen':
            d.line([px - 3, py - 3, px + 3, py + 3], fill=c, width=2); d.line([px - 3, py + 3, px + 3, py - 3], fill=c, width=2)
        else:
            d.rectangle([px - 3, py - 3, px + 3, py + 3], outline=c, width=2)
    for i, (v, c) in enumerate(MAU.items()):
        d.text((8, 6 + 12 * i), v, fill=c)
    d.text((100, 6), 'vong=tron, xuyen=cheo, giua=vuong; x: kinh do -180..180 (0=+x), y: vi do 0 (dinh dau)..180', fill=(0, 0, 0))
    im.save(os.path.join(D, 'ban_do_%s.png' % id_))
P_done = True
