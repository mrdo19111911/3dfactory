"""Do phu: ban kinh da theo huong (tra bang), do day tam giac, mat do texel tren man hinh (rho nhu toc.wgsl),
alpha mipmap (trung binh hop) de mo phong cach shader ve o xa."""
import numpy as np

import sys as _s, os as _o
_s.path.insert(0, _o.path.dirname(_o.path.abspath(__file__)))
import tia


class BanKinhDa:
    """r_da(huong) = ban kinh mat ngoai cung cua da doc tia tu O (luoi 0.5 do, nua sau + hai ben, theta <= 150)."""

    def __init__(self, O, Vd, Td, buoc=0.5):
        L = tia.XuyenTam(O, buoc, th_max=150.0, psi_max=179.0, r0=0.25)
        h = tia.giao(L, Vd, Td)
        t = np.full(len(L.o), np.inf)
        if len(h):
            np.minimum.at(t, h[:, 0].astype(np.int64), h[:, 1])
        self.r = (0.25 - t).reshape(L.ni, L.nj)
        self.L = L

    def tra(self, p):
        a, c, _ = self.L.chieu(p)
        i = np.clip(np.floor(a).astype(np.int64), 0, self.L.ni - 1)
        j = np.clip(np.floor(c).astype(np.int64), 0, self.L.nj - 1)
        return self.r[i, j]

    def ho(self, p):
        """Khoang ho (m) tu p toi da theo tia tu O: > 0 = ngoai da."""
        return np.linalg.norm(p - self.L.O, axis=-1) - self.tra(p)


def canh_dai(V, T):
    P = V[T]
    return np.max(np.stack([np.linalg.norm(P[:, 1] - P[:, 0], axis=1), np.linalg.norm(P[:, 2] - P[:, 1], axis=1),
                            np.linalg.norm(P[:, 0] - P[:, 2], axis=1)], 1), 1)


def rho_tam_giac(V, T, uv, wh, mm_px=0.8):
    """Texel / diem anh (max hai cot Jacobian, nhu toc.wgsl) khi nhin truc giao tu sau, diem anh = mm_px mm."""
    P = V[T][:, :, :2] / (mm_px * 1e-3)
    Q = uv[T] * np.array(wh, float)
    S = np.stack([P[:, 1] - P[:, 0], P[:, 2] - P[:, 0]], 2)
    U = np.stack([Q[:, 1] - Q[:, 0], Q[:, 2] - Q[:, 0]], 2)
    det = S[:, 0, 0] * S[:, 1, 1] - S[:, 0, 1] * S[:, 1, 0]
    ok = np.abs(det) > 1e-12
    inv = np.zeros_like(S)
    d = np.where(ok, det, 1.0)
    inv[:, 0, 0], inv[:, 1, 1] = S[:, 1, 1] / d, S[:, 0, 0] / d
    inv[:, 0, 1], inv[:, 1, 0] = -S[:, 0, 1] / d, -S[:, 1, 0] / d
    J = U @ inv
    r = np.maximum(np.linalg.norm(J[:, :, 0], axis=1), np.linalg.norm(J[:, :, 1], axis=1))
    return np.where(ok, r, 1e6)


def mip(a, cap):
    """Trung binh hop 2^cap x 2^cap (gan dung mipmap muc `cap`), cung kich thuoc anh goc."""
    k = 2 ** cap
    h, w = a.shape
    b = a[:h - h % k, :w - w % k].reshape(h // k, k, w // k, k).mean((1, 3))
    return np.repeat(np.repeat(b, k, 0), k, 1)


def alpha_thay(hits, T, uv, a, rho):
    """Alpha shader dung khi ve o xa: mix(sac, a_mip, clamp(rho-1)) (sac ~ cat 0.5 tren anh lam sac)."""
    if a is None or len(hits) == 0:
        return np.ones(len(hits))
    s = np.clip((a - 0.35) * 8.0 + 0.5, 0, 1)
    tg = hits[:, 2].astype(np.int64)
    u, v = hits[:, 3:4], hits[:, 4:5]
    q = (1 - u - v) * uv[T[tg, 0]] + u * uv[T[tg, 1]] + v * uv[T[tg, 2]]
    h, w = a.shape
    px = np.floor(q[:, 0] * w).astype(np.int64) % w
    py = np.floor(q[:, 1] * h).astype(np.int64) % h
    r = rho[tg]
    cap = np.clip(np.floor(np.log2(np.maximum(r, 1.0))), 0, 8).astype(int)
    a0 = np.empty(len(hits))
    for c in np.unique(cap):
        m = cap == c
        am = mip(s, int(c)) if c > 0 else s
        a0[m] = am[py[m], px[m]]
    sac = (s[py, px] >= 0.5).astype(float)
    k = np.clip(r - 1.0, 0, 1)
    return sac * (1 - k) + a0 * k
