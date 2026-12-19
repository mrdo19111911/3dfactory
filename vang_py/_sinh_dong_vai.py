"""Mẫu đơn vị `bo_xuong/_dong_khop.py` (CHỐT SAU) phần nhịp vai–xương đòn: goc_don, goc_lan, dat_canh_tay.

    ca_vai(rng) -> (vao, ra, mo_ta_them, bao)
"""
from __future__ import annotations

import numpy as np

import _sinh_dong_chung as c
import chung
from bo_xuong import _dong_khop as K
from bo_xuong._dong_tay import dau_ben
from bo_xuong._dong_xoay import LEN, TRUOC, chi_so, q_truc
from bo_xuong.dong_hoc import the_gioi
from bo_xuong.kieu import chuyen_dong_nghi

DQ = chung.doi_truc_quat


def _goc_don(rng, vao, ra):
    nang = np.concatenate([np.linspace(0, np.pi, 500), rng.uniform(-0.3, np.pi, 500)])
    nghi = np.concatenate([np.full(250, np.radians(40)), np.zeros(250), rng.uniform(0, np.pi / 2, 500)])
    vao.update({"goc_don.goc_nang": nang, "goc_don.goc_nang_nghi": nghi})
    ra["goc_don.ket_qua"] = K.goc_don(nang, nghi)
    ra["goc_lan.ket_qua"] = K.goc_lan(nang, nghi)
    for ten in ("NGUONG_VAI", "MEM_VAI", "PHAN_DON", "DON_TOI_DA", "NGUONG_LAN", "PHAN_LAN", "LAN_TOI_DA"):
        ra[ten] = np.float64(getattr(K, ten))


def _canh_tay(rng, ten, vao, ra, bao):
    """Khung 0..30: giơ tay trong mặt phẳng trán tới 0…150° (như bài thử); 31..: quat thế giới ngẫu nhiên.
    Mỗi khung gọi dat_canh_tay(khung, cd, f, ben, q_tg) cho cả hai bên (f = số khung)."""
    k, p = c.tao_khung(ten), ten + "."
    vao.update(c.vao_khung(k, p + "khung", ten))
    goc = np.linspace(0, 150, 31)
    F = len(goc) + 30
    cd = chuyen_dong_nghi(k, F)
    q = np.zeros((F, 2, 4))
    for j, ben in enumerate(("left", "right")):
        d0 = k.nghi[chi_so(k, ben + "LowerArm"), :3, 3] - k.nghi[chi_so(k, ben + "UpperArm"), :3, 3]
        g0 = np.degrees(np.arccos(-d0 @ LEN / np.linalg.norm(d0)))
        q[:31, j] = q_truc(dau_ben(ben) * TRUOC, np.radians(goc - g0))
        q[31:, j] = c.q_ngau_nhien(rng, F - 31, np.radians(170))
        for f in range(F):
            K.dat_canh_tay(k, cd, f, ben, q[f, j])
    vao.update({p + "dat_canh_tay.q_tg": DQ(q), p + "dat_canh_tay.py.q_tg": q, p + "dat_canh_tay.goc_gio": goc,
                p + "dat_canh_tay.ben": ["left", "right"]})
    ra.update(c.ra_cd(k, cd, p + "dat_canh_tay", bao))
    c.kiem_fk(vao, p + "khung", ra, p + "dat_canh_tay", bao)
    W = the_gioi(k, cd)                                    # kiểm: hướng cánh tay cuối = q_tg · hướng nghỉ
    from bo_xuong.dong_hoc import q_xoay
    lech = 0.0
    for j, ben in enumerate(("left", "right")):
        iU, iL = chi_so(k, ben + "UpperArm"), chi_so(k, ben + "LowerArm")
        d0 = k.nghi[iL, :3, 3] - k.nghi[iU, :3, 3]
        d = W[:, iL, :3, 3] - W[:, iU, :3, 3]
        lech = max(lech, float(np.abs(d - q_xoay(q[:, j], d0)).max()))
    c.lech(f"{ten}: hướng cánh tay = q_tg·d0", lech, 0.0, bao, nguong=1e-9)


def ca_vai(rng):
    vao, ra, bao = {}, {}, []
    _goc_don(rng, vao, ra)
    for ten in ("h0_ngon", "h1_ngon", "h0_thieu"):
        _canh_tay(rng, ten, vao, ra, bao)
    ghi = ("goc_don, goc_lan (goc_nang, goc_nang_nghi) rad (dùng chung vao.goc_don.*); dat_canh_tay trên khung giả (h0_thieu không có Shoulder → chỉ "
           "xoay_the_gioi cánh tay). q_tg (F,2,4) [left, right] quat THẾ GIỚI.")
    return vao, ra, dict(tam=True, ghi_chu=ghi), bao
