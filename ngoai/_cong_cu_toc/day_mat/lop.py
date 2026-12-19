"""Ca lop 67 kieu: gd 0 (tren dau mau A) va gd 3 (= 1812h), tia xuyen tam mien SO (nua sau dau: theta <= 85, |psi| <= 70)
+ tia truc giao vung gay (|x| <= 40 mm, y tu O.y-110 den O.y-40 mm: chi dem K2/K3, vi co tran (K1) o gay la binh thuong).
Ghi _log/dot_1812i/goc_lo/lop.tsv. Goi: python -I lop.py [id ...] (mac dinh ds_tat_ca.txt)."""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import du_lieu as dl, tia, phan_loai as pl

C = dl.chung()
LX = tia.XuyenTam(C['O'])
SO = (LX.th.ravel() <= np.radians(85)) & (np.abs(LX.ps.ravel()) <= np.radians(70))
LT = tia.TrucGiao(C['O'], y_duoi=1.45)
GAY = (np.abs(LT.X.ravel()) <= 0.04) & (LT.Y.ravel() >= C['O'][1] - 0.110) & (LT.Y.ravel() <= C['O'][1] - 0.040)


def mot(id_):
    T, uv, a, m = dl.toc_chung(id_)
    hang = [id_]
    for gd in (0, 3):
        V = dl.toc(id_, gd)
        Vd, Td = dl.da(gd)
        s = pl.thong_ke(pl.phan_loai(LX, V, T, uv, a, Vd, Td)['ma'], SO)
        g = pl.thong_ke(pl.phan_loai(LT, V, T, uv, a, Vd, Td)['ma'], GAY)
        hang += ['%.2f' % s[k] for k in ('lo', 'K1', 'K2', 'K3')] + ['%.2f' % g['K2'], '%.2f' % g['K3']]
    return '\t'.join(hang)


if __name__ == '__main__':
    ids = sys.argv[1:] or dl.ds_tat_ca()
    dau = 'id\t' + '\t'.join('%s_gd%d' % (k, gd) for gd in (0, 3) for k in ('so_lo', 'so_K1', 'so_K2', 'so_K3', 'gay_K2', 'gay_K3'))
    out = os.path.join(dl.THU_MUC, 'lop.tsv' if not sys.argv[1:] else 'lop_thu.tsv')
    with open(out, 'w', encoding='utf-8') as f:
        f.write(dau + '\n')
        for i, id_ in enumerate(ids):
            h = mot(id_)
            f.write(h + '\n')
            f.flush()
            print(i + 1, h, flush=True)
