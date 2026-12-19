"""python -I do_dich_uv.py <id> ... -- dem dinh lop ngoai ma phep dich UV ngang day ra NGOAI vung alpha cua anh goc
(alpha goc tai UV cu >= 0,5 nhung tai UV da dich < 0,5), va mau RGB trung binh cua diem anh trong suot (alpha<0,1)."""
import os
import sys

import numpy as np

DAY = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, DAY)
from dao_uv import nhan_dao, truc_dao  # noqa: E402
from do_dac import GOC_SP4, doc_danh_muc  # noqa: E402
from glb_doc import doc  # noqa: E402


def lay(arr, uvpx):
    H, W = arr.shape[:2]
    x = np.clip(np.round(uvpx[:, 0]).astype(int), 0, W - 1)
    y = np.clip(np.round(uvpx[:, 1]).astype(int), 0, H - 1)
    return arr[y, x]


def do(duong, buoc_soi=5.0, dich=0.37):
    P, _, UV, I, anh = doc(duong)
    arr = np.asarray(anh.convert("RGBA"), dtype=np.float64)
    H, W = arr.shape[:2]
    lab = nhan_dao(len(P), I)
    truc, mmpx = truc_dao(P, UV * [W, H], I, lab)
    dd = np.zeros(len(P), dtype=np.int64)
    dd[I.ravel()] = np.repeat(lab, 3)
    ax = truc[dd]
    vuong = np.column_stack([-ax[:, 1], ax[:, 0]])
    uv = UV * [W, H]
    a0 = lay(arr, uv)[:, 3] / 255
    ra = []
    for k in (1, 2):
        s = dich * k * buoc_soi / np.maximum(mmpx[dd], 1e-6)
        ak = lay(arr, uv + vuong * s[:, None])[:, 3] / 255
        ra.append(((a0 >= 0.5) & (ak < 0.5)).mean())
    trong = arr[arr[..., 3] < 25][:, :3]
    dac = arr[arr[..., 3] > 230][:, :3]
    return ra, (trong.mean() if len(trong) else -1), dac.mean(), np.median(s)


if __name__ == "__main__":
    dm = dict(doc_danh_muc(os.path.join(GOC_SP4, "xuong", "toc_tep", "danh_muc.toml")))
    for id_ in sys.argv[1:]:
        (r1, r2), t, d, s = do(os.path.join(GOC_SP4, dm[id_]))
        print("%s\tra_ngoai_k1=%.3f\tk2=%.3f\tRGB_trong=%.0f\tRGB_dac=%.0f\tdich_k2_px=%.1f" % (id_, r1, r2, t, d, s))
