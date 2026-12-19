"""VIEC 1: so thin-plate (round 1) voi dieu hoa x / r tren A (pre), B, hai ben. Ghi _log/dot_1812i/tai_khop/v2/viec1.txt + ear_dh_<mode>.npz."""
import os, sys, json, time
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE); sys.path.insert(0, os.path.join(HERE, '..'))
import numpy as np
import chung as c, toc_tai as tt, mo_hinh as mh, ben, luat_dh as L

OD = os.path.join(c.OD, 'v2'); os.makedirs(OD, exist_ok=True)
da = tt.da_tai(); DY = c.DY
out = []
P = lambda *a: (out.append(' '.join(str(x) for x in a)), print(out[-1].encode('ascii', 'replace').decode(), flush=True))


def tri(ten, dau, gd, tg):
    V = da[ten]['V'].copy()
    if ten == 'A': V = V + np.array([0, DY, 0])
    if ten == 'A' and gd == 'pre': V = c.R(V)
    return V[da[ten]['T'][tg]]


def vm(dau, SA, SB):
    PA, _ = c.mau(SA, 15000, 1); PB, _ = c.mau(SB, 15000, 2)
    M, t, _ = mh.fit(PA, PB, dau)['v_co_yz_x_tinh_tien']
    return M, t, PA


Rs = {}
for ten in ('A', 'B'):
    Th = da[ten]['Th']; V = da[ten]['V'] + (np.array([0, DY, 0]) if ten == 'A' else 0)
    Rs[ten] = L.ban_kinh_so(V, Th)
P('R_so (trung vi |p-O|, nua tren so): A %.4f  B %.4f  -> s_A %.3f  s_B %.3f' % (Rs['A'], Rs['B'], Rs['A'] / 0.09, Rs['B'] / 0.09))
P('hop s=1 (m): ', {k: round(v, 4) for k, v in L.hop(1.0).items()}, ' | hop cu (O): ', {k: round(v, 4) for k, v in dict(y0=O_ if False else 0).items()} if False else '')
res = {}
for mode in ('x', 'r', 'q', 'c'):
    E = {}
    for ten in ('A', 'B'):
        V = da[ten]['V'] + (np.array([0, DY, 0]) if ten == 'A' else 0)
        for dau in (1, -1):
            t0 = time.time()
            E[(ten, dau)] = L.phan_tich(V, da[ten]['T'], dau, mode, Rs[ten] / 0.09)
    res[mode] = E
    # luu tg + mask
    np.savez(os.path.join(OD, 'ear_dh_%s.npz' % mode), **{'%s%+d_tg' % k: v['tg'] for k, v in E.items()}, **{'%s%+d_mask' % k: v['mask'] for k, v in E.items()})
    P('--- mode %s: SOR vong: %s' % (mode, {('%s%+d' % k): v['it'] for k, v in E.items()}))
# so sanh voi thin-plate
P('%-5s %-4s %-6s | dtich | tam(y,z) mm | IoU mask | tam giac (n, IoU) | S(v): sy sz t(mm) | lech S o tam tai A (mm)' % ('mode', 'ben', 'dau'))
TP = {}
for dau in (1, -1):
    SA = tri('A', dau, 'pre', da['A']['tai'][dau]['tg']); SB = tri('B', dau, 'g2', da['B']['tai'][dau]['tg'])
    TP[dau] = vm(dau, SA, SB)
    PA = TP[dau][2]
for mode in ('tp', 'x', 'r', 'q', 'c'):
    for dau in (1, -1):
        rows = []
        for ten in ('A', 'B'):
            r0 = da[ten]['tai'][dau]
            r = r0 if mode == 'tp' else res[mode][(ten, dau)]
            m, m0 = r['mask'], r0['mask']; Lg = r['L']
            iou = (m & m0).sum() / max((m | m0).sum(), 1)
            ty, tz = Lg.Y[m].mean() * 1e3, Lg.Z[m].mean() * 1e3
            a, b = set(r['tg'].tolist()), set(r0['tg'].tolist())
            P('%-5s %-4s %+d | %5d | %7.1f %7.1f | %.3f | %5d  %.3f' % (mode, ten, dau, m.sum(), ty, tz, iou, len(a), len(a & b) / max(len(a | b), 1)))
        SA = tri('A', dau, 'pre', (da['A']['tai'][dau] if mode == 'tp' else res[mode][('A', dau)])['tg'])
        SB = tri('B', dau, 'g2', (da['B']['tai'][dau] if mode == 'tp' else res[mode][('B', dau)])['tg'])
        M, t, PA = vm(dau, SA, SB)
        M0, t0, _ = TP[dau]
        cen = c.mau(tri('A', dau, 'pre', da['A']['tai'][dau]['tg']), 4000, 3)[0].mean(0)
        du = (M @ cen + t) - (M0 @ cen + t0)
        P('   S(v) %+d: sy %.4f (tp %.4f, %.2f%%) sz %.4f (tp %.4f, %.2f%%) t(mm) %s (tp %s) | lech u_S tam tai A %.3f mm' % (dau, M[1, 1], M0[1, 1], 100 * (M[1, 1] / M0[1, 1] - 1), M[2, 2], M0[2, 2], 100 * (M[2, 2] / M0[2, 2] - 1),
                                np.round(t * 1e3, 1).tolist(), np.round(t0 * 1e3, 1).tolist(), np.linalg.norm(du) * 1e3))
open(os.path.join(OD, 'viec1.txt'), 'w', encoding='utf-8').write('\n'.join(out))
