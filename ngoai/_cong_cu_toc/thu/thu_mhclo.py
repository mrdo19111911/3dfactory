"""Test mhclo.py bang du lieu gia (tinh tay). Chay: python -I ngoai/_cong_cu_toc/thu/thu_mhclo.py (tu thu muc xuong)"""
import os
import sys
import tempfile

AQ = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(AQ))
import mhclo  # noqa: E402

ket = []


def chk(ten, ok, ct=""):
    ket.append(ok)
    print(("QUA   " if ok else "TRUOT ") + ten + ((" | " + str(ct)) if not ok else ""))


def gan(a, b):
    return all(abs(x - y) < 1e-9 for p, q in zip(a, b) for x, y in zip(p, q))


BASE = "v 0 0 0\nv 2 0 0\nv 0 4 0\nv 0 0 6\nv 2 4 6\n"
CLO = ("# tac gia\nobj_file t.obj\nx_scale 0 1 1.0\ny_scale 0 2 2.0\nz_scale 0 3 3.0\nverts 0\n"
       "0 1 2 0.5 0.25 0.25 0.1 0.2 0.3\n3\n4 4 4 1 0 0 0 0 0\ndelete_verts\n0 1 2\n")


def ghi(d, ten, s):
    p = os.path.join(d, ten)
    open(p, "w").write(s)
    return p


def main():
    with tempfile.TemporaryDirectory() as d:
        base = mhclo.doc_base(ghi(d, "b.obj", BASE))
        chk("doc_base 5 dinh", len(base) == 5, len(base))
        obj, ts, refs = mhclo.doc_mhclo(ghi(d, "a.mhclo", CLO))
        chk("doc_mhclo: obj_file + 3 ti le + 3 refs (delete_verts khong lan vao)", obj == "t.obj" and len(ts) == 3 and len(refs) == 3, (obj, ts, refs))
        # ti le: x=|0-2|/1=2, y=|0-4|/2=2, z=|0-6|/3=2 ; dinh0 = .5*(0,0,0)+.25*(2,0,0)+.25*(0,4,0)+(0.1,0.2,0.3)*2 = (0.7,1.4,0.6)
        mong = [(0.7, 1.4, 0.6), (0.0, 0.0, 6.0), (2.0, 4.0, 6.0)]
        ra = mhclo.vi_tri_dinh(base, os.path.join(d, "a.mhclo"), 3)
        chk("vi tri theo trong so + lech*ti le + dong 1 chi so", gan(ra, mong), ra)
        _, _, r2 = mhclo.doc_mhclo(os.path.join(d, "a.mhclo"))
        chk("khong co scale -> ti le 1", gan(mhclo.dung_vi_tri(base, {}, [[0, 1, 2, 1, 0, 0, 0.5, 0, 0]]), [(0.5, 0, 0)]))
        try:
            mhclo.vi_tri_dinh(base, os.path.join(d, "a.mhclo"), 4)
            chk("lech so dinh bao loi", False)
        except mhclo.LoiMhclo as e:
            chk("lech so dinh bao loi", "lech so dinh" in str(e), e)
        for ten, s in (("chi so ngoai base", "verts 0\n0 1 9 1 0 0 0 0 0\n"), ("dong 5 so", "verts 0\n1 2 3 4 5\n")):
            try:
                mhclo.vi_tri_dinh(base, ghi(d, "x.mhclo", s), None)
                chk(ten + " bao loi", False)
            except mhclo.LoiMhclo as e:
                chk(ten + " bao loi", True)
    print("TONG: %d/%d qua" % (sum(ket), len(ket)))
    return 0 if all(ket) else 1


if __name__ == "__main__":
    sys.exit(main())
