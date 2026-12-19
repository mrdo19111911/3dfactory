"""python -I xep_hang.py <do_tai_san.tsv> <ra.tsv> -- xep do min 67 kieu (chi de xuat thu tu danh muc).
Diem = trung binh hang (0 = min nhat) cua: be rong dai theo dien tich (nho = min), vet soi alpha (nho = min; khong do
duoc = te nhat), so tam giac (nhieu = min), mm/texel (nho = net)."""
import sys

import numpy as np


def main(vao, ra):
    dong = [d.rstrip("\n").split("\t") for d in open(vao, encoding="utf-8")]
    h, rows = dong[0], [r for r in dong[1:] if r and r[0].startswith("mh_")]
    c = {k: i for i, k in enumerate(h)}
    f = lambda k: np.array([float(r[c[k]]) for r in rows])
    w, vet, tg, mt = f("w_theo_dien_tich_mm"), f("vet_mm"), f("tam_giac"), f("mm_tren_texel")
    vet = np.where(vet < 0, 1e9, vet)
    hang = lambda x: np.argsort(np.argsort(x)) / max(len(x) - 1, 1)
    diem = (hang(w) + hang(vet) + hang(-tg) + hang(mt)) / 4
    o = np.argsort(diem, kind="stable")
    out = ["hang\tid\tdiem\tw_mm\tvet_mm\ttam_giac\tmm_texel\n"]
    for k, i in enumerate(o):
        out.append("%d\t%s\t%.3f\t%.0f\t%s\t%d\t%.2f\n" % (k + 1, rows[i][0], diem[i], w[i], rows[i][c["vet_mm"]], tg[i], mt[i]))
    open(ra, "w", encoding="utf-8", newline="\n").write("".join(out))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
