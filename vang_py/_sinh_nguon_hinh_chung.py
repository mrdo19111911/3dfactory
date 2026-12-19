"""Phần dùng chung của sinh_nguon_hinh.py (NGUON-6.1): nạp Antonia, nhân vật giả, đóng gói NhanVat vào `vao.*`,
sinh bộ tham số ngẫu nhiên. Chỉ ĐỌC newcharmorph (kieu, kho_tep, gia, may_numpy); không import bo_xuong.
"""
from __future__ import annotations

import os
from pathlib import Path

import numpy as np

GOC = Path(os.environ.get("SP4_GOC") or Path(__file__).resolve().parents[2])
TEP_ANTONIA = GOC / "newcharmorph" / "du_lieu" / "antonia_d.npz"
TEP_CHU_T = GOC / "newcharmorph" / "du_lieu" / "tham_so_makima_chu_T.json"
TEN_TEP_ANTONIA = "newcharmorph/du_lieu/antonia_d.npz"     # tương đối từ gốc dự án, ghi vào vao.tep
TEN_TEP_CHU_T = "newcharmorph/du_lieu/tham_so_makima_chu_T.json"
SO_BO = 20                                                 # số ThamSo ngẫu nhiên mỗi nhân vật


def nap_antonia():
    from newcharmorph.kho_tep import nap_nhan_vat_npz
    return nap_nhan_vat_npz(str(TEP_ANTONIA))


def nhan_vat_gia():
    """newcharmorph.gia.nhan_vat_gia() (12 đỉnh, 2 kiểu, DON/DUONG/AM/TO_HOP×4, 1 meta, 4 xương) + 1 morph TAT
    ("Tat_thu", không trục, có delta, bật ở cả 2 kiểu → w phải = 0). Toàn bộ được lưu vào vao.gia.*."""
    from newcharmorph.gia import nhan_vat_gia as _gia
    from newcharmorph.kieu import TAT
    nv = _gia()
    k, b = nv.kho, nv.thanh
    idx = np.array([0, 5, 11], np.int32)
    d = (0.05 * np.random.default_rng(11).standard_normal((3, 3))).astype(np.float32)
    k.ten = k.ten + ["Tat_thu"]
    k.con_tro = np.concatenate([k.con_tro, [k.con_tro[-1] + len(idx)]]).astype(np.int64)
    k.chi_so = np.concatenate([k.chi_so, idx]).astype(np.int32)
    k.delta = np.concatenate([k.delta, d]).astype(np.float32)
    b.loai = np.concatenate([b.loai, [TAT]]).astype(np.int8)
    b.tr_con_tro = np.concatenate([b.tr_con_tro, [b.tr_con_tro[-1]]]).astype(np.int64)
    nv.bat = np.concatenate([nv.bat, np.ones((nv.bat.shape[0], 1), bool)], 1)
    return nv


def dong_goi_nv(nv, tien_to: str) -> dict:
    """Mọi trường NhanVat (đúng tên khoá kho_tep: tam, nen, kho.*, thanh.*, meta.*, xuong.*) → {tien_to.nv.<khoá>}."""
    from newcharmorph.kho_tep import BANG, _dong_goi
    ra: dict = {}
    _dong_goi(nv, "", ra, bo_qua=tuple(BANG))
    for ten in BANG:
        if getattr(nv, ten) is not None:
            _dong_goi(getattr(nv, ten), ten + ".", ra)
    return {f"{tien_to}.nv.{k}": v for k, v in ra.items()}


def gop(*ds: dict) -> dict:
    """Gộp nhiều dict khoá; trùng khoá → RuntimeError (tránh ghi đè lặng lẽ)."""
    ra: dict = {}
    for d in ds:
        trung = set(ra) & set(d)
        if trung:
            raise RuntimeError(f"trùng khoá: {sorted(trung)}")
        ra.update(d)
    return ra


def bo_ngau_nhien(nv, rng, n: int = SO_BO, bien: float = 1.5):
    """n bộ (V (n,K) giá trị thanh TRƯỚC meta/kẹp, ME (n,E) meta, KI (n,) chỉ số kiểu thân).
    Thanh đều trong mac ± bien·(khoảng) (vượt khoảng để kẹp có tác dụng); ~25 % ô = đúng mặc định;
    meta đều trong [−1.5, 1.5] (~20 % = 0); kiểu thân đều trong [0, L)."""
    b = nv.thanh
    mac = np.asarray(b.mac_dinh, np.float64)
    lo = mac + bien * (np.asarray(b.nho_nhat, np.float64) - mac)
    hi = mac + bien * (np.asarray(b.lon_nhat, np.float64) - mac)
    V = lo + rng.random((n, b.so_thanh)) * (hi - lo)
    V = np.where(rng.random(V.shape) < 0.25, mac, V)
    E = len(nv.meta.ten)
    ME = rng.uniform(-1.5, 1.5, (n, E))
    ME = np.where(rng.random(ME.shape) < 0.2, 0.0, ME)
    KI = rng.integers(0, len(nv.kieu_ten), n).astype(np.int64)
    return V, ME, KI


def tham_so(nv, v, me, ki, tu_the=None):
    """ThamSo đầy đủ: mọi thanh có giá trị, mọi meta, kiểu ghi bằng tên (kể cả kiểu mặc định)."""
    from newcharmorph.kieu import ThamSo
    return ThamSo(gia_tri={t: float(x) for t, x in zip(nv.thanh.ten, v)},
                  meta={t: float(x) for t, x in zip(nv.meta.ten, me)}, kieu=nv.kieu_ten[int(ki)],
                  tu_the=dict(tu_the or {}))


def goc_ngau_nhien(rng, B: int, do_max: float = 40.0) -> np.ndarray:
    """(B,3) trục-góc: hướng đều trên mặt cầu, độ lớn đều trong [0, do_max] độ (như tham_so.ngau_nhien)."""
    h = rng.standard_normal((B, 3))
    h /= np.linalg.norm(h, axis=1, keepdims=True)
    return h * np.deg2rad(rng.random((B, 1)) * do_max)


def kiem(ten: str, a, b, nguong: float) -> float:
    """Lệch tuyệt đối lớn nhất giữa hai cách tính; vượt ngưỡng → RuntimeError."""
    lech = float(np.max(np.abs(np.asarray(a, np.float64) - np.asarray(b, np.float64)))) if np.size(a) else 0.0
    if not lech <= nguong:
        raise RuntimeError(f"{ten}: lệch {lech:.3g} > {nguong:g}")
    return lech
