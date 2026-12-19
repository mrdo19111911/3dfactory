"""Tong hop bang TSV cua chay.py. python -I tom_tat.py <bang.tsv>  (khong in dau)"""
import sys, collections
L = [l.rstrip('\n').split('\t') for l in open(sys.argv[1], encoding='utf-8')]
H = L[0]
R = [dict(zip(H, r)) for r in L[1:] if len(r) == len(H)]
dau = {}
for r in R:
    dau[(r['id'], r['bt'])] = r
ids = sorted({r['id'] for r in R})
BT = ['V0', 'V1', 'V2', 'V3', 'V4', 'V5']
f = lambda r, k: float(r[k])
print('so kieu', len(ids))
for bt in BT:
    rs = [dau[(i, bt)] for i in ids if (i, bt) in dau]
    if not rs:
        continue
    s, t = sum(f(r, 'dao_S') for r in rs), sum(f(r, 'dao_T') for r in rs)
    k2bad = [r['id'] for r in rs if f(r, 'K2') > 0.10]
    daobad = [r['id'] for r in rs if max(f(r, 'dao_S'), f(r, 'dao_T')) > 50]
    print('%s n=%d K2_tong %.2f K2_max %.2f (>0.10: %d) | dao S %.0f (%.2f%% / 13275) T %.0f (%.2f%% / 10194) | >50mm2: %d | dinh_them %d tam_them %d | doi_max %.2f | chan %d lat %d' % (
        bt, len(rs), sum(f(r, 'K2') for r in rs), max(f(r, 'K2') for r in rs), len(k2bad), s, 100 * s / 13275, t, 100 * t / 10194, len(daobad),
        sum(f(r, 'dinh_them') for r in rs), sum(f(r, 'tam_them') for r in rs), max(f(r, 'doi_max_mm') for r in rs), sum(f(r, 'dinh_chan') for r in rs), sum(f(r, 'lat') for r in rs)))
mo = sys.argv[2:] or []
for bt in ('V4', 'V5'):
    print('\nkieu hong cua', bt, '(K2 > 0.10 hoac dao > 50):')
    for i in ids:
        r = dau.get((i, bt))
        if r and (f(r, 'K2') > 0.10 or max(f(r, 'dao_S'), f(r, 'dao_T')) > 50):
            print('  %-38s K2 %s S %s T %s | V1 S %s T %s | V2 K2 %s S %s T %s | +dinh %s chan %s' % (i, r['K2'], r['dao_S'], r['dao_T'], dau[(i, 'V1')]['dao_S'], dau[(i, 'V1')]['dao_T'], dau[(i, 'V2')]['K2'], dau[(i, 'V2')]['dao_S'], dau[(i, 'V2')]['dao_T'], r['dinh_them'], r['dinh_chan']))
