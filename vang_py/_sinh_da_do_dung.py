"""DA-0.3 — dựng nhân vật mặc định và đặt các tư thế đã đo trong `bo_xuong/_thu/SOI_DA.md` mục 1–2.

Logic CHÉP (không import) từ bản lưu chỉ đọc `bo_xuong/_thu/soi_py/soi/`:
  - `dung`, `_tay`, `_khuyu`, `_hang`, `_goi`, `_co`, bảng TU_THE (hộp cắt)  ← soi_lib.py (md5 0d79efcc…)
  - bảng VUNG (vùng V/r của mục 2)                                            ← soi.py (md5 71ee752a…)
  - `ho_tay`, `goc_khuyu`, `cac_tu_the` (khuỷu), DOI (đỉnh đối xứng)          ← khuyu.py (md5 483cc40f…)
Bỏ toàn bộ phần chụp ảnh / ghi GLB. Chỉ dùng nguồn mặc định của `bo_xuong.ghep.nap_nguon`.
"""
from __future__ import annotations

import numpy as np
from scipy.spatial import cKDTree

from bo_xuong import dong_tac as dt, ghep, phu as ph, tu_ncm
from bo_xuong._dong_tay import dau_ben
from bo_xuong._dong_thu import _doc, goc_dang_nghi
from bo_xuong._dong_xoay import LEN, TRAI, TRUOC, q_truc, truc_gap, xoay_the_gioi
from bo_xuong._glb_xuong import cat_trong_so
from bo_xuong.dong_hoc import lbs, ma_tran_da, the_gioi
from bo_xuong.kieu import ChuyenDong, Da, NhanVatKhung, chuyen_dong_nghi

BEN = ("left", "right")
NHOM_BEN = {"left": "trai", "right": "phai"}
rad = np.radians


def dung():
    """(nv gốc 54 xương 8 xương/đỉnh, nv_phu đủ trọng số, nv4 = nv_phu cắt 4 xương/đỉnh, phần trọng số bị cắt lớn nhất)."""
    nguon = ghep.nap_nguon()
    nv = tu_ncm.tu_newcharmorph(nguon, None, ha_tay_do=50.0, so_xuong_moi_dinh=8)
    nv_phu = ph.them_sua_khop(ph.them_xoan(nv))
    khop, w, cat = cat_trong_so(nv_phu.da, 4)
    nv4 = NhanVatKhung(nv_phu.dinh, nv_phu.tam, nv_phu.khung, Da(khop, w))
    return nv, nv_phu, nv4, float(cat)


def _tay(kh, cd, goc):
    for b in BEN:
        g0 = goc_dang_nghi(kh, b)
        xoay_the_gioi(kh, cd, 0, b + "UpperArm", q_truc(dau_ben(b) * TRUOC, rad(goc - g0)))


def _khuyu(kh, cd, goc):
    for b in BEN:
        xoay_the_gioi(kh, cd, 0, b + "LowerArm", q_truc(truc_gap(_doc(kh, b, "LowerArm", "Hand"), TRUOC), rad(goc)))


def _hang(kh, cd, goc):
    for b in BEN:
        xoay_the_gioi(kh, cd, 0, b + "UpperLeg", q_truc(truc_gap(_doc(kh, b, "UpperLeg", "LowerLeg"), TRUOC), rad(goc)))


def _goi(kh, cd, goc):
    for b in BEN:
        xoay_the_gioi(kh, cd, 0, b + "LowerLeg", q_truc(truc_gap(_doc(kh, b, "LowerLeg", "Foot"), -TRUOC), rad(goc)))


def _co(kh, cd, truc, goc):
    co = [x for x in ("neck", "head") if x in kh.ten_vrm]
    for x in co:
        xoay_the_gioi(kh, cd, 0, x, q_truc(truc, rad(goc) / len(co)))


# Mục 2 — tên → (hàm đặt, xương tâm hộp (VRM), nửa cạnh hộp (m), lệch tâm (x,y,z) hệ Python,
#                 vùng V [(nhãn, xương VRM, tu, den, xương đo bán kính)])
_VAI = [("vai", "leftUpperArm", -0.4, 0.4, "leftUpperArm")]
_CO = [("co", "neck", -0.4, 0.6, "neck"), ("dau", "head", -0.4, 0.4, "neck")]
TU_THE_KHOP = {
    "tay_ngang_90": (lambda kh, cd: _tay(kh, cd, 90), "leftUpperArm", 0.20, (0, 0, -0.03), _VAI),
    "tay_cao_150": (lambda kh, cd: _tay(kh, cd, 150), "leftUpperArm", 0.20, (0, 0, 0.0), _VAI),
    "khuyu_120": (lambda kh, cd: _khuyu(kh, cd, 120), "leftLowerArm", 0.15, (0, 0, 0),
                  [("khuyu", "leftLowerArm", -0.4, 0.4, "leftLowerArm")]),
    "dui_90": (lambda kh, cd: _hang(kh, cd, 90), "leftUpperLeg", 0.24, (-0.05, -0.05, 0),
               [("hang", "leftUpperLeg", -0.3, 0.3, "leftUpperLeg")]),
    "goi_120": (lambda kh, cd: _goi(kh, cd, 120), "leftLowerLeg", 0.18, (0, 0, 0),
                [("goi", "leftLowerLeg", -0.4, 0.4, "leftLowerLeg")]),
    "co_cui_40": (lambda kh, cd: _co(kh, cd, TRAI, 40), "neck", 0.17, (0, 0, 0.03), _CO),
    "co_ngua_40": (lambda kh, cd: _co(kh, cd, TRAI, -40), "neck", 0.17, (0, 0, 0.03), _CO),
    "co_xoay_40": (lambda kh, cd: _co(kh, cd, LEN, 40), "neck", 0.17, (0, 0, 0.03), _CO),
}


def tu_the_khop(kh, ten):
    """ChuyenDong 1 khung của tư thế mục 2."""
    cd = chuyen_dong_nghi(kh, 1, 30, ten)
    TU_THE_KHOP[ten][0](kh, cd)
    return cd


def goc_khuyu(kh, cd, ben):
    """(F,) góc thật cánh tay–cẳng tay (độ) theo khung hình."""
    W = the_gioi(kh, cd)
    a, b, c = (W[:, kh.vi_tri(kh.ten_vrm[ben + t]), :3, 3] for t in ("UpperArm", "LowerArm", "Hand"))
    u, w = b - a, c - b
    cs = (u * w).sum(1) / np.linalg.norm(u, axis=1) / np.linalg.norm(w, axis=1)
    return np.degrees(np.arccos(np.clip(cs, -1, 1)))


def _mot_khung(cd, f):
    return ChuyenDong("x", cd.fps, cd.xoay[f:f + 1].copy(), cd.tinh_tien[f:f + 1].copy())


def tu_the_khuyu(kh, khung_dibo_them=(15, 31)):
    """Mục 1 — [(tên, ChuyenDong 1 khung)] như khuyu.cac_tu_the(); thêm khung đi bộ 15, 31 (tên trong SOI_DA)."""
    ds = [("nghi", chuyen_dong_nghi(kh, 1, 30, "nghi"))]
    db = dt.di_bo(kh)
    gL, gR = goc_khuyu(kh, db, "left"), goc_khuyu(kh, db, "right")
    khung = {int(gL.argmax()), int(gR.argmax()), int(gL.argmin())} | {f for f in khung_dibo_them if f < db.so_khung}
    ds += [(f"dibo_f{f:02d}", _mot_khung(db, f)) for f in sorted(khung)]
    for g in (45, 90, 120, 140):
        cd = chuyen_dong_nghi(kh, 1, 30, "k")
        _khuyu(kh, cd, g)
        ds.append((f"gap_{g}", cd))
    g_nghi = {b: goc_khuyu(kh, chuyen_dong_nghi(kh, 1), b)[0] for b in BEN}
    for tong in (70, 110, 135, 148):                  # gập quanh TRỤC BẢN LỀ TỰ NHIÊN (cánh tay × cẳng tay lúc nghỉ)
        cd = chuyen_dong_nghi(kh, 1, 30, "k")
        for b in BEN:
            a, e, h = (kh.nghi[kh.vi_tri(kh.ten_vrm[b + t]), :3, 3] for t in ("UpperArm", "LowerArm", "Hand"))
            xoay_the_gioi(kh, cd, 0, b + "LowerArm", q_truc(np.cross(e - a, h - e), rad(tong) - rad(g_nghi[b])))
        ds.append((f"tn_tong{tong}", cd))
    return ds, {"so_khung_di_bo": int(db.so_khung), "goc_trai_min_max": [float(gL.min()), float(gL.max())],
                "goc_phai_min_max": [float(gR.min()), float(gR.max())]}


def ho_tay(nv, ben):
    """(N,) đỉnh có ≥ nửa trọng số thuộc cánh tay `ben` và con cháu (da của nv gốc)."""
    kh = nv.khung
    i = kh.vi_tri(kh.ten_vrm[ben + "UpperArm"])
    ho = np.zeros(kh.so_xuong, bool)
    ho[i] = True
    for j in range(i + 1, kh.so_xuong):
        if kh.cha[j] >= 0 and ho[kh.cha[j]]:
            ho[j] = True
    return (nv.da.trong_so * ho[nv.da.chi_so]).sum(1) >= 0.5


def doi_xung(nv):
    """(N,) chỉ số đỉnh đối xứng qua mặt x = 0 (gần nhất) và khoảng cách lớn nhất (m)."""
    kc, doi = cKDTree(nv.dinh).query(nv.dinh * [-1, 1, 1])
    return doi.astype(np.int64), float(kc.max())


def luoi(nv, cd):
    """(đỉnh biến dạng, ma trận da (B,4,4), ma trận thế giới (B,4,4)) ở khung 0, hệ Python."""
    M = ma_tran_da(nv.khung, cd)[0]
    return lbs(nv, M), M, the_gioi(nv.khung, cd)[0]
