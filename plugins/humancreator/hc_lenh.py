"""Hai lệnh của plugin humancreator: `sinh` (thanh trượt -> GLB) và `thanh` (danh sách thanh -> JSON).

    lenh_sinh(ra, tham_so=None, du_lieu=None, bao_cao=None) -> mã thoát
    lenh_thanh(ra, loc=None, du_lieu=None)                  -> mã thoát
Mã thoát: 0 xong; 2 tên thanh không có / chuỗi tham số sai / thiếu file dữ liệu.
GLB ghi bằng `nguoi3d.xuat.ghi_glb` (dùng lại, không chép): mét, đổi Z lên/mặt −Y sang Y lên/mặt +Z, kèm pháp tuyến.
"""
from __future__ import annotations

import json
import os
import sys
import time

import hc_nhan_vat
import hc_tham_so

MA_SAI = 2


def _loi(*dong: str) -> int:
    for d in dong:
        print(d, file=sys.stderr)
    return MA_SAI


def _ghi_json(duong_dan: str, du: dict) -> None:
    os.makedirs(os.path.dirname(os.path.abspath(duong_dan)), exist_ok=True)
    with open(duong_dan, "w", encoding="utf-8") as f:
        json.dump(du, f, ensure_ascii=False, indent=1)


def _nap(du_lieu):
    """(nv, nguồn) hoặc (None, thông báo lỗi)."""
    try:
        return hc_nhan_vat.nap(du_lieu)
    except (FileNotFoundError, ValueError) as e:
        return None, str(e)


def lenh_sinh(ra: str, tham_so: str | None = None, du_lieu: str | None = None,
              bao_cao: str | None = None) -> int:
    """Sinh lưới thân với các thanh trong `tham_so` rồi ghi GLB ra `ra`; in tóm tắt; ghi báo cáo JSON nếu có."""
    t0 = time.perf_counter()
    try:
        gia_tri = hc_tham_so.phan_tich(tham_so)
    except hc_tham_so.LoiThamSo as e:
        return _loi(f"lỗi tham số: {e}")
    nv, nguon = _nap(du_lieu)
    if nv is None:
        return _loi(f"lỗi dữ liệu: {nguon}")
    try:
        hc_tham_so.kiem_ten(gia_tri, nv.thanh.ten)
    except hc_tham_so.LoiTenThanh as e:
        return _loi(f"lỗi: không có thanh {e.ten!r} trong nhân vật {nv.ten!r}. Tên gần giống nhất:",
                    *[f"  {t}" for t in e.goi_y])
    dinh, da_ap = hc_nhan_vat.sinh(nv, gia_tri)
    from nguoi3d.xuat import ghi_glb
    os.makedirs(os.path.dirname(os.path.abspath(ra)), exist_ok=True)
    ghi_glb(ra, dinh, nv.tam, ten="humancreator")
    lo, hi = dinh.min(0), dinh.max(0)
    canh_bao = [f"thanh {t!r}: {gia_tri[t]:g} ngoài khoảng, đã kẹp còn {x:g}"
                for t, x in da_ap.items() if x != gia_tri[t]]
    bc = {
        "dinh_dang": "humancreator.sinh", "phien_ban": 1, "du_lieu": nguon, "nhan_vat": nv.ten,
        "tep_glb": os.path.abspath(ra).replace("\\", "/"), "so_dinh": int(len(dinh)), "so_mat": int(len(nv.tam)),
        "kieu_mat": "tam_giac", "chieu_cao_m": float(hi[2] - lo[2]),
        "hop_bao_m": {"nho_nhat": [float(x) for x in lo], "lon_nhat": [float(x) for x in hi],
                      "he_truc": "cua goi: z len, mat nhin -y (GLB da doi sang y len, mat +z)"},
        "so_thanh": len(nv.thanh.ten), "thanh_da_ap": da_ap, "thanh_yeu_cau": gia_tri, "canh_bao": canh_bao,
        "glb_co": ["POSITION", "NORMAL", "chi so tam giac", "1 vat lieu mau da"],
        "glb_khong_co": ["xuong/skin", "UV", "anh da", "toc", "long mi dang soi", "hoat anh"],
        "thoi_gian_giay": round(time.perf_counter() - t0, 3),
    }
    if bao_cao:
        _ghi_json(bao_cao, bc)
    print(f"du_lieu: {nguon} (nhân vật {nv.ten}, {len(nv.thanh.ten)} thanh)")
    print(f"so_dinh: {bc['so_dinh']}")
    print(f"so_mat: {bc['so_mat']} (tam giác)")
    print(f"chieu_cao_m: {bc['chieu_cao_m']:.4f}")
    print(f"thanh_da_ap: {len(da_ap)}")
    for t, x in da_ap.items():
        print(f"  {t} = {x:g}")
    for c in canh_bao:
        print(f"cảnh báo: {c}", file=sys.stderr)
    print(f"da_ghi: {bc['tep_glb']} ({os.path.getsize(ra) / 1e6:.2f} MB)")
    return 0


def lenh_thanh(ra: str, loc: str | None = None, du_lieu: str | None = None) -> int:
    """Ghi danh sách thanh trượt (tên, khoảng, mặc định, nhóm, nguồn) ra JSON và in số lượng."""
    nv, nguon = _nap(du_lieu)
    if nv is None:
        return _loi(f"lỗi dữ liệu: {nguon}")
    ds = hc_nhan_vat.ds_thanh(nv, loc)
    nhom: dict[str, int] = {}
    for t in ds:
        nhom[t["nhom"]] = nhom.get(t["nhom"], 0) + 1
    _ghi_json(ra, {"dinh_dang": "humancreator.thanh", "phien_ban": 1, "du_lieu": nguon, "nhan_vat": nv.ten,
                   "loc": None if loc in (None, "", hc_nhan_vat.KHONG) else loc,
                   "tong_so_thanh": len(nv.thanh.ten), "so_thanh": len(ds), "so_nhom": len(nhom),
                   "nhom": nhom, "thanh": ds})
    print(f"so_thanh: {len(ds)} / {len(nv.thanh.ten)} ({len(nhom)} nhóm)")
    print(f"da_ghi: {os.path.abspath(ra)}".replace("\\", "/"))
    return 0
