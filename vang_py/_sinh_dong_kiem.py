"""Chế độ `--kiem` (so băm nguồn hiện tại với băm ghi trong npz, không ghi gì) và chạy pytest trước khi sinh.

    kiem_bam(thu_muc) -> int (số npz CU)
    chay_pytest() -> (ok: bool, dong_cuoi: str, toan_bo: str)
"""
from __future__ import annotations

import json
import os
import subprocess
import sys
from pathlib import Path

import numpy as np

import _sinh_dong_chung as c
import chung

TEST = ["bo_xuong/tests/test_dong_tac.py", "bo_xuong/tests/test_dong_tac_thu.py", "bo_xuong/tests/test_dong_tac_xoay.py",
        "bo_xuong/tests/test_dong_di_chan.py", "bo_xuong/tests/test_dong_khuyu.py"]


def _ten(p) -> str:
    return str(p).replace("\\", "/").split("/bo_xuong/")[-1]


def kiem_bam(thu_muc: Path) -> int:
    hien = {_ten(p): chung.bam_tep(p) for p in c.tep_nguon()}
    ds = sorted(thu_muc.glob("*.npz"))
    if not ds:
        print(f"không có npz nào trong {thu_muc}")
        return 1
    cu_theo_tep, so_cu = {t: [] for t in hien}, 0
    for p in ds:
        with np.load(p, allow_pickle=False) as z:
            mt = json.loads(str(z["_mo_ta"]))
        ghi = {_ten(t["duong_dan"]): t["bam"] for t in mt.get("tep_nguon", [])}
        if "nhom" not in mt and not mt.get("phu_thuoc"):   # npz bvh_*: nguồn riêng (.bvh + 2 script), không phải bo_xuong
            hien_np = {_ten(t["duong_dan"]): chung.bam_tep(t["duong_dan"]) if os.path.isfile(t["duong_dan"]) else None
                       for t in mt.get("tep_nguon", [])}
            lech = sorted(t for t in hien_np if ghi.get(t) != hien_np[t])
            for t in lech:
                cu_theo_tep.setdefault(t, []).append(p.stem)
            so_cu += bool(lech)
            print(f"{p.stem}: {'CU — ' + ', '.join(lech) if lech else 'MOI'}  [sinh {mt.get('ngay')}] (nguồn riêng: {len(hien_np)} file)")
            continue
        lech = sorted(t for t in hien if ghi.get(t) != hien[t]) + sorted(t for t in ghi if t not in hien)
        for t in lech:
            cu_theo_tep.setdefault(t, []).append(p.stem)
        dung = set(mt.get("phu_thuoc") or c.PHU_THUOC.get(mt.get("nhom"), hien))   # file npz thật sự phụ thuộc
        cu, khac = [t for t in lech if t in dung], [t for t in lech if t not in dung]
        so_cu += bool(cu)
        tam = " (tam)" if mt.get("tam") else ""
        print(f"{p.stem}{tam}: {'CU — ' + ', '.join(cu) if cu else 'MOI'}"
              + (f" (file không dùng đã đổi: {', '.join(khac)})" if khac else "") + f"  [sinh {mt.get('ngay')}]")
    print("--- theo file nguồn ---")
    for t, npz in cu_theo_tep.items():
        print(f"{t}: {'CU (băm khác bản ghi trong ' + str(len(npz)) + ' npz)' if npz else 'MOI'}")
    print(f"{len(ds) - so_cu}/{len(ds)} npz MOI")
    return so_cu


def chay_pytest():
    env = dict(os.environ, OPENBLAS_NUM_THREADS="1", PYTHONIOENCODING="utf-8")
    env["PYTHONPATH"] = str(c.GOC) + os.pathsep + env.get("PYTHONPATH", "")
    r = subprocess.run([sys.executable, "-m", "pytest", "-q", "-p", "no:cacheprovider", *TEST], cwd=c.GOC, env=env,
                       capture_output=True, text=True, encoding="utf-8", errors="replace")
    dong = [d for d in r.stdout.strip().splitlines() if d.strip()]
    return r.returncode == 0, (dong[-1] if dong else ""), r.stdout + r.stderr
