"""OBJ (MakeHuman) + anh mau PNG -> GLB chi co toc (G-1). Chi dung thu vien chuan.
Goi: python -I ngoai/_cong_cu_toc/obj_sang_glb.py <tep.obj> <anh_mau.png> <ra.glb> [--khong-alpha]
Ma thoat 0 = xong; khac 0 = tu choi/loi (mot dong ly do tren stderr)."""
import json
import math
import os
import struct
import sys

TOI_DA_TAM_GIAC = 150000
CHUKY_PNG = b"\x89PNG\r\n\x1a\n"
TEN_SCRIPT = "obj_sang_glb.py"


class Loi(Exception):
    pass


def _chi_so(tok, n, dong):
    """Chi so OBJ 1-goc (am = tinh tu cuoi) -> 0-goc."""
    i = int(tok)
    if i < 0:
        i = n + i
    elif i > 0:
        i -= 1
    else:
        raise Loi("chi so 0 khong hop le (dong %d)" % dong)
    if not 0 <= i < n:
        raise Loi("chi so ngoai pham vi (dong %d)" % dong)
    return i


def doc_obj(duong):
    """Tra (toa do, uv, cac mat); moi mat la list (chi_so_v, chi_so_vt)."""
    pos, uv, mats = [], [], []
    with open(duong, "r", encoding="utf-8", errors="replace") as f:
        for dong, s in enumerate(f, 1):
            t = s.split()
            if not t:
                continue
            k = t[0]
            try:
                if k == "v":
                    pos.append((float(t[1]), float(t[2]), float(t[3])))
                elif k == "vt":
                    uv.append((float(t[1]), float(t[2])))
                elif k == "f":
                    mats.append(_doc_mat(t[1:], len(pos), len(uv), dong))
            except (ValueError, IndexError):
                raise Loi("dong %d sai cu phap: %s" % (dong, s.strip()[:40]))
    if not pos or not mats:
        raise Loi("OBJ rong (khong co dinh hoac khong co mat)")
    if not uv:
        raise Loi("OBJ thieu vt")
    return pos, uv, mats


def _doc_mat(toks, npos, nuv, dong):
    if len(toks) < 3:
        raise Loi("mat < 3 dinh (dong %d)" % dong)
    mat = []
    for tk in toks:
        p = tk.split("/")
        if len(p) < 2 or p[1] == "":
            raise Loi("dinh mat thieu vt (dong %d)" % dong)
        mat.append((_chi_so(p[0], npos, dong), _chi_so(p[1], nuv, dong)))
    return mat


def dung_luoi(pos, uv, mats):
    """Tach dinh theo (v, vt) theo thu tu xuat hien; tam giac hoa quat; phap tuyen theo dien tich."""
    ban_do, vp, vu, tris = {}, [], [], []
    for mat in mats:
        ids = []
        for key in mat:
            j = ban_do.get(key)
            if j is None:
                j = ban_do[key] = len(vp)
                vp.append(pos[key[0]])
                vu.append((uv[key[1]][0], 1.0 - uv[key[1]][1]))
            ids.append(j)
        for k in range(1, len(ids) - 1):
            tris.append((ids[0], ids[k], ids[k + 1]))
    if len(tris) > TOI_DA_TAM_GIAC:
        raise Loi("qua %d tam giac (co %d)" % (TOI_DA_TAM_GIAC, len(tris)))
    return vp, vu, tris, _phap_tuyen(vp, tris)


def _phap_tuyen(vp, tris):
    acc = [[0.0, 0.0, 0.0] for _ in vp]
    for a, b, c in tris:
        pa, pb, pc = vp[a], vp[b], vp[c]
        u = (pb[0] - pa[0], pb[1] - pa[1], pb[2] - pa[2])
        w = (pc[0] - pa[0], pc[1] - pa[1], pc[2] - pa[2])
        n = (u[1] * w[2] - u[2] * w[1], u[2] * w[0] - u[0] * w[2], u[0] * w[1] - u[1] * w[0])
        if not all(math.isfinite(x) for x in n) or math.sqrt(n[0] ** 2 + n[1] ** 2 + n[2] ** 2) < 1e-20:
            continue
        for i in (a, b, c):
            acc[i] = [acc[i][0] + n[0], acc[i][1] + n[1], acc[i][2] + n[2]]
    out = []
    for x, y, z in acc:
        d = math.sqrt(x * x + y * y + z * z)
        out.append((x / d, y / d, z / d) if d > 1e-20 else (0.0, 1.0, 0.0))
    return out


def doc_png(duong):
    """Tra (byte, rong, cao, co_alpha) chi doc dau tep PNG."""
    with open(duong, "rb") as f:
        raw = f.read()
    if raw[:8] != CHUKY_PNG or raw[12:16] != b"IHDR":
        raise Loi("anh khong phai PNG")
    rong, cao = struct.unpack(">II", raw[16:24])
    kieu, o = raw[25], 8
    alpha = kieu in (4, 6)
    if kieu == 3:
        while o + 8 <= len(raw):
            dai, ten = struct.unpack(">I4s", raw[o:o + 8])
            if ten == b"tRNS":
                alpha = True
                break
            if ten == b"IDAT":
                break
            o += 12 + dai
    return raw, rong, cao, alpha


def _pad4(b, ch=b"\0"):
    return b + ch * (-len(b) % 4)


def dung_glb(vp, vu, tris, vn, png, ten_obj, dac=False):
    f32 = lambda seq, n: struct.pack("<%df" % (len(seq) * n), *[x for t in seq for x in t])
    pb = f32(vp, 3)
    kt = [pb, f32(vn, 3), f32(vu, 2), struct.pack("<%dI" % (len(tris) * 3), *[i for t in tris for i in t]), png]
    views, off, bin_ = [], 0, b""
    for k, d in enumerate(kt):
        v = {"buffer": 0, "byteOffset": off, "byteLength": len(d)}
        if k < 4:
            v["target"] = 34963 if k == 3 else 34962
        views.append(v)
        bin_ += _pad4(d)
        off = len(bin_)
    fp = struct.unpack("<%df" % (len(vp) * 3), pb)
    lo, hi, n = [min(fp[i::3]) for i in range(3)], [max(fp[i::3]) for i in range(3)], len(vp)
    gltf = {
        "asset": {"version": "2.0", "generator": TEN_SCRIPT},
        "scene": 0, "scenes": [{"nodes": [0]}], "nodes": [{"mesh": 0}],
        "meshes": [{"primitives": [{"attributes": {"POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2},
                                    "indices": 3, "material": 0, "mode": 4}],
                    "extras": {"nguon_obj": ten_obj}}],
        "accessors": [
            {"bufferView": 0, "componentType": 5126, "count": n, "type": "VEC3", "min": lo, "max": hi},
            {"bufferView": 1, "componentType": 5126, "count": n, "type": "VEC3"},
            {"bufferView": 2, "componentType": 5126, "count": n, "type": "VEC2"},
            {"bufferView": 3, "componentType": 5125, "count": len(tris) * 3, "type": "SCALAR"}],
        "bufferViews": views, "buffers": [{"byteLength": len(bin_)}],
        "images": [{"bufferView": 4, "mimeType": "image/png"}],
        "textures": [{"source": 0}],
        "materials": [{"name": "toc", "alphaMode": "OPAQUE" if dac else "BLEND", "doubleSided": True,
                       "pbrMetallicRoughness": {"baseColorTexture": {"index": 0},
                                                "metallicFactor": 0.0, "roughnessFactor": 0.8}}],
    }
    js = _pad4(json.dumps(gltf, sort_keys=True, separators=(",", ":")).encode("utf-8"), b" ")
    tong = 12 + 8 + len(js) + 8 + len(bin_)
    return (struct.pack("<4sII", b"glTF", 2, tong) + struct.pack("<I4s", len(js), b"JSON") + js
            + struct.pack("<I4s", len(bin_), b"BIN\0") + bin_)


def chuyen(obj, png, ra, khong_alpha, vi_tri=None):
    """vi_tri (tuy chon): toa do thay cho 'v' cua obj, cung thu tu/so luong (vd tu .mhclo); mat + uv van cua obj."""
    pos, uv, mats = doc_obj(obj)
    if vi_tri is not None:
        if len(vi_tri) != len(pos):
            raise Loi("vi_tri %d dinh != obj %d dinh" % (len(vi_tri), len(pos)))
        pos = vi_tri
    raw, rong, cao, alpha = doc_png(png)
    if not alpha and not khong_alpha:
        raise Loi("anh khong co kenh trong suot (dung --khong-alpha de ep)")
    vp, vu, tris, vn = dung_luoi(pos, uv, mats)
    glb = dung_glb(vp, vu, tris, vn, raw, os.path.basename(obj), khong_alpha)
    with open(ra, "wb") as f:
        f.write(glb)
    lo, hi = [[round(f([p[i] for p in vp]), 4) for i in range(3)] for f in (min, max)]
    return "dinh=%d tam_giac=%d hop=%s..%s anh=%dx%d alpha=%s" % (
        len(vp), len(tris), lo, hi, rong, cao, "co" if alpha else "khong")


def main(argv):
    co, a = "--khong-alpha" in argv, [x for x in argv if x != "--khong-alpha"]
    if len(a) != 3:
        sys.stderr.write("LOI: dung: obj_sang_glb.py <tep.obj> <anh.png> <ra.glb> [--khong-alpha]\n")
        return 2
    try:
        print(chuyen(a[0], a[1], a[2], co))
    except (Loi, OSError) as e:
        sys.stderr.write("LOI: %s\n" % e)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
