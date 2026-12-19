"""A6: thu tu lop truoc / sau nang tai cac tia 'top doi'; tren dau mau A. python -I a6.py <id>"""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import co_so as cs
from co_so import dl, tia

def tia_da(L, V, Tt):
    hd = tia.giao(L, V, Tt); t = np.full(len(L.o), np.inf)
    np.minimum.at(t, hd[:, 0].astype(np.int64), hd[:, 1]); return t

def tra(h, key_mul):
    """dict (r*key+tg) -> t cho cac giao dac."""
    return dict(zip((h['all_r'] * key_mul + h['all_tg']).tolist(), h['all_t'].tolist()))

def chay(id_, y0=1.52, y1=1.80, x=0.12, b=0.0005, ghi=True):
    a, s, T, uv = cs.hinh(id_)
    ga = dl.toc(id_, 'g')            # tren dau mau A (sau ma tran)
    G, H, A, tb = cs.anh(id_)
    z = np.load(os.path.join(cs.RA, 'a1_%s.npz' % id_))
    L = tia.TrucGiao(cs.C['O'], x_ban=x, y_tren=y1, y_duoi=y0, buoc=b)
    VdB, TdB = dl.da(1); VdA, TdA = dl.da(0)
    tdB = tia_da(L, VdB, TdB); tdA = tia_da(L, VdA, TdA)
    nt = len(T)
    hB = cs.tren_cung(L, a, T, uv, H); hS = cs.tren_cung(L, s, T, uv, H); hA = cs.tren_cung(L, ga, T, uv, H)  # kB.. gom ca giao duoi da (de do cao)
    kB, kS, kA = tra(hB, nt), tra(hS, nt), tra(hA, nt)
    TGs, TGt = z['tg_s'], z['tg_t']; tam_nang = z['tam_nang']
    n = len(L.o)
    doi = np.nonzero((TGs != TGt) & (TGs >= 0) & np.isfinite(tdB))[0]
    X = TGs[doi]; Y = TGt[doi]
    hs = lambda t, td: (td - t) * 1e3       # cao tren da (mm) doc theo tia; duong = tren da
    rows = []
    for r, x_, y_ in zip(doi, X, Y):
        xb = kB.get(int(r) * nt + int(x_), np.nan); xs = kS.get(int(r) * nt + int(x_), np.nan)
        xa = kA.get(int(r) * nt + int(x_), np.nan)
        yb = kB.get(int(r) * nt + int(y_), np.nan) if y_ >= 0 else np.nan
        ys = kS.get(int(r) * nt + int(y_), np.nan) if y_ >= 0 else np.nan
        ya = kA.get(int(r) * nt + int(y_), np.nan) if y_ >= 0 else np.nan
        rows.append((r, x_, y_, hs(xb, tdB[r]), hs(xs, tdB[r]), hs(xa, tdA[r]), hs(yb, tdB[r]), hs(ys, tdB[r]), hs(ya, tdA[r])))
    R = np.array(rows, float)
    if len(R) == 0:
        print(id_, 'khong co tia doi'); return None
    r, x_, y_, hxb, hxs, hxa, hyb, hys, hya = R.T
    co_y = y_ >= 0
    print(id_, 'tia doi tam giac top (Q nang): %d = %.0f mm2' % (len(R), len(R) * 0.25))
    print('  A) truoc nang khong co lop nao tren cung (X chim duoi da => thung): %d (%.0f%%)' % ((~co_y).sum(), 100 * (~co_y).mean()))
    print('  B) truoc nang co lop Y tren cung (X o duoi Y hoac cung vi tri): %d (%.0f%%)' % (co_y.sum(), 100 * co_y.mean()))
    m = co_y
    if m.any():
        xs_ = hxs[m]; ys_ = hys[m]; xb_ = hxb[m]; yb_ = hyb[m]
        ok0 = np.isfinite(xb_) & np.isfinite(yb_) & np.isfinite(xs_) & np.isfinite(ys_)
        inv = ok0 & (xb_ < yb_ - 1e-6) & (xs_ > ys_ + 1e-6)   # truoc: X thap hon Y; sau: X cao hon Y
        print('  B: DAO THU TU (truoc X thap hon Y, sau X cao hon Y): %d / %d (%.0f%%)' % (inv.sum(), ok0.sum(), 100 * inv.sum() / max(ok0.sum(), 1)))
        print('     cao X truoc/sau (mm, so voi da B) tv %.2f / %.2f ; cao Y truoc/sau tv %.2f / %.2f ; Y co bi nang: %.0f%%' % (np.nanmean(xb_), np.nanmean(xs_), np.nanmean(yb_), np.nanmean(ys_), 100 * tam_nang[y_[m].astype(int)].mean()))
        print('     X - Y truoc nang: tv %.2f mm (p10 %.2f p90 %.2f) ; sau nang: tv %.2f mm' % (np.nanmean(xb_-yb_), *np.nanpercentile(xb_-yb_, [10, 90]), np.nanmean(xs_-ys_)))
        ok = np.isfinite(xb_) & np.isfinite(yb_)
        print('     (do thieu giao: %d/%d tia khong co giao X hoac Y truoc nang -> bo khoi thong ke dao)' % ((~ok).sum(), m.sum()))
        ma = np.isfinite(hxa[m]) & np.isfinite(hya[m])
        if ma.any():
            xa_, ya_ = hxa[m][ma], hya[m][ma]
            print('     tren dau mau A (goc): X cao hon Y: %d/%d (%.0f%%) ; X-Y tb %.2f mm  => lop tren cung goc cua tia nay la %s' % ((xa_ > ya_).sum(), ma.sum(), 100 * (xa_ > ya_).mean(), (xa_-ya_).mean(), 'X' if (xa_ > ya_).mean() > .5 else 'Y'))
    # tren A: nhung tia doi - lop tren cung tren dau A la gi
    if ghi:
        np.savez_compressed(os.path.join(cs.RA, 'a6_%s.npz' % id_), R=R)
    return R

if __name__ == '__main__':
    chay(sys.argv[1])
