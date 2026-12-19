"""Golden `nguon/ten_vrm`: ánh xạ rigify → tên VRM (bo_xuong.ten_vrm) + thiếu bắt buộc + sai cây (tu_ncm._sai_cay_vrm).

    ca_ten_vrm(nguon) -> (vao, ra, ghi_chu)
Danh sách thử (mỗi ca: tên + cha theo chỉ số, cha đứng trước con):
  antonia        54 xương của nguồn mặc định
  rigify_goc     bộ rigify gốc (spine…spine.006, jaw, mắt, palm/heel/breast/pelvis không có tên VRM)
  thieu_chest    rigify_goc bỏ spine.002, spine.003 (chỉ còn hips, spine)
  thieu_mat      rigify_goc bỏ eye.L, eye.R
  thieu_bat_buoc antonia bỏ head, foot.L (con nối lên ông)
  sai_cay        antonia nhưng shoulder.L, shoulder.R gắn thẳng vào goc (tay không nằm dưới spine)
"""
from __future__ import annotations

import numpy as np

from bo_xuong import ten_vrm as tv
from bo_xuong.tu_ncm import _sai_cay_vrm


def chuoi(ds) -> np.ndarray:
    """Danh sách chuỗi → mảng <U (kể cả rỗng)."""
    return np.array(list(ds), dtype=np.str_)


def _rigify_goc() -> dict:
    """{tên: tên cha} của bộ rigify gốc (thứ tự chèn = cha trước con)."""
    c = {"root": None, "spine": "root", "spine.001": "spine", "spine.002": "spine.001", "spine.003": "spine.002",
         "spine.004": "spine.003", "spine.005": "spine.004", "spine.006": "spine.005", "jaw": "spine.006",
         "eye.L": "spine.006", "eye.R": "spine.006"}
    for b in ("L", "R"):
        c.update({f"breast.{b}": "spine.003", f"shoulder.{b}": "spine.003", f"upper_arm.{b}": f"shoulder.{b}",
                  f"forearm.{b}": f"upper_arm.{b}", f"hand.{b}": f"forearm.{b}", f"palm.01.{b}": f"hand.{b}"})
        for ngon in ("thumb", "f_index", "f_middle", "f_ring", "f_pinky"):
            cha = f"hand.{b}"
            for so in ("01", "02", "03"):
                c[f"{ngon}.{so}.{b}"] = cha
                cha = f"{ngon}.{so}.{b}"
        c.update({f"pelvis.{b}": "spine", f"thigh.{b}": "spine", f"shin.{b}": f"thigh.{b}",
                  f"foot.{b}": f"shin.{b}", f"toe.{b}": f"foot.{b}", f"heel.02.{b}": f"foot.{b}"})
    return c


def _tu_cha_ten(ds_ten, cha_idx) -> dict:
    return {t: (ds_ten[p] if p >= 0 else None) for t, p in zip(ds_ten, cha_idx)}


def _bo(cay: dict, bo) -> dict:
    """Bỏ các xương trong `bo`; con của xương bị bỏ nối lên tổ tiên gần nhất còn lại."""
    def len_tren(p):
        while p is not None and p in bo:
            p = cay[p]
        return p
    return {t: len_tren(p) for t, p in cay.items() if t not in bo}


def _chi_so(cay: dict):
    ten = list(cay)
    vt = {t: i for i, t in enumerate(ten)}
    cha = np.array([vt[p] if p is not None else -1 for p in cay.values()], np.int32)
    if np.any(cha >= np.arange(len(cha))):
        raise RuntimeError("danh sách thử: cha phải đứng trước con")
    return ten, cha


def danh_sach_thu(nguon) -> dict:
    an = _tu_cha_ten(list(nguon.xuong.ten), np.asarray(nguon.xuong.cha))
    rg = _rigify_goc()
    sai = dict(an)
    sai["shoulder.L"] = sai["shoulder.R"] = "goc"
    return {"antonia": an, "rigify_goc": rg, "thieu_chest": _bo(rg, {"spine.002", "spine.003"}),
            "thieu_mat": _bo(rg, {"eye.L", "eye.R"}), "thieu_bat_buoc": _bo(an, {"head", "foot.L"}), "sai_cay": sai}


def ca_ten_vrm(nguon):
    vao, ra = {}, {"bang.ten_vrm": chuoi(tv.TEN_VRM), "bang.bat_buoc": chuoi(tv.BAT_BUOC)}
    if len(tv.TEN_VRM) != 55 or len(tv.BAT_BUOC) != 15:
        raise RuntimeError("bảng VRM không phải 55/15")
    tom = []
    for ca, cay in danh_sach_thu(nguon).items():
        ten, cha = _chi_so(cay)
        ax = tv.anh_xa(ten)
        sai = _sai_cay_vrm(ten, cha, ax)
        vao[f"{ca}.ten"], vao[f"{ca}.cha"] = chuoi(ten), cha
        ra[f"{ca}.vrm_ten"], ra[f"{ca}.vrm_nguon"] = chuoi(ax), chuoi(ax.values())
        ra[f"{ca}.vrm_xuong"] = np.array([ten.index(t) for t in ax.values()], np.int32)
        ra[f"{ca}.thieu_bat_buoc"] = chuoi(tv.thieu_bat_buoc(ax))
        ra[f"{ca}.thieu_tuy_chon"] = chuoi(tv.thieu_tuy_chon(ax))
        ra[f"{ca}.sai_cay"] = chuoi(sai)
        tom.append(f"{ca}: {len(ten)} xương → {len(ax)} VRM, thiếu bb {tv.thieu_bat_buoc(ax)}, sai cây {sai}")
    if len(ra["antonia.vrm_ten"]) == 0 or "upperChest" in ra["thieu_chest.vrm_ten"]:
        raise RuntimeError("tự kiểm ten_vrm hỏng")
    return vao, ra, tom
