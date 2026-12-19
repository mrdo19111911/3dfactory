"""Hạ tầng KIỂM ĐỘC LẬP DA-0.2 (không import bo_xuong, không dùng hàm tự kiểm của tác giả).

    VANG, TAM                 thư mục golden thật / bản chạy lại (env KIEM_TAM)
    CA_LBS, CA_PHU            danh sách ca (file gốc, không kể file tách theo tư thế)
    doc(ca, goc) -> dict      mọi khoá của <goc>/da/<ca>.npz, đã gộp ra.dinh.<tt> từ các file tách <ca>_<tt>.npz
    q_R(q)                    quaternion (x,y,z,w) → 3×3 (viết lại, không chép)
    fk(cha, nghi, q, t, kieu) -> (W, Mda)   kieu "cong" = T(t0+t)·R0·R(q);  "cuc_bo" = L0·[R(q) | t]
    lbs(dinh, ct, xs, ws, Mda) -> (N,3)     theo CSR, float64
"""
from __future__ import annotations

import json
import os
from pathlib import Path

import numpy as np

GOC = Path(os.environ.get("SP4_GOC") or r"D:\single-person-v4")
VANG = GOC / "xuong" / "vang"
TAM = Path(os.environ.get("KIEM_TAM") or r"C:\Users\Ryzen\AppData\Local\Temp\claude\s\657048288140\scratchpad\vang_tam")
CA_LBS = ["lbs_ong", "lbs_antonia"]
CA_PHU = ["phu_ong", "phu_vai", "phu_hang", "phu_antonia"]


def doc(ca, goc=VANG) -> dict:
    """Đọc thẳng bằng np.load; gộp các file tách (theo _mo_ta.tach_tu_the)."""
    with np.load(Path(goc) / "da" / f"{ca}.npz", allow_pickle=False) as z:
        d = {k: z[k] for k in z.files}
    mt = json.loads(str(d["_mo_ta"]))
    for ten in mt.get("tach_tu_the", []):
        with np.load(Path(goc) / "da" / f"{ten}.npz", allow_pickle=False) as z:
            for k in z.files:
                if k.startswith("ra.dinh."):
                    d[k] = z[k]
                if k.startswith("vao.xoay.") and not np.array_equal(z[k], d[k]):
                    raise ValueError(f"{ten}: {k} khác bản trong {ca}")
    d["_mt"] = mt
    return d


def q_R(q):
    q = np.asarray(q, np.float64)
    n = np.sqrt((q * q).sum(-1, keepdims=True))
    a, b, c, w = np.moveaxis(q / n, -1, 0)
    return np.stack([np.stack([w * w + a * a - b * b - c * c, 2 * (a * b - w * c), 2 * (a * c + w * b)], -1),
                     np.stack([2 * (a * b + w * c), w * w - a * a + b * b - c * c, 2 * (b * c - w * a)], -1),
                     np.stack([2 * (a * c - w * b), 2 * (b * c + w * a), w * w - a * a - b * b + c * c], -1)], -2)


def fk(cha, nghi, q, t, kieu="cong"):
    B = len(cha)
    W = np.zeros((B, 4, 4))
    for b in range(B):
        L0 = nghi[b] if cha[b] < 0 else np.linalg.solve(nghi[cha[b]], nghi[b])
        X = np.eye(4)
        if kieu == "cong":
            X[:3, :3] = L0[:3, :3] @ q_R(q[b])
            X[:3, 3] = L0[:3, 3] + t[b]
        else:
            Q = np.eye(4)
            Q[:3, :3], Q[:3, 3] = q_R(q[b]), t[b]
            X = L0 @ Q
        W[b] = X if cha[b] < 0 else W[cha[b]] @ X
    return W, W @ np.linalg.inv(nghi)


def lbs(dinh, ct, xs, ws, Mda):
    hang = np.repeat(np.arange(len(ct) - 1), np.diff(ct))
    M = Mda[xs]
    p = np.einsum("eij,ej->ei", M[:, :3, :3], dinh[hang]) + M[:, :3, 3]
    out = np.zeros_like(dinh, dtype=np.float64)
    np.add.at(out, hang, ws.astype(np.float64)[:, None] * p)
    return out


def ten_tu_the(d):
    return [str(x) for x in d["vao.tu_the.ten"]]


def lech(a, b) -> float:
    return float(np.abs(np.asarray(a, np.float64) - np.asarray(b, np.float64)).max())
