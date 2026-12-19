"""Cong (h) G-10 luot 9 (R6b): chay lai thuoc dao lop a10 tren hinh SAU NANG moi (day_mat/xuat7) thay xuat5; ghi lop67_r6b.tsv.
Khong sua a10 / co_so: chi doi duong dan XUAT5 cua co_so truoc khi a10 doc. Cuoi: tong dien tich dao (tu sau S / tu tren T) so voi lop67.tsv
va cac kieu > 50 mm2. Chay: python -I a15.py [id ...] (cwd bat ky)."""
import os, sys
D = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, D)
os.environ['A10_OUT'] = 'lop67_r6b.tsv'
import co_so as cs
cs.XUAT5 = os.path.normpath(os.path.join(D, '..', '..', '..', '_log', 'dot_1812i', 'day_mat', 'xuat7'))
import a10


def doc(p):
    with open(p, encoding='utf-8') as f:
        h = f.readline().rstrip('\n').split('\t')
        return {r[0]: dict(zip(h, r)) for r in (l.rstrip('\n').split('\t') for l in f) if r and r[0]}


def tom_tat():
    cu, moi = doc(os.path.join(cs.RA, 'lop67.tsv')), doc(os.path.join(cs.RA, 'lop67_r6b.tsv'))
    for v in 'ST':
        k = 'dao_mm2_' + v
        tc, tm = sum(float(r[k]) for r in cu.values()), sum(float(r[k]) for r in moi.values())
        print('%s: dao truoc %.0f mm2, sau %.0f mm2 (%.2f %%), %d kieu' % (v, tc, tm, 100.0 * tm / max(tc, 1e-9), len(moi)))
    lon = [(i, float(r['dao_mm2_S']), float(r['dao_mm2_T'])) for i, r in moi.items() if max(float(r['dao_mm2_S']), float(r['dao_mm2_T'])) > 50]
    print('kieu > 50 mm2: %d' % len(lon))
    for i, s, t in sorted(lon, key=lambda x: -max(x[1], x[2])):
        print('  %s S %.0f T %.0f (truoc S %s T %s)' % (i, s, t, cu.get(i, {}).get('dao_mm2_S', '-'), cu.get(i, {}).get('dao_mm2_T', '-')))


if __name__ == '__main__':
    if sys.argv[1:] != ['--tom-tat']:
        a10.main(sys.argv[1:] or cs.dl.ds_tat_ca())
    tom_tat()
