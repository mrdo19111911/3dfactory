"""Đo một tư thế cho một toạ độ biến dạng x — mọi vùng chọn trên da GỐC lúc nghỉ (cùng tập cho mọi phương án)."""
import numpy as np

import thuoc as T
import vung as V
from bo_xuong import dong_hoc as dh
from tu_the import TU_THE

R_GO = {"LowerArm": 0.07, "LowerLeg": 0.10, "UpperLeg": 0.16, "UpperArm": 0.12}   # bán kính gồ tác giả dùng


class Vung:
    """Bộ vùng cố định cho một tư thế (tính một lần)."""

    def __init__(self, nv, ten, ben="left"):
        _, chi, _, duoi, ho, R = TU_THE[ten]
        self.duoi = ben + duoi
        ho = None if ho is None else ben + ho
        self.tam_V = V.tam_V(nv, self.duoi)
        self.tam = V.tam_vung(nv, self.duoi, R, ho)
        self.dinh7 = V.dinh_gan(nv, self.duoi, 0.07, ho)
        self.dinhR = V.dinh_gan(nv, self.duoi, R_GO[duoi], ho)
        self.dinh_vung = np.unique(self.tam)
        self.V0 = T.the_tich_nap(nv.dinh, self.tam_V)
        self.Vthan0 = T.the_tich_nap(nv.dinh, nv.tam)
        self.xuyen0 = T.cap_xuyen(nv.dinh, self.tam)[1]
        self.c0 = V.tam_khop(nv.khung, self.duoi)
        self.guong = V.ban_doi_xung(nv)


def _loi_lom(x, nv, c0, c1, dinh):
    if len(dinh) == 0:
        return float("nan"), float("nan")
    d = (np.linalg.norm(x[dinh] - c1, axis=1) - np.linalg.norm(nv.dinh[dinh] - c0, axis=1)) * 1000
    return float(d.max()), float(d.min())


def do(nv, vg, cd, x, x_lbs, f=0):
    kh = nv.khung
    W = dh.the_gioi(kh, cd)[f]
    M = W @ np.linalg.inv(kh.nghi)
    c1 = W[kh.vi_tri(kh.ten_vrm[vg.duoi]), :3, 3]
    Rt = V.R_troi(nv, M)[vg.tam].mean(1)
    lat = T.dem_lat(T.phap_tuyen(nv.dinh, vg.tam), T.phap_tuyen(x, vg.tam), Rt)
    m_x, so_x = T.cap_xuyen(x, vg.tam)
    nep, m_n = T.nep_moi(nv.dinh, x, vg.tam)
    loi, lom = _loi_lom(x, nv, vg.c0, c1, vg.dinh7)
    loiR, lomR = _loi_lom(x, nv, vg.c0, c1, vg.dinhR)
    a, b = vg.guong
    ra = {"V": T.the_tich_nap(x, vg.tam_V) / vg.V0,
          "Vthan_pct": (T.the_tich_nap(x, nv.tam) / vg.Vthan0 - 1) * 100,
          "lat": int(lat.sum()), "xuyen": so_x - vg.xuyen0, "nep": nep,
          "loi7": loi, "lom7": lom, "loiR": loiR, "lomR": lomR,
          "day_mm": float(np.linalg.norm(x - x_lbs, axis=1)[vg.dinh_vung].max() * 1000),
          "doi_xung_mm": float(np.linalg.norm(x[a] - x[b] * [-1, 1, 1], axis=1).max() * 1000)}
    ra.update(T.gian(nv.dinh, x, vg.tam))
    ra["_mask"] = {"lat": lat, "xuyen": m_x, "nep": m_n}
    return ra
