"""Ca trong_so (NGUON-3.1, bước 1–2) và luoi_nghi (NGUON-3.2, bước 3) — đáp án là newcharmorph.may_numpy.MayNumpy,
đối chiếu chéo với bản tham chiếu numpy thuần newcharmorph.gia.trong_so_tham_chieu / sinh_tham_chieu.
Hai nhân vật: "gia" (nhân vật giả, lưu toàn bộ ở vao.gia.*) và "antonia" (đọc từ vao.tep = antonia_d.npz).
"""
from __future__ import annotations

import math

import numpy as np

import _sinh_nguon_hinh_chung as c

SO_DAY_DU = 4          # Antonia: số bộ đầu lưu lưới đầy đủ (N,3) f64
SO_MAU = 2000          # Antonia: số đỉnh lấy mẫu cố định cho cả 20 bộ


def _hai_nv():
    return (("gia", c.nhan_vat_gia()), ("antonia", c.nap_antonia()))


def _vao_chung(ten, nv, V, ME, KI) -> dict:
    vao = {f"{ten}.bo.v": V, f"{ten}.bo.meta": ME, f"{ten}.bo.kieu": KI,
           f"{ten}.bo.kieu_ten": [nv.kieu_ten[int(k)] for k in KI]}
    return c.gop(vao, c.dong_goi_nv(nv, ten) if ten == "gia" else {})


def ca_trong_so(rng):
    from newcharmorph.gia import trong_so_tham_chieu
    from newcharmorph.may_numpy import MayNumpy
    vao, ra, bao = {"tep": c.TEN_TEP_ANTONIA, "kep": np.array([True, False])}, {}, []
    for ten, nv in _hai_nv():
        V, ME, KI = c.bo_ngau_nhien(nv, rng)
        vao = c.gop(vao, _vao_chung(ten, nv, V, ME, KI))
        VC = np.zeros((2,) + V.shape)
        W = np.zeros((2, len(V), nv.kho.so_morph))
        lech = 0.0
        for j, kep in enumerate((True, False)):
            may = MayNumpy(nv, kep=kep)
            for i in range(len(V)):
                P = c.tham_so(nv, V[i], ME[i], KI[i])
                may.dat_tham_so(P)
                VC[j, i], W[j, i] = may._vc, may._w
                lech = max(lech, c.kiem(f"{ten} w bộ {i} kep={kep}", W[j, i], trong_so_tham_chieu(nv, P, kep), 1e-12))
        ra |= {f"{ten}.vc": VC, f"{ten}.w": W}
        bao.append(f"  {ten}: K={nv.thanh.so_thanh} M={nv.kho.so_morph} E={len(nv.meta.ten)} "
                   f"L={len(nv.kieu_ten)}; |w| max {np.abs(W).max():.4g}; w=0: {(W == 0).mean():.1%}; "
                   f"MayNumpy vs tham chiếu lệch {lech:.3g}")
    ghi = ("20 ThamSo ngẫu nhiên × {gia, antonia} × kẹp {True, False}; vc = MayNumpy._vc (bước 1: meta + kẹp), "
           "w = MayNumpy._w (bước 2); đối chiếu gia.trong_so_tham_chieu ≤ 1e-12")
    return vao, ra, ghi, bao


def _tong(x: np.ndarray):
    """(tổng theo cột x/y/z bằng fsum, chuẩn Frobenius sqrt(fsum(x²)))."""
    return [math.fsum(x[:, k]) for k in range(3)], math.sqrt(math.fsum((x * x).reshape(-1)))


def ca_luoi_nghi(rng):
    from newcharmorph.gia import sinh_tham_chieu
    from newcharmorph.may_numpy import MayNumpy
    vao, ra, bao = {"tep": c.TEN_TEP_ANTONIA}, {}, []
    for ten, nv in _hai_nv():
        V, ME, KI = c.bo_ngau_nhien(nv, rng)
        kep = np.arange(len(V)) % 2 == 0
        vao = c.gop(vao, _vao_chung(ten, nv, V, ME, KI), {f"{ten}.bo.kep": kep})
        N = nv.n_dinh
        mau = np.arange(N) if ten == "gia" else np.sort(rng.choice(N, SO_MAU, replace=False))
        X = np.zeros((len(V), N, 3))
        lech = 0.0
        for i in range(len(V)):
            P = c.tham_so(nv, V[i], ME[i], KI[i])
            may = MayNumpy(nv, kep=bool(kep[i]))
            may.dat_tham_so(P)
            X[i] = may.luoi_nghi()
            lech = max(lech, c.kiem(f"{ten} lưới bộ {i}", X[i], sinh_tham_chieu(nv, P, bool(kep[i])), 1e-9))
        tong = [_tong(x) for x in X]
        ra |= {f"{ten}.chi_so_mau": mau.astype(np.int64), f"{ten}.mau": X[:, mau],
               f"{ten}.tong": np.array([t for t, _ in tong]), f"{ten}.chuan": np.array([n for _, n in tong]),
               f"{ten}.max_abs": np.abs(X).max(axis=(1, 2)),
               f"{ten}.day_du": X if ten == "gia" else X[:SO_DAY_DU]}
        bao.append(f"  {ten}: N={N}, mẫu {len(mau)} đỉnh, đầy đủ {len(ra[f'{ten}.day_du'])} bộ; "
                   f"MayNumpy vs sinh_tham_chieu lệch {lech:.3g} m")
    ghi = (f"20 bộ → MayNumpy.luoi_nghi() f64 hệ Python; kep = (i chẵn); antonia: {SO_DAY_DU} bộ đầu đầy đủ + "
           f"{SO_MAU} đỉnh mẫu cả 20 bộ + tổng/chuẩn/max toàn lưới; gia: đầy đủ cả 20; "
           "đối chiếu gia.sinh_tham_chieu ≤ 1e-9")
    return vao, ra, ghi, bao
