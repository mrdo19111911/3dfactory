"""Hạ tầng riêng của golden miền DONG (dùng `chung.py`, KHÔNG sửa nó).

    tep_nguon() -> [Path]                  bo_xuong: dong_tac.py, _dong_*.py, kieu.py, dong_hoc.py (băm vào `_mo_ta`)
    mo_ta(ca, tam, ghi_chu, **them)        `_mo_ta` chuẩn: lenh, ngay, tep_nguon (sha256 + md5), tep_sinh, tam, he_truc
    tao_khung(ten) / KHUNG                 khung người giả của `_dong_gia.khung_nguoi_gia` theo tên ca
    vao_khung(khung, tien_to)              khoá dựng lại khung ở hệ glTF (+ bản Python của `nghi`)
    ra_cd(khung, cd, tien_to)              xoay/tịnh tiến (glTF) + vị trí/hướng THẾ GIỚI từng khung, đã tự kiểm FK
    D_gltf(D)                              ma trận xoay THẾ GIỚI (độ lệch D, R_tg) Python → glTF: C·D·Cᵀ
Ghi chú: `chung.py` không có hàm đổi ma trận xoay thế giới 3×3; C·D·Cᵀ là đúng phép của `chung.doi_truc_quat`
(R' = C·R·Cᵀ, đã tự thử trong chung.py) viết dạng ma trận — không phải phép đổi trục thứ hai.
"""
from __future__ import annotations

import os
import sys
from pathlib import Path

import numpy as np

import chung
from _sinh_loi_fk import doi_truc_cd
from _sinh_loi_fk_thuan import fk_thuan
from bo_xuong import dong_hoc as dh
from bo_xuong._dong_gia import khung_nguoi_gia
from bo_xuong.kieu import BoKhung

GOC = Path(os.environ.get("SP4_GOC") or Path(__file__).resolve().parents[2])
BO = GOC / "bo_xuong"
VP = Path(__file__).resolve().parent
LENH = "python xuong/vang_py/sinh_dong.py"
NGUONG = 1e-9
HE_TRUC = ("glTF: mét, y lên, mặt +z, +x = trái nhân vật; đổi từ Python (z lên, mặt −y) bằng chung.C = "
           "[[1,0,0],[0,0,1],[0,-1,0]]: điểm/hướng (x,y,z)→(x,z,−y); ma trận xương thế giới C4·M; quat thế giới "
           "(x,y,z,w)→(x,z,−y,w); ma trận xoay thế giới C·D·Cᵀ; quat CỤC BỘ (ChuyenDong.xoay) không đổi; tinh_tien chỉ "
           "đổi ở xương gốc. Khoá có đoạn `.py.` = bản hệ Python để đối chiếu.")
# Tên ca khung → tham số khung_nguoi_gia. "thieu" = không ngón, bỏ Toes + Shoulder hai bên.
KHUNG = {"h0_ngon": dict(hat_giong=0, co_ngon=True, bo=()),
         "h1_ngon": dict(hat_giong=1, co_ngon=True, bo=()),
         "h0_khong": dict(hat_giong=0, co_ngon=False, bo=()),
         "h1_khong": dict(hat_giong=1, co_ngon=False, bo=()),
         "h0_thieu": dict(hat_giong=0, co_ngon=False,
                          bo=("leftToes", "rightToes", "leftShoulder", "rightShoulder"))}


_NEN = ["_dong_xoay.py", "_dong_gia.py", "kieu.py", "dong_hoc.py"]
# File bo_xuong mà mỗi nhóm THỰC SỰ chạy tới (gián tiếp tính cả). `--kiem` chỉ báo npz CU khi một file trong đây đổi.
PHU_THUOC = {"khung": ["_dong_gia.py", "kieu.py", "dong_hoc.py"], "xoay": _NEN, "ik": _NEN,
             "buoc": ["_dong_chan.py"] + _NEN, "chan": ["_dong_chan.py"] + _NEN, "tay": ["_dong_tay.py"] + _NEN,
             "khop": ["_dong_khop.py", "_dong_thu.py", "_dong_tay.py"] + _NEN,
             "vai": ["_dong_khop.py", "_dong_tay.py"] + _NEN,
             "di": ["dong_tac.py", "_dong_di.py", "_dong_chan.py", "_dong_khop.py", "_dong_tay.py"] + _NEN,
             "di_buoc": ["dong_tac.py", "_dong_di.py", "_dong_chan.py", "_dong_khop.py", "_dong_tay.py"] + _NEN,
             "tho": ["dong_tac.py", "_dong_tay.py"] + _NEN,
             "thu": ["dong_tac.py", "_dong_thu.py", "_dong_khop.py", "_dong_tay.py"] + _NEN}


def tep_nguon() -> list:
    return ([BO / "dong_tac.py"] + sorted(BO.glob("_dong_*.py")) + [BO / "kieu.py", BO / "dong_hoc.py"])


def tep_sinh() -> list:
    return sorted(VP.glob("_sinh_dong_*.py")) + [VP / "sinh_dong.py", VP / "chung.py", VP / "_sinh_loi_fk.py",
                                                 VP / "_sinh_loi_fk_thuan.py"]


def mo_ta(ca: str, tam: bool, ghi_chu: str, seed=None, **them) -> dict:
    mt = chung.mo_ta_chuan(f"{LENH} --ca {ca}", tep_nguon())
    mt["tep_sinh"] = chung.mo_ta_chuan("", tep_sinh())["tep_nguon"]
    mt.update(tam=bool(tam), ghi_chu=ghi_chu, he_truc=HE_TRUC, seed=seed, numpy=np.__version__,
              python=sys.version.split()[0], **them)
    if tam:
        mt["tam_ly_do"] = ("phụ thuộc bo_xuong/_dong_khop.py hoặc _dong_thu.py (CHỐT SAU, đang sửa) — sẽ sinh lại "
                           "bằng `--chi` khi bản Python chốt")
    return mt


def tao_khung(ten: str) -> BoKhung:
    return khung_nguoi_gia(**KHUNG[ten])


def khung_gltf(k: BoKhung) -> BoKhung:
    return BoKhung(list(k.ten), k.cha.copy(), chung.doi_truc_ma_tran(k.nghi), k.dai.copy(), list(k.lop),
                   dict(k.ten_vrm), dict(k.meta))


def D_gltf(D):
    """Ma trận xoay thế giới (...,3,3) Python → glTF."""
    return chung.C @ np.asarray(D, np.float64) @ chung.C.T


def vao_khung(k: BoKhung, tien_to: str, ten_ca: str | None = None) -> dict:
    """Đủ để dựng lại khung ở hệ glTF. Tịnh tiến/xoay nghỉ cục bộ cũng ghi (tính bằng dong_hoc trên khung glTF)."""
    g = khung_gltf(k)
    t0, r0 = dh.nghi_cuc_bo(g)
    p = tien_to + "."
    d = {p + "ten": list(g.ten), p + "cha": g.cha, p + "nghi": g.nghi, p + "dai": g.dai,
         p + "dau": g.dau(), p + "duoi": g.duoi(), p + "vrm_ten": list(g.ten_vrm),
         p + "vrm_xuong": np.array([g.vi_tri(t) for t in g.ten_vrm.values()], np.int32),
         p + "nghi_cuc_bo.t": t0, p + "nghi_cuc_bo.r": r0, p + "py.nghi": k.nghi}
    if ten_ca:
        kw = KHUNG[ten_ca]
        d.update({p + "ten_ca": ten_ca, p + "hat_giong": np.int32(kw["hat_giong"]), p + "co_ngon": kw["co_ngon"],
                  p + "bo": ",".join(kw["bo"])})
    return d


def lech(ten, a, b, bao=None, nguong=NGUONG) -> float:
    d = float(np.nanmax(np.abs(np.asarray(a, np.float64) - np.asarray(b, np.float64)))) if np.size(a) else 0.0
    if bao is not None:
        bao.append(f"  {ten}: lệch {d:.3g}")
    if not d <= nguong:
        raise RuntimeError(f"TỰ KIỂM HỎNG {ten}: lệch {d:.3g} > {nguong}")
    return d


def the_gioi_gltf(k: BoKhung, cd, bao=None):
    """→ (xoay (F,B,4), tinh_tien (F,B,3), dau, duoi (F,B,3), R (F,B,3,3)) hệ glTF; kiểm C4·W_py ≡ W_gltf."""
    g, cg = khung_gltf(k), doi_truc_cd(k, cd)
    W, Wp = dh.the_gioi(g, cg), dh.the_gioi(k, cd)
    lech("the_gioi glTF vs C4·the_gioi Python", W, chung.doi_truc_ma_tran(Wp), bao)
    dau, R = W[..., :3, 3], W[..., :3, :3]
    return cg.xoay, cg.tinh_tien, dau, dau + R[..., :, 1] * g.dai[None, :, None], R


def kiem_fk(vk: dict, tien_to: str, ra: dict, tien_to_ra: str, bao=None) -> float:
    """FK numpy thuần (_sinh_loi_fk_thuan) CHỈ từ khoá đã lưu → phải trùng vị trí/hướng thế giới đã lưu ≤ 1e-9."""
    p, q = tien_to + ".", tien_to_ra + "."
    W = fk_thuan(vk[p + "cha"], vk[p + "nghi"], ra[q + "xoay"], ra[q + "tinh_tien"])[0]
    dau = W[..., :3, 3]
    duoi = dau + W[..., :3, 1] * vk[p + "dai"][None, :, None]
    return max(lech("FK thuần: đầu", dau, ra[q + "the_gioi.dau"], bao),
               lech("FK thuần: đuôi", duoi, ra[q + "the_gioi.duoi"], bao),
               lech("FK thuần: xoay thế giới", W[..., :3, :3], ra[q + "the_gioi.xoay"], bao))


def ra_cd(k: BoKhung, cd, tien_to: str, bao=None) -> dict:
    xoay, tt, dau, duoi, R = the_gioi_gltf(k, cd, bao)
    p = tien_to + "."
    return {p + "xoay": xoay, p + "tinh_tien": tt, p + "the_gioi.dau": dau, p + "the_gioi.duoi": duoi,
            p + "the_gioi.xoay": R}


def cd_vao(k: BoKhung, cd, tien_to: str) -> dict:
    """Trạng thái ChuyenDong TRƯỚC khi gọi hàm (glTF): xoay, tinh_tien."""
    cg = doi_truc_cd(k, cd)
    return {tien_to + ".xoay": cg.xoay, tien_to + ".tinh_tien": cg.tinh_tien}


def q_ngau_nhien(rng, n, goc_max=np.pi):
    v = rng.normal(size=(n, 3))
    v /= np.linalg.norm(v, axis=1, keepdims=True)
    return dh.q_tu_truc_goc(v * rng.uniform(0, goc_max, (n, 1)))
