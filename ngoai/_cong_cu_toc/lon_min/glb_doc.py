"""Doc GLB toc (hop dong G-1: 1 luoi, 1 nhom tam giac, anh PNG nhung) bang ma rieng, khong thu vien glTF.
GLB tai ve = du lieu khong tin cay: chi doc, kiem kich thuoc truoc khi cat."""
import io
import json
import struct

import numpy as np
from PIL import Image

KIEU = {5126: "<f4", 5125: "<u4", 5123: "<u2", 5121: "u1"}
SO = {"VEC3": 3, "VEC2": 2, "SCALAR": 1}


def doc(duong):
    """-> P (n,3) f8, N (n,3) f8 hoac None, UV (n,2) f8 (toa do anh, y xuong), I (m,3) i8, anh RGBA (PIL)."""
    f = open(duong, "rb").read()
    if len(f) < 28 or f[:4] != b"glTF":
        raise ValueError("khong phai GLB")
    lj = struct.unpack("<I", f[12:16])[0]
    if 20 + lj + 8 > len(f):
        raise ValueError("GLB cut")
    j = json.loads(f[20:20 + lj])
    b = f[20 + lj + 8:]

    def acc(i):
        a = j["accessors"][i]
        bv = j["bufferViews"][a["bufferView"]]
        n = SO[a["type"]]
        o = bv.get("byteOffset", 0) + a.get("byteOffset", 0)
        dt = np.dtype(KIEU[a["componentType"]])
        if o + a["count"] * n * dt.itemsize > len(b):
            raise ValueError("accessor vuot bo dem")
        return np.frombuffer(b, dtype=dt, count=a["count"] * n, offset=o).reshape(-1, n)

    pr = j["meshes"][0]["primitives"][0]
    at = pr["attributes"]
    P = acc(at["POSITION"]).astype("f8")
    N = acc(at["NORMAL"]).astype("f8") if "NORMAL" in at else None
    UV = acc(at["TEXCOORD_0"]).astype("f8")
    I = acc(pr["indices"]).reshape(-1, 3).astype(np.int64)
    if I.size and (I.max() >= len(P) or I.min() < 0):
        raise ValueError("chi so ngoai khoang")
    bv = j["bufferViews"][j["images"][0]["bufferView"]]
    o = bv.get("byteOffset", 0)
    anh = Image.open(io.BytesIO(b[o:o + bv["byteLength"]]))
    anh.load()
    return P, N, UV, I, anh.convert("RGBA")
