"""Plugin `khung` của app xuong: gọi bo_xuong.ghep. File này chỉ đọc đối số.

    python chay.py nguoi --ra a.glb --bao_cao a.json [--tham_so "ten=1;..."] [--du_lieu x.npz]
                         [--dong_tac di_bo|tho|thu_bien_do|nghi] [--ha_tay 50] [--phu 1] [--mat 1] [--k 4]
"""
from __future__ import annotations

import argparse
import json
import sys


def _thanh(chuoi: str) -> dict:
    """ "ten=gia_tri;ten2=gia_tri2" → dict; "-" = không chỉnh. Tách ở dấu = cuối (tên được có dấu cách)."""
    if chuoi.strip() in ("", "-"):
        return {}
    ra = {}
    for muc in chuoi.split(";"):
        if not muc.strip():
            continue
        ten, dau, gia_tri = muc.rpartition("=")
        if not dau or not ten.strip():
            raise ValueError(f"mục thanh trượt sai cú pháp: {muc!r} (cần ten=gia_tri)")
        ra[ten.strip()] = float(gia_tri)
    return ra


def main(argv=None) -> int:
    for luong in (sys.stdout, sys.stderr):
        if hasattr(luong, "reconfigure"):
            luong.reconfigure(encoding="utf-8")
    ap = argparse.ArgumentParser(prog="khung")
    con = ap.add_subparsers(dest="lenh", required=True)
    x = con.add_parser("nguoi")
    x.add_argument("--ra", required=True)
    x.add_argument("--bao_cao", required=True)
    x.add_argument("--tham_so", default="-")
    x.add_argument("--du_lieu", default="-")
    x.add_argument("--dong_tac", default="di_bo")
    x.add_argument("--ha_tay", type=float, default=50.0)
    x.add_argument("--phu", type=int, default=1)
    x.add_argument("--mat", type=int, default=1)
    x.add_argument("--k", type=int, default=4)
    a = ap.parse_args(argv)
    from bo_xuong.ghep import dung_nguoi
    try:
        ra = dung_nguoi(a.ra, du_lieu=a.du_lieu, thanh=_thanh(a.tham_so), dong_tac=a.dong_tac, ha_tay_do=a.ha_tay,
                        phu=bool(a.phu), mat=bool(a.mat), so_xuong_moi_dinh=a.k, bao_cao=a.bao_cao)
    except (ValueError, KeyError, FileNotFoundError) as loi:
        print(f"LỖI: {loi}", file=sys.stderr)
        return 2
    print(json.dumps(ra, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    sys.exit(main())
