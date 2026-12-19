"""Xuất đồ đã may lên Antonia thành cặp tệp cho app: python xuat.py [--ra THƯ_MỤC] (mặc định xuong/do_mac)."""
from __future__ import annotations

import argparse
import io
import json
import struct
import sys
from pathlib import Path

import numpy as np
from PIL import Image
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import connected_components

from doc_gan import ghi_gan
from dung_do import mac
from hinh import lun
from nguon import BO, GOC, doc_bo
from than import Than
from truong_doi import da_duoi_vai

CANH = 2048  # app cũng thu ảnh về cỡ này
SAT, TI_LE, NHO = 0.03, 0.2, 0.25  # cùng số với SAT_THAN, 1 - TI_LE_OM, CHEO_CUNG của xuong-vai


def loai_manh(th, m, X) -> int:
    """0 ôm: ít nhất 80 % đỉnh cách da ≤ 3 cm. Còn lại là đồ lỏng: mọi khối rời đều nhỏ (hộp bao trong tệp gốc chéo < 25 cm) → 2 cứng (hộp, túi), không → 1 rộng."""
    if (lun(X, th.V, th.tam, th.N)[0] > SAT).mean() <= TI_LE:
        return 0
    g = np.unique(np.round(m["dinh"] / 1e-5), axis=0, return_inverse=True)[1].ravel()  # đỉnh trùng chỗ là một
    T, n = g[m["tam"]], g.max() + 1
    nhan = connected_components(coo_matrix((np.ones(T.size), (T.ravel(), np.roll(T, 1, 1).ravel())), (n, n)), False)[1][g]
    cheo = max(np.linalg.norm(np.ptp(m["dinh"][nhan == c], axis=0)) for c in np.unique(nhan))
    return 2 if cheo < NHO else 1


def anh_png(tho: bytes) -> bytes:
    """Giữ nguyên byte nếu đã là PNG ≤ 2048; JPEG hoặc ảnh lớn hơn thì ghi lại PNG."""
    im = Image.open(io.BytesIO(tho))
    if im.format == "PNG" and max(im.size) <= CANH:
        return tho
    if max(im.size) > CANH:
        im.thumbnail((CANH, CANH), Image.LANCZOS)
    ra = io.BytesIO()
    im.save(ra, "PNG", optimize=True)
    return ra.getvalue()


def vat_lieu(v: dict) -> dict:
    """Vật liệu gốc, bỏ phần mở rộng app không đọc; kiểu specular–glossiness đổi sang metallic–roughness."""
    ra = {k: v[k] for k in ("name", "doubleSided", "alphaMode", "alphaCutoff", "pbrMetallicRoughness", "normalTexture") if k in v}
    sg = v.get("extensions", {}).get("KHR_materials_pbrSpecularGlossiness")
    if sg:
        p = dict(baseColorFactor=sg.get("diffuseFactor", [1, 1, 1, 1]), metallicFactor=0, roughnessFactor=1 - sg.get("glossinessFactor", 1))
        if "diffuseTexture" in sg:
            p["baseColorTexture"] = sg["diffuseTexture"]
        ra["pbrMetallicRoughness"] = p
    return json.loads(json.dumps(ra))


class GhiGlb:
    """Gom mảnh đồ, vật liệu, ảnh (mỗi thứ một lần) thành một GLB không thân, không xương."""

    def __init__(self, goc):
        self.g, self.b, self.vl, self.anh = goc, bytearray(), {}, {}
        self.j = dict(asset=dict(version="2.0", generator="xuong do_theo_than_goc/xuat.py"), scene=0, scenes=[dict(nodes=[])], nodes=[], meshes=[],
                      materials=[], textures=[], images=[], samplers=[dict(magFilter=9729, minFilter=9987, wrapS=10497, wrapT=10497)], accessors=[], bufferViews=[])

    def khoi(self, b: bytes) -> int:
        self.b += b"\0" * (-len(self.b) % 4)
        self.j["bufferViews"].append(dict(buffer=0, byteOffset=len(self.b), byteLength=len(b)))
        self.b += b
        return len(self.j["bufferViews"]) - 1

    def mang(self, a, loai, kieu, **them) -> int:
        self.j["accessors"].append(dict(bufferView=self.khoi(a.tobytes()), componentType=kieu, count=len(a), type=loai, **them))
        return len(self.j["accessors"]) - 1

    def tam_anh(self, t: dict) -> dict:
        i = self.g.j["textures"][t["index"]]["source"]
        if i not in self.anh:
            v = self.g.j["bufferViews"][self.g.j["images"][i]["bufferView"]]
            o = v.get("byteOffset", 0)
            self.j["images"].append(dict(mimeType="image/png", bufferView=self.khoi(anh_png(self.g.b[o:o + v["byteLength"]]))))
            self.anh[i] = len(self.j["textures"])
            self.j["textures"].append(dict(source=len(self.j["images"]) - 1, sampler=0))
        return {"index": self.anh[i]} | ({"scale": t["scale"]} if "scale" in t else {})

    def so_vl(self, i: int) -> int:
        if i not in self.vl:
            v = vat_lieu(self.g.j["materials"][i])
            for cha in (v, v.get("pbrMetallicRoughness", {})):
                for k in [k for k in cha if k.endswith("Texture")]:
                    cha[k] = self.tam_anh(cha[k])
            self.vl[i] = len(self.j["materials"])
            self.j["materials"].append(v)
        return self.vl[i]

    def them(self, m: dict, X):
        x = X.astype("<f4")
        pr = dict(attributes=dict(POSITION=self.mang(x, "VEC3", 5126, min=x.min(0).tolist(), max=x.max(0).tolist()),
                                  TEXCOORD_0=self.mang(m["uv"].astype("<f4"), "VEC2", 5126)),
                  indices=self.mang(m["tam"].astype("<u4").reshape(-1, 1), "SCALAR", 5125), material=self.so_vl(m["i_vl"]))
        self.j["scenes"][0]["nodes"].append(len(self.j["nodes"]))
        self.j["nodes"].append(dict(name=m["ten"], mesh=len(self.j["meshes"])))
        self.j["meshes"].append(dict(name=m["ten"], primitives=[pr]))

    def ghi(self, tep: Path):
        self.b += b"\0" * (-len(self.b) % 4)
        self.j["buffers"] = [dict(byteLength=len(self.b))]
        j = json.dumps(self.j, ensure_ascii=False).encode()
        j += b" " * (-len(j) % 4)
        with open(tep, "wb") as f:
            f.write(struct.pack("<4sII", b"glTF", 2, 28 + len(j) + len(self.b)) + struct.pack("<I4s", len(j), b"JSON") + j)
            f.write(struct.pack("<I4s", len(self.b), b"BIN\0") + self.b)


def xuat(ten: str, ra: Path, th) -> dict:
    """Ghi cặp tệp của một bộ; trả kết quả `mac` để bài kiểm so lại."""
    bo = doc_bo(ten)
    kq = mac(th, bo)
    g = GhiGlb(bo["glb"])
    for m, x in zip(bo["do"], kq["X"]):
        g.them(m, x)
    cu = BO[ten]["cu"]
    g.ghi(ra / f"{cu}.glb")
    an = da_duoi_vai(th.V, th.N, [(x, m["tam"][m["duc"]]) for m, x in zip(bo["do"], kq["X"])])
    loai = [loai_manh(th, m, x) for m, x in zip(bo["do"], kq["X"])]
    de = max(0.0, th.V[:, 1].min() - min(x[:, 1].min() for x in kq["X"]))
    ghi_gan(ra / f"{cu}.gan", kq["B"], loai, an, de)
    for duoi in ("glb", "gan"):
        print(f"{cu}.{duoi}: {(ra / f'{cu}.{duoi}').stat().st_size / 1e6:.2f} MB")
    print(f"  {len(loai)} mảnh, {len(kq['B'].indptr) - 1} đỉnh, da ẩn {an.sum()}/{len(an)}, đế giày {1000 * de:.1f} mm, loại {loai}, {kq['tg']}")
    return dict(bo=bo, kq=kq)


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    p = argparse.ArgumentParser()
    p.add_argument("--ra", type=Path, default=Path(GOC) / "xuong/do_mac")
    ra = p.parse_args().ra
    ra.mkdir(parents=True, exist_ok=True)
    than = Than()
    for t in BO:
        xuat(t, ra, than)
