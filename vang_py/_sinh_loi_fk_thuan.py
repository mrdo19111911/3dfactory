"""FK + LBS viết lại bằng numpy thuần theo công thức của `xuong/ke_hoach/01_loi_nguon.md` mục 3 — KHÔNG dùng
bo_xuong, chỉ để tự kiểm golden `loi/gia_fk`, `loi/antonia_fk`:
    nghỉ cục bộ  L0[b] = nghi[cha]⁻¹ · nghi[b]  (gốc: nghi[b])
    cục bộ[f,b]  = T(t0[b] + tinh_tien[f,b]) · R(R0[b] · R(xoay[f,b]))      (xoay nhân BÊN PHẢI, hệ xương)
    the_gioi     = the_gioi[cha] · cục bộ;  ma_tran_da = the_gioi · nghi⁻¹
    lbs          = Σ_k w_k · (ma_tran_da[x_k] · (đỉnh + Σ giá_trị·delta))
"""
from __future__ import annotations

import numpy as np


def q_ma_tran(q):
    """Quaternion (...,4) (x, y, z, w) → (...,3,3)."""
    q = np.asarray(q, np.float64)
    q = q / np.linalg.norm(q, axis=-1, keepdims=True)
    x, y, z, w = (q[..., i] for i in range(4))
    R = np.empty(q.shape[:-1] + (3, 3))
    R[..., 0, 0], R[..., 0, 1], R[..., 0, 2] = 1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)
    R[..., 1, 0], R[..., 1, 1], R[..., 1, 2] = 2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)
    R[..., 2, 0], R[..., 2, 1], R[..., 2, 2] = 2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)
    return R


def fk_thuan(cha, nghi, xoay, tinh_tien):
    """→ (the_gioi (F,B,4,4), ma_tran_da (F,B,4,4), t0 (B,3), R0 (B,3,3))."""
    F, B = xoay.shape[:2]
    L0 = np.array([nghi[b] if cha[b] < 0 else np.linalg.inv(nghi[cha[b]]) @ nghi[b] for b in range(B)])
    t0, R0 = L0[:, :3, 3], L0[:, :3, :3]
    L = np.zeros((F, B, 4, 4))
    L[..., :3, :3] = R0[None] @ q_ma_tran(xoay)
    L[..., :3, 3] = t0[None] + tinh_tien
    L[..., 3, 3] = 1.0
    W = np.empty_like(L)
    for b in range(B):
        W[:, b] = L[:, b] if cha[b] < 0 else W[:, cha[b]] @ L[:, b]
    return W, W @ np.linalg.inv(nghi)[None], t0, R0


def lbs_thuan(vao, Mda, hinh):
    """Đỉnh (F,N,3) từ CSR da; nút gạt cộng trước (giá trị × delta float32 như numpy làm ở bo_xuong)."""
    ct, xs, ws = vao["da.con_tro"], vao["da.xuong"], vao["da.trong_so"].astype(np.float64)
    hang = np.repeat(np.arange(len(ct) - 1), np.diff(ct))
    ra = []
    for f in range(Mda.shape[0]):
        x = vao["dinh"].copy()
        for t, g in hinh.items():
            if g[f]:
                x[vao[f"hinh.{t}.chi_so"]] += float(g[f]) * vao[f"hinh.{t}.delta"]
        M = Mda[f, xs]
        p = np.einsum("eij,ej->ei", M[:, :3, :3], x[hang]) + M[:, :3, 3]
        y = np.zeros_like(x)
        np.add.at(y, hang, ws[:, None] * p)
        ra.append(y)
    return np.stack(ra)
