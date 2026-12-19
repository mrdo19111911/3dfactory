"""Nạp nhân vật + ba phương án (LBS thuần, xương phụ CŨ, xương phụ MỚI) và hàm biến dạng chung.

Bản CŨ = bản sao gói `bo_xuong_cu` (của tác giả, chép sang thư mục tạm của người kiểm; bản thật không bị đụng).
"""
import os
import sys
import time

import numpy as np

CU = r"C:\Users\Ryzen\AppData\Local\Temp\claude\s\657048288140\scratchpad\cu"
if CU not in sys.path:
    sys.path.insert(0, CU)

import bo_xuong_cu as goi_cu  # noqa: E402,F401
from bo_xuong import dong_hoc as dh_moi, ghep, kieu as kieu_moi, phu as phu_moi, tu_ncm  # noqa: E402
from bo_xuong_cu import dong_hoc as dh_cu, kieu as kieu_cu, phu as phu_cu, tu_ncm as tu_ncm_cu  # noqa: E402


def nap():
    nguon = ghep.nap_nguon()
    nv = tu_ncm.tu_newcharmorph(nguon, None, ha_tay_do=50.0, so_xuong_moi_dinh=8)
    nv_cu = tu_ncm_cu.tu_newcharmorph(nguon, None, ha_tay_do=50.0, so_xuong_moi_dinh=8)
    assert np.array_equal(nv.dinh, nv_cu.dinh) and np.array_equal(nv.tam, nv_cu.tam)
    assert np.array_equal(nv.da.trong_so, nv_cu.da.trong_so) and np.allclose(nv.khung.nghi, nv_cu.khung.nghi)
    t = time.perf_counter()
    x = phu_moi.them_xoan(nv)
    t1 = time.perf_counter()
    p_moi = phu_moi.them_sua_khop(x)
    t2 = time.perf_counter()
    p_cu = phu_cu.them_sua_khop(phu_cu.them_xoan(nv_cu))
    return {"nv": nv, "nv_cu": nv_cu, "moi": p_moi, "cu": p_cu, "x_moi": x,
            "giay_xoan": t1 - t, "giay_sua": t2 - t1}


def cat_k(p, k):
    """Giữ k ô trọng số lớn nhất mỗi đỉnh rồi chuẩn hoá (tự viết, không dùng _glb_xuong)."""
    if not k:
        return p
    w = p.da.trong_so.astype(np.float64)
    thu = np.argsort(-w, axis=1, kind="stable")[:, :k]
    cs = np.take_along_axis(p.da.chi_so, thu, 1)
    ws = np.take_along_axis(w, thu, 1)
    ws = ws / ws.sum(1, keepdims=True)
    return type(p)(p.dinh, p.tam, p.khung, type(p.da)(cs.astype(np.int32), ws.astype(np.float32)), {}, dict(p.meta))


def bien_dang(G, ten, cd, k=0, f=0):
    """Toạ độ đỉnh (N,3) của phương án `ten` ∈ {lbs, cu, moi} ở khung f; cd viết cho bộ xương chính (gói mới)."""
    if ten == "lbs":
        q = cat_k(G["nv"], k)
        return dh_moi.lbs(q, dh_moi.ma_tran_da(q.khung, cd)[f])
    if ten == "moi":
        cdp = phu_moi.nuong(G["nv"], G["moi"], cd)
        q = cat_k(G["moi"], k)
        return dh_moi.lbs(q, dh_moi.ma_tran_da(q.khung, cdp)[f])
    cd_c = kieu_cu.chuyen_dong_nghi(G["nv_cu"].khung, cd.so_khung, cd.fps, cd.ten)
    cd_c.xoay[:], cd_c.tinh_tien[:] = cd.xoay, cd.tinh_tien
    cdp = phu_cu.nuong(G["nv_cu"], G["cu"], cd_c)
    q = cat_k(G["cu"], k)
    return dh_cu.lbs(q, dh_cu.ma_tran_da(q.khung, cdp)[f])


def cd_nghi(kh, F=1):
    return kieu_moi.chuyen_dong_nghi(kh, F, 30.0, "nghi")
