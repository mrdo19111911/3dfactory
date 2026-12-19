"""python -I sinh_p4.py <thu_muc p4> <id,...> [nhom] -- (nhom: hau to ten tep dm_/kb_; khung Toc chi hien ~4 kieu danh muc) pha 4: hai danh muc thu (that / lop3) xep cac kieu can bam len dau,
chep chan_toc.toml canh moi danh muc, sinh kich ban chup (Bo cong so truoc; moi kieu x Truoc/Ben/Sau) cho 2 cot x 2 co
man, va kich ban do (1 anh / kieu: app khong dung tang 3D khi kich ban khong chup) cho danh muc goc. Bam nut theo `ten` trong danh muc."""
import os
import re
import shutil
import sys

XUONG = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
NGUON = {"that": os.path.join(XUONG, "toc_tep", "danh_muc.toml"),
         "lop": os.path.join(XUONG, "_log", "dot_1812h", "lon_min", "danh_muc_lop3.toml")}


def tach(txt):
    dau, *khoi = re.split(r"(?m)^\[\[toc\]\]\s*$", txt)
    return dau, ["[[toc]]" + k for k in khoi]


def id_ten(k):
    return re.search(r'(?m)^id = "([^"]+)"', k).group(1), re.search(r'(?m)^ten = "([^"]+)"', k).group(1)


def kb(ra, ten, thu, cot, hau, chup=True):
    L = ["cho_xong 600", "the Quần áo", "bam Bộ công sở", "cho_xong 600", "the Tóc", "cho 2"]
    for i, t in ten:
        L += ["bam " + t, "cho_xong 300", "cho 4"]
        for v, g in ((("Trước", "truoc"), ("Bên", "ben"), ("Sau", "sau")) if chup else (("Trước", "truoc"),)):
            L += ["bam " + v, "cho 3", "chup %s/%s__%s__%s__%s.png" % (thu, i, cot, g, hau)]
    L += ["thoat"]
    open(ra, "w", encoding="utf-8").write("\n".join(L) + "\n")


def main(a):
    p4, ids = os.path.abspath(a[1]), a[2].split(",")
    nhom = a[3] if len(a) > 3 else ""
    tho = os.path.join(p4, "tho").replace("\\", "/")
    os.makedirs(tho, exist_ok=True)
    cct = os.path.join(XUONG, "toc_tep", "chan_toc.toml")
    canh = os.path.join(os.path.dirname(NGUON["lop"]), "chan_toc.toml")
    if not os.path.exists(canh):
        shutil.copyfile(cct, canh)
    shutil.copyfile(cct, os.path.join(p4, "chan_toc.toml"))
    for cot, nguon in NGUON.items():
        dau, khoi = tach(open(nguon, encoding="utf-8").read())
        theo = {id_ten(k)[0]: k for k in khoi}
        dau_tien = [theo[i] for i in ids]
        con = [k for k in khoi if id_ten(k)[0] not in ids]
        txt = dau.rstrip("\n") + "\n# pha 4: ban sao, chi doi thu tu (%s len dau)\n\n" % ",".join(ids)
        txt += "".join(k.rstrip("\n") + "\n\n" for k in dau_tien + con)
        open(os.path.join(p4, "dm_%s%s.toml" % (cot, nhom)), "w", encoding="utf-8", newline="\n").write(txt)
        ten = [id_ten(theo[i]) for i in ids]
        for hau in ("1080", "800"):
            kb(os.path.join(p4, "kb_%s%s%s.txt" % (cot, hau, nhom)), ten, tho, cot, hau)
        kb(os.path.join(p4, "kb_%sdo%s.txt" % (cot, nhom)), ten, tho, cot, "do", chup=False)
        print(cot, len(ten), "kieu")


if __name__ == "__main__":
    main(sys.argv)
