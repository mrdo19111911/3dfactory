"""Loi 2 (gay): mep duoi toc o gay theo tung cot (nhin truc giao tu sau, 1 mm), cac giai doan 0..3;
tach do doi cua dinh vung gay theo buoc (dy, xuyen tam, day_va_do, muc nen); do gian tam giac; do phu khi ve o xa
(alpha mipmap theo rho nhu toc.wgsl). Ghi _log/dot_1812i/goc_lo/gay_<id>.txt."""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import du_lieu as dl, tia, phan_loai as pl, do_them as dt

C = dl.chung()
X_GAY = 0.040  # |x| <= 40 mm: bo cac lon toc ben tai


def mep(ma, L, y_tren_o):
    """Moi cot |x| <= X_GAY: (y_dac = thap nhat ma tu dinh toc xuong lien tuc la toc, y_thap = diem toc thap nhat)."""
    M = ma.reshape(L.ni, L.nj)
    cot = np.nonzero(np.abs(L.X[0]) <= X_GAY)[0]
    yd, yt, lo = [], [], []
    for j in cot:
        c = M[:, j]
        toc = np.nonzero(c == 1)[0]
        if len(toc) == 0:
            continue
        i0 = toc[0]
        k = i0
        while k + 1 < L.ni and c[k + 1] == 1:
            k += 1
        yd.append(L.Y[k, j])
        yt.append(L.Y[toc[-1], j])
        lo.append(c[k + 1:toc[-1] + 1])
    lo = np.concatenate(lo) if lo else np.zeros(0, np.int8)
    return np.array(yd), np.array(yt), lo


def phu_xa(r, T, uv, a, V, L):
    """Ty le da con thay qua toc khi ve o xa: tich (1 - alpha_thay) cua cac giao toc dung truoc da."""
    rho = dt.rho_tam_giac(V, T, uv, a.shape[::-1]) if a is not None else np.ones(len(T))
    ht = r['ht']
    at = dt.alpha_thay(ht, T, uv, a, rho)
    ri = ht[:, 0].astype(np.int64)
    truoc = ht[:, 1] < r['t_da'][ri]
    thay = np.ones(len(L.o))
    np.multiply.at(thay, ri[truoc], 1 - np.clip(at[truoc], 0, 1))
    return thay, rho


def mot_kieu(id_):
    T, uv, a, m = dl.toc_chung(id_)
    out = ['# %s gay (|x| <= %.0f mm), y tinh tu mat B (y %.4f); O.y - mat_y = %.1f mm' % (id_, X_GAY * 1e3, C['mat_y'], (C['O'][1] - C['mat_y']) * 1e3)]
    out.append('gd\ty_dac tv/p10/p90 (mm)\ty_thap tv\tdai rang cua tv/p90/max\t%da trong dai rang (K1/K2/K3)\tda thay o xa trong dai rang tv\trho tg dai rang tv')
    L = tia.TrucGiao(C['O'], y_duoi=1.45)
    for gd in range(4):
        V = dl.toc(id_, gd)
        Vd, Td = dl.da(gd)
        r = pl.phan_loai(L, V, T, uv, a, Vd, Td)
        yd, yt, lo = mep(r['ma'], L, C['O'][1])
        f = lambda y: (y - C['mat_y']) * 1e3
        rc = (yd - yt) * 1e3
        nlo = max(len(lo), 1)
        k = [100.0 * np.count_nonzero(lo == c) / nlo for c in (2, 3, 4)]
        thay, rho = phu_xa(r, T, uv, a, V, L)
        # dai rang cua: cac o giua y_thap va y_dac cua cot
        M = np.zeros((L.ni, L.nj), bool)
        cot = np.nonzero(np.abs(L.X[0]) <= X_GAY)[0]
        for j, (a_, b_) in zip(cot, zip(yd, yt)):
            M[:, j] = (L.Y[:, j] < a_) & (L.Y[:, j] >= b_)
        M = M.ravel()
        tg = r['tg_dac'][M & (r['tg_dac'] >= 0)]
        out.append('%d\t%.1f / %.1f / %.1f\t%.1f\t%.1f / %.1f / %.1f\t%.1f (%.1f/%.1f/%.1f)\t%.2f\t%.2f' % (
            gd, np.median(f(yd)), np.percentile(f(yd), 10), np.percentile(f(yd), 90), np.median(f(yt)), np.median(rc), np.percentile(rc, 90), rc.max(),
            sum(k), k[0], k[1], k[2], np.median(thay[M]) if M.any() else np.nan, np.median(rho[tg]) if len(tg) else np.nan))
    out += tach_doi(id_, T)
    s = '\n'.join(out) + '\n'
    open(os.path.join(dl.THU_MUC, 'gay_%s.txt' % id_), 'w', encoding='utf-8').write(s)
    print(s)


def tach_doi(id_, T):
    """Dinh vung gay (theo gd 0: sau O, |x| <= 40 mm, y < O.y - 40 mm): tach do doi theo buoc."""
    g, g2, pre, s1, s2, s3 = (dl.toc(id_, k) for k in ('g', 'g2', 'pre', 's1', 's2', 's3'))
    x = dl.xt(id_)
    O = C['O']
    sel = (g[:, 2] < O[2]) & (np.abs(g[:, 0]) <= X_GAY) & (g[:, 1] < O[1] - 0.040)
    out = ['vung gay: %d dinh (y gd0 tu %.1f den %.1f mm so voi mat B)' % (sel.sum(), (g[sel, 1].min() - C['mat_y']) * 1e3, (g[sel, 1].max() - C['mat_y']) * 1e3)]
    if not sel.any():
        return out
    q = lambda v: '%.2f/%.2f/%.2f' % (np.percentile(v, 10), np.median(v), np.percentile(v, 90))
    mm = lambda d: d[sel] * 1e3
    out.append('buoc\t|doi| p10/tv/p90 mm\tdoi y p10/tv/p90 mm\tso dinh doi > 0.01 mm')
    for ten, d in (('G5b: day (s1-g)', s1 - g), ('G9: dy (g2-g)', g2 - g), ('G9: xuyen tam (pre-g2)', pre - g2), ('G9: day (s2-pre)', s2 - pre), ('muc nen (s3-s2)', s3 - s2), ('tong G9 (s3-g)', s3 - g), ('G9 - G5b (s3-s1)', s3 - s1)):
        n = np.linalg.norm(mm(d), axis=1)
        out.append('%s\t%s\t%s\t%d' % (ten, q(n), q(mm(d)[:, 1]), np.count_nonzero(n > 0.01)))
    w = np.where(np.abs(x[sel, 1]) > 1e-9, x[sel, 0] / np.where(np.abs(x[sel, 1]) > 1e-9, x[sel, 1], 1), 0)
    hy = -(g2[sel] - O)[:, 1] / np.linalg.norm(g2[sel] - O, axis=1)
    out.append('xuyen tam vung gay: w p10/tv/p90 %s; de (mm) %s; c %s; r - rA (mm) %s; -h.y %s (tat dan tu 0.60 toi 0.85)' % (
        q(w), q(x[sel, 1] * 1e3), q(x[sel, 2]), q(x[sel, 3] * 1e3), q(hy)))
    # do gian canh tam giac vung gay
    tsel = np.all(sel[T], 1)
    for ten, V in (('s1', s1), ('s2', s2)):
        e0 = np.concatenate([np.linalg.norm(g[T[tsel, i]] - g[T[tsel, (i + 1) % 3]], axis=1) for i in range(3)])
        e1 = np.concatenate([np.linalg.norm(V[T[tsel, i]] - V[T[tsel, (i + 1) % 3]], axis=1) for i in range(3)])
        k = e1[e0 > 1e-5] / e0[e0 > 1e-5]
        out.append('gian canh %s/g vung gay: p1 %.3f tv %.3f p99 %.3f max %.3f' % (ten, np.percentile(k, 1), np.median(k), np.percentile(k, 99), k.max()))
    return out


if __name__ == '__main__':
    for id_ in sys.argv[1:]:
        mot_kieu(id_)
