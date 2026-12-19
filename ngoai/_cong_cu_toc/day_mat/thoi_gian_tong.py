"""Tom tat _log/dot_1812i/day_mat/thoi_gian.tsv -> thoi_gian_tom.txt. Goi: python -I thoi_gian_tong.py"""
import os
import numpy as np
D = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '..', '_log', 'dot_1812i', 'day_mat'))
L = [l.rstrip('\n').split('\t') for l in open(os.path.join(D, os.environ.get('TG_VAO', 'thoi_gian.tsv')), encoding='utf8')]
h = L[1]
R = [dict(zip(h, [r[0]] + [float(x.replace('(lap)', '').replace('(lặp)', '')) for x in r[1:]])) for r in L[2:]]
out = [L[0][0]]
for c in h[3:9] + ['kc_dinh_goc', 'kc_khac']:
    v = np.array([r[c] for r in R])
    out.append('%-14s trung vi %9.2f  p90 %9.2f  max %9.2f  tong %10.1f' % (c, np.median(v), np.percentile(v, 90), v.max(), v.sum()))
t = np.array([r['tl_day_mat'] for r in R])
out.append('ti le day_mat / tong cac buoc: trung vi %.3f max %.3f' % (np.median(t), t.max()))
dm = np.array([r['ms_day_mat'] for r in R])
out.append('so kieu day_mat > 30 ms: %d / %d; > 100 ms: %d' % ((dm > 30).sum(), len(dm), (dm > 100).sum()))
out.append('ms_day_mat theo kc: ' + 'trung binh %.2f us / (kc_dinh_goc+kc_khac)' % (1e3 * dm.sum() / sum(r['kc_dinh_goc'] + r['kc_khac'] for r in R)))
out.append('\n10 kieu cham nhat (day_mat):')
for r in sorted(R, key=lambda r: -r['ms_day_mat'])[:10]:
    out.append('  %-34s dinh %6d tam %6d | glb %6.1f ap_mt %5.1f bang_ap %5.1f dvd %6.1f day_mat %7.1f tong_dung %7.1f | kc dinh %6d khac %7d luot %d' % (r['id'], r['n_dinh'], r['n_tam'], r['ms_glb'], r['ms_ap_ma_tran'], r['ms_bang_ap'], r['ms_day_va_do'], r['ms_day_mat'], r['ms_tong_dung'], r['kc_dinh_goc'], r['kc_khac'], r['so_luot']))
open(os.path.join(D, os.environ.get('TG_RA', 'thoi_gian_tom.txt')), 'w', encoding='utf8').write('\n'.join(out) + '\n')
print('\n'.join(out))
