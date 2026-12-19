"""python -I do_dac.py <danh_muc.toml> <ra.tsv> -- do do "dac" cua anh trong suot cho moi kieu trong danh muc.
dac = ti le diem anh alpha > 250 trong vung anh ma luoi dung toi (ve tam giac UV); kem so tam giac, cu anh."""
import os
import sys

import numpy as np

DAY = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, DAY)
from anh_soi import ve_dao  # noqa: E402
from glb_doc import doc  # noqa: E402

GOC_SP4 = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(DAY))))


def doc_danh_muc(p):
    """-> list (id, tep) theo thu tu trong danh muc (chi doc khoa id/tep)."""
    ra, cur = [], {}
    for d in open(p, encoding="utf-8"):
        d = d.strip()
        if d == "[[toc]]":
            cur = {}
            ra.append(cur)
        elif "=" in d and ra:
            k, v = d.split("=", 1)
            cur[k.strip()] = v.strip().strip('"')
    return [(c["id"], c["tep"]) for c in ra if "id" in c and "tep" in c]


def dac(P, UV, I, anh):
    W, H = anh.size
    vung = ve_dao(UV * [W, H], I, np.zeros(len(I), dtype=np.int64), W, H) > 0
    a = np.asarray(anh, dtype=np.uint8)[..., 3]
    n = max(int(vung.sum()), 1)
    return float((a[vung] > 250).sum()) / n, float((a[vung] > 127).sum()) / n


def main(dm, ra):
    out = ["id\tdac\tphu50\ttam_giac\tanh\ttep\n"]
    for id_, tep in doc_danh_muc(dm):
        P, _, UV, I, anh = doc(os.path.join(GOC_SP4, tep))
        d, p = dac(P, UV, I, anh)
        out.append("%s\t%.3f\t%.3f\t%d\t%dx%d\t%s\n" % (id_, d, p, len(I), *anh.size, tep))
        print(id_, round(d, 3), len(I), flush=True)
    open(ra, "w", encoding="utf-8", newline="\n").write("".join(out))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
