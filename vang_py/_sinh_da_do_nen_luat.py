"""DA-3.15 — `cat_k` Python = `xuong_da::cat_k::cat_k_chi_tiet` (luật DA-1.7, cấu hình mặc định): chuẩn hoá hàng như
`Da::cat_k(0)` của lõi, hàng m > k → `MoHinh` + `qp.minimax`, ghi hàng (x > 1e-7, sắp ổn định giảm dần, Σ = 1, f32).
Đầu vào/ra: da CSR (con_tro, xuong, trong_so f32). Trả thêm thống kê như `ThongKeCat` (bo_max = "w cắt" nghĩa gốc).
"""
from __future__ import annotations

import numpy as np

import _sinh_da_do_nen_cat as mau
import _sinh_da_do_nen_qp as qp


def chuan_hoa_k0(ct, xs, ws):
    """`Da::cat_k(0)`: mỗi hàng sắp ổn định giảm dần theo w (f32), chia tổng hai lần như lõi → CSR mới."""
    rx, rw = [], []
    for v in range(len(ct) - 1):
        a, b = int(ct[v]), int(ct[v + 1])
        x, w = xs[a:b], ws[a:b]
        tt = sorted(range(b - a), key=lambda j: -float(w[j]))
        tong = 0.0
        for j in range(b - a):
            tong += float(w[j])
        giu = 0.0
        for j in tt:
            giu += float(w[j]) / tong
        for j in tt:
            v_ = float(w[j]) / tong / giu if giu > 0.0 else float(w[j])
            rx.append(int(x[j]))
            rw.append(v_)
    return np.asarray(ct, np.int64), np.asarray(rx, np.int64), np.asarray(rw, np.float64).astype(np.float32)


def cat_k(ct, xs, ws, khung, k, ch=mau.CH):
    """khung = (cha, nghi, dai, lop). Trả (con_tro, xuong, trong_so f32, dict(bo_max, don_max, mat_max, so_hang))."""
    ct, xs, ws = chuan_hoa_k0(ct, xs, ws)
    tk = dict(bo_max=0.0, don_max=0.0, mat_max=0.0, so_hang=0)
    if k == 0:
        return ct, xs, ws, tk
    mh = mau.MoHinh(*khung, ch=ch)
    rho = ch["ban_kinh_do"] * mh.co()
    n = len(mh.cha)
    rct, rx, rw = [0], [], []
    for v in range(len(ct) - 1):
        a, b = int(ct[v]), int(ct[v + 1])
        hx, hw = xs[a:b], [float(w) for w in ws[a:b]]
        if b - a <= k:
            rx += hx.tolist()
            rw += ws[a:b].tolist()
            rct.append(len(rx))
            continue
        x = mot_hang(mh, hx, hw, rho, k)
        tk["so_hang"] += 1
        bo = don = mat = 0.0
        for t, (bb, w) in enumerate(zip(hx, hw)):
            don += max(w - x[t], 0.0)
            if x[t] <= mau.NHO:
                bo += w
                if bb >= n:
                    mat += w
        tk["bo_max"] = max(tk["bo_max"], float(np.float32(bo)))
        tk["don_max"] = max(tk["don_max"], float(np.float32(don)))
        tk["mat_max"] = max(tk["mat_max"], float(np.float32(mat)))
        tt = sorted([t for t in range(len(hx)) if x[t] > mau.NHO], key=lambda t: -x[t])
        tong = 0.0
        for t in tt:
            tong += x[t]
        for t in tt:
            rx.append(int(hx[t]))
            rw.append(float(np.float32(x[t] / tong)))
        rct.append(len(rx))
    return np.asarray(rct, np.int64), np.asarray(rx, np.int64), np.asarray(rw, np.float32), tk


def mot_hang(mh, hx, hw, rho, k):
    """Như Rust `cat_k::mot_hang` (minimax = true)."""
    p0 = mh.uoc_dinh(hx, hw)
    do_ = [(p0, 1.0)]
    for c in range(3):
        e = np.zeros(3)
        e[c] = rho
        do_.append((p0 + e, 1.0 / 6.0))
        do_.append((p0 - e, 1.0 / 6.0))
    qs = mh.q_mau(hx, hw, do_)
    m2 = len(hx)
    while m2 > k and qp.so_tap(m2, k) > mau.TO_HOP_TOI_DA:
        m2 -= 1
    duoc = list(range(m2)) if m2 < len(hx) else []
    return qp.minimax(qs, np.asarray(hw), k, duoc)[0]


def w_bo_max(ct0, xs0, ws0, ct, xs):
    """"w cắt" nghĩa gốc giữa da GỐC (CSR chưa chuẩn hoá) và da đã cắt — như Rust `cong::cat::w_bo_max`."""
    m = 0.0
    for v in range(len(ct0) - 1):
        a, b = int(ct0[v]), int(ct0[v + 1])
        con = set(xs[int(ct[v]):int(ct[v + 1])].tolist())
        tong = sum(max(float(w), 0.0) for w in ws0[a:b])
        if tong <= 0.0:
            continue
        bo = sum(max(float(w), 0.0) for x, w in zip(xs0[a:b], ws0[a:b]) if int(x) not in con)
        m = max(m, bo / tong)
    return m
