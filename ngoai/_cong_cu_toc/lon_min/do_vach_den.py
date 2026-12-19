"""python -I do_vach_den.py <bang_lop.tsv> <do_dac.tsv> [buoc_soi=5] [doi=4] -- tim vach den do dich UV tren moi kieu da ap.
Moi dinh lop ngoai (k=1..2): UV da dich roi ra ngoai moi dao UV, cho anh goc DAC -> nguy co vach. 'Den' = them anh ghep
tai do alpha >= 128 va do sang < 0,5 x toc. In: ti le ra ngoai-dac, ti le den cach cu (dem=0), cach moi (noi dao)."""
import os
import sys

import numpy as np

DAY = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, DAY)
from do_dac import GOC_SP4  # noqa: E402
from anh_soi import ve_dao  # noqa: E402
from dao_uv import nhan_dao  # noqa: E402
from glb_doc import doc  # noqa: E402
from lop import lop  # noqa: E402


def dinh_ra_ngoai(duong, id_, tham):
    """-> (ti le dinh lop ngoai co UV da dich roi ra NGOAI moi dao UV ma anh goc o do DAC (alpha>=128),
           ti le dinh 'den' (them: do sang < 0,5 x toc) trong anh ghep cach cu, va trong anh ghep cach moi)."""
    P, _, UV, I, anh = doc(duong)
    A0 = np.asarray(anh.convert("RGBA"), dtype=np.float64)
    H, W = A0.shape[:2]
    dao = ve_dao(UV * [W, H], I, nhan_dao(len(P), I), W, H)
    kq = []
    for dem in (0, 1):
        P2, UV2, I2, _, a = lop(duong, id_, dict(tham, dem=dem))
        a = np.asarray(a, dtype=np.float64)
        n = len(P)
        uv = UV2[n:] * [W, 2 * H]
        x = np.clip(uv[:, 0].astype(int), 0, W - 1)
        y = np.clip(uv[:, 1].astype(int) - H, 0, H - 1)
        ngoai = (dao[y, x] == 0) & (A0[y, x, 3] >= 128)
        Lt = A0[(dao > 0) & (A0[..., 3] > 200)][:, :3].mean()
        px = a[y + H, x]
        den = ngoai & (px[:, 3] >= 128) & (px[:, :3].mean(1) < 0.5 * Lt)
        kq.append((ngoai.mean(), den.mean()))
    return kq[0][0], kq[0][1], kq[1][1]


if __name__ == "__main__":
    bs = float(sys.argv[3]) if len(sys.argv) > 3 else 5.0
    doi = float(sys.argv[4]) if len(sys.argv) > 4 else 4.0
    dd = [l.rstrip("\n").split("\t") for l in open(sys.argv[2], encoding="utf-8")]
    tep = {x[0]: x[dd[0].index("tep")] for x in dd[1:] if x and x[0]}
    rows = [l.rstrip("\n").split("\t") for l in open(sys.argv[1], encoding="utf-8")]
    print("id\tra_ngoai_dac\tden_cu\tden_moi")
    for r in rows[1:]:
        if r[4] != "co":
            continue
        d = os.path.join(GOC_SP4, tep[r[0]])
        rn, cu, moi = dinh_ra_ngoai(d, r[0], {"buoc_soi": bs, "doi": doi})
        print("%s\t%.4f\t%.4f\t%.4f" % (r[0], rn, cu, moi), flush=True)
