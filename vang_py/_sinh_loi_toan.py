"""Golden `loi/toan` (hàm toán) và `loi/da_cat` (cắt da K xương) — gọi từ sinh_loi.py.

    ca_toan(rng)   -> (vao, ra, ghi_chu)   đáp án: bo_xuong.dong_hoc.{q_tu_truc_goc, ma_tran_thanh_q, khung_xuong_tu_dau_duoi}
    ca_da_cat(rng) -> (vao, ra, ghi_chu)   đáp án: bo_xuong.tu_ncm.da_tu_csr (K = 4, 8, 0)
Hàm toán thuần (không gắn hệ trục): đầu vào ngẫu nhiên, KHÔNG đổi trục.
"""
from __future__ import annotations

import numpy as np

from bo_xuong import dong_hoc as dh


def _huong(rng, n):
    """n vectơ đơn vị ngẫu nhiên (n,3)."""
    v = rng.normal(size=(n, 3))
    return v / np.linalg.norm(v, axis=1, keepdims=True)


def _truc_goc(rng):
    """200 vectơ trục-góc: 150 góc [0, 3π), 20 góc rất nhỏ (gồm 0 và < 1e-12), 30 góc gần π."""
    goc = np.concatenate([rng.uniform(0, 3 * np.pi, 150), [0.0, 0.0, 1e-13, 5e-13, 2e-12],
                          10.0 ** rng.uniform(-11, -3, 15), np.pi + rng.uniform(-1e-3, 1e-3, 30)])
    v = _huong(rng, len(goc)) * goc[:, None]
    return {"truc_goc.v": v}, {"truc_goc.q": dh.q_tu_truc_goc(v)}


def _ma_tran_q(rng):
    """150 ma trận xoay sạch (gồm I và 30 ca gần 180°) + 100 ma trận nhiễu nhẹ σ ∈ [1e-7, 1e-3]."""
    q = rng.normal(size=(250, 4))
    q /= np.linalg.norm(q, axis=1, keepdims=True)
    q[0] = (0, 0, 0, 1)
    q[1:31, 3] = rng.uniform(-1e-4, 1e-4, 30)                    # gần 180°: w ≈ 0
    q[1:31] /= np.linalg.norm(q[1:31], axis=1, keepdims=True)
    q *= np.where(q[:, 3:4] < 0, -1.0, 1.0)
    m = dh.q_thanh_ma_tran(q)
    sigma = np.zeros(250)
    sigma[150:] = 10.0 ** rng.uniform(-7, -3, 100)
    m = m + rng.normal(size=m.shape) * sigma[:, None, None]
    return ({"ma_tran_q.m": m, "ma_tran_q.sigma": sigma, "ma_tran_q.q_sach": q},
            {"ma_tran_q.q": dh.ma_tran_thanh_q(m)})


def _khung(rng):
    """200 ca khung_xuong_tu_dau_duoi: 170 ngẫu nhiên + 30 dự phòng (trục phụ ∥ xương, gồm xương gần trục x);
    và 10 ca lỗi (độ dài < 1e-9)."""
    dau = rng.normal(size=(200, 3))
    y = _huong(rng, 200)
    y[185:] = _huong(rng, 15) * 0.05 + [1.0, 0, 0]               # |y.x| ≥ 0.9 → nhánh trục khác = z
    y /= np.linalg.norm(y, axis=1, keepdims=True)
    duoi = dau + y * rng.uniform(0.01, 1.0, (200, 1))
    phu = rng.normal(size=(200, 3)) * rng.uniform(0.2, 3.0, (200, 1))
    phu[170:] = (duoi[170:] - dau[170:]) * rng.choice([-2.0, 0.5, 1.0], (30, 1))
    m, du_phong = [], []
    for a, b, p in zip(dau, duoi, phu):
        yy = (b - a) / np.linalg.norm(b - a)
        du_phong.append(np.linalg.norm(p - np.dot(p, yy) * yy) < 1e-6)
        m.append(dh.khung_xuong_tu_dau_duoi(a, b, p))
    dau_l = rng.normal(size=(10, 3))
    duoi_l = dau_l + _huong(rng, 10) * np.array([0.0] * 5 + [1e-10, 5e-10, 9e-10, 1e-12, 3e-11])[:, None]
    phu_l = rng.normal(size=(10, 3))
    la_loi = []
    for a, b, p in zip(dau_l, duoi_l, phu_l):
        try:
            dh.khung_xuong_tu_dau_duoi(a, b, p)
            la_loi.append(False)
        except ValueError:
            la_loi.append(True)
    if not all(la_loi):
        raise RuntimeError("khung_xuong_tu_dau_duoi không báo lỗi ở ca độ dài < 1e-9")
    return ({"khung.dau": dau, "khung.duoi": duoi, "khung.truc_phu": phu,
             "khung_loi.dau": dau_l, "khung_loi.duoi": duoi_l, "khung_loi.truc_phu": phu_l},
            {"khung.m": np.array(m), "khung.du_phong": np.array(du_phong), "khung_loi.la_loi": np.array(la_loi)})


def ca_toan(rng):
    vao, ra = {}, {}
    for f in (_truc_goc, _ma_tran_q, _khung):
        v, r = f(rng)
        vao.update(v), ra.update(r)
    return vao, ra, "hàm toán thuần, không đổi trục; goc_lech không có đáp án Python"


def _bang_da(rng, N=500, B=40):
    """CSR ngẫu nhiên đã chuẩn hoá (float32, mọi trọng số > 0). loai: 0 ngẫu nhiên, 1 bằng nhau hết, 2 hoà một phần."""
    so = rng.integers(1, 13, N)
    so[:12] = np.arange(1, 13)
    loai = rng.choice(3, N, p=[0.5, 0.25, 0.25])
    xuong, ts = [], []
    for n, l in zip(so, loai):
        xuong.append(rng.choice(B, n, replace=False))
        w = rng.exponential(1.0, n)
        if l == 1:
            w[:] = 1.0
        elif l == 2:
            w = rng.choice([1.0, 2.0, 3.0], n)                    # nhiều giá trị trùng → thử sắp ỔN ĐỊNH
        ts.append((w / w.sum()).astype(np.float32))
    con_tro = np.concatenate([[0], np.cumsum(so)]).astype(np.int32)
    return con_tro, np.concatenate(xuong).astype(np.int32), np.concatenate(ts), loai.astype(np.int32), B


def ca_da_cat(rng):
    from bo_xuong.tu_ncm import da_tu_csr     # nạp muộn: ca `toan` không kéo theo tu_ncm
    con_tro, xuong, ts, loai, B = _bang_da(rng)
    vao = {"con_tro": con_tro, "xuong": xuong, "trong_so": ts, "loai_hang": loai, "so_xuong": np.int32(B)}
    ra = {}
    for K in (4, 8, 0):
        da, cat = da_tu_csr(con_tro, xuong, ts, K)
        ra[f"k{K}.chi_so"], ra[f"k{K}.trong_so"], ra[f"k{K}.cat"] = da.chi_so, da.trong_so, np.float64(cat[K])
    ra["k4.cat_k8"] = np.float64(da_tu_csr(con_tro, xuong, ts, 4)[1][8])
    return vao, ra, "da_tu_csr(con_tro, xuong, trong_so, K) không doi_chi_so; hệ trục không áp dụng"
