"""Ca npz_tom_tat (NGUON-1.2): tóm tắt 41 khoá của antonia_d.npz đọc thẳng bằng np.load (đúng byte trong file).

Mỗi khoá một hàng (theo thứ tự z.files = thứ tự trong zip): tên, dtype (chuỗi numpy, vd "<f4", "|b1", "<U7"),
ndim, shape (đệm −1 tới 3 chiều), số phần tử, loại (so_nguyen | so_thuc | bool | chuoi), tổng.
Tổng: số nguyên/bool → int64 chính xác (bool = số ô True); thực → math.fsum trên f64 (làm tròn đúng 1 lần) +
tổng |x|; chuỗi → tổng số ký tự (sau khi cắt NUL cuối). Phần tử đầu/cuối theo thứ tự C (phẳng).
"""
from __future__ import annotations

import math

import numpy as np

from _sinh_nguon_hinh_chung import TEN_TEP_ANTONIA, TEP_ANTONIA

SO_CHIEU_MAX = 3


def _loai(a: np.ndarray) -> str:
    k = a.dtype.kind
    return {"b": "bool", "i": "so_nguyen", "u": "so_nguyen", "f": "so_thuc", "U": "chuoi"}[k]


def _hang(ten: str, a: np.ndarray) -> dict:
    lo, phang = _loai(a), a.reshape(-1)
    h = dict(khoa=ten, dtype=a.dtype.str, ndim=a.ndim, shape=list(a.shape) + [-1] * (SO_CHIEU_MAX - a.ndim),
             so_phan_tu=a.size, loai=lo, tong_nguyen=0, tong_thuc=0.0, tong_abs=0.0,
             dau_nguyen=0, cuoi_nguyen=0, dau_thuc=0.0, cuoi_thuc=0.0, dau_chuoi="", cuoi_chuoi="")
    if a.ndim > SO_CHIEU_MAX:
        raise ValueError(f"{ten}: {a.ndim} chiều > {SO_CHIEU_MAX}")
    if a.size == 0:
        return h
    if lo == "chuoi":
        h.update(tong_nguyen=int(sum(len(str(s)) for s in phang)), dau_chuoi=str(phang[0]), cuoi_chuoi=str(phang[-1]))
    elif lo in ("so_nguyen", "bool"):
        x = phang.astype(np.int64)
        h.update(tong_nguyen=int(x.sum(dtype=np.int64)), tong_thuc=float(math.fsum(x.astype(np.float64))),
                 tong_abs=float(math.fsum(np.abs(x).astype(np.float64))),
                 dau_nguyen=int(x[0]), cuoi_nguyen=int(x[-1]), dau_thuc=float(x[0]), cuoi_thuc=float(x[-1]))
    else:
        x = phang.astype(np.float64)
        h.update(tong_thuc=float(math.fsum(x)), tong_abs=float(math.fsum(np.abs(x))),
                 dau_thuc=float(x[0]), cuoi_thuc=float(x[-1]))
    return h


def ca_npz_tom_tat(rng):
    del rng                                      # ca này không ngẫu nhiên
    with np.load(TEP_ANTONIA, allow_pickle=False) as z:
        hang = [_hang(k, z[k]) for k in z.files]
    cot = lambda t, kieu=None: np.array([h[t] for h in hang], kieu) if kieu else [h[t] for h in hang]  # noqa: E731
    vao = {"tep": TEN_TEP_ANTONIA}
    ra = {"so_khoa": len(hang), "khoa": cot("khoa"), "dtype": cot("dtype"), "loai": cot("loai"),
          "ndim": cot("ndim", np.int32), "shape": cot("shape", np.int64), "so_phan_tu": cot("so_phan_tu", np.int64),
          "tong_nguyen": cot("tong_nguyen", np.int64), "tong_thuc": cot("tong_thuc", np.float64),
          "tong_abs": cot("tong_abs", np.float64), "dau_nguyen": cot("dau_nguyen", np.int64),
          "cuoi_nguyen": cot("cuoi_nguyen", np.int64), "dau_thuc": cot("dau_thuc", np.float64),
          "cuoi_thuc": cot("cuoi_thuc", np.float64), "dau_chuoi": cot("dau_chuoi"), "cuoi_chuoi": cot("cuoi_chuoi")}
    ghi = (f"tóm tắt {len(hang)} khoá của {TEN_TEP_ANTONIA}; tổng thực = math.fsum f64; so: nguyên bằng tuyệt đối, "
           "thực |Δ| ≤ 1e-9·max(tong_abs, 1)")
    bao = [f"  {h['khoa']:<22} {h['dtype']:<5} {str(tuple(s for s in h['shape'] if s >= 0)):<14} "
           f"tong={h['tong_nguyen'] if h['loai'] != 'so_thuc' else repr(h['tong_thuc'])}" for h in hang]
    return vao, ra, ghi, bao
