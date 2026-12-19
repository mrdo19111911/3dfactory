"""Dau mau cua ho toc MakeHuman (G-5): phan DAU cua nhom `body` trong base.obj -> GLB chi co dau.
Giu NGUYEN toa do + don vi cua base.obj (dm, y len, mat +z) y nhu obj_sang_glb.py lam voi toc (khong doi truc).
Bo moi nhom khac `body` (helper-*, joint-*). Cat o co: lat co tiet dien (be ngang x be sau) nho nhat giua cam va vai.
Chi thu vien chuan, tat dinh. Goi: python -I ngoai/_cong_cu_toc/tao_dau_mau.py <base.obj> <ra.glb>"""
import json
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from obj_sang_glb import _pad4, _phap_tuyen  # noqa: E402

BUOC = 0.05  # be day lat khi do be ngang (dm)


def doc_than(duong):
    """(toa do moi dinh, cac mat cua nhom body) — mat la list chi so 0-goc."""
    pos, mats, nhom = [], [], None
    with open(duong, "r", encoding="utf-8", errors="replace") as f:
        for s in f:
            t = s.split()
            if not t:
                continue
            if t[0] == "v":
                pos.append((float(t[1]), float(t[2]), float(t[3])))
            elif t[0] == "g":
                nhom = t[1] if len(t) > 1 else None
            elif t[0] == "f" and nhom == "body":
                mats.append([int(x.split("/")[0]) - 1 for x in t[1:]])
    if not mats:
        raise SystemExit("LOI: khong co nhom body")
    return pos, mats


def y_cat_co(pos, ids):
    """Quet lat tu dinh dau xuong: W = be ngang lon nhat cua dau; qua cam (be < 0,75 W) roi toi vai (> 1,2 W)
    thi dung; tra y giua lat co tiet dien (be ngang x be sau) nho nhat trong doan do (cam rong ngang nhu co
    nhung sau hon nhieu)."""
    top = max(pos[i][1] for i in ids)
    lat = {}
    for i in ids:
        k = int((top - pos[i][1]) / BUOC)
        b, z0, z1 = lat.get(k, (0.0, float("inf"), float("-inf")))
        lat[k] = (max(b, abs(pos[i][0])), min(z0, pos[i][2]), max(z1, pos[i][2]))
    w, qua_cam, hep = 0.0, False, None
    for k in range(max(lat) + 1):
        if k not in lat:
            continue
        b, z0, z1 = lat[k]
        if not qua_cam:
            w = max(w, b)
            qua_cam = b < 0.75 * w
        elif b > 1.2 * w:
            break
        if qua_cam and (hep is None or b * (z1 - z0) < hep[1]):
            hep = (k, b * (z1 - z0))
    if hep is None:
        raise SystemExit("LOI: khong tim thay co")
    return top - (hep[0] + 0.5) * BUOC


def dung_glb(vp, tris):
    vn = _phap_tuyen(vp, tris)
    pb = struct.pack("<%df" % (len(vp) * 3), *[x for p in vp for x in p])
    nb = struct.pack("<%df" % (len(vn) * 3), *[x for p in vn for x in p])
    ib = struct.pack("<%dI" % (len(tris) * 3), *[i for t in tris for i in t])
    views, bin_ = [], b""
    for k, d in enumerate((pb, nb, ib)):
        views.append({"buffer": 0, "byteOffset": len(bin_), "byteLength": len(d), "target": 34963 if k == 2 else 34962})
        bin_ += _pad4(d)
    lo, hi = [min(p[i] for p in vp) for i in range(3)], [max(p[i] for p in vp) for i in range(3)]
    gltf = {
        "asset": {"version": "2.0", "generator": "tao_dau_mau.py"},
        "scene": 0, "scenes": [{"nodes": [0]}], "nodes": [{"mesh": 0, "name": "dau_mau"}],
        "meshes": [{"primitives": [{"attributes": {"POSITION": 0, "NORMAL": 1}, "indices": 2, "mode": 4}],
                    "extras": {"nguon_obj": "base.obj (nhom body, phan dau)"}}],
        "accessors": [
            {"bufferView": 0, "componentType": 5126, "count": len(vp), "type": "VEC3", "min": lo, "max": hi},
            {"bufferView": 1, "componentType": 5126, "count": len(vp), "type": "VEC3"},
            {"bufferView": 2, "componentType": 5125, "count": len(tris) * 3, "type": "SCALAR"}],
        "bufferViews": views, "buffers": [{"byteLength": len(bin_)}],
    }
    js = _pad4(json.dumps(gltf, sort_keys=True, separators=(",", ":")).encode("utf-8"), b" ")
    tong = 12 + 8 + len(js) + 8 + len(bin_)
    return (struct.pack("<4sII", b"glTF", 2, tong) + struct.pack("<I4s", len(js), b"JSON") + js
            + struct.pack("<I4s", len(bin_), b"BIN\0") + bin_)


def main(argv):
    if len(argv) != 2:
        sys.stderr.write("LOI: dung: tao_dau_mau.py <base.obj> <ra.glb>\n")
        return 2
    pos, mats = doc_than(argv[0])
    y0 = y_cat_co(pos, sorted({i for m in mats for i in m}))
    moi, vp, tris = {}, [], []
    for m in mats:
        if min(pos[i][1] for i in m) < y0:
            continue
        ids = []
        for i in m:
            if i not in moi:
                moi[i] = len(vp)
                vp.append(pos[i])
            ids.append(moi[i])
        tris += [(ids[0], ids[k], ids[k + 1]) for k in range(1, len(ids) - 1)]
    with open(argv[1], "wb") as f:
        f.write(dung_glb(vp, tris))
    print("y_cat=%.4f dinh=%d tam_giac=%d hop_y=%.4f..%.4f" % (y0, len(vp), len(tris), min(p[1] for p in vp), max(p[1] for p in vp)))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
