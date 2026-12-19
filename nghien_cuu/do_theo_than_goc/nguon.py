"""Bảng dữ liệu hai bộ đồ (vật liệu nào là đồ, vật liệu nào là thân đo) + đọc về hệ app, mét."""
from __future__ import annotations

import re
import sys

import numpy as np

from doc_glb import Glb

GOC = "D:/single-person-v4/"
CU = GOC + "xuong/kiem/anh_moi/giao_dien_2026-12-15/dot6/ao2/"
sys.path.append(CU)
from lop_chung import doc as doc_cu  # noqa: E402

BO = {
    "congso": dict(tep="models/Origin Obj/gloria.glb", truc=lambda x: x / 100, cu="bo_cong_so",
                   do=r"^MI_(LowerBody|Skirt|Shoes|UpperBody|Gloves)_NPC002$", than=r"^MI_(NPC002|NPC002_0|Face_NPC002)$", thay=None),
    "chien": dict(tep="models/quiet_nude_-_kranaway.glb", truc=lambda x: np.stack([x[:, 0], -x[:, 2], x[:, 1]], 1) / 100, cu="do_chien",
                  do=r"^(material|equipment.*|material_4|bra_metal|material_6|Gloves|panties|stocking)$",
                  than=r"^(Head|Arms|Torso|Legs)(\.001)?$", thay=r"^Gloves$",
                  bo_mon=("Object_44",)),  # vòng buộc tóc: đi kèm mái tóc không có trong bộ
}


def gop(ds):
    """Ghép nhiều lưới: (đỉnh, tam giác, mảnh của từng đỉnh)."""
    o = np.cumsum([0] + [len(m["dinh"]) for m in ds])
    return np.concatenate([m["dinh"] for m in ds]), np.concatenate([m["tam"] + k for m, k in zip(ds, o)]), np.repeat(np.arange(len(ds)), np.diff(o))


def doc_bo(ten: str) -> dict:
    """do = danh sách mảnh đồ; than = lưới thân đo (chỉ để đo, không vẽ); glb."""
    b = BO[ten]
    g = Glb(GOC + b["tep"])
    L = g.luoi()
    for m in L:
        m["dinh"] = b["truc"](m["dinh"])
    do = [m for m in L if re.match(b["do"], m["vl"]) and m["ten"] not in b.get("bo_mon", ())]
    than = [m for m in L if re.match(b["than"], m["vl"])]
    thay = [m for m in L if b["thay"] and re.match(b["thay"], m["vl"])]
    for m in do:
        m["mau"], m["anh"] = g.vat_lieu(m["i_vl"])
        m["duc"] = do_duc(m)
    return dict(ten=ten, glb=g, do=do, than=than, thay=thay)


def do_duc(m) -> np.ndarray:
    """Tam giác nào là vải đục (alpha ở tâm và ba góc đều > 0,5)."""
    if m["anh"] is None:
        return np.full(len(m["tam"]), m["mau"][3] > 0.5)
    h, w = m["anh"].shape[:2]
    u = m["uv"][m["tam"]]
    u = np.concatenate([u, u.mean(1, keepdims=True)], 1) % 1.0
    a = m["anh"][(u[..., 1] * h).astype(int).clip(0, h - 1), (u[..., 0] * w).astype(int).clip(0, w - 1), 3]
    return a.min(1) * m["mau"][3] > 127


def ghep_thu_tu(V, S, V2, T) -> np.ndarray:
    """Cách cũ bỏ vài tam giác suy biến: tìm tam giác gốc ứng với từng tam giác còn lại (quy hoạch động theo độ dài cạnh)."""
    k = len(S) - len(T)
    c = lambda X, F: np.linalg.norm(X[F] - X[np.roll(F, 1, 1)], axis=2) + 1e-5
    a, b = np.log(c(V, S)), np.log(c(V2, T))
    gia = np.stack([np.minimum(np.abs(a[o:o + len(T)] - b).sum(1), 3) for o in range(k + 1)], 1)
    tot, vet = gia[0].copy(), np.zeros((len(T), k + 1), int)
    for j in range(1, len(T)):
        v = [int(np.argmin(tot[: o + 1])) for o in range(k + 1)]
        tot, vet[j] = tot[v] + gia[j], v
    o, ra = int(np.argmin(tot)), np.zeros(len(T), int)
    for j in range(len(T) - 1, -1, -1):
        ra[j], o = j + o, vet[j, o]
    return ra


def do_hien_tai(bo: dict, kho: str, dang: str) -> list[np.ndarray]:
    """Vị trí đồ của CÁCH CŨ, chuyển về chỉ số đỉnh tệp gốc (NaN = đỉnh cách cũ đã bỏ)."""
    g, th = doc_cu(f"{GOC}xuong/_thu/ao2/lop_v12/{BO[bo['ten']]['cu']}")
    r, _ = doc_cu(f"{GOC}xuong/_thu/ao2/{kho}/{BO[bo['ten']]['cu']}")
    ra, cu = [], [x["ten"].split("|")[0] for x in th["manh"]]
    for m in bo["do"]:
        k = cu.index(m["ten"])
        t, s = g[f"tho_tam{k}"], m["tam"]
        s = s[ghep_thu_tu(m["dinh"], s, g[f"tho{k}"], t)]
        X = np.full(m["dinh"].shape, np.nan)
        X[s.ravel()] = r[f"{dang}{k}"][t.ravel()]
        ra.append(X)
    return ra
