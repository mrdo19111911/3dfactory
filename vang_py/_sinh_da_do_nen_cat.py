"""DA-3.15 — bản Python của LUẬT CẮT k Rust `xuong/crates/xuong-da/src/cat_k.rs` + `cat_k/mau.rs` (DA-1.7; k chốt = 6):
mẫu 256 tư thế ngẫu nhiên tổng quát (số ngẫu nhiên = băm splitmix64 của (hạt, mẫu, xương, kênh) — chép nguyên thuật
toán Rust, trùng bit), ước vị trí đỉnh từ hàng trọng số, điểm dò ±ρ, ma trận Q_s, rồi `_sinh_da_do_nen_qp.minimax`.
Dãy phép tính chép đúng Rust (phép xoay quaternion kiểu glam 0.34 `mul_vec3`, slerp, from_axis_angle; cộng tuần tự)
để trọng số sau cắt trùng Rust tới làm tròn. Đầu vào/ra là da CSR (con_tro, xuong, trong_so f32) như `xuong_kieu::Da`.
KHÔNG đọc kết quả cắt của Rust.
"""
from __future__ import annotations

import math

import numpy as np

import _sinh_da_do_nen_qp as qp

M64 = (1 << 64) - 1
NHO = 1e-7
TO_HOP_TOI_DA = 5000
TRUNG_DAU = 0.05
NGUON = ("chinh", "xoan")
# CauHinh::default() của Rust.
CH = dict(so_mau=256, goc=60.0 * (math.pi / 180.0), doi=0.15, ban_kinh_do=0.05, lech_f=0.1, ti_le_hoat=0.5,
          hat=0x5EED_CA7C)


def ngau(hat, a, b, kenh):
    a, b = int(a), int(b)
    z = hat ^ ((a * 0x9E3779B97F4A7C15) & M64) ^ ((b * 0xC2B2AE3D27D4EB4F) & M64) ^ ((kenh * 0x165667B19E3779F9) & M64)
    for _ in range(2):
        z = (z + 0x9E3779B97F4A7C15) & M64
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & M64
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & M64
        z ^= z >> 31
    return (z >> 11) / float(1 << 53)


def _truc_quay(truc, goc):
    """glam `DQuat::from_axis_angle` → (x, y, z, w)."""
    s, c = math.sin(goc * 0.5), math.cos(goc * 0.5)
    return (truc[0] * s, truc[1] * s, truc[2] * s, c)


def _slerp_tu_don_vi(q, f):
    """glam `DQuat::IDENTITY.slerp(q, f)`."""
    x, y, z, w = q
    dot = 0.0 * x + 0.0 * y + 0.0 * z + 1.0 * w
    if dot < 0.0:
        x, y, z, w, dot = -x, -y, -z, -w, -dot
    if dot > 1.0 - 2.220446049250313e-16:
        a = (0.0 * (1.0 - f) + x * f, 0.0 * (1.0 - f) + y * f, 0.0 * (1.0 - f) + z * f, 1.0 * (1.0 - f) + w * f)
        r = 1.0 / math.sqrt(a[0] * a[0] + a[1] * a[1] + a[2] * a[2] + a[3] * a[3])
        return tuple(v * r for v in a)
    th = math.acos(min(max(dot, -1.0), 1.0))
    s1, s2, ts = math.sin(th * (1.0 - f)), math.sin(th * f), math.sin(th)
    nd = 1.0 / ts
    return ((0.0 * s1 + x * s2) * nd, (0.0 * s1 + y * s2) * nd, (0.0 * s1 + z * s2) * nd, (1.0 * s1 + w * s2) * nd)


def _quay(q, rx, ry, rz):
    """glam `DQuat::mul_vec3` (q là tuple số hoặc mảng (S,1)); r = các thành phần (mảng)."""
    bx, by, bz, w = q
    b2 = bx * bx + by * by + bz * bz
    t = w * w - b2
    rd = (rx * bx + ry * by + rz * bz) * 2.0
    w2 = w * 2.0
    cx, cy, cz = by * rz - ry * bz, bz * rx - rz * bx, bx * ry - rx * by
    return rx * t + bx * rd + cx * w2, ry * t + by * rd + cy * w2, rz * t + bz * rd + cz * w2


class MoHinh:
    """Như `cat_k/mau.rs::MoHinh` (khung: cha (n,), nghi (n,4,4) hàng-cột, dai (n,), lop [str])."""

    def __init__(self, cha, nghi, dai, lop, ch=CH):
        self.ch, n = ch, len(cha)
        nghi = np.asarray(nghi).astype(np.float32)
        dai32 = np.asarray(dai).astype(np.float32)
        dau32, y32 = nghi[:, :3, 3], nghi[:, :3, 1]
        self.cha = [int(c) if c >= 0 else None for c in cha]
        self.dau = dau32.astype(np.float64)
        self.duoi = (dau32 + y32 * dai32[:, None]).astype(np.float64)
        y = y32.astype(np.float64)
        self.truc = np.zeros_like(y)
        for i in range(n):
            r = 1.0 / math.sqrt(y[i, 0] * y[i, 0] + y[i, 1] * y[i, 1] + y[i, 2] * y[i, 2])
            if math.isfinite(r) and r > 0.0:
                self.truc[i] = y[i] * r
        self.dai, self.lop = dai32.astype(np.float64), list(lop)
        self.dan = [self._dan(h, dai32) for h in range(n)]
        S, h = ch["so_mau"], ch["hat"]
        self.hoat = np.zeros((n, S), bool)
        self.q = np.zeros((n, S, 4))
        for g in range(n):
            if self.lop[g] in NGUON:
                for s in range(S):
                    self.hoat[g, s] = ngau(h, s, g, 8) < ch["ti_le_hoat"]
                    self.q[g, s] = self.xoay(g, s)

    def _dan(self, h, dai32):
        if self.lop[h] in NGUON or self.cha[h] is None:
            return None
        c = self.cha[h]
        tran = TRUNG_DAU * max(float(dai32[c]), 1e-6)
        tot = None
        for d in range(len(self.cha)):
            if d != h and self.cha[d] == c and self.lop[d] == "chinh":
                v = self.dau[d] - self.dau[h]
                kc = math.sqrt(v[0] * v[0] + v[1] * v[1] + v[2] * v[2])
                if kc <= tran and (tot is None or kc < tot[0]):
                    tot = (kc, d)
        return None if tot is None else tot[1]

    def xoay(self, g, s):
        h, goc = self.ch["hat"], self.ch["goc"]
        goc = goc * (0.5 + 0.5 * ngau(h, s, g, 1))
        if self.lop[g] == "xoan":
            dau = -1.0 if ngau(h, s, g, 2) < 0.5 else 1.0
            return _truc_quay(self.truc[g], dau * goc)
        z = 2.0 * ngau(h, s, g, 3) - 1.0
        t = 2.0 * math.pi * ngau(h, s, g, 4)
        r = math.sqrt(max(1.0 - z * z, 0.0))
        return _truc_quay((r * math.cos(t), r * math.sin(t), z), goc)

    def _xoay_quanh(self, g, p, chon):
        """p = (px, py, pz) mảng (S, P); áp xoay nguồn g quanh đầu nó ở các mẫu `chon`."""
        q = tuple(self.q[g, :, c][:, None] for c in range(4))
        d = self.dau[g]
        r = _quay(q, p[0] - d[0], p[1] - d[1], p[2] - d[2])
        return tuple(np.where(chon[:, None], d[c] + r[c], p[c]) for c in range(3))

    def diem(self, b, p):
        """Vị trí các điểm dò `p` ((P,3)) theo xương b ở mọi mẫu → (px, py, pz) mảng (S, P)."""
        S = self.ch["so_mau"]
        p = tuple(np.repeat(p[None, :, c], S, 0) for c in range(3))
        if b >= len(self.cha):
            return p
        x = b
        d = self.dan[b]
        if d is not None and self.hoat[d].any():
            h, chon = self.ch["hat"], self.hoat[d]
            moi = [np.array(c, copy=True) for c in p]
            for s in np.nonzero(chon)[0].tolist():
                f = min(max(ngau(h, s, d, 5) + self.ch["lech_f"] * (2.0 * ngau(h, s, b, 6) - 1.0), 0.0), 1.0)
                qf = _slerp_tu_don_vi(tuple(self.q[d, s]), f)
                dich = self.ch["doi"] * self.dai[b] * (2.0 * ngau(h, s, b, 7) - 1.0)
                db, tb = self.dau[b], self.truc[b]
                r = _quay(qf, *(p[c][s] - db[c] + tb[c] * dich for c in range(3)))
                for c in range(3):
                    moi[c][s] = db[c] + r[c]
            # Mẫu có xương dẫn xoay: đi tiếp từ cha (không lọc); mẫu khác: từ b (b không phải nguồn → như từ cha).
            p, x = tuple(moi), self.cha[b]
        while x is not None:
            if self.hoat[x].any():
                p = self._xoay_quanh(x, p, self.hoat[x])
            c = self.cha[x]
            x = c if (c is not None and c < x) else None
        return p

    def q_mau(self, xs, ws, do_):
        """(S, m, m) — như `MoHinh::q_mau`."""
        pts = np.array([d[0] for d in do_])
        tr = [d[1] for d in do_]
        v = [self.diem(int(b), pts) for b in xs]
        c = [0.0, 0.0, 0.0]
        for j in range(len(xs)):
            c = [c[k] + v[j][k] * ws[j] for k in range(3)]
        D = np.stack([np.stack([v[j][k] - c[k] for k in range(3)], -1) for j in range(len(xs))], 2)  # (S,P,m,3)
        cham = (D[:, :, :, None, 0] * D[:, :, None, :, 0] + D[:, :, :, None, 1] * D[:, :, None, :, 1]
                + D[:, :, :, None, 2] * D[:, :, None, :, 2])
        q = 0.0
        for p in range(len(tr)):
            q = q + tr[p] * cham[:, p]
        return q

    def uoc_dinh(self, xs, ws):
        n = len(self.cha)
        doan = [(self.dau[x], self.duoi[x], w) for x, w in zip(xs, ws) if x < n]
        tong = 0.0
        for d in doan:
            tong += d[2]
        if tong <= 0.0:
            return np.zeros(3)
        p = np.zeros(3)
        for a, b, w in doan:
            p = p + (a + b) * 0.5 * w
        p = p / tong
        for _ in range(16):
            s = np.zeros(3)
            for a, b, w in doan:
                s = s + _gan_nhat(a, b, p) * w
            p = s / tong
        return p

    def co(self):
        tat = np.concatenate([self.dau, self.duoi])
        return max(float((tat.max(0) - tat.min(0)).max()), 1e-6) if len(self.dau) else 1.0


def _gan_nhat(a, b, p):
    ab = b - a
    l2 = ab[0] * ab[0] + ab[1] * ab[1] + ab[2] * ab[2]
    if l2 <= 0.0:
        return a
    pa = p - a
    t = min(max((pa[0] * ab[0] + pa[1] * ab[1] + pa[2] * ab[2]) / l2, 0.0), 1.0)
    return a + ab * t
