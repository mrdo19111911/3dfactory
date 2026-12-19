"""Chọn thanh trượt + đo + tự kiểm cho 2 dáng cực trị (DA-5.1) — phần tính của `sinh_nguon_dang.py`.

    nap_nguon_mac_dinh() -> NhanVat newcharmorph (Antonia E, đúng nguồn mặc định của bo_xuong.ghep.nap_nguon)
    dung(nv, gia_tri) -> NhanVatKhung hệ Python  (tu_newcharmorph, ha_tay_do=50, so_xuong_moi_dinh=0 — như lbs_antonia)
    do(k) -> {chieu_cao_m, cao_dau_m, ti_le_dau}    chiều cao = z max − z min lưới nghỉ; đầu = các đỉnh có xương
        trội (trọng số lớn nhất) là xương VRM "head", cao đầu = z max − z min của chúng (đỉnh đầu → cằm)
    thanh_dang_1(nv) / thanh_dang_2(nv, k0) -> (gia_tri, ghi_chu)
    kiem(nv, k, k0, gia_tri) -> dict   số đỉnh/tam giác trùng Antonia, NaN, tam giác đảo pháp tuyến, ngoài khoảng
Mọi giá trị thanh là số thực Python lấy thẳng từ nho_nhat/lon_nhat (hoặc α·biên, α trên lưới 0,01) → tất định.
"""
from __future__ import annotations

import numpy as np

HA_TAY_DO = 50.0
NGUONG_TI_LE_DAU = 1.05          # dáng 2: ti_le_dau ≤ 1,05 × mặc định
CAO_TOI_THIEU = 1.45             # dáng 2: chiều cao ≥ 1,45 m
# Thanh độ dài (đuôi " L"/" R" thêm sau) và thanh thân giữa: đẩy cùng chiều (dáng 1 lên lon_nhat, dáng 2 về nho_nhat).
DAI_HAI_BEN = ("MR dai canh tay", "MR dai cang tay", "MR dai ban tay", "MR dai dui", "MR dai cang chan",
               "MR dai ban chan", "MR cao mat ca")
DAI_GIUA = ("MR dai than duoi", "MR dai than tren", "MR dai co")
RONG = ("MR rong vai", "MR rong hong")
VONG_TIEN_TO = ("MR chu vi ", "MR ngang than ", "MR day truoc than ", "MR day sau than ")
# Thanh CharMorph nghĩa rõ, không dính tuổi; đặt thẳng giá trị.
CM_DANG_1 = {"Chubby body only": 1.0, "Breast big": 1.0, "Thigh full": 1.0, "Calf full": 1.0}
CM_DANG_2 = {"Thin": 1.0}
DAU_DANG_2 = {"MR cao dau": -1.0}  # đầu thấp hơn = phía người lớn (trẻ em đầu to)


def nap_nguon_mac_dinh():
    from bo_xuong.ghep import nap_nguon
    return nap_nguon(None)


def dung(nv, gia_tri: dict):
    from bo_xuong.tu_ncm import tu_newcharmorph
    return tu_newcharmorph(nv, dict(gia_tri), ha_tay_do=HA_TAY_DO, so_xuong_moi_dinh=0)


def do(k) -> dict:
    d = k.dinh
    dau = k.da.chi_so[:, 0] == k.khung.vi_tri(k.khung.ten_vrm["head"])
    h = float(d[:, 2].max() - d[:, 2].min())
    hd = float(d[dau, 2].max() - d[dau, 2].min())
    return {"chieu_cao_m": h, "cao_dau_m": hd, "ti_le_dau": hd / h}


def _bien(nv):
    b = nv.thanh
    return ({t: float(x) for t, x in zip(b.ten, b.nho_nhat)}, {t: float(x) for t, x in zip(b.ten, b.lon_nhat)})


def _ten_dai(nv) -> list:
    ten = [t + s for t in DAI_HAI_BEN for s in (" L", " R")] + list(DAI_GIUA)
    thieu = [t for t in ten + list(RONG) if t not in set(nv.thanh.ten)]
    if thieu:
        raise KeyError(f"nguồn thiếu thanh {thieu}")
    return ten


def _ten_vong(nv) -> list:
    return [t for t in nv.thanh.ten if t.startswith(VONG_TIEN_TO)]


def thanh_dang_1(nv):
    """Cao, to, đầy đặn: mọi thanh độ dài/rộng/vòng MR lên lon_nhat + 4 thanh CharMorph đầy đặn = +1."""
    _, hi = _bien(nv)
    gt = {t: hi[t] for t in _ten_dai(nv) + list(RONG) + _ten_vong(nv)}
    gt.update(CM_DANG_1)
    return gt, {"alpha_dai": 1.0}


def _dang_2_alpha(nv, a100: int) -> dict:
    lo, _ = _bien(nv)
    gt = {t: (lo[t] if a100 == 100 else round(lo[t] * a100 / 100.0, 6)) for t in _ten_dai(nv)}
    gt.update({t: lo[t] for t in list(RONG) + _ten_vong(nv)})
    gt.update(CM_DANG_2)
    gt.update(DAU_DANG_2)
    return gt


def _dat_dang_2(nv, a100: int, tl0: float):
    s = do(dung(nv, _dang_2_alpha(nv, a100)))
    return s["chieu_cao_m"] >= CAO_TOI_THIEU and s["ti_le_dau"] <= NGUONG_TI_LE_DAU * tl0, s


def thanh_dang_2(nv, k0):
    """Thấp, mảnh: thanh độ dài = α·nho_nhat, α lớn nhất trên lưới 0,01 sao cho cao ≥ 1,45 m và tỉ lệ đầu
    ≤ 1,05 × mặc định (chặt nhị phân; số đo đơn điệu theo α); vòng/rộng = nho_nhat; Thin = 1; MR cao dau = −1."""
    tl0 = do(k0)["ti_le_dau"]
    ok, s = _dat_dang_2(nv, 100, tl0)
    thu = [(100, s)]
    if not ok:
        tot, xau = 0, 100
        if not _dat_dang_2(nv, 0, tl0)[0]:
            raise RuntimeError("α = 0 vẫn không đạt ràng buộc người lớn")
        while xau - tot > 1:
            g = (tot + xau) // 2
            ok_g, s_g = _dat_dang_2(nv, g, tl0)
            thu.append((g, s_g))
            tot, xau = (g, xau) if ok_g else (tot, g)
        a100 = tot
    else:
        a100 = 100
    return _dang_2_alpha(nv, a100), {"alpha_dai": a100 / 100.0,
                                     "thu_alpha": [{"alpha": a / 100.0, **v} for a, v in thu]}


def phap_tuyen(k) -> np.ndarray:
    d, t = k.dinh, k.tam
    return np.cross(d[t[:, 1]] - d[t[:, 0]], d[t[:, 2]] - d[t[:, 0]])


def kiem(nv, k, k0, gia_tri: dict) -> dict:
    """Tự kiểm một dáng so với Antonia mặc định k0; lỗi cứng → RuntimeError."""
    lo, hi = _bien(nv)
    ngoai = [t for t, x in gia_tri.items() if not lo[t] <= x <= hi[t]]
    dao = int((np.einsum("ij,ij->i", phap_tuyen(k), phap_tuyen(k0)) < 0).sum())
    bao = {"so_dinh": len(k.dinh), "so_tam": len(k.tam), "tam_trung_antonia": bool(np.array_equal(k.tam, k0.tam)),
           "co_nan": bool(not np.isfinite(k.dinh).all() or not np.isfinite(k.khung.nghi).all()),
           "so_tam_dao_vs_mac_dinh": dao, "ngoai_khoang": ngoai,
           "so_thanh_kich_bien": sum(x in (lo[t], hi[t]) for t, x in gia_tri.items()),
           "ten_khung_trung": list(k.khung.ten) == list(k0.khung.ten)}
    if (bao["so_dinh"] != len(k0.dinh) or not bao["tam_trung_antonia"] or bao["co_nan"] or ngoai
            or not bao["ten_khung_trung"] or dao > 0.001 * len(k.tam)):
        raise RuntimeError(f"tự kiểm hỏng: {bao}")
    return bao
