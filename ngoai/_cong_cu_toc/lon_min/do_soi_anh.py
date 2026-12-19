"""python -I do_soi_anh.py <anh.png> <x0,y0,x1,y1> -- do net soi tren anh chup: chu ky troi (diem anh) theo hang ngang
(pho FFT trung binh cac hang, bo tan so 0) va do tuong phan cao tan (trung binh |dL/dx|)."""
import sys

import numpy as np
from PIL import Image


def do(f, hop):
    L = np.asarray(Image.open(f).convert("L").crop(hop), dtype=np.float64)
    L = L - L.mean(1, keepdims=True)
    S = (np.abs(np.fft.rfft(L, axis=1)) ** 2).mean(0)
    n = L.shape[1]
    k = np.arange(len(S))
    m = k >= 2
    kk = k[m][np.argmax(S[m])]
    hf = np.abs(np.diff(L, axis=1)).mean()
    return n / kk, hf


if __name__ == "__main__":
    hop = tuple(int(v) for v in sys.argv[2].split(","))
    for f in sys.argv[1].split(";"):
        ck, hf = do(f, hop)
        print("%s\tchu_ky_px=%.2f\tdL_dx=%.2f" % (f.split("/")[-1], ck, hf))
