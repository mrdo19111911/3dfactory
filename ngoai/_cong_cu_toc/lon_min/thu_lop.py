"""python -I thu_lop.py <thu_muc_ra> <ten_danh_muc.toml> <bien_the;...> <id> [<id> ...]
bien_the = ten:sac(0/1):k=v,k=v  (vd "lop:0:", "lops:1:", "b3:1:buoc_soi=3,doi=4"). Nguon = tep ma toc_tep/danh_muc.toml tro toi.
Ghi <ra>/glb/<id>__<ten>.glb + <ra>/<ten_danh_muc.toml> (kieu goc + cac bien the) + <ra>/<ten_danh_muc>.tsv."""
import os
import sys
import time

DAY = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, DAY)
sys.path.insert(0, os.path.dirname(DAY))
from do_dac import GOC_SP4, doc_danh_muc  # noqa: E402
from lop import lop, png  # noqa: E402
from obj_sang_glb import dung_glb  # noqa: E402

DM_THAT = os.path.join(GOC_SP4, "xuong", "toc_tep", "danh_muc.toml")
DAU_MAU = "xuong/ngoai/makehuman_toc/glb/dau_mau_makehuman.glb"


def khoi(id_, ten, tep):
    return '[[toc]]\nid = "%s"\nten = "%s"\ntep = "%s"\ndau_mau = "%s"\n' % (id_, ten, tep, DAU_MAU)


def bien_the(s):
    ten, sac, th = (s.split(":") + ["", ""])[:3]
    tham = {k: float(v) for k, v in (kv.split("=") for kv in th.split(",") if kv)}
    return ten, sac == "1", tham


def main(argv):
    ra, ten_dm, bts, ids = os.path.abspath(argv[1]), argv[2], [bien_the(s) for s in argv[3].split(";")], argv[4:]
    os.makedirs(os.path.join(ra, "glb"), exist_ok=True)
    rel = os.path.relpath(ra, GOC_SP4).replace("\\", "/")
    nguon = dict(doc_danh_muc(DM_THAT))
    toml, tsv = ["# danh muc thu (thu_lop.py)\n"], ["id\tbien_the\ttam_giac\tms\tbyte\n"]
    for id_ in ids:
        toml.append(khoi(id_, id_[3:] + " goc", nguon[id_]))
        for ten, sac, tham in bts:
            t0 = time.perf_counter()
            P, UV, I, N, anh = lop(os.path.join(GOC_SP4, nguon[id_]), id_, tham, sac)
            b = dung_glb(P.tolist(), UV.tolist(), I.tolist(), N.tolist(), png(anh), id_ + "__" + ten)
            ms = (time.perf_counter() - t0) * 1000
            open(os.path.join(ra, "glb", "%s__%s.glb" % (id_, ten)), "wb").write(b)
            toml.append(khoi("%s__%s" % (id_, ten), "%s %s" % (id_[3:], ten), "%s/glb/%s__%s.glb" % (rel, id_, ten)))
            tsv.append("%s\t%s\t%d\t%.0f\t%d\n" % (id_, ten, len(I), ms, len(b)))
            print(id_, ten, len(I), int(ms), "ms", len(b), "B", flush=True)
    open(os.path.join(ra, ten_dm), "w", encoding="utf-8", newline="\n").write("\n".join(toml))
    open(os.path.join(ra, ten_dm.replace(".toml", ".tsv")), "w", encoding="utf-8", newline="\n").write("".join(tsv))


if __name__ == "__main__":
    main(sys.argv)
