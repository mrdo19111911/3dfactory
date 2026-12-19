"""A1: ban do lop tren cung tu sau, truoc / sau nang. python -I a1.py <id> [y_duoi y_tren]"""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
from PIL import Image
import co_so as cs
from co_so import dl, tia

def chay(id_, y0=1.52, y1=1.80, x=0.12, b=0.0005):
    a, s, T, uv = cs.hinh(id_)
    G, H, A, tb = cs.anh(id_)
    L = tia.TrucGiao(cs.C['O'], x_ban=x, y_tren=y1, y_duoi=y0, buoc=b)
    Vd, Td = dl.da(1)
    hd = tia.giao(L, Vd, Td); n = len(L.o)
    t_da = np.full(n, np.inf)
    np.minimum.at(t_da, hd[:, 0].astype(np.int64), hd[:, 1])
    dich = np.linalg.norm(s - a, axis=1)
    tam_nang = (dich[T] > 0).any(1)
    print(id_, 'dinh nang', int((dich > 0).sum()), 'max mm %.2f' % (dich.max() * 1e3), 'tam nang', int(tam_nang.sum()))
    kq = {}
    for ten, V in (('truoc', a), ('sau', s)):
        h = cs.tren_cung(L, V, T, uv, H, t_da=t_da)
        TG, TT, RGB = cs.dau_tien(h)
        kq[ten] = (TG, TT, RGB, h)
    np.savez_compressed(os.path.join(cs.RA, 'a1_%s.npz' % id_), tg_t=kq['truoc'][0], tt_t=kq['truoc'][1], rgb_t=kq['truoc'][2],
                        tg_s=kq['sau'][0], tt_s=kq['sau'][1], rgb_s=kq['sau'][2], t_da=t_da, ni=L.ni, nj=L.nj, tam_nang=tam_nang)
    # anh: 3 cot = mau (truoc), mau (sau), ban do (do = tam giac nang tren cung sau; xanh = khac tam giac truoc)
    sh = (L.ni, L.nj)
    def mau(RGB, TG):
        im = np.where((TG >= 0)[:, None], RGB, np.where(np.isfinite(t_da)[:, None], [0.8, 0.62, 0.52], [0.6, 0.65, 0.75]))
        return (np.clip(im, 0, 1) ** (1 / 2.2) * 255).astype(np.uint8).reshape(sh + (3,))
    TGs, TGt = kq['sau'][0], kq['truoc'][0]
    nang_top = (TGs >= 0) & tam_nang[np.maximum(TGs, 0)]
    doi = (TGs != TGt)
    ban = np.full((n, 3), 235, np.uint8)
    ban[(TGs >= 0)] = 150
    ban[doi & (TGs >= 0)] = [30, 80, 230]
    ban[nang_top] = [220, 30, 30]
    im = np.concatenate([mau(kq['truoc'][2], TGt), mau(kq['sau'][2], TGs), ban.reshape(sh + (3,))], 1)
    Image.fromarray(im).save(os.path.join(cs.RA, 'a1_%s.png' % id_))
    print('rays', n, 'top la tam nang: %d (%.2f%%)' % (nang_top.sum(), 100 * nang_top.mean()), 'tia doi tam giac top', int((doi & (TGs >= 0)).sum()))

if __name__ == '__main__':
    chay(sys.argv[1], *(float(v) for v in sys.argv[2:4]))
