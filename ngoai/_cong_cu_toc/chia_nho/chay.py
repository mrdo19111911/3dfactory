"""Chay V0..V5 tren cac kieu toc; ghi TSV (them dong). python -I chay.py <ra.tsv> [id ...]  (mac dinh 67 kieu)
V0 s3 | V1 nang thuan (xuat5) | V2 R6b (xuat7) | V3 chia + nang khong chan lop | V4 chia + nang + khong vuot lop tren | V5 = V4 voi nguong chia 5 mm"""
import os, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import thuoc as th, da_kc, chia as ch, nang as ng
from thuoc import dl

R = os.path.normpath(os.path.join(th.D, '..', '..', '..', '_log', 'dot_1812i'))
NPZ = os.path.join(R, 'chia_nho', 'npz')
COT = ['id', 'bt', 'K2', 'dao_S', 'dao_T', 'dao_S05', 'dao_T05', 'dinh', 'tam', 'dinh_them', 'tam_them', 'dinh_doi', 'doi_max_mm', 'dinh_chan', 'lat', 'chia_tam', 'xuyen', 'xa', 'giay']


def hinh_cu(id_, ten, k):
    V = np.fromfile(os.path.join(R, 'day_mat', ten, id_ + '.s3.f32'), '<f4').reshape(-1, 3).astype(np.float64)
    return V, k.T0, k.uv0, np.arange(k.nt0), np.zeros(len(V)), dict(chan=0, xa=0, chia=0, xuyen=0)


def hinh_chia(k, da, nguong, cap, sel):
    V, T, uv = k.V0, k.T0, k.uv0
    V1, T1, uv1, cha, wid, _ = ch.chia(V, T, uv, sel, nguong)
    V2, ylift, info = ng.nang_dinh(V1, T1, uv1, cha, wid, da, cap)
    return V2, T1, uv1, cha, ylift, info, V1, wid


def do(k, V, T, uv, cha, y, info, ten, t0):
    nt0 = k.nt0
    nvo = len(k.V0)
    # dinh doi: theo vi tri
    doi_dinh = y > 1e-9 if len(y) == len(V) else None
    doi_tam = doi_dinh[T].any(1)
    fl = 0
    if doi_tam.any():
        P0 = k.V0[k.T0[cha[doi_tam]]]
        n0 = np.cross(P0[:, 1] - P0[:, 0], P0[:, 2] - P0[:, 0])
        P1 = V[T[doi_tam]]
        n1 = np.cross(P1[:, 1] - P1[:, 0], P1[:, 2] - P1[:, 0])
        fl = int(((n0 * n1).sum(1) < 0).sum())
    k2 = k.k2(V, T, uv)
    dao = k.dao(V, T, uv, cha, doi_tam)
    dich = np.linalg.norm(V - np.vstack([V[:0]] + [V]), axis=1) if False else y
    return dict(id=k.id, bt=ten, K2='%.3f' % k2, dao_S='%.0f' % dao['S'], dao_T='%.0f' % dao['T'], dao_S05='%.0f' % dao['S05'], dao_T05='%.0f' % dao['T05'], dinh=len(V), tam=len(T),
                dinh_them=len(V) - nvo, tam_them=len(T) - nt0, dinh_doi=int(doi_dinh.sum()), doi_max_mm='%.2f' % (y.max() * 1e3),
                dinh_chan=info.get('chan', 0), lat=fl, chia_tam=info.get('chia', 0), xuyen=info.get('xuyen', 0), xa=info.get('xa', 0),
                giay='%.1f' % (time.time() - t0))


def mot(id_, chung, da, f, bts):
    k = th.Kieu(id_, chung)
    nT = k.nt0
    kq = []
    sel, st = ng.chon_chia(k.V0, k.T0, da)
    for bt in bts:
        t0 = time.time()
        if bt == 'V0':
            V, T, uv, cha, y, info = k.V0, k.T0, k.uv0, np.arange(nT), np.zeros(len(k.V0)), {}
        elif bt in ('V1', 'V2'):
            V, T, uv, cha, y, info = hinh_cu(id_, 'xuat5' if bt == 'V1' else 'xuat7', k)
            y = np.linalg.norm(V - k.V0, axis=1)
        else:
            ngu = 0.005 if bt == 'V5' else 0.008
            ng.GAP_CUNG = 0.0 if bt == 'V6' else None
            V, T, uv, cha, y, info, V1, wid = hinh_chia(k, da, ngu, bt != 'V3', sel)
            info = dict(info, chia=st['vong'], xuyen=st['xuyen'])
            if bt == 'V4':
                os.makedirs(NPZ, exist_ok=True)
                np.savez_compressed(os.path.join(NPZ, id_ + '.V4.npz'), V=V.astype('f4'), V1=V1.astype('f4'), T=T, uv=uv.astype('f4'), cha=cha, y=y.astype('f4'))
        r = do(k, V, T, uv, cha, y, info, bt, t0)
        kq.append(r)
        f.write('\t'.join(str(r[c]) for c in COT) + '\n'); f.flush()
        print(id_, bt, 'K2', r['K2'], 'S', r['dao_S'], r['dao_S05'], 'T', r['dao_T'], r['dao_T05'], '+d', r['dinh_them'], '+t', r['tam_them'], 'doi_max', r['doi_max_mm'], 'chan', r['dinh_chan'], r['giay'] + 's', flush=True)
    return kq


if __name__ == '__main__':
    ra = sys.argv[1]
    ids = sys.argv[2:] or dl.ds_tat_ca()
    bts = os.environ.get('BT', 'V0,V1,V2,V3,V4,V5,V6').split(',')
    chung = th.Chung()
    Vd, Td = dl.da(3)
    da = da_kc.Da(Vd, Td, th.C['O'])
    nov = not os.path.exists(ra)
    with open(ra, 'a', encoding='utf-8') as f:
        if nov:
            f.write('\t'.join(COT) + '\n')
        for i, id_ in enumerate(ids):
            try:
                mot(id_, chung, da, f, bts)
            except Exception as e:
                import traceback; traceback.print_exc()
                print(id_, 'LOI', repr(e)[:200], flush=True)
