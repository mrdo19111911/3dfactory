"""python -I do_p4.py <tho> <hau_to> <x0,y0,x1,y1> <cot,...> <id,...> -- pha 4: moi kieu x goc nhin x cot, trong hop dau:
sang = do sang TB diem toc; soc = TB |dL/dx| (tuong phan soc doc theo hang ngang) chi giua hai diem toc LONG (bo vien 2 px);
ck = chu ky troi FFT theo hang (px). Diem toc = khac nen (diem goc hop) > 30 va khong phai da (bo mau da bang R-B > 45)."""
import sys

import numpy as np
from PIL import Image


def mat_na(a):
    nen = a[1, 1]
    khac = np.abs(a - nen).sum(2) > 30
    da = (a[..., 0] - a[..., 2] > 45) & (a[..., 0] > 150)
    return khac & ~da


def co_lai(m, r=2):
    o = m.copy()
    for _ in range(r):
        o = o & np.roll(o, 1, 0) & np.roll(o, -1, 0) & np.roll(o, 1, 1) & np.roll(o, -1, 1)
    return o


def do(f, hop):
    a = np.asarray(Image.open(f).convert("RGB").crop(hop), dtype=np.float64)
    m = co_lai(mat_na(a))
    L = a.mean(2)
    cap = m[:, 1:] & m[:, :-1]
    soc = np.abs(np.diff(L, axis=1))[cap].mean()
    hang = [L[y, m[y]] for y in range(L.shape[0]) if m[y].sum() >= 32]
    S = np.zeros(17)
    for h in hang:
        h = h[:32] - h[:32].mean()
        S += np.abs(np.fft.rfft(h)) ** 2
    ck = 32 / (2 + np.argmax(S[2:]))
    return L[m].mean(), soc, ck


def main(a):
    tho, hau, hop, cots, ids = a[1], a[2], tuple(int(v) for v in a[3].split(",")), a[4].split(","), a[5].split(",")
    print("id\tgoc\t" + "\t".join("sang_%s\tsoc_%s\tck_%s" % (c, c, c) for c in cots))
    for i in ids:
        for g in ("truoc", "ben", "sau"):
            r = []
            for c in cots:
                r += ["%.1f\t%.2f\t%.1f" % do("%s/%s__%s__%s__%s.png" % (tho, i, c, g, hau), hop)]
            print("%s\t%s\t%s" % (i[3:], g, "\t".join(r)))


if __name__ == "__main__":
    main(sys.argv)
