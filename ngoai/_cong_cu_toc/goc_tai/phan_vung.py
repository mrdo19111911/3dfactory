"""Cat tren B: tam giac toc cat phan tai B NAM TRONG dien tich tai A (chong nhau) hay phan CHI CO o B (ngoai dau vet tai A)?
Dau vet tai A = mask anh ben cua A (khung B). Giai doan g2 va s3. -> phan_vung.tsv"""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import toc_tai as tt, giao_tt as gt, cat_tai as ct, du_lieu as dl

da = tt.da_tai()
od = os.path.join(dl.THU_MUC, '..', 'goc_tai')


def mot(id_, dm):
    res = {}
    for g in ('g2', 's3'):
        P = tt.toc_gd(id_, g)
        for dau in (1, -1):
            r = da['B']['tai'][dau]; rA = da['A']['tai'][dau]
            V, Tg = da['B']['V'], da['B']['T'][r['tg']]
            S = V[Tg]
            lo, hi = ct._vung(r, dau)
            H = P[dm['T']]
            ok = (dau * H[:, :, 0].max(1) > 0.03) & (H[:, :, 1].max(1) >= lo[0]) & (H[:, :, 1].min(1) <= hi[0]) & (H[:, :, 2].max(1) >= lo[1]) & (H[:, :, 2].min(1) <= hi[1])
            hid = np.nonzero(ok)[0]
            si, hi_ = gt.giao_nhau(S, H[hid]) if len(hid) else (np.zeros(0, int), np.zeros(0, int))
            c = S.mean(1)
            L = r['L']
            i = np.clip(((L.y0 - c[:, 1]) / L.b).astype(int), 0, L.ni - 1); j = np.clip(((c[:, 2] - L.z0) / L.b).astype(int), 0, L.nj - 1)
            tren_A = rA['mask'][i, j]
            th = hid[hi_] if len(hi_) else np.zeros(0, int)
            dac = dm['dac'][th]
            a = set(th[dac & tren_A[si]].tolist()); b = set(th[dac & ~tren_A[si]].tolist())
            res[(g, dau)] = (len(a - b), len(b - a), len(a & b))  # chi qua phan chong, chi qua phan B-rieng, ca hai
    return res


if __name__ == '__main__':
    ids = sys.argv[1:] or dl.ds_tat_ca()
    with open(os.path.join(od, 'phan_vung.tsv'), 'w', encoding='utf-8') as f:
        f.write('id\tgd\tchi_chong\tchi_B_rieng\tca_hai\n')
        for id_ in ids:
            r = mot(id_, tt.nap(id_))
            for g in ('g2', 's3'):
                v = [sum(r[(g, d)][k] for d in (1, -1)) for k in range(3)]
                f.write('%s\t%s\t%d\t%d\t%d\n' % (id_, g, *v))
            f.flush()
