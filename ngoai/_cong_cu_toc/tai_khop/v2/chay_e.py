"""VIEC 2 + 3 vong 2: ap E1/E2/E3 len giai doan pre cua 67 kieu; bo dem cu (cat_tai) + tam voi + sai so e = h_B - h_A.
Goi: E_COMBOS='[["E1",5,45,0],["E2",5,45,0],["E3",5,20,0.5]]' E_HAU=_a [EAR=tp|c] python -I chay_e.py [id ...]
-> _log/dot_1812i/tai_khop/v2/e_chay<HAU>.tsv (moi dong 1 kieu x to hop) + e_tong<HAU>.json (thong ke gop)."""
import os, sys, json, time
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE); sys.path.insert(0, os.path.join(HERE, '..'))
import numpy as np
import chung as c, toc_tai as tt, cat_tai as ct, mat_nhin as mn, du_lieu as dl, mo_hinh as mh
import e_dang as ed, kc_dau as kd

OD = os.path.join(c.OD, 'v2'); os.makedirs(OD, exist_ok=True)
EAR = os.environ.get('EAR', 'tp'); HAU = os.environ.get('E_HAU', '')
COMBOS = [(a, float(b), float(d), float(l)) for a, b, d, l in json.loads(os.environ['E_COMBOS'])]
NHE = ['mh_elvs_short_side_do', 'mh_culturalibre_hair_14', 'mh_o4saken_curly01', 'mh_o4saken_chinesebob01', 'mh_elvs_lara_hair',
       'mh_culturalibre_hair_05', 'mh_elvs_grump_hair', 'mh_punkduck_alpha7_long2', 'mh_o4saken_long01', 'mh_elvs_braided_rows']
da = tt.da_tai(); C = c.C; O = c.O; DY = c.DY
SIDE = {1: '+x', -1: '-x'}
R_ZONE = (0.005, 0.050); R_NGOAI = 0.080


def tri(ten, dau, gd, tg):
    V = da[ten]['V'].copy()
    if ten == 'A': V = V + np.array([0, DY, 0])
    if ten == 'A' and gd == 'pre': V = c.R(V)
    return V[da[ten]['T'][tg]]


def mo_hinh_tai():
    """cs[dau] = dict(M, t, DEN, US) cho tai tim theo luat EAR (tp = thin-plate vong 1)."""
    cs = {}
    npz = None if EAR == 'tp' else np.load(os.path.join(OD, 'ear_dh_%s.npz' % EAR))
    for dau in (1, -1):
        tgA = da['A']['tai'][dau]['tg'] if npz is None else npz['A%+d_tg' % dau]
        tgB = da['B']['tai'][dau]['tg'] if npz is None else npz['B%+d_tg' % dau]
        SA = tri('A', dau, 'pre', tgA)
        if npz is None:
            m = json.load(open(os.path.join(c.OD, 'mo_hinh.json')))['%s_pre_v_co_yz_x_tinh_tien' % SIDE[dau]]; M, t = np.array(m['M']), np.array(m['t'])
        else:
            PA, _ = c.mau(SA, 15000, 1); PB, _ = c.mau(tri('B', dau, 'g2', tgB), 15000, 2)
            M, t, _ = mh.fit(PA, PB, dau)['v_co_yz_x_tinh_tien']
        DEN = c.mau(SA, int(os.environ.get('NS', 12000)), 9)[0]
        cs[dau] = dict(M=M, t=t, DEN=DEN, US=DEN @ (M - np.eye(3)).T + t, mat_z=C['mat_z'])
    return cs


CS = mo_hinh_tai()
CS0 = CS if EAR == 'tp' else None
if CS0 is None:
    EAR_s, EAR = EAR, 'tp'; CS0 = mo_hinh_tai(); EAR = EAR_s   # tai thin-plate chi de dinh vung
DMAX = max(max(ed.tam_voi_toi_da(CS[d], p) for d in (1, -1) for p in COMBOS), R_NGOAI) + 0.002


def canh(T):
    e = np.concatenate([T[:, [0, 1]], T[:, [1, 2]], T[:, [2, 0]]]); e.sort(1)
    return np.unique(e, axis=0)


def gan(pre, dau, DEN):
    P = DEN; lo, hi = P.min(0) - DMAX, P.max(0) + DMAX
    idx = np.nonzero(np.all((pre >= lo) & (pre <= hi), 1) & (dau * pre[:, 0] > 0))[0]
    d, ix = c.gan_nhat(pre[idx], P, 400) if len(idx) else (np.zeros(0), np.zeros(0, int))
    return idx, d, ix


def mot(id_, tong):
    dm = tt.nap(id_); T = dm['T']
    pre, g2, g = dl.toc(id_, 'pre'), dl.toc(id_, 'g2'), dl.toc(id_, 'g')
    E = canh(T); e0, e1 = E[:, 0], E[:, 1]
    dg2 = np.linalg.norm(g2[e0] - g2[e1], axis=1); ok = dg2 > 2e-4
    d_pre = np.linalg.norm(pre[e0] - pre[e1], axis=1); ok2 = d_pre > 2e-4
    near = {dau: gan(pre, dau, CS[dau]['DEN']) for dau in (1, -1)}
    near0 = near if EAR == 'tp' else {dau: gan(pre, dau, CS0[dau]['DEN']) for dau in (1, -1)}
    # tap dinh cho thuoc do VIEC 3: |h_A| <= 20 mm, cach tai A (thin-plate) <= 80 mm, phia dau, |x| > 3 cm
    V3 = {}
    for dau in (1, -1):
        idx, d, _ = near0[dau]
        s = idx[(d <= R_NGOAI) & (dau * pre[idx, 0] > 0.03)]; dd = d[(d <= R_NGOAI) & (dau * pre[idx, 0] > 0.03)]
        hA = kd.co_dau(g[s], da['A']['V'], da['A']['Th'], dau) if len(s) else np.zeros(0)
        k = np.abs(hA) <= 0.020
        s, dd, hA = s[k], dd[k], hA[k]
        hB = kd.co_dau(pre[s], da['B']['V'], da['B']['Th'], dau) if len(s) else np.zeros(0)
        V3[dau] = dict(s=s, d=dd, hA=hA, hB=hB)
    zon = lambda d: np.where(d <= R_ZONE[0], 0, np.where(d <= R_ZONE[1], 1, 2))
    tong.setdefault('_pre', dict(e=[[], [], []]))
    for dau in (1, -1):
        v = V3[dau]; z = zon(v['d']); e = np.abs(v['hB'] - v['hA']) * 1e3
        for k in range(3): tong['_pre']['e'][k].append(e[z == k])
    sau_pre = (pre[:, 1] > C['mat_y']) & (pre[:, 2] > C['mat_z'] - 0.03)
    rows = []
    for phep in COMBOS:
        PE = pre.copy(); noi = []
        for dau in (1, -1):
            idx, d, ix = near[dau]
            if len(idx) == 0: continue
            dp, w, Dp = ed.dich(pre, idx, d, ix, CS[dau], phep)
            PE[idx] += dp
        mv = np.linalg.norm(PE - pre, axis=1); moved = mv > 1e-9
        reach = 0.0
        for dau in (1, -1):
            idx, d, _ = near[dau]
            r = moved[idx] & (mv[idx] > 5e-5)
            if r.any(): reach = max(reach, float(d[r].max()))
        touched = (moved[e0] | moved[e1]) & ok2
        lipE = np.linalg.norm((PE - pre)[e0] - (PE - pre)[e1], axis=1)[touched] / d_pre[touched]
        lipER = np.linalg.norm((PE - g2)[e0] - (PE - g2)[e1], axis=1)[ok] / dg2[ok]
        n0 = np.cross(pre[T[:, 1]] - pre[T[:, 0]], pre[T[:, 2]] - pre[T[:, 0]]); n1 = np.cross(PE[T[:, 1]] - PE[T[:, 0]], PE[T[:, 2]] - PE[T[:, 0]])
        lat = int(((n0 * n1).sum(1) < 0).sum())
        chi = [ct.cat_ben(PE, dm, da['B'], 'B', dau) for dau in (1, -1)]
        key = '%s_%g_%g_%g' % phep + ('' if EAR == 'tp' else '@' + EAR)
        row = dict(id=id_, combo=key, cat_dac=int(sum(x['cat_dac'] for x in chi)), chim_n=int(sum(x['chim_n'] for x in chi)), chim_ge3=int(sum(x['chim_ge3'] for x in chi)),
                   chim_max=float(max(x['chim_max_mm'] for x in chi)), n_doi=int(moved.sum()), lat=lat, lipE_max=float(lipE.max()) if len(lipE) else 0.0,
                   lipER_max=float(lipER.max()), front_max=float(mv[sau_pre].max() * 1e3), front_n=int((mv[sau_pre] > 1e-9).sum()), reach=reach * 1e3)
        g_ = tong.setdefault(key, dict(mv=[], lipE=[], lipER=[], e=[[], [], []], dself=[]))
        g_['mv'].append(mv[moved] * 1e3); g_['lipE'].append(lipE); g_['lipER'].append(lipER)
        for dau in (1, -1):
            v = V3[dau]
            if len(v['s']) == 0: continue
            m = moved[v['s']]; hB = v['hB'].copy()
            if m.any(): hB[m] = kd.co_dau(PE[v['s'][m]], da['B']['V'], da['B']['Th'], dau)
            z = zon(v['d']); e = np.abs(hB - v['hA']) * 1e3
            for k in range(3): g_['e'][k].append(e[z == k])
            g_['dself'].append(np.abs(hB - v['hB'])[z == 2] * 1e3)
        if id_ in NHE:
            row['tho'] = int(sum(mn.mot(PE, dm, da['B'], dau, 'B')[0][1] for dau in (1, -1)))
        rows.append(row)
    if id_ in NHE:
        rows.append(dict(id=id_, combo='pre_tho_nong', tho=int(sum(mn.mot(pre, dm, da['B'], dau, 'B')[0][1] for dau in (1, -1)))))
    return rows


def q3(x):
    return [float(np.median(x)), float(np.percentile(x, 90)), float(x.max())] if len(x) else [0.0, 0.0, 0.0]


if __name__ == '__main__':
    ids = sys.argv[1:] or dl.ds_tat_ca(); tong = {}
    f = open(os.path.join(OD, 'e_chay%s.tsv' % HAU if not sys.argv[1:] else 'e_chay_thu.tsv'), 'w', encoding='utf-8')
    for i, id_ in enumerate(ids):
        t0 = time.time()
        for r in mot(id_, tong): f.write(json.dumps(r) + '\n')
        f.flush(); print(i + 1, id_, '%.1fs' % (time.time() - t0), flush=True)
    cat = lambda xs: np.concatenate(xs) if xs else np.zeros(0)
    out = dict(_pre=dict(e=[q3(cat(a)) + [int(len(cat(a)))] for a in tong['_pre']['e']]))
    for k, g in tong.items():
        if k == '_pre': continue
        mv, lE, lER = cat(g['mv']), cat(g['lipE']), cat(g['lipER'])
        out[k] = dict(mv=q3(mv), lipE=[float(lE.max()), float(np.percentile(lE, 99))] if len(lE) else [0, 0], lipER=[float(lER.max()), float(np.percentile(lER, 99))],
                      e=[q3(cat(a)) + [int(len(cat(a)))] for a in g['e']], dself=q3(cat(g['dself'])))
    json.dump(out, open(os.path.join(OD, 'e_tong%s.json' % (HAU if not sys.argv[1:] else '_thu')), 'w'), indent=1)
