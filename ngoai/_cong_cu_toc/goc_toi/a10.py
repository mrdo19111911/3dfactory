"""A10: ca lop 67 kieu. Dao thu tu lop do nang, tu sau va tu tren. python -I a10.py [id ...] -> _log/dot_1812i/goc_toi/lop67.tsv"""
import os, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import co_so as cs
from co_so import dl, tia
lin = lambda x: np.where(x <= 0.04045, x/12.92, ((x+0.055)/1.055)**2.4)
lum = lambda c: 0.2126*c[..., 0]+0.7152*c[..., 1]+0.0722*c[..., 2]

class TrucTren:
    """Tia song song -y tu tren xuong; luoi x, z (1 mm)."""
    def __init__(self, O, x_ban=0.14, z_lo=-0.14, z_hi=0.16, buoc=0.001, y0=1.95, y_qua=0.35):
        self.O, self.b = np.asarray(O, float), buoc
        self.ni = int(round((z_hi - z_lo) / buoc)); self.nj = int(round(2 * x_ban / buoc))
        self.x0, self.z0 = x_ban, z_hi
        z = z_hi - (np.arange(self.ni) + 0.5) * buoc; x = x_ban - (np.arange(self.nj) + 0.5) * buoc
        Z, X = np.meshgrid(z, x, indexing='ij'); self.X, self.Z = X, Z
        self.o = np.stack([X, np.full_like(X, y0), Z + O[2]*0], -1).reshape(-1, 3)
        self.d = np.tile([0.0, -1.0, 0.0], (len(self.o), 1))
        self.tmax = np.full(len(self.o), y0 - 1.2)
    def o_cua(self, P):
        a = (self.z0 - P[..., 2]) / self.b; c = (self.x0 - P[..., 0]) / self.b
        return tia._hop(a.min(1), a.max(1), c.min(1), c.max(1), self.ni, self.nj, np.zeros(len(P), bool))

def tda(L, V, Tt):
    hd = tia.giao(L, V, Tt); t = np.full(len(L.o), np.inf)
    np.minimum.at(t, hd[:, 0].astype(np.int64), hd[:, 1]); return t

def mot(id_, L, ten, VdB, TdB, tdB, VdA, TdA, tdA):
    a, s, T, uv = cs.hinh(id_); G, H, A, tb = cs.anh(id_)
    dich = np.linalg.norm(s - a, axis=1); nang_t = (dich[T] > 0).any(1)
    nt = len(T)
    hB = cs.tren_cung(L, a, T, uv, H, t_da=tdB); hS = cs.tren_cung(L, s, T, uv, H, t_da=tdB)
    TGt, Tt_, RGBt = cs.dau_tien(hB); TGs, Ts_, RGBs = cs.dau_tien(hS)
    n = len(L.o)
    # t cua moi (tia, tam giac) truoc nang, mo rong ca duoi da -> dung hits tat ca (all_*)
    key_b = hB['all_r'] * nt + hB['all_tg']; o = np.argsort(key_b); kb = key_b[o]; tb_ = hB['all_t'][o]
    def t_truoc(r, tg):
        k = r * nt + tg; i = np.searchsorted(kb, k); i = np.minimum(i, len(kb) - 1)
        return np.where(kb[i] == k, tb_[i], np.nan)
    X = (TGs >= 0) & nang_t[np.maximum(TGs, 0)] & (TGs != TGt)
    rr = np.nonzero(X)[0]
    A_ = rr[TGt[rr] < 0]            # truoc khong co lop tren cung: lap lo
    Bm = rr[TGt[rr] >= 0]           # truoc co lop Y tren cung
    tx = t_truoc(Bm, TGs[Bm]); ty = Ts_[Bm] * 0 + Tt_[Bm]   # truoc: t cua Y (top truoc), t cua X truoc
    # dao: truoc X sau hon Y (tx > ty) ; sau nang X truoc Y (Ts_ < t cua Y sau nang)
    hS_key = hS['all_r'] * nt + hS['all_tg']; o2 = np.argsort(hS_key); ks = hS_key[o2]; ts_ = hS['all_t'][o2]
    k = Bm * nt + TGt[Bm]; i2 = np.minimum(np.searchsorted(ks, k), len(ks) - 1)
    tys = np.where(ks[i2] == k, ts_[i2], np.nan)
    inv = (tx > ty + 1e-6) & (Ts_[Bm] < tys - 1e-6)
    inv_r = Bm[inv]
    # dong ho: ti le sac do (do sang texel) cua tia dao so voi trung vi mọi tia top (sau nang)
    ok = TGs >= 0
    Ltex = lum(lin(RGBs)); med_all = np.median(Ltex[ok]) if ok.any() else np.nan
    dark = np.median(Ltex[inv_r]) / med_all if len(inv_r) else np.nan
    dark_all = np.median(Ltex[X]) / med_all if X.any() else np.nan
    ar = (L.b * 1e3) ** 2
    ntg_inv = len(np.unique(TGs[inv_r]))
    return dict(ten=ten, nang_dinh=int((dich > 0).sum()), nang_tam=int(nang_t.sum()), top_nang_mm2=ar*int((ok & nang_t[np.maximum(TGs,0)]).sum()),
                doi_mm2=ar*len(rr), lap_lo_mm2=ar*len(A_), dao_mm2=ar*len(inv_r), n_tam_dao=ntg_inv, toi=dark, toi_doi=dark_all,
                ghi_dao_ratio=float(len(inv_r)) / max(len(Bm), 1))

def main(ids):
    VdB, TdB = dl.da(1); VdA, TdA = dl.da(0)
    Ls = {'S': tia.TrucGiao(cs.C['O'], x_ban=0.13, y_tren=1.80, y_duoi=1.30, buoc=0.001), 'T': TrucTren(cs.C['O'])}
    tdb = {k: tda(L, VdB, TdB) for k, L in Ls.items()}
    out = os.path.join(cs.RA, os.environ.get('A10_OUT', 'lop67.tsv'))
    cols = ['id', 'nang_dinh', 'nang_tam']
    with open(out, 'w', encoding='utf-8') as f:
        keys = ['top_nang_mm2', 'doi_mm2', 'lap_lo_mm2', 'dao_mm2', 'n_tam_dao', 'toi', 'toi_doi']
        f.write('\t'.join(cols + [k + '_' + v for v in 'ST' for k in keys]) + '\n')
        for i, id_ in enumerate(ids):
            t0 = time.time()
            try:
                r = {v: mot(id_, Ls[v], v, VdB, TdB, tdb[v], VdA, TdA, None) for v in 'ST'}
            except Exception as e:
                print(id_, 'LOI', repr(e)[:120], flush=True); continue
            f.write('\t'.join([id_, str(r['S']['nang_dinh']), str(r['S']['nang_tam'])] + ['%.4g' % r[v][k] for v in 'ST' for k in keys]) + '\n'); f.flush()
            print(i + 1, id_, 'S dao %.0f mm2 lap_lo %.0f | T dao %.0f lap_lo %.0f | %.0fs' % (r['S']['dao_mm2'], r['S']['lap_lo_mm2'], r['T']['dao_mm2'], r['T']['lap_lo_mm2'], time.time() - t0), flush=True)

if __name__ == '__main__':
    ids = sys.argv[1:] or dl.ds_tat_ca()
    main(ids)
