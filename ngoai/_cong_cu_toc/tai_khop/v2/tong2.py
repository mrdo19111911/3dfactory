"""Gop e_chay<HAU>.tsv + e_tong<HAU>.json (nhieu HAU) -> bang VIEC 2 + VIEC 3. Goi: python -I tong2.py _a _b ... ; ghi e_tong2.txt."""
import os, sys, json
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE); sys.path.insert(0, os.path.join(HERE, '..'))
import numpy as np
import chung as c, du_lieu as dl

OD = os.path.join(c.OD, 'v2'); HAUS = sys.argv[1:] or ['_a']
G = os.path.join(dl.THU_MUC, '..', 'goc_tai')
h, *rows = [l.rstrip('\n').split('\t') for l in open(os.path.join(G, 'cat.tsv'), encoding='utf-8')]
base = {}
for r in rows:
    d = dict(zip(h, r)); b = base.setdefault((d['id'], d['gd']), dict(cat=0)); b['cat'] += int(d['cat_dac'])
ids = dl.ds_tat_ca(); cA = {i: base[(i, 'g')]['cat'] for i in ids}
vuot = lambda f: sum(f[i] > cA[i] + max(0.1 * cA[i], 5) for i in ids)
R = []; tong = {}
for hau in HAUS:
    R += [json.loads(l) for l in open(os.path.join(OD, 'e_chay%s.tsv' % hau), encoding='utf-8')]
    tong.update(json.load(open(os.path.join(OD, 'e_tong%s.json' % hau))))
combos = []
for r in R:
    if r['combo'] != 'pre_tho_nong' and r['combo'] not in combos: combos.append(r['combo'])
tho = {r['id']: r['tho'] for r in R if r['combo'] == 'pre_tho_nong'}
out = []; P = lambda *a: out.append(' '.join(str(x) for x in a))
P('VIEC 2 (cot nhu vong 1; "den" = cat tren tai B thin-plate, cung bo dem). Moc: g(A) %d [34 kieu>=3] ; pre(B) %d' % (sum(cA.values()), sum(base[(i, 'pre')]['cat'] for i in ids)))
P('%-16s %6s %4s %5s %12s %5s %5s | %-9s | %-9s | %-16s | %-9s | %5s | %s' % ('to hop', 'catB', '>=3', 'vuotA', 'chim(>=3)', 'sau', 'lat', 'LipE mx/99', 'LipER mx/99', 'doi tv/p90/max', 'tran mx(n)', 'reach', 'thay'))
for k in combos:
    S = {r['id']: r for r in R if r['combo'] == k}; t = tong[k]; cat = {i: S[i]['cat_dac'] for i in ids}
    th = sum(r['tho'] for r in R if r['combo'] == k and r['id'] in tho)
    P('%-16s %6d %4d %5d %5d(%4d) %5.1f %5d | %.2f/%.2f | %.2f/%.2f | %.2f/%.1f/%.1f | %.2f(%d) | %5.1f | %d' % (k, sum(cat.values()), sum(v >= 3 for v in cat.values()), vuot(cat), sum(S[i]['chim_n'] for i in ids), sum(S[i]['chim_ge3'] for i in ids),
          max(S[i]['chim_max'] for i in ids), sum(S[i]['lat'] for i in ids), *t['lipE'], *t['lipER'], *t['mv'], max(S[i]['front_max'] for i in ids), sum(S[i]['front_n'] > 0 for i in ids),
          max(S[i]['reach'] for i in ids), th))
P('(thay duoc: tho nong 10 kieu nang, pre = %d)' % sum(tho.values()))
P('')
P('VIEC 3: |e| = |h_B - h_A| (mm) tv/p90/max (so dinh); dinh co |h_A|<=20 mm; vung theo khoang cach d toi tai A: loi d<=5, tat dan 5<d<=50 (= E1(5,45)), ngoai 50<d<=80')
Z = ['loi', 'tat dan', 'ngoai']
P('%-16s | %-32s | %-32s | %-32s | ngoai: |hB_X - hB_pre| max' % ('X', *Z))
q = lambda a: '%.2f/%.2f/%.2f (%d)' % tuple(a)
P('%-16s | %-32s | %-32s | %-32s |' % ('pre (chua E)', *[q(a) for a in tong['_pre']['e']]))
for k in combos:
    P('%-16s | %-32s | %-32s | %-32s | %.3f' % (k, *[q(a) for a in tong[k]['e']], tong[k]['dself'][2]))
open(os.path.join(OD, 'e_tong2.txt'), 'w', encoding='utf-8').write('\n'.join(out)); print('\n'.join(out))
