"""Gom so lieu so_sanh_*.tsv/json/npz thanh bang tom tat (tom_tat.txt)."""
import json
import os
import sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from chung import RA  # noqa: E402

L = [l.rstrip('\n').split('\t') for l in open(os.path.join(RA, 'so_sanh_kieu.tsv'))]
cot, rows = L[0], L[1:]
I = {k: i for i, k in enumerate(cot)}
bien = list(dict.fromkeys(r[1] for r in rows))
da = json.load(open(os.path.join(RA, 'so_sanh_da.json')))
sau = np.load(os.path.join(RA, 'sau_dat.npz'))
out = []


def tong(b, k):
    return sum(float(r[I[k]]) for r in rows if r[1] == b)


def lon(b, k):
    return max(float(r[I[k]]) for r in rows if r[1] == b)


nk = len([r for r in rows if r[1] == 'V0'])
out.append('So kieu: %d' % nk)
r0 = [r for r in rows if r[1] == 'V0']
out.append('Tren DAU MAU A (tac gia ve san chim, giai doan g2): dinh duoi da A %d / %d; dien tich duoi da A %.2f %% (%.0f / %.0f mm2)' % (
    sum(int(r[I['dinh_duoi_A_goc']]) for r in r0), sum(int(r[I['n_dinh_dau']]) for r in r0),
    100 * tong('V0', 'dt_duoi_A_goc') / tong('V0', 'dt_dau_mm2'), tong('V0', 'dt_duoi_A_goc'), tong('V0', 'dt_dau_mm2')))
out.append('')
out.append('(i) lech da dau |d| mm: trung vi / p90 / lon nhat; theo vung (trung vi/p90/max); gay dao ham de o bien o (mm/do: trung vi, lon nhat)')
for b in bien:
    t = da[b]
    out.append('%-5s %.2f / %.2f / %.2f   %s   gay %.4f / %.4f' % (b, t['da_tv'], t['da_p90'], t['da_max'],
               '  '.join('%s %.2f/%.2f/%.2f' % (k, *v) for k, v in t['da_vung'].items()), *t['gay_dh']))
out.append('')
out.append('(ii) TOC CHUI VAO DA B ngay sau chieu, truoc day: dinh duoi da | %% dien tich duoi da (vung dau) | trong do: chim san tren A | do dat [tai, manh phang, con lai] (mm2) | sau cac mau do dat mm tv/p90/max')
out.append('(iii) Lip(u) lon nhat tren canh; (iv) tam giac lat (so voi g2)')
for b in bien:
    s = sau[b]
    dt = tong(b, 'dt_dau_mm2')
    out.append('%-5s dinh %6d | %.3f %% | san %.0f | dat %.0f [%.0f, %.0f, %.0f] | sau %.2f/%.2f/%.2f | Lip %.3f | lat %d' % (
        b, tong(b, 'dinh_duoi_B'), 100 * tong(b, 'dt_duoi_B') / dt, tong(b, 'dt_san'), tong(b, 'dt_dat'),
        tong(b, 'dt_dat_tai'), tong(b, 'dt_dat_phang'), tong(b, 'dt_dat_con'),
        np.median(s) if len(s) else 0, np.percentile(s, 90) if len(s) else 0, s.max() if len(s) else 0, lon(b, 'lip'), int(tong(b, 'lat'))))
out.append('')
out.append('(v) 10 kieu te nhat theo dien tich duoi da B o V0 (mm2: tong / san / dat) va o cac ban khac (tong)')
xep = sorted(r0, key=lambda r: -float(r[I['dt_duoi_B']]))[:10]
out.append('%-40s %s' % ('kieu', '  '.join('%8s' % b for b in bien)))
for r in xep:
    v = {b: [x for x in rows if x[0] == r[0] and x[1] == b][0] for b in bien}
    out.append('%-40s %s   (V0 san %.0f dat %.0f, A goc %.0f)' % (r[0], '  '.join('%8.0f' % float(v[b][I['dt_duoi_B']]) for b in bien),
               float(r[I['dt_san']]), float(r[I['dt_dat']]), float(r[I['dt_duoi_A_goc']])))
open(os.path.join(RA, 'tom_tat.txt'), 'w').write('\n'.join(out) + '\n')
print('\n'.join(out))
