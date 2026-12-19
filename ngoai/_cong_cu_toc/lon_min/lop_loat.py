"""python -I lop_loat.py <do_dac.tsv> <thu_muc_ra_glb> <danh_muc_ra.toml> <bang_ra.tsv> [id_chi_chay ...]
Chuyen ca loat "them lop soi" theo LUAT SO DO (khong theo ten):
  ap neu  NGUONG_DAC <= dac < 0,999  va  tam_giac * (so_lop + 1) <= 150.000
  dac >= 0,999 = anh khong co vung trong suot (toc khoi / tet), khong phai dai bang -> khong ap.
Nguon = tep ma toc_tep/danh_muc.toml tro toi. KHONG ghi de: tep ra da co -> dung, bao loi.
Danh muc ra = ban sao tung dong cua danh muc that, chi doi dong `tep` cua kieu duoc ap.
Co id_chi_chay: chi chuyen cac id do (de kiem trung byte), khong viet danh muc/bang."""
import os
import sys
import time

DAY = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, DAY)
sys.path.insert(0, os.path.dirname(DAY))
from do_dac import GOC_SP4  # noqa: E402
from lop import lop, png  # noqa: E402
from obj_sang_glb import dung_glb  # noqa: E402

DM_THAT = os.path.join(GOC_SP4, "xuong", "toc_tep", "danh_muc.toml")
NGUONG_DAC = 0.68  # khe 0,667 -> 0,699 cua phan bo 67 kieu
THAM = {"buoc_soi": 5.0, "doi": 4.0, "toi": 0.72}  # bo chon o buoc 1 (s5)
TRAN = 150000


def chon(r):
    dac, tg = float(r["dac"]), int(r["tam_giac"])
    if dac >= 0.999:
        return False, "anh dac tron (khoi/tet), khong co trong suot"
    if dac < NGUONG_DAC:
        return False, "dac %.2f < %.2f (da co soi trong alpha)" % (dac, NGUONG_DAC)
    if tg * 3 > TRAN:
        return False, "x3 = %d > %d tam giac" % (tg * 3, TRAN)
    return True, "dac %.2f >= %.2f, x3 = %d" % (dac, NGUONG_DAC, tg * 3)


def chuyen(id_, tep, ra):
    dich = os.path.join(ra, id_ + ".glb")
    if os.path.exists(dich):
        raise FileExistsError(dich)
    t0 = time.perf_counter()
    P, UV, I, N, anh = lop(os.path.join(GOC_SP4, tep), id_, THAM, sac=False)
    b = dung_glb(P.tolist(), UV.tolist(), I.tolist(), N.tolist(), png(anh), id_ + "__lop")
    open(dich, "wb").write(b)
    return len(I), (time.perf_counter() - t0) * 1000, len(b), anh.size


def main(a):
    tsv, ra, dm_ra, bang = a[1], os.path.abspath(a[2]), a[3], a[4]
    os.makedirs(ra, exist_ok=True)
    dong = [d.rstrip("\n").split("\t") for d in open(tsv, encoding="utf-8")]
    rows = [dict(zip(dong[0], d)) for d in dong[1:] if d and d[0]]
    if a[5:]:
        for r in rows:
            if r["id"] in a[5:]:
                print(r["id"], *chuyen(r["id"], r["tep"], ra)[:3], flush=True)
        return
    rel = os.path.relpath(ra, GOC_SP4).replace("\\", "/")
    ap, out = {}, ["id\tdac\ttam_giac\ttam_giac_sau\tap\tly_do\tbyte_truoc\tbyte_sau\tms\n"]
    for r in sorted(rows, key=lambda r: -float(r["dac"])):
        ok, ly = chon(r)
        bt = os.path.getsize(os.path.join(GOC_SP4, r["tep"]))
        if ok:
            n, ms, nb, _ = chuyen(r["id"], r["tep"], ra)
            ap[r["id"]] = "%s/%s.glb" % (rel, r["id"])
            out.append("%s\t%s\t%s\t%d\tco\t%s\t%d\t%d\t%.0f\n" % (r["id"], r["dac"], r["tam_giac"], n, ly, bt, nb, ms))
            print(r["id"], n, int(ms), "ms", flush=True)
        else:
            out.append("%s\t%s\t%s\t%s\tkhong\t%s\t%d\t%d\t0\n" % (r["id"], r["dac"], r["tam_giac"], r["tam_giac"], ly, bt, bt))
    open(bang, "w", encoding="utf-8", newline="\n").write("".join(out))
    moi, cur = ["# ban sao toc_tep/danh_muc.toml, kieu tam dac tro sang glb_lop (lop_loat.py)\n"], None
    for d in open(DM_THAT, encoding="utf-8"):
        s = d.strip()
        if s.startswith("id") and "=" in s:
            cur = s.split("=", 1)[1].strip().strip('"')
        if s.startswith("tep") and "=" in s and cur in ap:
            d = 'tep = "%s"\n' % ap[cur]
        moi.append(d)
    open(dm_ra, "w", encoding="utf-8", newline="\n").write("".join(moi))


if __name__ == "__main__":
    main(sys.argv)
