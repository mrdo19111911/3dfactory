"""Đọc GLB tối thiểu: lưới theo node, vật liệu (màu nền + ảnh), xương (khớp ở tư thế bind). Không nhân ma trận node."""
from __future__ import annotations

import io
import json
import struct

import numpy as np
from PIL import Image

_KIEU = {5126: "<f4", 5125: "<u4", 5123: "<u2", 5121: "<u1"}
_SO = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}


class Glb:
    def __init__(self, duong: str):
        with open(duong, "rb") as f:
            f.read(12)
            n, _ = struct.unpack("<II", f.read(8))
            self.j = json.loads(f.read(n))
            f.read(8)
            self.b = f.read()

    def mang(self, i: int) -> np.ndarray:
        """Accessor i → (n, số thành phần)."""
        a = self.j["accessors"][i]
        v = self.j["bufferViews"][a["bufferView"]]
        kieu, so = np.dtype(_KIEU[a["componentType"]]), _SO[a["type"]]
        dau = v.get("byteOffset", 0) + a.get("byteOffset", 0)
        buoc = v.get("byteStride") or kieu.itemsize * so
        tho = np.frombuffer(self.b, np.uint8, buoc * (a["count"] - 1) + kieu.itemsize * so, dau)
        x = np.lib.stride_tricks.as_strided(tho, (a["count"], kieu.itemsize * so), (buoc, 1))
        x = np.ascontiguousarray(x).view(kieu).reshape(a["count"], so)
        if a.get("normalized"):
            x = x.astype(np.float32) / np.iinfo(kieu).max
        return x

    def luoi(self) -> list[dict]:
        """Mọi lưới: ten (node), vl (tên vật liệu), dinh, tam, uv, và (khop, w) nếu có da."""
        ra = []
        for nut in self.j["nodes"]:
            if "mesh" not in nut:
                continue
            for pr in self.j["meshes"][nut["mesh"]]["primitives"]:
                a = pr["attributes"]
                m = dict(ten=nut["name"], vl=self.j["materials"][pr["material"]]["name"], i_vl=pr["material"],
                         dinh=self.mang(a["POSITION"]).astype(float), tam=self.mang(pr["indices"]).reshape(-1, 3).astype(np.int64),
                         uv=self.mang(a["TEXCOORD_0"]).astype(float) if "TEXCOORD_0" in a else None,
                         phang=a.get("NORMAL") is None)
                if "JOINTS_0" in a:
                    bo = [k for k in (0, 1) if f"JOINTS_{k}" in a]
                    m["khop"] = np.hstack([self.mang(a[f"JOINTS_{k}"]).astype(np.int64) for k in bo])
                    m["w"] = np.hstack([self.mang(a[f"WEIGHTS_{k}"]).astype(float) for k in bo])
                ra.append(m)
        return ra

    def vat_lieu(self, i: int) -> tuple[np.ndarray, np.ndarray | None]:
        """(màu nền RGBA tuyến tính, ảnh RGBA sRGB hoặc None)."""
        m = self.j["materials"][i]
        sg = m.get("extensions", {}).get("KHR_materials_pbrSpecularGlossiness")
        p = sg or m.get("pbrMetallicRoughness", {})
        mau = np.array(p.get("diffuseFactor" if sg else "baseColorFactor", [1, 1, 1, 1]), float)
        t = p.get("diffuseTexture" if sg else "baseColorTexture")
        return mau, None if t is None else self.anh(self.j["textures"][t["index"]]["source"])

    def anh(self, i: int, toi_da: int = 2048) -> np.ndarray:
        v = self.j["bufferViews"][self.j["images"][i]["bufferView"]]
        o = v.get("byteOffset", 0)
        im = Image.open(io.BytesIO(self.b[o:o + v["byteLength"]])).convert("RGBA")
        if max(im.size) > toi_da:
            im.thumbnail((toi_da, toi_da))
        return np.asarray(im)

    def xuong(self) -> tuple[list[str], np.ndarray, np.ndarray]:
        """(tên khớp, cha theo chỉ số khớp (-1), vị trí khớp ở tư thế bind) của da đầu tiên."""
        s = self.j["skins"][0]
        ibm = self.mang(s["inverseBindMatrices"]).reshape(-1, 4, 4).transpose(0, 2, 1).astype(float)
        tra = {n: k for k, n in enumerate(s["joints"])}
        cha = np.full(len(tra), -1)
        for n in s["joints"]:
            for c in self.j["nodes"][n].get("children", []):
                if c in tra:
                    cha[tra[c]] = tra[n]
        return [self.j["nodes"][n]["name"] for n in s["joints"]], cha, np.linalg.inv(ibm)[:, :3, 3]
