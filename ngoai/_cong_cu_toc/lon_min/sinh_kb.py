"""python -I sinh_kb.py <ra kb.txt> <thu_muc anh tuyet doi> <hau_to> <bien_the,...> <id> [...] -- kich ban chup: Bo cong so truoc,
moi kieu x bien the x goc nhin (Truoc, Ben, Sau, thu "Tren"). Ten nut = "<id bo mh_> <bien the>"."""
import sys


def main(a):
    ra, thu, hau, bts, ids = a[1], a[2].rstrip("/") + "/", a[3], a[4].split(","), a[5:]
    L = ["cho_xong 600", "the Quần áo", "bam Bộ công sở", "cho_xong 600", "the Tóc", "cho 2"]
    for i in ids:
        for b in bts:
            L += ["bam %s %s" % (i[3:], b), "cho_xong 300", "cho 1"]
            for v, ten in (("Trước", "truoc"), ("Bên", "ben"), ("Sau", "sau")):
                L += ["bam " + v, "cho 1.5", "chup %s%s__%s__%s__%s.png" % (thu, i, b, ten, hau)]
    L += ["bam Trên", "cho 1.5", "chup %sthu_tren__%s.png" % (thu, hau), "thoat"]
    open(ra, "w", encoding="utf-8").write("\n".join(L) + "\n")


if __name__ == "__main__":
    main(sys.argv)
