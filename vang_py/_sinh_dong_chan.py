"""Mẫu đơn vị `bo_xuong/_dong_chan.py`: mui_nghi, diem_de, ban_chan_tu_mui, dat_chan (trên khung giả).

    ca_chan(rng) -> (vao, ra, mo_ta_them, bao)
"""
from __future__ import annotations

import numpy as np

import _sinh_dong_chung as c
import chung
from bo_xuong import _dong_chan as CH
from bo_xuong import _dong_xoay as X
from bo_xuong.kieu import chuyen_dong_nghi

D = chung.doi_truc_diem
TEN_DE = ("got", "de", "dau_ngon")


def _de(k, p, vao, ra):
    for ben in ("left", "right"):
        q = f"{p}{ben}."
        ra[q + "mui_nghi"] = D(CH.mui_nghi(k, ben))
        de = CH.diem_de(k, ben)
        ra[q + "diem_de.co"] = np.array([t in de for t in TEN_DE])
        ra[q + "diem_de.xuong"] = np.array([de[t][0] if t in de else -1 for t in TEN_DE], np.int32)
        ra[q + "diem_de.diem"] = D(np.array([de[t][1] if t in de else [np.nan] * 3 for t in TEN_DE]))
    vao[p + "diem_de.ten"] = list(TEN_DE)


def _ban_chan(rng, k, p, vao, ra, F=120):
    for ben in ("left", "right"):
        q = f"{p}{ben}.ban_chan_tu_mui."
        mui = CH.mui_nghi(k, ben) + rng.normal(0, 0.1, (F, 3)) * [1, 1, 0.3]
        mui[:, 2] = CH.mui_nghi(k, ben)[2] + np.abs(rng.normal(0, 0.03, F)) * (rng.random(F) < 0.6)
        goc = np.radians(rng.uniform(-30, 70, F))
        bam = np.clip(rng.uniform(-0.2, 1.2, F), 0, 1)
        co, Db, Dn = CH.ban_chan_tu_mui(k, ben, mui, goc, bam)
        vao.update({q + "mui": D(mui), q + "py.mui": mui, q + "goc_ban": goc, q + "bam": bam})
        ra.update({q + "co_chan": D(co), q + "D_ban": c.D_gltf(Db), q + "D_ngon": c.D_gltf(Dn),
                   q + "py.co_chan": co, q + "py.D_ban": Db, q + "py.D_ngon": Dn})


def _dat_chan(rng, k, p, vao, ra, bao, F=40):
    """Hông đã xoay/dời ngẫu nhiên rồi dat_chan hai bên tới đích trong tầm; D_ban/D_ngon ngẫu nhiên nhỏ."""
    cd = chuyen_dong_nghi(k, F)
    ih = X.chi_so(k, "hips")
    X.xoay_the_gioi(k, cd, None, ih, c.q_ngau_nhien(rng, F, np.radians(15)))
    X.dat_tinh_tien_tg(k, cd, ih, rng.normal(0, 0.03, (F, 3)))
    vao.update(c.cd_vao(k, cd, p + "dat_chan.cd_truoc"))
    for j, ben in enumerate(("left", "right")):
        q = f"{p}dat_chan.{ben}."
        co0 = X.dau_nghi(k, ben + "Foot")
        co = co0 + rng.normal(0, 0.08, (F, 3)) + [0, 0, 0.05]
        Db = X.q_thanh_ma_tran(c.q_ngau_nhien(rng, F, np.radians(40)))
        Dn = X.q_thanh_ma_tran(c.q_ngau_nhien(rng, F, np.radians(40)))
        hg = X.TRUOC if j == 0 else X.don_vi(X.TRUOC + rng.normal(0, 0.2, 3))
        if j == 0:
            CH.dat_chan(k, cd, ben, co, Db, Dn)
        else:
            CH.dat_chan(k, cd, ben, co, Db, None, huong_goi=hg)            # D_ngon=None → ngón theo bàn chân
        vao.update({q + "co_chan": D(co), q + "D_ban": c.D_gltf(Db), q + "huong_goi": D(hg),
                    q + "py.co_chan": co, q + "py.D_ban": Db, q + "co_D_ngon": j == 0})
        if j == 0:
            vao[q + "D_ngon"], vao[q + "py.D_ngon"] = c.D_gltf(Dn), Dn
    ra.update(c.ra_cd(k, cd, p + "dat_chan", bao))
    c.kiem_fk(vao, p + "khung", ra, p + "dat_chan", bao)


def ca_chan(rng):
    vao, ra, bao = {}, {}, []
    for ten in ("h0_ngon", "h1_ngon", "h0_thieu"):
        k, p = c.tao_khung(ten), ten + "."
        vao.update(c.vao_khung(k, p + "khung", ten))
        _de(k, p, vao, ra)
        _ban_chan(rng, k, p, vao, ra)
        _dat_chan(rng, k, p, vao, ra, bao)
    ghi = ("mui_nghi, diem_de (thứ tự got/de/dau_ngon; thiếu → co=False, xuong=-1, diem=NaN), ban_chan_tu_mui, "
           "dat_chan (left: có D_ngon, huong_goi=TRUOC; right: D_ngon=None, huong_goi lệch ngẫu nhiên). SAN = 0.")
    ra.update({"SAN": np.float64(CH.SAN), "TI_LE_GOT": np.float64(CH.TI_LE_GOT), "TI_LE_NGON": np.float64(CH.TI_LE_NGON)})
    return vao, ra, dict(tam=False, ghi_chu=ghi), bao
