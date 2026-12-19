"""Viết xuong/vang/nguon/KHOA_KHUNG.md: bảng khoá | shape | dtype | ý nghĩa, đọc THẬT từ file đã ghi; khoá cùng dạng
giữa các ca được gộp thành một dòng mẫu (<ca>, <p>, <h>, <K>)."""
from __future__ import annotations

import re
from pathlib import Path

import numpy as np

from _sinh_nguon_khung_y import DAU, GOP, Y

TEP = ("ten_vrm", "khung", "da", "dung", "bx_nhan_vat", "bx_chuyen_dong", "bx_ky_vong", "tu_the_doi")


def _gop(tep, k):
    for mau, thay in GOP.get(tep, ()):
        k = re.sub(mau, thay, k)
    return k


def _bang(tep, z):
    nhom: dict[str, list] = {}
    for k in z.files:
        if not k.startswith("_"):
            nhom.setdefault(_gop(tep, k), []).append(k)
    d = ["| khoá | shape | dtype | ý nghĩa |", "|---|---|---|---|"]
    for g, ds in nhom.items():
        shp = list(dict.fromkeys(str(z[k].shape) for k in ds))
        dt = "/".join(dict.fromkeys(str(z[k].dtype) for k in ds))
        shp_s = " / ".join(shp[:4]) + (" …" if len(shp) > 4 else "")
        d.append(f"| `{g}` | {shp_s} | {dt} | {Y.get(tep, {}).get(g, '')} |")
    return d


def viet(thu_muc: Path) -> int:
    d = list(DAU)
    for tep in TEP:
        with np.load(thu_muc / f"{tep}.npz", allow_pickle=False) as z:
            d += ["", f"## {tep}.npz — {Y[tep]['_']}", *_bang(tep, z)]
            if tep in ("bx_nhan_vat", "bx_chuyen_dong"):
                d += ["", f"`json` = `{str(z['json'])[:300]}`"]
    import chung
    d += ["", "## Băm (sinh cùng lần chạy; khác ngày chỉ `_mo_ta` đổi)", "| file | byte | md5 |", "|---|---|---|"]
    d += [f"| {t}.npz | {(thu_muc / f'{t}.npz').stat().st_size} | {chung.bam_tep(thu_muc / f'{t}.npz').split('md5=')[1]} |"
          for t in TEP]
    (thu_muc / "KHOA_KHUNG.md").write_text("\n".join(d) + "\n", encoding="utf-8")
    return len(d)
