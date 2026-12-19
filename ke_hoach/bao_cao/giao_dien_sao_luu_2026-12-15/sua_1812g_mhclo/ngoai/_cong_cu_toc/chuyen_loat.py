"""Chuyen hang loat MOI kieu toc trong giai_nen/ -> ngoai/makehuman_toc/glb/mh_<ten>.glb (+ DANH_SACH.md, danh_sach.tsv, anh nho).
Goi (tu thu muc xuong): python -I ngoai/_cong_cu_toc/chuyen_loat.py"""
import json
import os
import struct
import subprocess
import sys

QD = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [QD, os.path.join(QD, "thu")]
import obj_sang_glb as o2g  # noqa: E402
import ghi_ds  # noqa: E402
import thu_anh  # noqa: E402
import thu_chuyen  # noqa: E402

MH = os.path.join(os.path.dirname(QD), "makehuman_toc")
VALIDATOR = os.path.join(os.path.dirname(QD), "gltf-validator", "gltf_validator.exe")
GN = os.path.join(MH, "giai_nen")

def duyet():
    """Moi thu muc con co .obj + .mhmat duoi giai_nen/<goi>/, sap xep (goi, ten) de tat dinh."""
    out = []
    for goi in sorted(os.listdir(GN)):
        for goc, _, fs in os.walk(os.path.join(GN, goi)):
            low = [f.lower() for f in fs]
            if any(f.endswith(".obj") for f in low) and any(f.endswith(".mhmat") for f in low):
                out.append((goi, os.path.basename(goc), goc))
    return sorted(out)

def tim(thu_muc, ten):
    """Tim tep theo ten khong phan biet hoa thuong (hoac None)."""
    for f in os.listdir(thu_muc):
        if f.lower() == ten.lower():
            return os.path.join(thu_muc, f)

def doc_mhclo(duong):
    """Tra (list dong gioi thieu '#' nguyen van, obj_file)."""
    dau, obj = [], None
    for s in open(duong, encoding="utf-8", errors="replace"):
        s = s.rstrip("\r\n")
        if s.startswith("#"):
            dau.append(s[1:].strip())
        elif s.startswith("obj_file"):
            obj = s.split(None, 1)[1].strip()
    return [d for d in dau if d and not d.startswith("This is a")], obj

def doc_mhmat(duong):
    for s in open(duong, encoding="utf-8", errors="replace"):
        if s.startswith("diffuseTexture"):
            return s.split(None, 1)[1].strip()

def validator(glb):
    if not os.path.exists(VALIDATOR):
        return "khong co validator"
    r = subprocess.run([VALIDATOR, "-o", glb], capture_output=True, text=True)
    try:
        d = json.loads(r.stdout)["issues"]
        return "loi=%d canh_bao=%d" % (d["numErrors"], d["numWarnings"])
    except (ValueError, KeyError):
        return "validator khong doc duoc (rc=%d)" % r.returncode

def xu_ly(d, ten):
    """Tra (gioi thieu mhclo, obj, anh_nhung, (rong, cao goc), co_alpha, nguyen_byte)."""
    clos = sorted(f for f in os.listdir(d) if f.lower().endswith(".mhclo"))
    gt, objn = doc_mhclo(os.path.join(d, clos[0])) if clos else (["(khong co .mhclo)"], None)
    objs = [f for f in os.listdir(d) if f.lower().endswith(".obj")]
    obj = tim(d, objn) if objn else (os.path.join(d, objs[0]) if len(objs) == 1 else None)
    mhmat = [f for f in os.listdir(d) if f.lower().endswith(".mhmat")]
    tex = doc_mhmat(os.path.join(d, mhmat[0])) if len(mhmat) == 1 else None
    if not obj or not tex:
        raise ValueError("thieu obj hoac diffuseTexture (obj=%s, mhmat=%d, tex=%s)" % (objn, len(mhmat), tex))
    mat = tim(d, tex)
    if not mat:
        raise ValueError("khong thay anh " + tex)
    mp = os.path.join(MH, "anh_2048", "mh_%s.png" % ten)
    r = thu_anh.thu_png(mat, mp, 2048)
    anh = mp if r[4] else mat
    return gt, obj, anh, r[:2], thu_anh.co_alpha_that(anh), not r[4]

def anh_nho(d, ten, kich):
    """Chep .thumb (neu co) thanh glb/mh_<ten>.png dung kich; tra True/False."""
    th = [f for f in os.listdir(d) if f.lower().endswith(".thumb")]
    if not th:
        return False
    thu_anh.anh_nho(os.path.join(d, th[0]), os.path.join(MH, "glb", "mh_%s.png" % ten), kich)
    return True

def main():
    [os.makedirs(os.path.join(MH, x), exist_ok=True) for x in ("glb", "anh_2048")]
    ref = os.path.join(os.path.dirname(QD), "..", "crates", "xuong-app", "anh_toc", "sinh_dai_thang.png")
    kich = struct.unpack(">II", open(ref, "rb").read()[16:24])
    rows, bang, dung = [], [], {}
    for goi, ten, d in duyet():
        id_ = ten if ten not in dung else "%s_%s" % (ten, goi)
        dung[ten] = goi
        try:
            gt, obj, anh, og, alpha, nb = xu_ly(d, id_)
            ra = os.path.join(MH, "glb", "mh_%s.glb" % id_)
            o2g.chuyen(obj, anh, ra, not alpha)
            sl, loi = thu_chuyen.kiem_glb(ra, obj)
            va = validator(ra)
            if "loi=0 " not in va + " ":
                loi.append("validator: " + va)
            tg, gp = ghi_ds.tac_gia_giay_phep(gt)
            rows.append(dict(id="mh_" + id_, goi=goi, ten_goc=ten, obj=os.path.relpath(obj, MH).replace(os.sep, "/"),
                             tac_gia=tg, giay_phep=gp, alpha=alpha, nguyen_byte=nb, anh="%dx%d -> %dx%d" % (
                                 og + sl["anh"]), dinh=sl["dinh"], tam_giac=sl["tam_giac"], byte=os.path.getsize(ra),
                             sha=ghi_ds.sha(ra), anh_nho=anh_nho(d, id_, kich)))
            bang.append("%-36s %s | %s | %d dinh %d tam | rong x %.2f | alpha_min %d | %s | %s" % (
                id_, goi, "CHU Y " + "; ".join(loi) if loi else "DAT", sl["dinh"], sl["tam_giac"],
                sl["hop"][1][0] - sl["hop"][0][0], sl["alpha_min"], "nguyen_byte" if nb else "chuan_hoa", va))
        except Exception as e:  # kieu loi: ghi ly do roi di tiep
            bang.append("%-36s %s | LOI %s: %s" % (id_, goi, type(e).__name__, e))
    ghi_ds.ghi(os.path.join(MH, "glb"), rows)
    print("\n".join(bang))
    return 0

if __name__ == "__main__":
    sys.exit(main())
