"""Phan tich chi tiet cho cac kieu (tham so dong lenh), giai doan 0..3:
- tia xuyen tam (1 do, theta <= 125, psi +-90) va truc giao tu sau (1 mm): phan loai K1/K2/K3, ban do PNG;
- mien: SO = theta <= 85, |psi| <= 70 (nua sau so, bo vung tai); GAY = 90 < theta <= 125, |psi| <= 40;
- vung loi 1: hop (theta, psi) bao cac tia K2 trong SO o moi giai doan (+3 do);
- chi tiet K2: do chim, canh dai nhat, khoang ho dinh-da; ty le "ca 3 dinh tren da" (day cung lom).
Ghi ra _log/dot_1812i/goc_lo/chi_tiet_<id>.txt."""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import du_lieu as dl, tia, phan_loai as pl, do_them as dt

C = dl.chung()
RA = os.path.join(dl.THU_MUC, 'ban_do')
os.makedirs(RA, exist_ok=True)
BK = {}


def bk(gd):
    k = 0 if gd == 0 else 1
    if k not in BK:
        BK[k] = dt.BanKinhDa(C['O'], *dl.da(gd))
    return BK[k]


def pct(x, q):
    return np.percentile(x, q) if len(x) else float('nan')


def chi_tiet_k2(r, L, mask, V, T, gd):
    """Thong ke K2 tren cac tia `mask`."""
    k2 = mask & (r['ma'] == 3)
    if not k2.any():
        return 'K2: 0 tia'
    sau = (r['t_dac'][k2] - r['t_da'][k2]) * 1e3
    tg = np.unique(r['tg_dac'][k2])
    cd = dt.canh_dai(V, T[tg]) * 1e3
    ho = bk(gd).ho(V[T[tg]].reshape(-1, 3)).reshape(-1, 3) * 1e3
    tren3 = np.all(ho > 0, 1)
    s = 'K2: %d tia; do chim tv %.2f p90 %.2f max %.2f mm; %d tam giac: canh dai nhat tv %.1f p90 %.1f max %.1f mm\n' % (
        k2.sum(), pct(sau, 50), pct(sau, 90), sau.max(), len(tg), pct(cd, 50), pct(cd, 90), cd.max())
    s += '   ho dinh-da cua cac dinh: tv %.2f p10 %.2f min %.2f max %.2f mm; tam giac ca 3 dinh tren da (day cung lom): %d/%d; ca 3 duoi da: %d\n' % (
        pct(ho, 50), pct(ho, 10), ho.min(), ho.max(), tren3.sum(), len(tg), np.all(ho < 0, 1).sum())
    return s


def mot_kieu(id_):
    T, uv, a, m = dl.toc_chung(id_)
    out = ['# %s  (n_dinh %s, nen %s mm, anh %sx%s)' % (id_, m['n_dinh'], m['nen_mm'], m['anh_w'], m['anh_h'])]
    Lx = tia.XuyenTam(C['O'])
    so = (Lx.th.ravel() <= np.radians(85)) & (np.abs(Lx.ps.ravel()) <= np.radians(70))
    gay = (Lx.th.ravel() > np.radians(90)) & (np.abs(Lx.ps.ravel()) <= np.radians(40))
    kq = {}
    for gd in range(4):
        V = dl.toc(id_, gd)
        Vd, Td = dl.da(gd)
        kq[gd] = (V, pl.phan_loai(Lx, V, T, uv, a, Vd, Td))
        pl.anh_ban_do(kq[gd][1]['ma'], Lx.ni, Lx.nj, os.path.join(RA, 'xt_%s_%d.png' % (id_, gd)), 3)
        Lt = tia.TrucGiao(C['O'])
        rt = pl.phan_loai(Lt, V, T, uv, a, Vd, Td)
        pl.anh_ban_do(rt['ma'], Lt.ni, Lt.nj, os.path.join(RA, 'tg_%s_%d.png' % (id_, gd)), 2)
    # vung loi 1 = hop bao K2 trong SO o moi giai doan
    k2 = np.zeros(len(Lx.o), bool)
    for gd in range(4):
        k2 |= so & (kq[gd][1]['ma'] == 3)
    if k2.any():
        th, ps = np.degrees(Lx.th.ravel()[k2]), np.degrees(Lx.ps.ravel()[k2])
        hop = (th.min() - 3, th.max() + 3, ps.min() - 3, ps.max() + 3)
        vung = (np.degrees(Lx.th.ravel()) >= hop[0]) & (np.degrees(Lx.th.ravel()) <= hop[1]) & (np.degrees(Lx.ps.ravel()) >= hop[2]) & (np.degrees(Lx.ps.ravel()) <= hop[3])
        out.append('vung K2 (theta %.0f..%.0f do, psi %.0f..%.0f do; psi > 0 = ben phai nguoi nhin tu sau)' % hop)
    else:
        vung = None
    out.append('gd\tmien\tn\tlo%\tK1%\tK2%\tK3%')
    for gd in range(4):
        r = kq[gd][1]
        for ten, mien in (('SO', so), ('GAY', gay)) + ((('VUNG', vung),) if vung is not None else ()):
            s = pl.thong_ke(r['ma'], mien)
            out.append('%d\t%s\t%d\t%.2f\t%.2f\t%.2f\t%.2f' % (gd, ten, s['n'], s['lo'], s['K1'], s['K2'], s['K3']))
    for gd in range(4):
        V, r = kq[gd]
        out.append('gd %d SO %s' % (gd, chi_tiet_k2(r, Lx, so, V, T, gd).rstrip()))
    # alpha cua toc tai cac tia lo da (K3): phan bo
    for gd in range(4):
        r = kq[gd][1]
        k3 = (r['ma'] == 4) & (so | gay)
        if k3.any():
            ht = r['ht']
            sel = np.isin(ht[:, 0].astype(np.int64), np.nonzero(k3)[0])
            out.append('gd %d K3 (SO+GAY): %d tia; alpha (sau lam sac) cua giao toc tren cac tia nay: tv %.3f p90 %.3f max %.3f' % (
                gd, k3.sum(), pct(r['al'][sel], 50), pct(r['al'][sel], 90), r['al'][sel].max()))
    s = '\n'.join(out) + '\n'
    open(os.path.join(dl.THU_MUC, 'chi_tiet_%s.txt' % id_), 'w', encoding='utf-8').write(s)
    print(s)
    return kq


if __name__ == '__main__':
    for id_ in sys.argv[1:]:
        mot_kieu(id_)
