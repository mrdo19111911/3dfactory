"""Mẫu đơn vị `bo_xuong/_dong_tay.py`: co_ngon, dau_ben, q_giua, q_ha_tay, nam_tay.

    ca_tay(rng) -> (vao, ra, mo_ta_them, bao)
"""
from __future__ import annotations

import numpy as np

import _sinh_dong_chung as c
import chung
from bo_xuong import _dong_tay as T
from bo_xuong.kieu import chuyen_dong_nghi

D, DQ = chung.doi_truc_diem, chung.doi_truc_quat
GOC_NGOAI = np.radians([0.0, 3.0, 8.0, 15.0, 30.0])


def _q_giua(rng, vao, ra, n=300):
    d0, d1 = rng.normal(size=(n, 3)), rng.normal(size=(n, 3))
    d1[:10] = d0[:10] * rng.uniform(0.5, 2, (10, 1))                     # trùng hướng → đơn vị
    d1[10:20] = -d0[10:20] * rng.uniform(0.5, 2, (10, 1))                # ngược hướng → Python cũng trả đơn vị
    d1[20:30] = d0[20:30] + 1e-7 * rng.normal(size=(10, 3))
    q = np.array([T.q_giua(d0[i], d1[i]) for i in range(n)])
    vao.update({"q_giua.d0": D(d0), "q_giua.d1": D(d1), "q_giua.py.d0": d0, "q_giua.py.d1": d1})
    ra.update({"q_giua.q": DQ(q), "q_giua.py.q": q})


def _tren_khung(rng, ten, vao, ra, bao, F=40):
    k, p = c.tao_khung(ten), ten + "."
    vao.update(c.vao_khung(k, p + "khung", ten))
    ra[p + "co_ngon"] = np.bool_(T.co_ngon(k))
    vao[p + "q_ha_tay.goc_ngoai"] = GOC_NGOAI
    for ben in ("left", "right"):
        q = np.array([T.q_ha_tay(k, ben, g) for g in GOC_NGOAI])
        ra[f"{p}q_ha_tay.{ben}"], ra[f"{p}q_ha_tay.py.{ben}"] = DQ(q), q
        ra[f"{p}q_ha_tay.{ben}.mac_dinh"] = DQ(T.q_ha_tay(k, ben))
    if not T.co_ngon(k):
        return
    cd = chuyen_dong_nghi(k, F)
    muc = np.concatenate([np.linspace(0, 1, F - 8), rng.uniform(-0.2, 1.3, 8)])
    vao[p + "nam_tay.muc"] = muc
    T.nam_tay(k, cd, None, "left", muc)
    T.nam_tay(k, cd, None, "right", muc[::-1].copy())
    T.nam_tay(k, cd, 3, "left", 0.5)                                       # gọi một khung, muc vô hướng (ghi đè khung 3)
    vao[p + "nam_tay.ghi_chu"] = "left: muc; right: muc đảo ngược; sau đó left khung 3 đặt lại muc=0.5 (f=3)"
    ra.update(c.ra_cd(k, cd, p + "nam_tay", bao))
    c.kiem_fk(vao, p + "khung", ra, p + "nam_tay", bao)


def ca_tay(rng):
    vao, ra, bao = {}, {}, []
    ra["dau_ben.left"], ra["dau_ben.right"] = np.float64(T.dau_ben("left")), np.float64(T.dau_ben("right"))
    _q_giua(rng, vao, ra)
    for ten in ("h0_ngon", "h1_ngon", "h0_thieu"):
        _tren_khung(rng, ten, vao, ra, bao)
    ra["GOC_NAM_CAI"], ra["GOC_NAM_THUONG"] = np.array(T._GOC_NAM["Thumb"]), np.array(T._GOC_NAM_THUONG)
    ghi = "co_ngon, dau_ben, q_giua (quat thế giới, đổi trục), q_ha_tay (5 goc_ngoai + mặc định 8°), nam_tay"
    return vao, ra, dict(tam=False, ghi_chu=ghi), bao
