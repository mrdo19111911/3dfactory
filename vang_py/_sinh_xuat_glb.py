"""Đọc lại GLB do Python ghi (bo_xuong.doc_glb) → phần `ra.*` không phụ thuộc trục, và KIỂM công thức đổi quy ước.

Công thức (C4 = đổi trục 4×4; W_glb = C4·W_py·C4ᵀ là thế giới trong GLB Python; W_r = C4·W_py là thế giới Rust):
    W_r = W_glb · C4                                (mọi xương, mọi khung)
    TRS cục bộ:  gốc      L_r = L_glb · C4          → t_r = t_glb,        q_r = q_glb ∘ q_C
                 xương con L_r = C4ᵀ · L_glb · C4   → t_r = C4ᵀ·t_glb,    q_r = q_C⁻¹ ∘ q_glb ∘ q_C
                 (goc_chung là nút đơn vị ở cả hai quy ước, nên "gốc" = xương có cha −1)
    IBM:         IBM_r = C4ᵀ · IBM_glb              (⇒ W_r·IBM_r = W_glb·IBM_glb: lưới sau gắn da trùng nhau)
    POSITION / NORMAL / delta nút gạt / JOINTS / WEIGHTS / weights hoạt ảnh: giống hệt.
q_C = quaternion của C = (−√½, 0, 0, √½). Quaternion so theo q ≡ −q (cả kênh một dấu).
    tu_glb(tep) -> (du, ra_phan)     kiem_doi(du, ra, cha, bao) -> None (lệch > ngưỡng → RuntimeError)
"""
from __future__ import annotations

import numpy as np

import chung
from bo_xuong import dong_hoc as dh
from bo_xuong.doc_glb import doc_glb

C4 = chung.C4
Q_C = dh.ma_tran_thanh_q(chung.C)


def tu_glb(tep):
    """→ (du của doc_glb, dict ra: da.khop/trong_so, hinh.<t>.dac, ha<i>.kenh.loai/nut)."""
    du = doc_glb(tep)
    ra = {"da.khop": du["khop"].astype(np.int32), "da.trong_so": du["trong_so"]}
    for t, dac in du["hinh"].items():
        ra[f"hinh.{t}.dac"] = dac
    for i, ha in enumerate(du["hoat_anh"]):
        ra[f"ha{i}.kenh.loai"] = [k["loai"] for k in ha["kenh"]]
        ra[f"ha{i}.kenh.nut"] = np.array([k["nut"] for k in ha["kenh"]], np.int32)
    return du, ra


def _mat(t, q):
    M = np.zeros(np.shape(q)[:-1] + (4, 4))
    M[..., :3, :3], M[..., :3, 3], M[..., 3, 3] = dh.q_thanh_ma_tran(q), t, 1.0
    return M


def _q_sang_r(q_glb, la_goc):
    q = np.asarray(q_glb, np.float64)
    if la_goc:
        return dh.q_nhan(q, Q_C)
    return dh.q_nhan(dh.q_nhan(dh.q_nghich(Q_C), q), Q_C)


def _lech_q(a, b):
    """Lệch max giữa hai dãy quaternion, cho phép đổi dấu toàn dãy."""
    return min(float(np.abs(a - b).max()), float(np.abs(a + b).max()))


def _ghi(ten, d, nguong, bao):
    bao.append(f"  {ten}: {d:.3g}")
    if not d <= nguong:
        raise RuntimeError(f"KIỂM ĐỔI QUY ƯỚC HỎNG {ten}: lệch {d:.3g} > {nguong}")


def kiem_doi(du, ra, cha, bao):
    """So ra.* (tính trực tiếp quy ước Rust) với giá trị GLB Python đã chuyển bằng công thức trên."""
    nodes, B = du["json"]["nodes"], len(cha)
    lech_nut = 0.0
    for i in range(B):
        n = nodes[i]
        L = _mat(np.array(n["translation"]), np.array(n["rotation"]))
        L_r = (L if cha[i] < 0 else C4.T @ L) @ C4
        lech_nut = max(lech_nut, float(np.abs(L_r - _mat(ra["nut.t"][i], ra["nut.r"][i])).max()))
    _ghi("TRS nút (ma trận) vs GLB→Rust", lech_nut, 1e-9, bao)
    _ghi("IBM vs C4ᵀ·IBM_glb", float(np.abs(C4.T @ du["nghich_bind"] - ra["ibm"]).max()), 1e-5, bao)
    _ghi("POSITION vs luoi.nghi", float(np.abs(du["dinh"] - ra["luoi.nghi"]).max()), 0.0, bao)
    _ghi("NORMAL vs phap_tuyen", float(np.abs(du["phap_tuyen"] - ra["phap_tuyen"]).max()), 1e-7, bao)
    for i, ha in enumerate(du["hoat_anh"]):
        lq = lt = lw = 0.0
        p = f"ha{i}."
        xx, tx = list(ra[p + "xoay.xuong"]), list(ra[p + "tinh_tien.xuong"])
        for k in ha["kenh"]:
            b = k["nut"]
            if k["loai"] == "rotation":
                lq = max(lq, _lech_q(_q_sang_r(k["gia_tri"], cha[b] < 0), ra[p + "xoay.gia_tri"][xx.index(b)]))
            elif k["loai"] == "translation":
                t = k["gia_tri"].astype(np.float64)
                t_r = t if cha[b] < 0 else chung.doi_truc_nguoc_diem(t)
                lt = max(lt, float(np.abs(t_r - ra[p + "tinh_tien.gia_tri"][tx.index(b)]).max()))
            else:
                lw = max(lw, float(np.abs(k["gia_tri"] - ra[p + "hinh.gia_tri"]).max()))
            if float(np.abs(k["t"] - ra[p + "t"]).max()) != 0.0:
                raise RuntimeError(f"{p}: trục thời gian GLB khác ra.{p}t")
        _ghi(f"{p}xoay vs GLB→Rust (q≡−q)", lq, 1e-6, bao)
        _ghi(f"{p}tinh_tien vs GLB→Rust", lt, 1e-6, bao)
        _ghi(f"{p}hinh vs GLB", lw, 1e-6, bao)
