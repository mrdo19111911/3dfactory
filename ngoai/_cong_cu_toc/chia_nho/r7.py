"""Thuoc (c)(h) cho G-10 R7 tren xuat8 (toc_goc_lo voi GOC_LO_RA=.../day_mat/xuat8). python -I r7.py <ra.tsv> [id ...]
Moc 'khong dao' = <id>.in.f32 (hinh vao day_mat, tam giac goc t.u32); hinh sau = s2 (sau chia + nang, tam giac t2.u32, cha = goc.u32,
uv = uv2.f32 cua kho). K2 do tren s2 va tren s3 (hinh kho hien = s2 + nang nen)."""
import os, sys, time
D = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, D)
sys.path.insert(0, os.path.join(D, '..', 'goc_lo'))
import numpy as np
import du_lieu as dl
dl.THU_MUC = os.path.normpath(os.path.join(D, '..', '..', '..', '_log', 'dot_1812i', 'day_mat', 'xuat8'))
_toc = dl.toc
dl.toc = lambda i, g: _toc(i, 'in') if g == 's3' else _toc(i, g)
import thuoc as th

COT = ['id', 'K2_s2', 'K2_s3', 'K2_in', 'dao_S', 'dao_T', 'dao_S05', 'dao_T05', 'dinh_them', 'tam_them', 'dinh_doi', 'doi_max_mm', 'lat', 'giay']


def f32(id_, ten, k=3):
    return np.fromfile(os.path.join(dl.THU_MUC, '%s.%s' % (id_, ten)), '<f4').reshape(-1, k).astype(np.float64)


def u32(id_, ten, k):
    return np.fromfile(os.path.join(dl.THU_MUC, '%s.%s' % (id_, ten)), '<u4').reshape(-1, k).astype(np.int64)


def mot(id_, chung):
    t0 = time.time()
    k = th.Kieu(id_, chung)
    V, V3, T, cha = f32(id_, 's2.f32'), f32(id_, 's3.f32'), u32(id_, 't2.u32', 3), u32(id_, 'goc.u32', 1)[:, 0]
    uv = f32(id_, 'uv2.f32', 2) if os.path.getsize(os.path.join(dl.THU_MUC, id_ + '.uv2.f32')) else k.uv0
    cp = u32(id_, 'cha.u32', 2)
    V1 = k.V0.copy()
    if len(cp):
        V1 = np.vstack([V1, np.zeros((len(cp), 3))])
        for i, (a, b) in enumerate(cp):
            V1[len(k.V0) + i] = (V1[a] + V1[b]) * 0.5
    assert len(V1) == len(V) == len(V3) and len(uv) == len(V), id_
    y = np.linalg.norm(V - V1, axis=1)
    doi = y > 1e-9
    doi_tam = doi[T].any(1)
    fl = 0
    if doi_tam.any():
        P0 = k.V0[k.T0[cha[doi_tam]]]
        P1 = V[T[doi_tam]]
        n0 = np.cross(P0[:, 1] - P0[:, 0], P0[:, 2] - P0[:, 0])
        n1 = np.cross(P1[:, 1] - P1[:, 0], P1[:, 2] - P1[:, 0])
        fl = int(((n0 * n1).sum(1) < 0).sum())
    dao = k.dao(V, T, uv, cha, doi_tam)
    return dict(id=id_, K2_s2='%.3f' % k.k2(V, T, uv), K2_s3='%.3f' % k.k2(V3, T, uv), K2_in='%.3f' % k.k2(k.V0, k.T0, k.uv0),
                dao_S='%.0f' % dao['S'], dao_T='%.0f' % dao['T'], dao_S05='%.0f' % dao['S05'], dao_T05='%.0f' % dao['T05'],
                dinh_them=len(cp), tam_them=len(T) - k.nt0, dinh_doi=int(doi.sum()), doi_max_mm='%.2f' % (y.max() * 1e3), lat=fl,
                giay='%.1f' % (time.time() - t0))


if __name__ == '__main__':
    ra = sys.argv[1]
    ids = sys.argv[2:] or dl.ds_tat_ca()
    chung = th.Chung()
    with open(ra, 'w', encoding='utf-8') as f:
        f.write('\t'.join(COT) + '\n')
        for id_ in ids:
            try:
                r = mot(id_, chung)
                f.write('\t'.join(str(r[c]) for c in COT) + '\n'); f.flush()
                print(id_, 'K2', r['K2_s2'], r['K2_s3'], 'S', r['dao_S'], 'T', r['dao_T'], '+d', r['dinh_them'], 'lat', r['lat'], flush=True)
            except Exception as e:
                import traceback; traceback.print_exc()
                print(id_, 'LOI', repr(e)[:200], flush=True)
