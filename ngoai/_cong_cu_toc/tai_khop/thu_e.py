"""VIEC 3: ap E(p) = p + w(p) (S(p) - p) len giai doan pre cua 67 kieu; do bang bo dem cu (goc_tai/cat_tai.py).
Goi: python -I thu_e.py [id ...]  -> _log/dot_1812i/tai_khop/thu_e.tsv + thu_e_tong.json"""
import os, sys, json, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import chung as c, toc_tai as tt, cat_tai as ct, mat_nhin as mn, du_lieu as dl, bang_xt as bx

COMBOS = [('v_co_yz_x_tinh_tien', 5, 30), ('v_co_yz_x_tinh_tien', 5, 45), ('v_co_yz_x_tinh_tien', 10, 60),
          ('iv_afin_ICP', 5, 45), ('iv_afin_ICP', 10, 60), ('i_tinh_tien', 5, 45), ('ii_co_deu', 5, 45), ('iii_co_3_truc', 5, 45)]
if os.environ.get('E_COMBOS'):
    COMBOS = [(a, int(b), int(d)) for a, b, d in json.loads(os.environ['E_COMBOS'])]
HAU = os.environ.get('E_HAU', '')
NHE = ['mh_elvs_short_side_do', 'mh_culturalibre_hair_14', 'mh_o4saken_curly01', 'mh_o4saken_chinesebob01', 'mh_elvs_lara_hair',
       'mh_culturalibre_hair_05', 'mh_elvs_grump_hair', 'mh_punkduck_alpha7_long2', 'mh_o4saken_long01', 'mh_elvs_braided_rows']
MH = json.load(open(os.path.join(c.OD, 'mo_hinh.json')))
da = tt.da_tai(); B = c.bang(); C = c.C; O = c.O
DEN = {d: c.mau(c.tai_tri('A', d, 'pre'), 12000, 9)[0] for d in (1, -1)}
SIDE = {1: '+x', -1: '-x'}


def tron_w(d, r0, D):
    t = np.clip((d - r0) / D, 0, 1)
    return 1 - t * t * (3 - 2 * t)


def canh(T):
    e = np.concatenate([T[:, [0, 1]], T[:, [1, 2]], T[:, [2, 0]]]); e.sort(1)
    return np.unique(e, axis=0)


def tren_da(P):
    """Do cao tren da B (m) theo bang dung lai: |p-O| - (r_A tron + delta tron)."""
    v = P - O; r = np.linalg.norm(v, axis=1); h = v / np.maximum(r, 1e-9)[:, None]
    ra, de, _ = bx.tra(B, h)
    return r - (ra + de)


def dung_E(pre, ten, r0, D, near):
    """Tra (PE, w) voi near = {dau: (idx, d)}."""
    PE = pre.copy(); W = np.zeros(len(pre))
    for dau in (1, -1):
        idx, d = near[dau]
        if len(idx) == 0:
            continue
        m = MH['%s_pre_%s' % (SIDE[dau], ten)]
        M, t = np.array(m['M']), np.array(m['t'])
        w = tron_w(d, r0 * 1e-3, D * 1e-3)
        p = pre[idx]
        PE[idx] = p + w[:, None] * (p @ M.T + t - p)
        W[idx] = w
    return PE, W


def mot(id_, tong):
    dm = tt.nap(id_); T = dm['T']
    pre, g2 = dl.toc(id_, 'pre'), dl.toc(id_, 'g2')
    E = canh(T); e0, e1 = E[:, 0], E[:, 1]
    dg2 = np.linalg.norm(g2[e0] - g2[e1], axis=1); ok = dg2 > 2e-4
    ldR = np.linalg.norm((pre - g2)[e0] - (pre - g2)[e1], axis=1)[ok] / dg2[ok]
    tong['lipR_max'] = max(tong.get('lipR_max', 0), ldR.max())
    near = {}
    Dmax = max(c_[2] for c_ in COMBOS) * 1e-3
    for dau in (1, -1):
        P = DEN[dau]; lo, hi = P.min(0) - Dmax, P.max(0) + Dmax
        idx = np.nonzero(np.all((pre >= lo) & (pre <= hi), 1) & (dau * pre[:, 0] > 0))[0]
        d, _ = c.gan_nhat(pre[idx], P, 400) if len(idx) else (np.zeros(0), None)
        near[dau] = (idx, d)
    rows = []
    hP = tren_da(pre)
    sau_pre = (pre[:, 1] > C['mat_y']) & (pre[:, 2] > C['mat_z'] - 0.03)
    for (ten, r0, D) in COMBOS:
        PE, W = dung_E(pre, ten, r0, D, near)
        mv = np.linalg.norm(PE - pre, axis=1); moved = mv > 1e-9
        dE = ct_ = None
        d_pre = np.linalg.norm(pre[e0] - pre[e1], axis=1); ok2 = d_pre > 2e-4
        touched = (moved[e0] | moved[e1]) & ok2
        lipE = np.linalg.norm((PE - pre)[e0] - (PE - pre)[e1], axis=1)[touched] / d_pre[touched]
        lipER = np.linalg.norm((PE - g2)[e0] - (PE - g2)[e1], axis=1)[ok] / dg2[ok]
        n0 = np.cross(pre[T[:, 1]] - pre[T[:, 0]], pre[T[:, 2]] - pre[T[:, 0]]); n1 = np.cross(PE[T[:, 1]] - PE[T[:, 0]], PE[T[:, 2]] - PE[T[:, 0]])
        lat = int(((n0 * n1).sum(1) < 0).sum())
        cat = sum(ct.cat_ben(PE, dm, da['B'], 'B', dau)['cat_dac'] for dau in (1, -1))
        chi = [ct.cat_ben(PE, dm, da['B'], 'B', dau) for dau in (1, -1)]
        hE = tren_da(PE)
        gan = moved & (np.abs(hP) <= 0.020)
        dh = np.abs(hE - hP)[gan]
        vung = gan & (W < 1.0 - 1e-9)    # vung tat dan (ngoai loi tai)
        row = dict(id=id_, combo='%s_%d_%d' % (ten, r0, D), cat_dac=int(cat), chim_n=int(sum(x['chim_n'] for x in chi)), chim_ge3=int(sum(x['chim_ge3'] for x in chi)),
                   chim_max=float(max(x['chim_max_mm'] for x in chi)), n_doi=int(moved.sum()), lat=lat, lipE_max=float(lipE.max()) if len(lipE) else 0.0,
                   lipER_max=float(lipER.max()), front_max=float(mv[sau_pre].max() * 1e3), front_n=int((mv[sau_pre] > 1e-9).sum()))
        tong.setdefault(row['combo'], dict(mv=[], dh=[], dhv=[], lipE=[], lipER=[]))
        g = tong[row['combo']]
        g['mv'].append(mv[moved] * 1e3); g['dh'].append(dh * 1e3); g['dhv'].append(np.abs(hE - hP)[vung] * 1e3); g['lipE'].append(lipE); g['lipER'].append(lipER)
        if id_ in NHE:
            row['tho'] = int(sum(mn.mot(PE, dm, da['B'], dau, 'B')[0][1] for dau in (1, -1)))
        rows.append(row)
    if id_ in NHE:
        for dau in (1, -1):
            pass
        rows.append(dict(id=id_, combo='pre_tho_nong', tho=int(sum(mn.mot(pre, dm, da['B'], dau, 'B')[0][1] for dau in (1, -1)))))
    return rows


if __name__ == '__main__':
    ids = sys.argv[1:] or dl.ds_tat_ca()
    tong = {}
    f = open(os.path.join(c.OD, 'thu_e%s.tsv' % HAU if not sys.argv[1:] else 'thu_e_thu.tsv'), 'w', encoding='utf-8')
    for i, id_ in enumerate(ids):
        t0 = time.time()
        for r in mot(id_, tong):
            f.write(json.dumps(r) + '\n')
        f.flush()
        print(i + 1, id_, '%.1fs' % (time.time() - t0), flush=True)
    out = {}
    cat = lambda xs: np.concatenate(xs) if xs else np.zeros(0)
    for k, g in tong.items():
        if k == 'lipR_max':
            out[k] = g; continue
        q = lambda x: [float(np.median(x)), float(np.percentile(x, 90)), float(x.max())] if len(x) else [0, 0, 0]
        mv, dh, dhv, lE, lER = (cat(g[n]) for n in ('mv', 'dh', 'dhv', 'lipE', 'lipER'))
        out[k] = dict(mv=q(mv), n_mv=len(mv), dh=q(dh), n_dh=len(dh), dhv=q(dhv), n_dhv=len(dhv), lipE=[float(lE.max()), float(np.percentile(lE, 99))] if len(lE) else [0, 0], lipER=[float(lER.max()), float(np.percentile(lER, 99))])
    json.dump(out, open(os.path.join(c.OD, 'thu_e_tong%s.json' % HAU if not sys.argv[1:] else 'thu_e_tong_thu.json'), 'w'), indent=1)
