"""python -I do_vien.py <tho> <x0,y0,x1,y1> <goc_tham_chieu> <bien_the,...> <goc_nhin,...> <id,...> [hau_to=1080]
Vien lam tam so voi cot tham chieu: diem anh toc MOI (co o bien the, khong co o tham chieu) = quang vien;
be rong quang = so diem moi / chu vi bong tham chieu; 'checker' = trung binh dap ung loc o co 2x2 |a-b-c+d|/4 trong dai vien
(dau hieu phu mot phan cua alpha-to-coverage); 'checker_trong' = cung loc trong long bong toc."""
import sys

import numpy as np
from PIL import Image


def nap(f, hop):
    a = np.asarray(Image.open(f).convert("RGB").crop(hop)).astype(np.float64)
    return a, np.abs(a - a[2, 2]).sum(2) > 20


def checker(a, vung):
    L = a.mean(2)
    ca = np.abs(L - np.roll(L, -1, 1) - np.roll(L, -1, 0) + np.roll(np.roll(L, -1, 0), -1, 1)) / 4  # loc o co 2x2
    return ca[vung].mean() if vung.any() else 0.0


def main(a):
    tho, hop, ref, bts, gocs, ids = a[1], tuple(int(v) for v in a[2].split(",")), a[3], a[4].split(","), a[5].split(","), a[6].split(",")
    hau = a[7] if len(a) > 7 else "1080"
    print("id\tgoc\tbien_the\tquang_px\tbe_rong_px\tchecker_vien\tchecker_trong")
    for i in ids:
        for g in gocs:
            ar, mr = nap("%s/%s__%s__%s__%s.png" % (tho, i, ref, g, hau), hop)
            cv = (mr[:, 1:] != mr[:, :-1]).sum() + (mr[1:] != mr[:-1]).sum()
            for b in [ref] + bts:
                ab, mb = nap("%s/%s__%s__%s__%s.png" % (tho, i, b, g, hau), hop)
                moi = mb & ~mr
                vien = mb & ~(np.roll(mb, 2, 0) & np.roll(mb, -2, 0) & np.roll(mb, 2, 1) & np.roll(mb, -2, 1))
                print("%s\t%s\t%s\t%d\t%.2f\t%.2f\t%.2f" % (i, g, b, moi.sum(), moi.sum() / max(cv, 1), checker(ab, vien),
                                                      checker(ab, mb & ~vien)))


if __name__ == "__main__":
    main(sys.argv)
