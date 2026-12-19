"""python -I kiem_xuat.py <tep.glb|vrm> ... -- in co tung anh trong tep xuat + so tam giac tung luoi (doc bang ma rieng)."""
import io
import json
import struct
import sys

from PIL import Image

for f in sys.argv[1:]:
    b = open(f, "rb").read()
    cl = struct.unpack("<I", b[12:16])[0]
    j = json.loads(b[20:20 + cl])
    bin0 = 20 + cl + 8
    print(f.split("/")[-1], "anh", len(j.get("images", [])))
    for k, im in enumerate(j.get("images", [])):
        bv = j["bufferViews"][im["bufferView"]]
        o = bin0 + bv.get("byteOffset", 0)
        w, h = Image.open(io.BytesIO(b[o:o + bv["byteLength"]])).size
        print("  anh", k, im.get("name"), im.get("mimeType"), "%dx%d" % (w, h), bv["byteLength"])
    for m in j["meshes"]:
        n = sum(j["accessors"][p["indices"]]["count"] // 3 for p in m["primitives"] if "indices" in p)
        print("  luoi", m.get("name"), n)
