"""Đo lại góc của 17 tư thế chuẩn từ ma trận thế giới (hệ Python) — đối chiếu góc khai báo (DA-3.13: ± 0,5°).

    do_lai(kh, W, ten) -> dict   W (B,4,4) của tư thế `ten`
"""
from __future__ import annotations

import numpy as np

from _sinh_da_phu_tu_the import BEN, LEN, _dau, _goc, _i


def _quay(W, kh, vrm) -> float:
    """Góc xoay thế giới (độ) của xương so với lúc nghỉ."""
    i = _i(kh, vrm)
    R = W[i, :3, :3] @ kh.nghi[i, :3, :3].T
    return float(np.degrees(np.arccos(np.clip((np.trace(R) - 1) / 2, -1.0, 1.0))))


def do_lai(kh, W, ten) -> dict:
    """Số đo lại từ W (B,4,4) hệ Python, để đối chiếu với góc khai báo (DA-3.13: ± 0,5°)."""
    p = lambda v: W[_i(kh, v), :3, 3]  # noqa: E731
    khop = lambda b, a, c, d: _goc(p(b + c) - p(b + a), p(b + d) - p(b + c))  # noqa: E731
    r = {}
    for b in BEN:
        if ten.startswith("khuyu_") or ten == "van_cang_tay_90":
            r[b + "_khuyu"] = khop(b, "UpperArm", "LowerArm", "Hand")
        if ten in ("goi_120", "ngoi_xom"):
            r[b + "_goi"] = khop(b, "UpperLeg", "LowerLeg", "Foot")
        if ten in ("hang_90", "ngoi_xom"):
            r[b + "_hang"] = _goc(p(b + "LowerLeg") - p(b + "UpperLeg"), _dau(kh, b + "LowerLeg") - _dau(kh, b + "UpperLeg"))
        if ten == "ngoi_xom":
            u0 = _goc(_dau(kh, b + "Foot") - _dau(kh, b + "LowerLeg"), _dau(kh, b + "Toes") - _dau(kh, b + "Foot"))
            r[b + "_co_chan_doi"] = khop(b, "LowerLeg", "Foot", "Toes") - u0
        if ten.startswith("vai_"):
            r[b + "_vai"] = _goc(p(b + "LowerArm") - p(b + "UpperArm"), -LEN)
        if ten == "van_cang_tay_90":
            r[b + "_quay_cang_tay"] = _quay(W, kh, b + "LowerArm")
        if ten == "nam_tay":
            r[b + "_dau_ngon_giua_toi_co_tay_m"] = float(np.linalg.norm(p(b + "MiddleDistal") - p(b + "Hand")))
            r[b + "_luc_nghi_m"] = float(np.linalg.norm(_dau(kh, b + "MiddleDistal") - _dau(kh, b + "Hand")))
    if ten.startswith("co_"):
        r["quay_head"] = _quay(W, kh, "head")
    if ten == "van_than_45":
        r["quay_upperChest"] = _quay(W, kh, "upperChest")
    return r
