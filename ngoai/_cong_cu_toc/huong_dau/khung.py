"""Viec 1: khung truc moi dau (A sau m + dy, B) theo 2 cach; goc lech A -> B + do bat dinh; lech tam sau khop quay.
Ghi _log/dot_1812i/huong_dau/khung.json + khung.txt."""
import json
import os
import sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from chung import nap, da_truong, RA  # noqa: E402
from khop import khop, doi_xung, goc_do, quay, mau_mat  # noqa: E402

c, (VA, TA), (VB, TB), mA, mB = nap()
O, ym = c['O'], c['mat_y']
dA, dB = da_truong(VA, TA, O), da_truong(VB, TB, O)
out, dong = {}, []


def khung_mat(m, O):
    x = m[1] - m[0]; x /= np.linalg.norm(x)          # trai (+x) -> phai (-x)
    f = (m[0] + m[1]) / 2 - O; f -= x * (f @ x); f /= np.linalg.norm(f)
    return np.array([x, np.cross(f, x), f])          # hang: ngang, dinh, truoc


# Cach 1 (moc mat)
FA, FB = khung_mat(mA, O), khung_mat(mB, O)
R1 = FB.T @ FA
out['cach1'] = {'goc_do': goc_do(R1).tolist(), 'mat_A': mA.tolist(), 'mat_B': mB.tolist()}
nhay = []
for dO in ([0, 0.003, 0], [0, -0.003, 0], [0, 0, 0.003], [0, 0, -0.003]):
    nhay.append(goc_do(khung_mat(mB, O + dO).T @ khung_mat(mA, O + dO))[0])
out['cach1']['nghieng_khi_doi_O_3mm'] = nhay
dong.append('CACH 1 (moc mat): goc A->B (truoc-sau quanh x, quanh truc doc y, trai-phai quanh z) = %s do' % np.round(goc_do(R1), 3))
dong.append('  mat A (sau m+dy) %s ; mat B %s (mm)' % (np.round(mA * 1000, 2).tolist(), np.round(mB * 1000, 2).tolist()))
dong.append('  doi O +-3 mm (y, y, z, z) => nghieng truoc-sau %s do (O dung chung cho ca hai dau)' % np.round(nhay, 3))


def vung(P, ten):
    v = P - O
    tai = (np.abs(P[:, 0]) > 0.055) & (P[:, 1] < ym + 0.045) & (P[:, 1] > ym - 0.07)
    r1 = (P[:, 1] > ym + 0.015) & ~tai
    th = np.degrees(np.arccos(v[:, 1] / np.linalg.norm(v, axis=1)))
    mat = (P[:, 2] > O[2] + 0.02) & (P[:, 1] < ym + 0.015)
    return {'so_tren_mat': r1, 'cao': P[:, 1] > ym + 0.045, 'sau': r1 & (P[:, 2] < O[2]), 'truoc': r1 & (P[:, 2] >= O[2]),
            'ca_gay': (th < 125) & ~mat & ~tai}[ten]


# Cach 2: mat phang doi xung
dx = {}
for ten, V, da in (('A', VA, dA), ('B', VB[VB[:, 1] > 1.45], dB)):
    P = V[vung(V, 'so_tren_mat')]
    n, cc, rms = doi_xung(P, da)
    dx[ten] = n
    out['doi_xung_' + ten] = {'n': n.tolist(), 'c_mm': cc * 1000, 'rms_mm': rms, 'so_diem': len(P)}
    dong.append('CACH 2 mat doi xung %s: n = %s, lech x0 %.3f mm, rms %.3f mm, %d diem; xoay quanh y %.3f do, nghieng trai-phai %.3f do'
                % (ten, np.round(n, 5), cc * 1000, rms, len(P), np.degrees(np.arctan2(-n[2], n[0])), np.degrees(np.arctan2(n[1], n[0]))))
# Cach 2: khop cung quanh O
BOT = {'quay': [0, 1, 2], 'quay+co': [0, 1, 2, 6], 'quay+doi': [0, 1, 2, 3, 4, 5], 'quay+doi+co': [0, 1, 2, 3, 4, 5, 6],
       'doi_xung:quay_x+doi_yz': [0, 4, 5], 'doi_xung:quay_x+doi_yz+co': [0, 4, 5, 6]}
kq = []
VBh = mau_mat(VB, TB[(VB[TB][:, :, 1] > 1.45).all(1)], 12000)
SA = mau_mat(VA, TA, 12000)
for vu in ('so_tren_mat', 'cao', 'sau', 'truoc', 'ca_gay'):
    for bt, td in BOT.items():
        for chieu in ('A->B', 'B->A'):
            P, da = (SA[vung(SA, vu)], dB) if chieu == 'A->B' else (VBh[vung(VBh, vu)], dA)
            x, rms, nd = khop(P, da, O, td)
            R = quay(x[:3]); t = x[3:6]; s = np.exp(x[6])
            if chieu == 'B->A':        # dao: p_B -> O + sR(p - O) + t  =>  A->B: R^T, t' = -R^T t / s
                R, t, s = R.T, -(R.T @ t) / s, 1 / s
            g = goc_do(R)
            kq.append({'vung': vu, 'bac_tu_do': bt, 'chieu': chieu, 'goc_do': g.tolist(), 'doi_mm': (t * 1000).tolist(), 'co': s, 'rms_mm': rms, 'so_diem': nd})
            dong.append('  %-11s %-12s %s goc %s do  doi %s mm  co %.4f  rms %.2f mm  n %d' % (vu, bt, chieu, np.round(g, 2), np.round(t * 1000, 2), s, rms, nd))
out['khop'] = kq
G = np.array([k['goc_do'] for k in kq])
for bt in BOT:
    sel = np.array([k['bac_tu_do'] == bt for k in kq])
    dong.append('TOM %s: goc trung vi %s, khoang [min..max] truoc-sau %.2f..%.2f, doc %.2f..%.2f, trai-phai %.2f..%.2f'
                % (bt, np.round(np.median(G[sel], 0), 2), G[sel, 0].min(), G[sel, 0].max(), G[sel, 1].min(), G[sel, 1].max(), G[sel, 2].min(), G[sel, 2].max()))
json.dump(out, open(os.path.join(RA, 'khung.json'), 'w'), indent=1)
open(os.path.join(RA, 'khung.txt'), 'w').write('\n'.join(dong) + '\n')
print('\n'.join(dong))
