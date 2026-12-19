"""Cặp tệp đồ đã may `<id>.glb` + `<id>.gan` (ke_hoach/do_da_may_2026-12-16.md): ghi phần `.gan`, đọc lại cả cặp."""
from __future__ import annotations

import struct
from pathlib import Path

import numpy as np
from scipy.sparse import csr_matrix

from doc_glb import Glb

DAU, K = b"GANDO001", 64


def lam_tron(w) -> np.ndarray:
    """Trọng số → u16, mỗi hàng cộng lại đúng 65535 (phần lẻ dồn vào số lớn nhất)."""
    q = np.rint(w * 65535).astype(np.int64)
    q[np.arange(len(q)), q.argmax(1)] += 65535 - q.sum(1)
    return q.astype("<u2")


def ghi_gan(tep: Path, B: csr_matrix, loai, da_an, de_giay: float):
    n_do, n_than = B.shape
    assert (np.diff(B.indptr) == K).all() and n_than <= 65536
    with open(tep, "wb") as f:
        f.write(DAU + struct.pack("<4If", len(loai), n_do, n_than, K, de_giay))
        f.write(np.asarray(loai, np.uint8).tobytes() + np.asarray(da_an, np.uint8).tobytes())
        f.write(B.indices.astype("<u2").tobytes() + lam_tron(B.data.reshape(n_do, K)).tobytes())


def doc_cap(thu_muc: Path, ten: str) -> dict:
    """manh (đỉnh, tam giác, uv, ảnh, màu), o (đỉnh đầu từng mảnh), B, loai, da_an, de_giay. Sai cỡ → báo lỗi."""
    g = Glb(str(thu_muc / f"{ten}.glb"))
    manh = g.luoi()
    for m in manh:
        m["mau"], m["anh"] = g.vat_lieu(m["i_vl"])
    b = (thu_muc / f"{ten}.gan").read_bytes()
    n_manh, n_do, n_than, k, de = struct.unpack_from("<4If", b, 8)
    o = np.cumsum([0] + [len(m["dinh"]) for m in manh])
    if b[:8] != DAU or k != K or n_manh != len(manh) or n_do != o[-1]:
        raise ValueError(f"{ten}: đầu tệp .gan không khớp GLB ({b[:8]}, {n_manh}/{len(manh)} mảnh, {n_do}/{o[-1]} đỉnh, k={k})")
    if len(b) != 28 + n_manh + n_than + 4 * n_do * k:
        raise ValueError(f"{ten}: tệp .gan dài {len(b)} byte, không đúng cỡ")
    p = 28 + n_manh + n_than
    cot, w = (np.frombuffer(b, "<u2", n_do * k, p + 2 * n_do * k * i).astype(int) for i in (0, 1))
    tong = w.reshape(n_do, k).sum(1)
    B = csr_matrix((w / np.repeat(tong, k), cot, np.arange(0, n_do * k + 1, k)), (n_do, n_than))
    return dict(ten=ten, manh=manh, o=o, B=B, tong=tong, loai=np.frombuffer(b, np.uint8, n_manh, 28),
                da_an=np.frombuffer(b, np.uint8, n_than, 28 + n_manh) == 1, de_giay=de)


def dung_do(cap: dict, doi) -> list[np.ndarray]:
    """Đỉnh từng mảnh khi thân dời `doi` (n_than × 3) so với mặc định: đỉnh trong GLB + B·doi."""
    X = np.concatenate([m["dinh"] for m in cap["manh"]]) + cap["B"] @ doi
    return [X[a:b] for a, b in zip(cap["o"], cap["o"][1:])]
