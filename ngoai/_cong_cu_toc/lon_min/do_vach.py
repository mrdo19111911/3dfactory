"""python -I do_vach.py <x0,y0,x1,y1> <anh.png> ... -- do vach toi doc trong hop (nhin sau):
moi cot: do sang trung binh (L) cac diem anh la toc (khac nen). vach = min L cua 5 cot giua / trung vi L hai ben (cot 10..25% va 75..90%).
Lam tam vien: xem lam_tam."""
import sys

import numpy as np
from PIL import Image


def mat_na(a):
    nen = a[2, 2].astype(np.float64)
    return np.abs(a.astype(np.float64) - nen).sum(2) > 30


def vach(a, m):
    L = a.astype(np.float64).mean(2)
    cot = np.array([L[m[:, x], x].mean() if m[:, x].sum() > 5 else np.nan for x in range(a.shape[1])])
    xs = np.nonzero(~np.isnan(cot))[0]
    x0, x1 = xs.min(), xs.max()
    w = x1 - x0
    c = (x0 + x1) // 2
    giua = np.nanmin(cot[c - 4:c + 5])
    ben = np.nanmedian(np.r_[cot[x0 + int(.1 * w):x0 + int(.25 * w)], cot[x0 + int(.75 * w):x0 + int(.9 * w)]])
    return giua / ben


def lam_tam(a, m, r=3):
    """Do lam tam vien: trong dai +-r px quanh bien bong toc, trung binh |L - trung binh 3x3| (nang luong cao tan);
    va ti le diem anh 'nua phu' (lech nen 12..45 don vi sang - dau hieu alpha-to-coverage/dither)."""
    L = a.astype(np.float64).mean(2)
    box = sum(np.roll(np.roll(L, i, 0), j, 1) for i in (-1, 0, 1) for j in (-1, 0, 1)) / 9.0
    gian, co = m.copy(), m.copy()
    for s in range(1, r + 1):
        for ax in (0, 1):
            gian |= np.roll(m, s, ax) | np.roll(m, -s, ax)
            co &= np.roll(m, s, ax) & np.roll(m, -s, ax)
    dai = gian & ~co
    dai[:r + 1], dai[-r - 1:], dai[:, :r + 1], dai[:, -r - 1:] = False, False, False, False
    lech = np.abs(a.astype(np.float64) - a[2, 2].astype(np.float64)).sum(2)
    nua = (lech > 12) & (lech < 45) & dai
    return np.abs(L - box)[dai].mean(), nua.sum() / max(dai.sum(), 1)


if __name__ == "__main__":
    hop = tuple(int(v) for v in sys.argv[1].split(","))
    for f in sys.argv[2:]:
        a = np.asarray(Image.open(f).convert("RGB").crop(hop))
        m = mat_na(a)
        hf, nua = lam_tam(a, m)
        print("%s\tvach=%.3f\tvien_hf=%.2f\tnua_phu=%.3f" % (f.replace("\\", "/").split("/")[-1], vach(a, m), hf, nua))
