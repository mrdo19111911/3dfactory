"""Mat nhin tu ben (tia truc giao, luoi 1 mm) tren dien tich vanh tai: che / tho qua toc / de tran. Goi: python -I mat_nhin.py [id ...]
Phan loai moi diem anh cua tai (mask): CHE = co tam giac toc DAC truoc da tai; THO_NONG = toc dac nam sau da tai <= 8 mm;
THO_SAU = toc dac sau da tai 8..40 mm; TOC_KHAC = co toc nhung chi trong suot / dac xa > 40 mm; TRAN = khong co tam giac toc nao tren tia."""
import os, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import toc_tai as tt, tia, tai, du_lieu as dl

NONG, SAU = 0.008, 0.040
TEN = ['che', 'tho_nong', 'tho_sau', 'toc_khac', 'tran']


def mot(P, dm, da, dau, g_ten):
    r = da['tai'][dau]
    L, mask = r['L'], r['mask']
    T = dm['T']
    H = P[T]
    ok = (H[:, :, 1].max(1) >= tai.HOP['y0']) & (H[:, :, 1].min(1) <= tai.HOP['y1']) & (H[:, :, 2].max(1) >= tai.HOP['z0']) & (H[:, :, 2].min(1) <= tai.HOP['z1'])
    hid = np.nonzero(ok)[0]
    n = L.o.shape[0]
    ht = tia.giao(L, P, T[hid]) if len(hid) else np.zeros((0, 5))
    if len(ht):
        ht[:, 2] = hid[ht[:, 2].astype(int)]
    hs = tia.giao(L, da['V'], da['Th'])
    ts = np.full(n, np.inf)
    if len(hs):
        np.minimum.at(ts, hs[:, 0].astype(np.int64), hs[:, 1])
    r_ = ht[:, 0].astype(np.int64) if len(ht) else np.zeros(0, np.int64)
    dac = dm['dac'][ht[:, 2].astype(np.int64)] if len(ht) else np.zeros(0, bool)
    co = np.zeros(n, bool); co[r_] = True
    t_dac_min = np.full(n, np.inf)
    t_sau_min = np.full(n, np.inf)  # toc dac nho nhat nam sau da (t > ts)
    if len(ht):
        np.minimum.at(t_dac_min, r_[dac], ht[dac, 1])
        sau = dac & (ht[:, 1] > ts[r_])
        np.minimum.at(t_sau_min, r_[sau], ht[sau, 1])
    mk = mask.ravel()
    ma = np.full(n, 4, np.int8)
    ma[co] = 3
    gap = t_sau_min - ts
    ma[co & (gap <= SAU)] = 2
    ma[co & (gap <= NONG)] = 1
    ma[co & (t_dac_min < ts - 1e-6)] = 0
    c = np.bincount(ma[mk], minlength=5)
    return c, ma.reshape(L.ni, L.nj)


def mot_kieu(id_, luu_ma=False):
    da = tt.da_tai()
    dm = tt.nap(id_)
    out = []
    for g, ten in (('g', 'A'), ('s3', 'B')):
        P = tt.toc_gd(id_, g)
        for dau in (1, -1):
            c, ma = mot(P, dm, da[ten], dau, ten)
            out.append((id_, g, '+x' if dau == 1 else '-x', c, ma if luu_ma else None))
    return out


if __name__ == '__main__':
    ids = sys.argv[1:] or dl.ds_tat_ca()
    od = os.path.join(dl.THU_MUC, '..', 'goc_tai')
    out = os.path.join(od, 'mat.tsv' if not sys.argv[1:] else 'mat_thu.tsv')
    with open(out, 'w', encoding='utf-8') as f:
        f.write('id\tgd\tben\tn_tai\t' + '\t'.join(TEN) + '\n')
        for i, id_ in enumerate(ids):
            t0 = time.time()
            for (_, g, b, c, _m) in mot_kieu(id_):
                f.write('\t'.join([id_, g, b, str(int(c.sum()))] + [str(int(x)) for x in c]) + '\n')
            f.flush()
            print(i + 1, id_, '%.1fs' % (time.time() - t0), flush=True)
