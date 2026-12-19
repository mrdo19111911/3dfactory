"""Tính + tự kiểm + đóng gói golden gắn da (LBS) cho miền DA — mọi thứ lưu ở hệ glTF.

    tinh(nv_py, cd_py) -> (nv_g, cd_g, W, Mda, dinh, bao)   FK + LBS bằng bo_xuong.dong_hoc trên bản ĐÃ đổi trục;
        tự kiểm ≤ 1e-9 (lệch → RuntimeError): W == C4·W_py, đỉnh == C·đỉnh_py, và FK/LBS numpy thuần
        (_sinh_loi_fk_thuan, chỉ từ dữ liệu đã đổi trục) == kết quả dong_hoc.
    vao_nhan_vat(nv_g, tien_to="") -> dict   đỉnh, tam giác, da CSR, khung (tên, cha, nghỉ 4×4, dài, lớp, VRM)
    ra_tu_the(ds_ten, cd_g, W, Mda, dinh, co_dinh=True) -> (vao_tt, ra_tt)   khoá theo tên tư thế
    ghi(ca, vao, ra, mt, ds_ten, tran=15e6) -> [Path]  một file; nếu > trần thì tách ra.dinh.<tt> sang ca_<tt>.npz
"""
from __future__ import annotations

import numpy as np

import chung
from _sinh_loi_fk import _csr, doi_truc_cd, doi_truc_nv
from _sinh_loi_fk_thuan import fk_thuan, lbs_thuan
from bo_xuong import dong_hoc as dh

NGUONG = 1e-9
MIEN = "da"


def _lech(ten, a, b, bao) -> float:
    d = float(np.abs(np.asarray(a) - np.asarray(b)).max())
    bao.append((ten, d))
    if not d <= NGUONG:
        raise RuntimeError(f"TỰ KIỂM HỎNG {ten}: lệch {d:.3g} > {NGUONG}")
    return d


def _fk_lbs(nv, cd):
    W, Mda = dh.the_gioi(nv.khung, cd), dh.ma_tran_da(nv.khung, cd)
    return W, Mda, np.stack([dh.lbs(nv, Mda[f]) for f in range(cd.so_khung)])


def tinh(nv_py, cd_py):
    bao = []
    nv, cd = doi_truc_nv(nv_py), doi_truc_cd(nv_py.khung, cd_py)
    W, Mda, dinh = _fk_lbs(nv, cd)
    Wp, _, dinh_p = _fk_lbs(nv_py, cd_py)
    _lech("the_gioi gltf vs C4·the_gioi py", W, chung.doi_truc_ma_tran(Wp), bao)
    _lech("dinh gltf vs C·dinh py", dinh, chung.doi_truc_diem(dinh_p), bao)
    con_tro, xuong, ts = _csr(nv.da)
    _kiem_csr(con_tro, ts)
    W2, M2, _, _ = fk_thuan(nv.khung.cha, nv.khung.nghi, cd.xoay, cd.tinh_tien)
    _lech("the_gioi numpy thuần", W2, W, bao)
    _lech("ma_tran_da numpy thuần", M2, Mda, bao)
    vao = {"dinh": nv.dinh, "da.con_tro": con_tro, "da.xuong": xuong, "da.trong_so": ts}
    d_thuan = lbs_thuan(vao, M2, {})
    _lech("dinh LBS numpy thuần (từ dữ liệu đã đổi trục) vs dong_hoc", d_thuan, dinh, bao)
    _lech("dinh LBS numpy thuần vs C·dinh py", d_thuan, chung.doi_truc_diem(dinh_p), bao)
    return nv, cd, W, Mda, dinh, bao


def _kiem_csr(con_tro, ts):
    """Trọng số giảm dần (không tăng) trong mỗi hàng, > 0, tổng hàng ≈ 1."""
    hang = np.repeat(np.arange(len(con_tro) - 1), np.diff(con_tro))
    tang = (np.diff(ts.astype(np.float64)) > 0) & (hang[1:] == hang[:-1])
    tong = np.bincount(hang, ts.astype(np.float64), len(con_tro) - 1)
    if tang.any() or (ts <= 0).any() or np.abs(tong - 1).max() > 1e-6:
        raise RuntimeError("CSR da: trọng số không giảm dần / ≤ 0 / tổng ≠ 1")


def vao_nhan_vat(nv, tien_to=""):
    k, t = nv.khung, tien_to
    con_tro, xuong, ts = _csr(nv.da)
    return {f"{t}dinh": nv.dinh, f"{t}tam": nv.tam, f"{t}da.con_tro": con_tro, f"{t}da.xuong": xuong,
            f"{t}da.trong_so": ts, f"{t}khung.ten": list(k.ten), f"{t}khung.cha": k.cha, f"{t}khung.nghi": k.nghi,
            f"{t}khung.dai": k.dai, f"{t}khung.lop": list(k.lop), f"{t}khung.vrm_ten": list(k.ten_vrm) or [""],
            f"{t}khung.vrm_xuong": np.array([k.vi_tri(x) for x in k.ten_vrm.values()] or [-1], np.int32)}


def ra_tu_the(ds_ten, cd, W, Mda, dinh, co_dinh=True):
    vao, ra = {"tu_the.ten": list(ds_ten)}, {}
    for f, t in enumerate(ds_ten):
        vao[f"xoay.{t}"], vao[f"tinh_tien.{t}"] = cd.xoay[f], cd.tinh_tien[f]
        ra[f"the_gioi.{t}"], ra[f"ma_tran_da.{t}"] = W[f], Mda[f]
        if co_dinh:
            ra[f"dinh.{t}"] = dinh[f]
    return vao, ra


def _co(d) -> int:
    return sum(np.asarray(v).nbytes for v in d.values())


def ghi(ca, vao, ra, mt, ds_ten, tran=15e6):
    """Ghi `ca`. Nếu ước lượng > tran: ra.dinh.<tt> (và bản sao vao.xoay.<tt>) sang `<ca>_<tt>.npz` riêng."""
    if _co(vao) + _co(ra) <= tran:
        return [chung.ghi_vang(MIEN, ca, vao, ra, mt)]
    tach = {k: ra.pop(k) for k in [f"dinh.{t}" for t in ds_ten]}
    mt_c = dict(mt, tach_tu_the=[f"{ca}_{t}" for t in ds_ten],
                ghi_chu_tach=f"ra.dinh.<tu_the> nằm ở {MIEN}/{ca}_<tu_the>.npz (file > {tran / 1e6:g} MB)")
    ds = [chung.ghi_vang(MIEN, ca, vao, ra, mt_c)]
    for t in ds_ten:
        mt_t = dict(mt, co_so=f"{MIEN}/{ca}.npz", tu_the=t,
                    ghi_chu_tach=f"chỉ chứa ra.dinh.{t}; mọi đầu vào khác ở {MIEN}/{ca}.npz")
        ds.append(chung.ghi_vang(MIEN, f"{ca}_{t}", {f"xoay.{t}": vao[f"xoay.{t}"]}, {f"dinh.{t}": tach[f"dinh.{t}"]},
                                 mt_t))
    return ds
