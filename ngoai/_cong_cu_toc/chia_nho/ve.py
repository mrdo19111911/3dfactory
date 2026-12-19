"""Ve nhin tu sau: V0 / V1 / V2 / V4 canh nhau (chi toc + dau). python -I ve.py <id> ... -> _log/dot_1812i/chia_nho/to_<id>.png
Mau = texel toc x lambert theo phap tuyen mat; da hong = lo da khong co toc (K1), do = lo da co toc nam duoi da (K2)."""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
from PIL import Image, ImageDraw
import thuoc as th, nang as ng, da_kc
import co_so as cs
from co_so import dl, tia

R = os.path.normpath(os.path.join(th.D, '..', '..', '..', '_log', 'dot_1812i'))


def anh_hinh(L, V, T, uv, H, tda_, shape):
    ht = tia.giao(L, V, T)
    n = len(L.o)
    r = ht[:, 0].astype(np.int64); tg = ht[:, 2].astype(np.int64)
    q = (1 - ht[:, 3:4] - ht[:, 4:5]) * uv[T[tg, 0]] + ht[:, 3:4] * uv[T[tg, 1]] + ht[:, 4:5] * uv[T[tg, 2]]
    h, w = H.shape[:2]
    px, py = np.floor(q[:, 0] * w).astype(np.int64) % w, np.floor(q[:, 1] * h).astype(np.int64) % h
    ok = (H[py, px, 3] >= 128) & (ht[:, 1] < tda_[r])
    r, t, tg, px, py = r[ok], ht[ok, 1], tg[ok], px[ok], py[ok]
    o = np.lexsort((t, r)); r, t, tg, px, py = r[o], t[o], tg[o], px[o], py[o]
    dau = np.ones(len(r), bool); dau[1:] = r[1:] != r[:-1]
    r, tg, px, py = r[dau], tg[dau], px[dau], py[dau]
    P = V[T[tg]]
    nr = np.cross(P[:, 1] - P[:, 0], P[:, 2] - P[:, 0]); nr /= np.maximum(np.linalg.norm(nr, axis=1, keepdims=True), 1e-18)
    ld = np.array([0.0, 0.35, -1.0]); ld /= np.linalg.norm(ld)
    sh = 0.45 + 0.55 * np.abs(nr @ ld)
    img = np.full((n, 3), 255.0)
    # da
    tdd = tda_
    mask_da = np.isfinite(tdd)
    pt = L.o + L.d * np.where(mask_da, tdd, 0)[:, None]
    dau_ = mask_da & (np.linalg.norm(pt - th.C['O'], axis=1) < 0.13)
    img[dau_] = [235, 190, 175]
    img[r] = H[py, px, :3] * sh[:, None]
    co = np.zeros(n, bool); co[r] = True
    # K2: tia ma da lo truoc toc dac nhung co toc duoi da -> do
    ht_all = tia.giao(L, V, T)
    ra = ht_all[:, 0].astype(np.int64); cohair = np.zeros(n, bool); cohair[ra] = True
    k2 = dau_ & ~co & cohair
    img[k2] = [230, 30, 30]
    return np.clip(img, 0, 255).astype(np.uint8).reshape(shape + (3,))


def main(id_):
    chung = th.Chung()
    L = tia.TrucGiao(th.C['O'], x_ban=0.12, y_tren=1.80, y_duoi=1.52, buoc=0.0005)
    Vd, Td = chung.Vd, chung.Td
    hd = tia.giao(L, Vd, Td); tdd = np.full(len(L.o), np.inf); np.minimum.at(tdd, hd[:, 0].astype(np.int64), hd[:, 1])
    k = th.Kieu(id_, chung)
    G, H, A, tb = cs.anh(id_)
    z = np.load(os.path.join(R, 'chia_nho', 'npz', id_ + '.V4.npz'))
    ten = {'V0': (k.V0, k.T0, k.uv0), 'V1': None, 'V2': None, 'V4': (z['V'].astype(float), z['T'], z['uv'].astype(float))}
    for bt, d in (('V1', 'xuat5'), ('V2', 'xuat7')):
        V = np.fromfile(os.path.join(R, 'day_mat', d, id_ + '.s3.f32'), '<f4').reshape(-1, 3).astype(np.float64)
        ten[bt] = (V, k.T0, k.uv0)
    pan = []
    for bt in ('V0', 'V1', 'V2', 'V4'):
        V, T, uv = ten[bt]
        im = Image.fromarray(anh_hinh(L, V, T, uv, H, tdd, (L.ni, L.nj)))
        ImageDraw.Draw(im).text((6, 4), bt, fill=(0, 0, 0))
        pan.append(np.array(im))
    out = np.concatenate(pan, 1)
    Image.fromarray(out).save(os.path.join(R, 'chia_nho', 'to_%s.png' % id_))
    print('ok', id_, out.shape)


if __name__ == '__main__':
    for i in sys.argv[1:]:
        main(i)
