"""Gop thu_e.tsv (+ cat.tsv cu cho moc g / pre / s3) -> bang moi to hop; ghi tong_e.txt."""
import os, sys, json
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import chung as c, du_lieu as dl
HAU = os.environ.get('E_HAU', '')

G = os.path.join(dl.THU_MUC, '..', 'goc_tai')
h, *rows = [l.rstrip('\n').split('\t') for l in open(os.path.join(G, 'cat.tsv'), encoding='utf-8')]
base = {}
for r in rows:
    d = dict(zip(h, r)); k = (d['id'], d['gd'])
    b = base.setdefault(k, dict(cat=0, chim=0, chim_max=0.0))
    b['cat'] += int(d['cat_dac']); b['chim'] += int(d['chim_n']); b['chim_max'] = max(b['chim_max'], float(d['chim_max_mm']))
R = [json.loads(l) for l in open(os.path.join(c.OD, 'thu_e%s.tsv' % HAU), encoding='utf-8')]
ids = dl.ds_tat_ca()
cA = {i: base[(i, 'g')]['cat'] for i in ids}
out = []
P = lambda *a: out.append(' '.join(str(x) for x in a))
tot = lambda gd: sum(base[(i, gd)]['cat'] for i in ids)
n3 = lambda gd: sum(base[(i, gd)]['cat'] >= 3 for i in ids)
vuot = lambda f: sum(f[i] > cA[i] + max(0.1 * cA[i], 5) for i in ids)
P('MOC (cat dac tren tai, 67 kieu, hai ben): g(A)=%d [kieu>=3: %d]; pre(B)=%d [%d, vuot A: %d]; s3(B)=%d [%d, vuot A: %d]' % (tot('g'), n3('g'), tot('pre'), n3('pre'), vuot({i: base[(i, 'pre')]['cat'] for i in ids}), tot('s3'), n3('s3'), vuot({i: base[(i, 's3')]['cat'] for i in ids})))
P('dinh chim: g %d | pre %d (max %.1f mm) ; "vuot" = cat_B > cat_A + max(10%% cat_A, 5)' % (sum(base[(i, 'g')]['chim'] for i in ids), sum(base[(i, 'pre')]['chim'] for i in ids), max(base[(i, 'pre')]['chim_max'] for i in ids)))
tong = json.load(open(os.path.join(c.OD, 'thu_e_tong%s.json' % HAU)))
P('Lip(R) max tren 67 kieu (truong doi, canh >0,2 mm) = %.3f' % tong['lipR_max'])
combos = []
for r in R:
    if r['combo'] != 'pre_tho_nong' and r['combo'] not in combos: combos.append(r['combo'])
P('%-30s %6s %5s %5s %6s %5s %6s | %5s %5s %5s | lipE max/p99 | lipE.R max/p99 | doi tv/p90/max mm | front max/n' % ('to hop', 'catB', 'k>=3', 'vuotA', 'chim', 'ge3', 'chmax', 'lat', 'dh_tv', 'dhmax'))
tho = {r['id']: r['tho'] for r in R if r['combo'] == 'pre_tho_nong'}
for k in combos:
    S = {r['id']: r for r in R if r['combo'] == k}
    cat = {i: S[i]['cat_dac'] for i in ids}; t = tong[k]
    P('%-30s %6d %5d %5d %6d %5d %6.1f | %5d %5.2f %5.2f | %.2f/%.2f | %.2f/%.2f | %.2f/%.2f/%.1f | %.2f/%d' % (k, sum(cat.values()), sum(v >= 3 for v in cat.values()), vuot(cat), sum(S[i]['chim_n'] for i in ids), sum(S[i]['chim_ge3'] for i in ids), max(S[i]['chim_max'] for i in ids),
          sum(S[i]['lat'] for i in ids), t['dh'][0], t['dh'][2], *t['lipE'], *t['lipER'], *t['mv'], max(S[i]['front_max'] for i in ids), sum(S[i]['front_n'] > 0 for i in ids)))
P('Do cao tren da cua dinh toc gan so (|h|<=20 mm, bi doi): |dh| tv/p90/max (mm) ; rieng vung tat dan (ngoai loi tai) tv/p90/max ; so dinh')
for k in combos:
    t = tong[k]; P('  %-30s %.2f/%.2f/%.2f (n=%d) | tat dan %.2f/%.2f/%.2f (n=%d)' % (k, *t['dh'], t['n_dh'], *t['dhv'], t['n_dhv']))
P('Thay duoc (tho_nong, 10 kieu nang, hai ben, diem anh): pre %d | ' % sum(tho.values()) + ' | '.join('%s %d' % (k, sum(r['tho'] for r in R if r['combo'] == k and r['id'] in tho)) for k in combos))
P('10 kieu nang nhat sau E, to hop tot nhat theo tong (cat A / pre / s3 / E):')
best = min(combos, key=lambda k: sum(r['cat_dac'] for r in R if r['combo'] == k))
S = {r['id']: r for r in R if r['combo'] == best}
for i in sorted(ids, key=lambda i: -S[i]['cat_dac'])[:10]:
    P('  %-30s %4d %4d %4d %4d' % (i, cA[i], base[(i, 'pre')]['cat'], base[(i, 's3')]['cat'], S[i]['cat_dac']))
P('  (to hop tot nhat theo tong cat: %s)' % best)
for k in combos:
    S = {r['id']: r for r in R if r['combo'] == k}
    top = sorted(ids, key=lambda i: -S[i]['cat_dac'])[:10]
    P('  %-30s top10: %s' % (k, ', '.join('%s %d(A %d)' % (i.replace('mh_', ''), S[i]['cat_dac'], cA[i]) for i in top[:4])))
open(os.path.join(c.OD, 'tong_e%s.txt' % HAU), 'w', encoding='utf-8').write('\n'.join(out))
print('\n'.join(out))
