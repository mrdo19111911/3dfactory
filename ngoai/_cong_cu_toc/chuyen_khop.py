"""Chuyen MOI kieu toc thanh GLB co vi tri dinh lay tu .mhclo (khop dau mau) -> ngoai/makehuman_toc/glb_khop/mh_<ten>.glb.
Goi (tu thu muc xuong): python -I ngoai/_cong_cu_toc/chuyen_loat.py --mhclo-goc <base.obj>
Khong ghi vao glb/ hay anh_2048/ (chi doc). Thieu .mhclo / lech so dinh -> mot dong LOI, bo tep do."""
import hashlib
import os
import sys

import chuyen_loat as cl
import mhclo
import mhclo_cung
import obj_sang_glb as o2g

RA = os.path.join(cl.MH, "glb_khop")


def chon_mhclo(d, obj):
    """.mhclo cung thu muc: uu tien cai co obj_file trung ten obj, khong thi cai dau tien; None neu khong co."""
    clos = sorted(f for f in os.listdir(d) if f.lower().endswith(".mhclo"))
    for f in clos:
        n = mhclo.doc_mhclo(os.path.join(d, f))[0]
        if n and n.lower() == os.path.basename(obj).lower():
            return os.path.join(d, f)
    return os.path.join(d, clos[0]) if clos else None


def dau_vao(d, ten):
    """(obj, anh) nhu chuyen_loat.xu_ly nhung KHONG ghi gi: anh = anh_2048/mh_<ten>.png neu da co, khong thi anh goc."""
    clos = sorted(f for f in os.listdir(d) if f.lower().endswith(".mhclo"))
    objn = cl.doc_mhclo(os.path.join(d, clos[0]))[1] if clos else None
    objs = [f for f in os.listdir(d) if f.lower().endswith(".obj")]
    obj = cl.tim(d, objn) if objn else (os.path.join(d, objs[0]) if len(objs) == 1 else None)
    mhmat = [f for f in os.listdir(d) if f.lower().endswith(".mhmat")]
    tex = cl.doc_mhmat(os.path.join(d, mhmat[0])) if len(mhmat) == 1 else None
    mat = cl.tim(d, tex) if tex else None
    if not obj or not mat:
        raise ValueError("thieu obj hoac anh mau")
    mp = os.path.join(cl.MH, "anh_2048", "mh_%s.png" % ten)
    return obj, (mp if os.path.exists(mp) else mat)


def chay(base_obj, RA=RA, cung=False):
    """cung=True: nhom dinh gan cung dung theo G-7 (mhclo_cung), thu muc ra RA (tham so)."""
    base = mhclo.doc_base(base_obj)
    os.makedirs(RA, exist_ok=True)
    ok = loi = 0
    dung = {}
    for goi, ten, d in cl.duyet():
        id_ = ten if ten not in dung else "%s_%s" % (ten, goi)
        dung[ten] = goi
        try:
            obj, anh = dau_vao(d, id_)
            clo = chon_mhclo(d, obj)
            if clo is None:
                raise mhclo.LoiMhclo("khong co .mhclo")
            pos = o2g.doc_obj(obj)[0]
            if cung:
                vt, tin = mhclo_cung.vi_tri_cung(base, clo, pos)
                [print("    %s: %s" % (id_, t)) for t in tin]
            else:
                vt = mhclo.vi_tri_dinh(base, clo, len(pos))
            ra = os.path.join(RA, "mh_%s.glb" % id_)
            alpha = cl.thu_anh.co_alpha_that(anh)
            tt = o2g.chuyen(obj, anh, ra, not alpha, vt)
            va = cl.validator(ra)
            if "loi=0 " not in va + " ":
                raise ValueError("validator: " + va)
            print("OK  %-36s %s | %s | sha %s" % (id_, tt, va, hashlib.sha256(open(ra, "rb").read()).hexdigest()[:16]))
            ok += 1
        except Exception as e:  # ghi ly do roi di tiep, khong dung toa do obj
            if os.path.exists(os.path.join(RA, "mh_%s.glb" % id_)):
                os.remove(os.path.join(RA, "mh_%s.glb" % id_))
            print("LOI %-36s %s: %s" % (id_, type(e).__name__, e))
            loi += 1
    print("TONG: OK %d, LOI %d" % (ok, loi))
    return 0 if loi == 0 else 1


def main(argv):
    i = argv.index("--mhclo-goc")
    if i + 1 >= len(argv):
        sys.stderr.write("LOI: --mhclo-goc can duong base.obj\n")
        return 2
    ra = argv[argv.index("--ra") + 1] if "--ra" in argv else RA
    if "--cung" in argv and os.path.abspath(ra) == os.path.abspath(RA):
        sys.stderr.write("LOI: --cung phai di voi --ra <thu muc moi>, khong ghi de glb_khop\n")
        return 2
    return chay(argv[i + 1], ra, "--cung" in argv)
