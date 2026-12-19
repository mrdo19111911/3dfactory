"""Lệnh `sinh_xuong` của humancreator: sinh người ở dáng chữ A, quay mặt theo hướng đi của BoneDry, kèm mã BoneDry
dựng xương đúng với thân vừa sinh (khớp lấy từ newcharmorph) + gắn da + một động tác.

    lenh_sinh_xuong(ra, ra_ma, tham_so, du_lieu, dong_tac, ha_tay, thoi_luong, do_phan_giai) -> mã thoát
"""
from __future__ import annotations

import os

import numpy as np

import hc_lenh
import hc_nhan_vat
import hc_tham_so
import hc_xuong


def lenh_sinh_xuong(ra: str, ra_ma: str, tham_so=None, du_lieu=None, dong_tac: str = "walk_cycle(speed=1.2, stride=0.65)",
                    ha_tay: float = 50.0, thoi_luong: float = 1.0, do_phan_giai: int = 64) -> int:
    try:
        gia_tri = hc_tham_so.phan_tich(tham_so)
    except hc_tham_so.LoiThamSo as e:
        return hc_lenh._loi(f"lỗi tham số: {e}")
    nv, nguon = hc_lenh._nap(du_lieu)
    if nv is None:
        return hc_lenh._loi(f"lỗi dữ liệu: {nguon}")
    if nv.xuong is None:
        return hc_lenh._loi(f"lỗi: nhân vật {nv.ten!r} không có bộ xương, không viết được mã BoneDry")
    try:
        hc_tham_so.kiem_ten(gia_tri, nv.thanh.ten)
    except hc_tham_so.LoiTenThanh as e:
        return hc_lenh._loi(f"lỗi: không có thanh {e.ten!r}. Tên gần giống nhất:", *[f"  {t}" for t in e.goi_y])
    dinh, da_ap = hc_nhan_vat.sinh(nv, gia_tri)
    dang = hc_xuong.ha_tay(nv.xuong, dinh, ha_tay)
    try:
        ds = hc_xuong.ds_xuong(nv.xuong, hc_xuong.sang_bonedry(hc_xuong.khop(nv.xuong, dang)))
    except ValueError as e:
        return hc_lenh._loi(f"lỗi: {e}")
    from nguoi3d.xuat import ghi_glb
    for f in (ra, ra_ma):
        os.makedirs(os.path.dirname(os.path.abspath(f)), exist_ok=True)
    ghi_glb(ra, hc_xuong.sang_bonedry(dang).astype(np.float32), nv.tam, ten="humancreator")
    with open(ra_ma, "w", encoding="utf-8") as f:
        f.write(hc_xuong.ma_bonedry(ds, dong_tac, thoi_luong=thoi_luong, do_phan_giai=do_phan_giai))
    print(f"du_lieu: {nguon}")
    print(f"so_dinh: {len(dinh)}  so_mat: {len(nv.tam)}  chieu_cao_m: {float(np.ptp(dang[:, 2])):.4f}")
    print(f"so_xuong: {len(ds)}  ha_tay_do: {ha_tay:g}  dong_tac: {dong_tac}")
    print(f"thanh_da_ap: {len(da_ap)}")
    return 0
