"""python -I chay.py <thu_muc_ra> <phep,phep,...> <id> [<id> ...]
Bien GLB toc goc (ngoai/makehuman_toc/glb_khop_v2/<id>.glb) thanh GLB thu: phep = soi | lop | xe | xe_lop.
Ghi <ra>/glb/<id>__<phep>.glb, <ra>/danh_muc_thu.toml (ca kieu goc lan kieu bien doi), <ra>/so_bien_doi.tsv.
Tat dinh: hat giong = crc32(id). Chi doc tep goc."""
import io
import os
import sys
import time
import zlib

DAY = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, DAY)
sys.path.insert(0, os.path.dirname(DAY))  # obj_sang_glb.py (dung lai dung_glb, khong sua)
import numpy as np  # noqa: E402

from anh_soi import anh_soi, ghep_doc  # noqa: E402
from dao_uv import nhan_dao, phap_ra_ngoai, truc_dao  # noqa: E402
from glb_doc import doc  # noqa: E402
from hinh import nhan_lop, xe_dai  # noqa: E402
from obj_sang_glb import dung_glb  # noqa: E402

XUONG = os.path.dirname(os.path.dirname(os.path.dirname(DAY)))  # .../xuong
GOC_SP4 = os.path.dirname(XUONG)
NGUON = os.path.join(XUONG, "ngoai", "makehuman_toc", "glb_khop_v2")
DAU_MAU = "xuong/ngoai/makehuman_toc/glb/dau_mau_makehuman.glb"
TAM = np.array([0.0, 7.3, 0.65])
TRAN = 150000


def png(im):
    b = io.BytesIO()
    im.save(b, "PNG", compress_level=6)
    return b.getvalue()


def bien(id_, phep):
    """-> (P, UV, I, anh PIL) cua kieu `id_` sau phep `phep`."""
    P, _, UV, I, anh = doc(os.path.join(NGUON, id_ + ".glb"))
    hat = zlib.crc32(id_.encode())
    W, H = anh.size
    lab = nhan_dao(len(P), I)
    truc, mmpx = truc_dao(P, UV * [W, H], I, lab)
    dao_dinh = np.zeros(len(P), dtype=np.int64)
    dao_dinh[I.ravel()] = np.repeat(lab, 3)
    if phep.startswith("xe"):
        P, UV, I, dao_dinh = xe_dai(P, UV, I, dao_dinh, truc, mmpx, W, H, TAM, hat + 1)
        lab = dao_dinh[I[:, 0]]
    soi = anh_soi(anh, UV * [W, H], I, lab, truc, mmpx, hat + 2)
    if phep in ("soi", "xe"):
        return P, UV, I, soi
    if phep in ("lop", "xe_lop"):
        P, UV, I = nhan_lop(P, UV, I, dao_dinh, truc, mmpx, W, H, TAM, hat + 3)
        return P, UV, I, ghep_doc(anh, soi)
    raise ValueError("phep la: " + phep)


def ghi(ra, id_, phep):
    t0 = time.perf_counter()
    P, UV, I, anh = bien(id_, phep)
    if len(I) > TRAN:
        raise ValueError("%s %s: %d tam giac > %d" % (id_, phep, len(I), TRAN))
    N = phap_ra_ngoai(P, I, TAM)
    b = dung_glb(P.tolist(), UV.tolist(), I.tolist(), N.tolist(), png(anh), id_ + "__" + phep)
    ms = (time.perf_counter() - t0) * 1000
    ten = os.path.join(ra, "glb", "%s__%s.glb" % (id_, phep))
    open(ten, "wb").write(b)
    return len(I), ms, len(b), anh.size


def khoi(id_, ten, tep):
    return '[[toc]]\nid = "%s"\nten = "%s"\ntep = "%s"\ndau_mau = "%s"\n' % (id_, ten, tep, DAU_MAU)


def main(argv):
    ra, pheps, ids = os.path.abspath(argv[1]), argv[2].split(","), argv[3:]
    os.makedirs(os.path.join(ra, "glb"), exist_ok=True)
    rel = os.path.relpath(ra, GOC_SP4).replace("\\", "/")
    toml, tsv = ["# danh muc thu lon_min (sinh boi ngoai/_cong_cu_toc/lon_min/chay.py)\n"], ["id\tphep\ttam_giac\tms\tbyte\tanh\n"]
    for id_ in ids:
        src = os.path.join(NGUON, id_ + ".glb")
        P, _, UV, I, anh = doc(src)
        toml.append(khoi(id_, id_[3:] + " goc", "xuong/ngoai/makehuman_toc/glb_khop_v2/%s.glb" % id_))
        tsv.append("%s\tgoc\t%d\t0\t%d\t%dx%d\n" % (id_, len(I), os.path.getsize(src), *anh.size))
        for ph in pheps:
            if len(I) * {"soi": 1, "lop": 3, "xe": 6, "xe_lop": 18}[ph] > TRAN:
                print(id_, ph, "BO QUA: du kien qua", TRAN, "tam giac", flush=True)
                continue
            n, ms, nb, sz = ghi(ra, id_, ph)
            toml.append(khoi("%s__%s" % (id_, ph), "%s %s" % (id_[3:], ph), "%s/glb/%s__%s.glb" % (rel, id_, ph)))
            tsv.append("%s\t%s\t%d\t%.0f\t%d\t%dx%d\n" % (id_, ph, n, ms, nb, *sz))
            print(id_, ph, n, "tam giac", int(ms), "ms", nb, "B", flush=True)
    open(os.path.join(ra, "danh_muc_thu.toml"), "w", encoding="utf-8", newline="\n").write("\n".join(toml))
    open(os.path.join(ra, "so_bien_doi.tsv"), "w", encoding="utf-8", newline="\n").write("".join(tsv))


if __name__ == "__main__":
    main(sys.argv)
