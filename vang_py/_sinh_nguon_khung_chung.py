"""Phần chung cho sinh_nguon_khung.py (NGUON-6.2): nạp Antonia mặc định, `_mo_ta` có sha256 mọi module đã nạp.

    tep_nguon_mac_dinh() -> Path    đúng đường dẫn mặc định của bo_xuong.ghep.nap_nguon (antonia_e.npz)
    nap_antonia()        -> newcharmorph NhanVat (qua newcharmorph.kho_tep, KHÔNG import bo_xuong.ghep)
    mo_ta(ca, lenh, them_tep=(), **them) -> dict cho chung.ghi_vang
    kiem_khong_phu(mt)   ném RuntimeError nếu bo_xuong.phu / _phu_* / ghep bị nạp
"""
from __future__ import annotations

import datetime
import os
import sys
from pathlib import Path

import numpy as np

import chung

VP = Path(__file__).resolve().parent
GOC = Path(os.environ.get("SP4_GOC") or VP.parents[1])
SEED = {"ten_vrm": 601, "khung": 602, "da": 603, "dung": 604, "bx": 605, "tu_the_doi": 606}


def tep_nguon_mac_dinh() -> Path:
    import newcharmorph
    return Path(newcharmorph.__file__).resolve().parent / "du_lieu" / "antonia_e.npz"


def nap_antonia():
    from newcharmorph.kho_tep import nap_nhan_vat_npz
    return nap_nhan_vat_npz(str(tep_nguon_mac_dinh()))


def module_da_nap() -> list[Path]:
    """File .py của mọi module bo_xuong / newcharmorph / vang_py trong sys.modules (+ script chính), sắp xếp."""
    goc_ok = [(GOC / "bo_xuong").resolve(), (GOC / "newcharmorph").resolve(), VP]
    ds = {(VP / "sinh_nguon_khung.py").resolve()}
    for m in list(sys.modules.values()):
        f = getattr(m, "__file__", None)
        if f and f.endswith(".py") and any(Path(f).resolve().is_relative_to(g) for g in goc_ok):
            ds.add(Path(f).resolve())
    return sorted(ds, key=lambda p: str(p).lower())


def mo_ta(ca: str, lenh: str, them_tep=(), **them) -> dict:
    mt = chung.mo_ta_chuan(f"{lenh} --ca {ca}", module_da_nap() + [Path(t) for t in them_tep])
    for t in mt["tep_nguon"]:                 # đường dẫn tương đối so với gốc dự án (băm/kích thước giữ nguyên)
        dd = Path(t["duong_dan"]).resolve()
        if dd.is_relative_to(GOC.resolve()):
            t["duong_dan"] = dd.relative_to(GOC.resolve()).as_posix()
    mt.update(goc_du_an="SP4_GOC (tep_nguon.duong_dan tương đối so với gốc này)",
              ngay=datetime.date.today().isoformat(), seed=SEED.get(ca), numpy=np.__version__, **them)
    kiem_khong_phu(mt)
    return mt


def kiem_khong_phu(mt: dict | None = None) -> None:
    """bo_xuong.phu / bo_xuong._phu_* / bo_xuong.ghep không được nằm trong sys.modules (ghep.py chỉ được băm)."""
    cam = [m for m in sys.modules if m in ("bo_xuong.phu", "bo_xuong.ghep") or m.startswith("bo_xuong._phu_")]
    if cam:
        raise RuntimeError(f"module cấm bị nạp: {cam}")
