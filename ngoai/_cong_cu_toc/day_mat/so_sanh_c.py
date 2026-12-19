"""Cong (c) G-10: TRUOC (_log/dot_1812i/goc_lo/lop.tsv, gd3) -> SAU (_log/dot_1812i/day_mat/xuat/lop.tsv, gd3). Ghi so_sanh_c.txt. Goi: python -I so_sanh_c.py"""
import os
R = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '..', '_log', 'dot_1812i'))


def doc(p):
    L = [l.rstrip('\n').split('\t') for l in open(p, encoding='utf8')]
    return L[0], {r[0]: dict(zip(L[0][1:], map(float, r[1:]))) for r in L[1:]}


h, A = doc(os.path.join(R, 'goc_lo', 'lop.tsv'))
_, B = doc(os.path.join(R, os.environ.get('DAY_MAT_XUAT', 'day_mat/xuat'), 'lop.tsv'))
COT = ['so_lo_gd3', 'so_K1_gd3', 'so_K2_gd3', 'so_K3_gd3', 'gay_K2_gd3', 'gay_K3_gd3']
out = []


def P(s=''):
    out.append(s)
    print(s)


ids = [i for i in A if i in B]
P('%d kieu co ca truoc/sau (truoc %d, sau %d)' % (len(ids), len(A), len(B)))
P('Cot: so_* = nua sau dau; gay_* = gay (K1 o gay la binh thuong nen khong do). Don vi %% dien tich.')
P('\n3 kieu benh (truoc -> sau):')
for i in ('mh_culturalibre_hair_18', 'mh_elvs_witchy_lil_bob', 'mh_grinsegold_wig_bow_tie'):
    P('  %-28s ' % i + ' '.join('%s %.2f->%.2f' % (c[:-4], A[i][c], B[i][c]) for c in COT))
P('\nKieu co so_K2 sau > 0.10 %%: %s' % ([(i, B[i]['so_K2_gd3'], A[i]['so_K2_gd3']) for i in ids if B[i]['so_K2_gd3'] > 0.10] or 'khong'))
P('\nKieu tang > 0.05 diem o bat ky cot nao:')
n = 0
for i in ids:
    t = [(c[:-4], A[i][c], B[i][c]) for c in COT if B[i][c] - A[i][c] > 0.05]
    if t:
        n += 1
        P('  %-34s ' % i + ' '.join('%s %.2f->%.2f' % x for x in t))
P('  (%d kieu)' % n)
P('\nTong theo cot (cong 67 kieu): ' + ' '.join('%s %.2f->%.2f' % (c[:-4], sum(A[i][c] for i in ids), sum(B[i][c] for i in ids)) for c in COT))
P('Max theo cot: ' + ' '.join('%s %.2f->%.2f' % (c[:-4], max(A[i][c] for i in ids), max(B[i][c] for i in ids)) for c in COT))
P('\nBang day du (truoc -> sau), chi kieu co thay doi > 0.005 o cot nao:')
for i in ids:
    if any(abs(B[i][c] - A[i][c]) > 0.005 for c in COT):
        P('  %-34s ' % i + ' '.join('%.2f->%.2f' % (A[i][c], B[i][c]) for c in COT))
open(os.path.join(R, 'day_mat', os.environ.get('DAY_MAT_SS', 'so_sanh_c.txt')), 'w', encoding='utf8').write('\n'.join(out) + '\n')
