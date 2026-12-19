"""Tu thu obj_sang_glb.py bang ma doc GLB tu viet (khong thu vien glTF).
Chay: python -I ngoai/_cong_cu_toc/thu/thu_chuyen.py   (tu thu muc xuong)"""
import json
import os
import struct
import subprocess
import sys
import tempfile
import zlib

AQ = os.path.dirname(os.path.abspath(__file__))
SCRIPT = os.path.join(os.path.dirname(AQ), "obj_sang_glb.py")
OBJ = os.path.join(AQ, "o_vuong.obj")
PNG = os.path.join(AQ, "o_vuong.png")
ket = []


def chk(ten, ok, chi_tiet=""):
    ket.append(ok)
    print(("QUA   " if ok else "TRUOT ") + ten + ((" | " + str(chi_tiet)) if not ok else ""))


def chunk(ten, d):
    return struct.pack(">I", len(d)) + ten + d + struct.pack(">I", zlib.crc32(ten + d))


def ghi_png(duong, kieu, rong=2, cao=2, trns=False):
    kenh = {6: 4, 2: 3}.get(kieu, 1)
    raw = b"".join(b"\0" + bytes(range(10, 10 + rong * kenh)) for _ in range(cao))
    out = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", rong, cao, 8, kieu, 0, 0, 0))
    if kieu == 3:
        out += chunk(b"PLTE", bytes(3 * 256))
        if trns:
            out += chunk(b"tRNS", b"\x80")
    out += chunk(b"IDAT", zlib.compress(raw)) + chunk(b"IEND", b"")
    open(duong, "wb").write(out)


def chay(obj, png, ra, *them):
    r = subprocess.run([sys.executable, "-I", SCRIPT, obj, png, ra, *them], capture_output=True, text=True)
    return r.returncode, r.stdout.strip(), r.stderr.strip()


def doc_glb(duong):
    b = open(duong, "rb").read()
    mg, ver, tong = struct.unpack("<4sII", b[:12])
    assert mg == b"glTF" and ver == 2 and tong == len(b)
    dj, tj = struct.unpack("<I4s", b[12:20])
    assert tj == b"JSON" and dj % 4 == 0
    js = json.loads(b[20:20 + dj])
    o = 20 + dj
    db, tb = struct.unpack("<I4s", b[o:o + 8])
    assert tb == b"BIN\0" and db % 4 == 0 and o + 8 + db == len(b)
    return js, b[o + 8:o + 8 + db]


def view(js, bin_, i):
    v = js["bufferViews"][i]
    assert v["byteOffset"] % 4 == 0
    return bin_[v["byteOffset"]:v["byteOffset"] + v["byteLength"]]


def thu_chinh(tmp):
    ra = os.path.join(tmp, "a.glb")
    rc, out, err = chay(OBJ, PNG, ra)
    chk("chay o_vuong ma 0", rc == 0, err)
    print("      ", out)
    js, bin_ = doc_glb(ra)
    acc = js["accessors"]
    chk("so dinh 4", acc[0]["count"] == 4 and acc[1]["count"] == 4 and acc[2]["count"] == 4, acc)
    chk("so chi so 6 (2 tam giac)", acc[3]["count"] == 6 and acc[3]["componentType"] == 5125)
    pos = struct.unpack("<12f", view(js, bin_, 0))
    chk("toa do giu nguyen", pos == (0, 0, 0, 2, 0, 0, 2, 3, 0, 0, 3, 0), pos)
    chk("POSITION min/max", acc[0]["min"] == [0, 0, 0] and acc[0]["max"] == [2, 3, 0], (acc[0]["min"], acc[0]["max"]))
    uv = struct.unpack("<8f", view(js, bin_, 2))
    chk("UV da lat v", uv == (0, .75, 1, .75, 1, .25, 0, .25), uv)
    nor = struct.unpack("<12f", view(js, bin_, 1))
    chk("phap tuyen +z", nor == (0, 0, 1) * 4, nor)
    idx = struct.unpack("<6I", view(js, bin_, 3))
    chk("tam giac hoa quat", idx == (0, 1, 2, 0, 2, 3), idx)
    chk("byte anh nhung trung PNG goc", view(js, bin_, 4) == open(PNG, "rb").read())
    mat, img = js["materials"][0], js["images"][0]
    chk("alphaMode BLEND + doubleSided", mat["alphaMode"] == "BLEND" and mat["doubleSided"] is True, mat)
    pbr = mat["pbrMetallicRoughness"]
    chk("kim loai 0 / nham 0.8", pbr["metallicFactor"] == 0 and pbr["roughnessFactor"] == 0.8, pbr)
    chk("mimeType png", img["mimeType"] == "image/png")
    chk("generator + nguon_obj la ten tep", js["asset"]["generator"] == "obj_sang_glb.py"
        and js["meshes"][0]["extras"]["nguon_obj"] == "o_vuong.obj", js["meshes"][0].get("extras"))
    chk("1 nut 1 luoi 1 nhom", len(js["nodes"]) == 1 and len(js["meshes"]) == 1 and len(js["meshes"][0]["primitives"]) == 1)
    ra2 = os.path.join(tmp, "b.glb")
    chay(OBJ, PNG, ra2)
    chk("hai lan chay trung tung byte", open(ra, "rb").read() == open(ra2, "rb").read())


def thu_tu_choi(tmp):
    def ghi(ten, nd):
        p = os.path.join(tmp, ten)
        open(p, "w").write(nd)
        return p
    ra = os.path.join(tmp, "x.glb")
    rong = ghi("rong.obj", "# khong co gi\n")
    chk("OBJ rong bi tu choi", chay(rong, PNG, ra)[0] != 0)
    thieu = ghi("thieu.obj", "v 0 0 0\nv 1 0 0\nv 1 1 0\nf 1 2 3\n")
    rc, _, err = chay(thieu, PNG, ra)
    chk("thieu vt bi tu choi", rc != 0 and "vt" in err, err)
    chk("OBJ co v/f nhung khong vt: mat 1/1 van loi", chay(
        ghi("thieu2.obj", "v 0 0 0\nv 1 0 0\nv 1 1 0\nf 1/1 2/1 3/1\n"), PNG, ra)[0] != 0)
    khong = ghi("khongpng.png", "day khong phai png")
    chk("anh khong phai PNG bi tu choi", chay(OBJ, khong, ra)[0] != 0)
    rgb = os.path.join(tmp, "rgb.png")
    ghi_png(rgb, 2)
    rc, _, err = chay(OBJ, rgb, ra)
    chk("anh RGB khong alpha bi tu choi", rc != 0 and "trong suot" in err, err)
    chk("--khong-alpha cho ep", chay(OBJ, rgb, ra, "--khong-alpha")[0] == 0)
    pal = os.path.join(tmp, "pal.png")
    ghi_png(pal, 3)
    chk("PNG bang mau khong tRNS bi tu choi", chay(OBJ, pal, ra)[0] != 0)
    ghi_png(pal, 3, trns=True)
    chk("PNG bang mau co tRNS duoc nhan alpha", chay(OBJ, pal, ra)[0] == 0)
    gray = os.path.join(tmp, "gray_a.png")
    ghi_png(gray, 4)
    chk("PNG xam+alpha (kieu 4) duoc nhan", chay(OBJ, gray, ra)[0] == 0)
    nhieu = ghi("nhieu.obj", "v 0 0 0\nv 1 0 0\nv 1 1 0\nvt 0 0\n" + "f 1/1 2/1 3/1\n" * 150001)
    rc, _, err = chay(nhieu, PNG, ra)
    chk("> 150000 tam giac bi tu choi", rc != 0 and "150000" in err, err)
    am = ghi("am.obj", "v 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\nvt 0 0\nvt 1 0\nvt 1 1\nvt 0 1\n"
             "f -4/-4 -3/-3 -2/-2 -1/-1\nf 1/1//2 2/2 3/3\n")
    rc, out, err = chay(am, PNG, ra)
    chk("chi so am + mat 5 dinh... (cu phap la -> loi hoac qua)", rc in (0, 1), err)
    rc, out, err = chay(ghi("am2.obj", "v 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\nvt 0 0\nvt 1 0\nvt 1 1\nvt 0 1\n"
                            "f -4/-4/1 -3/-3/1 -2/-2/1 -1/-1/1\n"), PNG, ra)
    chk("chi so am (f a/b/c) cho 4 dinh 2 tam giac", rc == 0 and "dinh=4 tam_giac=2" in out, (out, err))


def kiem_glb(glb, obj):
    """Doc lai GLB that, doi chieu voi OBJ goc. Tra (dict so lieu, list loi). Can PIL de dem alpha."""
    import io
    loi, js, bin_ = [], *doc_glb(glb)
    pairs, tam, nv = set(), 0, 0
    for s in open(obj, encoding="utf-8", errors="replace"):
        t = s.split()
        if t[:1] == ["v"]:
            nv += 1
        elif t[:1] == ["f"]:
            tam += len(t) - 3
            for x in t[1:]:
                a = x.split("/")
                pairs.add((int(a[0]) if int(a[0]) > 0 else nv + int(a[0]) + 1, a[1]))
    acc = js["accessors"]
    if acc[0]["count"] != len(pairs):
        loi.append("dinh %d != %d" % (acc[0]["count"], len(pairs)))
    if acc[3]["count"] != tam * 3:
        loi.append("tam giac %d != %d" % (acc[3]["count"] // 3, tam))
    lo, hi = acc[0]["min"], acc[0]["max"]
    if not all(abs(x) < 1e6 for x in lo + hi):
        loi.append("hop bao khong huu han")
    rong = hi[0] - lo[0]
    if not 1.49 <= rong <= 3.0:
        loi.append("rong ngang %.2f ngoai 1.5-3" % rong)
    from PIL import Image
    im = Image.open(io.BytesIO(view(js, bin_, 4))).convert("RGBA")
    amin = im.getchannel("A").getextrema()[0]
    if amin >= 255 and js["materials"][0]["alphaMode"] != "OPAQUE":
        loi.append("anh khong co alpha < 255")
    return {"dinh": acc[0]["count"], "tam_giac": acc[3]["count"] // 3, "hop": (lo, hi), "anh": im.size, "alpha_min": amin}, loi


def main():
    if not os.path.exists(PNG):
        ghi_png(PNG, 6)
        print("da sinh", PNG)
    with tempfile.TemporaryDirectory() as tmp:
        thu_chinh(tmp)
        thu_tu_choi(tmp)
    print("TONG: %d/%d qua" % (sum(ket), len(ket)))
    return 0 if all(ket) else 1


if __name__ == "__main__":
    sys.exit(main())
