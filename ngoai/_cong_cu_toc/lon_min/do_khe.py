"""python -I do_khe.py <bang_lop.tsv> <do_dac.tsv> [doi_mm=4] -- voi moi kieu da ap: dinh trung vi tri (khac dao UV, vd duong ngoi
trai/phai) sau khi doi lop ngoai cung (so_lop*doi mm) theo phap tuyen rieng tung dinh thi tach nhau bao xa (= khe nut).
In: id, so dinh trung, khe lon nhat / p90 (mm) khi KHONG han phap tuyen, va khi CO han (han_phap)."""
import os
import sys

import numpy as np

DAY = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, DAY)
from dao_uv import phap_ra_ngoai  # noqa: E402
from do_dac import GOC_SP4  # noqa: E402
from glb_doc import doc  # noqa: E402
from lop import TAM  # noqa: E402


def han_phap(P, N, tol=1e-4):
    """Dinh trung vi tri (sai < tol don vi) dung chung mot phap tuyen (trung binh) -> doi ra ngoai khong nut duong noi."""
    _, inv = np.unique(np.round(P / tol).astype(np.int64), axis=0, return_inverse=True)
    inv = inv.ravel()
    S = np.zeros((inv.max() + 1, 3))
    np.add.at(S, inv, N)
    S /= np.maximum(np.linalg.norm(S, axis=1), 1e-12)[:, None]
    return S[inv]


def khe(P, N, d, tol=1e-4):
    _, inv, cnt = np.unique(np.round(P / tol).astype(np.int64), axis=0, return_inverse=True, return_counts=True)
    inv = inv.ravel()
    Q = P + N * d
    S = np.zeros((cnt.size, 3))
    np.add.at(S, inv, Q)
    tb = S / cnt[:, None]
    r = np.linalg.norm(Q - tb[inv], axis=1) * 2 * 106.6  # ~ khoang cach 2 ban sao, mm
    dup = cnt[inv] > 1
    return int(dup.sum()), r[dup]


if __name__ == "__main__":
    doi = float(sys.argv[3]) if len(sys.argv) > 3 else 4.0
    dd = [l.rstrip("\n").split("\t") for l in open(sys.argv[2], encoding="utf-8")]
    tep = {x[0]: x[dd[0].index("tep")] for x in dd[1:] if x and x[0]}
    d = 2 * doi / 106.6
    rows = [l.rstrip("\n").split("\t") for l in open(sys.argv[1], encoding="utf-8")]
    h = rows[0]
    print("id\tdinh_trung\tkhe_max_mm\tkhe_p90_mm\tkhe_max_han_mm")
    for r in rows[1:]:
        r = dict(zip(h, r))
        if r["ap"] != "co":
            continue
        P, _, UV, I, _ = doc(os.path.join(GOC_SP4, tep[r["id"]]))
        N = phap_ra_ngoai(P, I, TAM)
        n, k0 = khe(P, N, d)
        _, k1 = khe(P, han_phap(P, N), d)
        f = lambda k, q: np.percentile(k, q) if len(k) else 0.0
        print("%s\t%d\t%.2f\t%.2f\t%.2f" % (r["id"], n, f(k0, 100), f(k0, 90), f(k1, 100)))
