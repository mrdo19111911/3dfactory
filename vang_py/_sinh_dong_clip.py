"""Golden động tác trọn clip: di_bo, tho, thu_bien_do trên khung người giả. Một npz = một clip, cùng bộ khoá.

    CLIP: {ca: (dong_tac, ten_khung, tham_so, tam)}
    sinh_clip(ca) -> (vao, ra, mo_ta_them, bao)
tam = True khi clip GỌI (trực tiếp/gián tiếp) bo_xuong/_dong_khop.py hoặc _dong_thu.py (đang chốt sau):
di_bo gọi _dong_khop qua _tay (phan_ra, q_xoan_ve, q_gap, dat_canh_tay); thu_bien_do là _dong_thu;
tho KHÔNG gọi hàm nào của hai file đó (chỉ _dong_xoay + dau_ben của _dong_tay).
"""
from __future__ import annotations

import json

import numpy as np

import _sinh_dong_chung as c
from bo_xuong import dong_tac

P1 = dict(toc_do=1.2, sai_buoc=0.65)          # mặc định
P2 = dict(toc_do=0.9, sai_buoc=0.55, fps=30)  # chậm, bước ngắn
P3 = dict(toc_do=1.6, sai_buoc=0.75, fps=24)  # nhanh, bước dài, fps khác
CLIP = {}
for _ten, _p in (("p1", P1), ("p2", P2), ("p3", P3)):
    for _tc in (True, False):
        CLIP[f"di_bo_{_ten}_{'tai_cho' if _tc else 'tien'}_chot_sau"] = ("di_bo", "h0_ngon", dict(_p, tai_cho=_tc), True)
CLIP.update({
    "di_bo_h1_ngon_chot_sau": ("di_bo", "h1_ngon", dict(tai_cho=False), True),
    "di_bo_h0_thieu_chot_sau": ("di_bo", "h0_thieu", dict(tai_cho=False), True),
    "tho_h0_ngon": ("tho", "h0_ngon", {}, False),
    "tho_h0_thieu": ("tho", "h0_thieu", dict(chu_ky=3.0, fps=24), False),
    "thu_bien_do_h0_ngon_chot_sau": ("thu_bien_do", "h0_ngon", {}, True),
    "thu_bien_do_h0_thieu_chot_sau": ("thu_bien_do", "h0_thieu", {}, True),
})


def _meta(meta: dict) -> dict:
    """meta → khoá riêng cho số/bool/chuỗi; `doan` của thu_bien_do tách cột; goc_do thành mảng."""
    ra = {"meta_json": json.dumps(meta, ensure_ascii=False)}
    for k, v in meta.items():
        if k == "doan":
            ra.update({"meta.doan.ten": [d[0] for d in v], "meta.doan.dau": np.array([d[1] for d in v], np.int32),
                       "meta.doan.cuoi": np.array([d[2] for d in v], np.int32), "meta.doan.khop": [d[3] for d in v],
                       "meta.doan.goc_max": np.array([d[4] for d in v], np.float64)})
        elif k == "goc_do":
            ra["meta.goc_do"] = np.array(v, np.float64)
        elif isinstance(v, bool):
            ra["meta." + k] = np.bool_(v)
        elif isinstance(v, (int, float)):
            ra["meta." + k] = np.float64(v)
        elif isinstance(v, str):
            ra["meta." + k] = v
    return ra


def sinh_clip(ca: str):
    ten_dt, ten_khung, ts, tam = CLIP[ca]
    k = c.tao_khung(ten_khung)
    cd = getattr(dong_tac, ten_dt)(k, **ts)
    cd2 = getattr(dong_tac, ten_dt)(c.tao_khung(ten_khung), **ts)         # tất định trong cùng tiến trình
    bao = [f"  chạy lại cùng tham số: lệch xoay {np.abs(cd.xoay - cd2.xoay).max():.3g}"]
    if not (np.array_equal(cd.xoay, cd2.xoay) and np.array_equal(cd.tinh_tien, cd2.tinh_tien)):
        raise RuntimeError(f"{ca}: chạy hai lần ra khác nhau")
    vao = c.vao_khung(k, "khung", ten_khung)
    vao.update({"dong_tac": ten_dt, "tham_so_json": json.dumps(ts, ensure_ascii=False),
                "fps": np.float64(cd.fps)})
    ra = c.ra_cd(k, cd, "cd", bao)
    ra.update({"so_khung": np.int32(cd.so_khung), "fps": np.float64(cd.fps), "lap": np.bool_(cd.lap),
               "ten": cd.ten})
    ra.update(_meta(cd.meta))
    c.kiem_fk(vao, "khung", ra, "cd", bao)
    if cd.hinh:
        raise RuntimeError(f"{ca}: clip có nút gạt hình — chưa hỗ trợ lưu")
    ghi = (f"bo_xuong.dong_tac.{ten_dt}(khung_nguoi_gia(**{c.KHUNG[ten_khung]}), **{ts}); xoay cục bộ (x,y,z,w) "
           f"không đổi trục; vị trí/hướng thế giới đã đổi glTF; so sánh Rust theo THẾ GIỚI")
    return vao, ra, dict(tam=tam, ghi_chu=ghi), bao
