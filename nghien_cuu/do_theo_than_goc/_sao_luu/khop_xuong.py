"""Bước 1: đưa thân gốc + đồ về dáng nghỉ của Antonia. Có xương thì dùng bảng xương, không xương thì khớp xương Antonia vào mặt."""
from __future__ import annotations

import re

import numpy as np
from scipy.spatial import cKDTree

from hinh import lay_mau, phap_dinh, tron
from than import NGON, Than, lbs, log, mu

# xương Antonia ← (khớp đầu, khớp đuôi) của bộ xương nguồn; {B} = l/r. Dữ liệu theo HỌ xương, không theo bộ đồ.
BANG = {"goc": ("pelvis", "spine"), "spine.001": ("spine", "spine1"), "spine.002": ("spine1", "spine2"), "spine.003": ("spine2", "neck"),
        "neck": ("neck", "head"), "head": ("head", None)}
BANG2 = {"shoulder": ("{B}Scapula", "{B}Shoulder"), "upper_arm": ("{B}Shoulder", "{B}Forearm"), "forearm": ("{B}Forearm", "{B}Hand"),
         "hand": ("{B}Hand", "{B}Mid1"), "thigh": ("{B}Thigh", "{B}Knee"), "shin": ("{B}Knee", "{B}Foot"), "foot": ("{B}Foot", "{B}Metatarsa"),
         **{f"{n}.0{k}": (f"{{B}}{m}{k}", f"{{B}}{m}{k + 1}") for n, m in zip(NGON, ("Index", "Mid", "Ring", "Pinky", "Thumb")) for k in (1, 2, 3)}}
PHU = {"chest": "spine2", "neck1": "neck"}  # khớp phụ nằm giữa một xương Antonia


GIU = 1e-5


def ten_goc(t: str) -> str:
    return re.split(r"_0", t)[0]


def khop_nguon(glb):
    """Tên rút gọn → (chỉ số khớp, vị trí mét). Khớp thiếu ma trận bind thì suy từ khớp con qua độ dời cục bộ."""
    ten, cha, p = glb.xuong()
    s = glb.j["skins"][0]
    ibm = glb.mang(s["inverseBindMatrices"]).reshape(-1, 4, 4).transpose(0, 2, 1).astype(float)
    for c in range(len(ten) - 1, -1, -1):
        n = glb.j["nodes"][s["joints"][c]]
        if cha[c] >= 0 and np.allclose(p[cha[c]], 0) and not np.allclose(p[c], 0) and "Twist1" in ten[c]:
            p[cha[c]] = (np.linalg.inv(ibm[c]) @ np.linalg.inv(_cuc_bo(n)))[:3, 3]
    return ten, cha, p / 100


def _cuc_bo(n):
    if "matrix" in n:
        return np.array(n["matrix"], float).reshape(4, 4).T
    from scipy.spatial.transform import Rotation
    M = np.eye(4)
    M[:3, :3] = Rotation.from_quat(n.get("rotation", [0, 0, 0, 1])).as_matrix() * n.get("scale", [1, 1, 1])
    M[:3, 3] = n.get("translation", [0, 0, 0])
    return M


def _ngan(a, b):
    """Phép xoay ngắn nhất đưa hướng a về hướng b."""
    a, b = a / np.linalg.norm(a), b / np.linalg.norm(b)
    v, c = np.cross(a, b), a @ b
    s = np.linalg.norm(v)
    return np.eye(3) if s < 1e-9 else mu(v / s * np.arctan2(s, c))


def _kabsch(A, B):
    u, _, vt = np.linalg.svd(B.T @ A)
    return u @ np.diag([1, 1, np.linalg.det(u @ vt)]) @ vt


def theo_xuong(th: Than, glb, luoi: list[dict]):
    """Nguồn có xương: (vị trí mới từng lưới, trọng số trên 54 xương Antonia từng lưới)."""
    ten, cha, p = khop_nguon(glb)
    tra = {}
    for k, t in enumerate(ten):
        tra.setdefault(ten_goc(t), k)
    tim = lambda t: next(v for n, v in tra.items() if n.startswith(t)) if t.endswith("Metatarsa") else tra[t]
    bang = {a: b for a, b in BANG.items()}
    for ben, B in ((".L", "l"), (".R", "r")):
        bang.update({a + ben: tuple(x.format(B=B) for x in b) for a, b in BANG2.items()})
    dai = lambda x, y: np.linalg.norm(x - y)
    cap = {a: (tim(d), None if c is None or (c not in tra and not c.endswith("Metatarsa")) else tim(c)) for a, (d, c) in bang.items()}
    chung = sum(dai(th.dau[th.i(a)], th.duoi[th.i(a)]) for a in cap if a[:5] in ("spine", "thigh", "shin.")) / \
        sum(dai(p[d], p[c]) for a, (d, c) in cap.items() if a[:5] in ("spine", "thigh", "shin."))
    M, R = np.zeros((len(th.ten), 3, 4)), {}
    for b, t in enumerate(th.ten):
        if t not in cap:  # ngón chân và nửa dưới cẳng tay theo xương cha
            M[b], R[b] = M[th.cha[b]], R[th.cha[b]]
            continue
        d, c = cap[t]
        nen = R.get(th.cha[b], np.eye(3))
        dich, huong, co = th.dau[b], None, chung
        if t == "goc":  # hông: ba mốc hai đùi + gốc cột sống
            m = [(cap[x][0], th.dau[th.i(x)]) for x in ("thigh.L", "thigh.R", "spine.001")]
            A, B = np.array([p[i] for i, _ in m]), np.array([q for _, q in m])
            xo, dich, nguon = _kabsch(A - A.mean(0), B - B.mean(0)), B.mean(0), A.mean(0)
        else:
            nguon = p[d]
            if t.startswith("hand"):  # bàn tay: bốn gốc ngón
                m = [th.i(f"{n}.01{t[-2:]}") for n in NGON[:4]]
                xo = _kabsch(np.array([p[cap[th.ten[i]][0]] - p[d] for i in m]), np.array([th.dau[i] - th.dau[b] for i in m]))
            elif c is None:
                xo = nen
            else:
                huong, dh = p[c] - p[d], th.duoi[b] - th.dau[b]
                if t.startswith("foot"):  # bàn chân chỉ xoay quanh trục đứng: đế vẫn nằm ngang
                    huong, dh, nen = huong * [1, 0, 1], dh * [1, 0, 1], np.eye(3)
                else:
                    co = np.linalg.norm(dh) / np.linalg.norm(huong)
                xo = _ngan(nen @ huong, dh) @ nen
        S = chung * np.eye(3)
        if huong is not None:
            u = huong / np.linalg.norm(huong)
            S = S + (co - chung) * np.outer(u, u)
        R[b] = xo
        M[b, :, :3] = xo @ S
        M[b, :, 3] = dich - M[b, :, :3] @ nguon
    ve = np.full(len(ten), -1)
    nguoc = {d: a for a, (d, _) in cap.items()}
    for k in range(len(ten)):  # xương phụ gộp về tổ tiên gần nhất có trong bảng
        j = k
        while j >= 0 and tra[ten_goc(ten[j])] not in nguoc:
            j = tra[PHU[ten_goc(ten[j])]] if ten_goc(ten[j]) in PHU else cha[j]
        a = "goc" if j < 0 else nguoc[tra[ten_goc(ten[j])]]
        ve[k] = th.i(a if not ten_goc(ten[k]).endswith("ForearmTwist2") else a.replace("forearm", "forearm_xoan"))
    ra = []
    for m in luoi:
        W = np.zeros((len(m["dinh"]), len(th.ten)))
        np.add.at(W, (np.arange(len(W))[:, None], ve[m["khop"]]), m["w"])
        ra.append((lbs(m["dinh"], W / W.sum(1, keepdims=True), M), W / W.sum(1, keepdims=True)))
    return ra, dict(ti_le=chung)


class KhopMat:
    """Nguồn không xương: khớp xương Antonia (xoay + co dài) vào mặt thân gốc bằng Gauss–Newton điểm–mặt hai chiều."""

    def __init__(self, th: Than, V, T, ti_le, so=6000):
        self.th, self.g = th, ti_le
        t, b = lay_mau(V, T, 40000)
        self.Y = np.einsum("nk,nkj->nj", b, V[T[t]])
        self.NY = np.einsum("nk,nkj->nj", b, phap_dinh(V, T)[T[t]])
        self.NY /= np.linalg.norm(self.NY, axis=1, keepdims=True) + 1e-20
        self.cay = cKDTree(np.hstack([self.Y, 0.05 * self.NY]))
        self.chon = np.unique(lay_mau(th.V, th.tam, so)[0])
        self.chon = th.tam[self.chon, 0]
        nb = len(th.ten)
        self.R, self.s, self.goc = np.repeat(np.eye(3)[None], nb, 0), np.ones(nb), np.zeros(3)
        self.duoi_cay = np.zeros((nb, nb), bool)  # [b, c]: c thuộc cây con của b
        for c in range(nb):
            j = c
            while j >= 0:
                self.duoi_cay[j, c], j = True, th.cha[j]

    def ma_tran(self):
        th = self.th
        M, dau = np.zeros((len(self.s), 3, 4)), np.zeros((len(self.s), 3))
        for b, p in enumerate(th.cha):
            u = th.duoi[b] - th.dau[b]
            n = np.linalg.norm(u)
            S = self.g * (np.eye(3) + ((self.s[b] - 1) * np.outer(u, u) / n ** 2 if n > 1e-6 else 0))
            dau[b] = self.goc + th.dau[b] * self.g if p < 0 else M[p, :, :3] @ th.dau[b] + M[p, :, 3]
            M[b, :, :3] = self.R[b] @ S
            M[b, :, 3] = dau[b] - M[b, :, :3] @ th.dau[b]
        return M, dau

    def buoc(self, mo, co_gian, xa, phat):
        """Một bước: `mo` = xương được xoay, `co_gian` = xương được co dài, `xa` = ngưỡng bắt cặp."""
        th, c = self.th, self.chon
        M, dau = self.ma_tran()
        W = th.W[c]
        x = lbs(th.V[c], W, M)
        n = np.einsum("nij,nj->ni", np.tensordot(W, M[:, :, :3], 1), th.N[c])
        n /= np.linalg.norm(n, axis=1, keepdims=True)
        d, i = self.cay.query(np.hstack([x, 0.05 * n]), workers=-1)
        j2 = np.arange(0, len(self.Y), 4)
        d2, k2 = cKDTree(np.hstack([x, 0.05 * n])).query(np.hstack([self.Y[j2], 0.05 * self.NY[j2]]), workers=-1)
        v, y = np.concatenate([np.arange(len(x)), k2]), np.concatenate([i, j2])
        ok = np.concatenate([d, d2]) < xa
        v, y = v[ok], y[ok]
        ny = self.NY[y]
        r = ((x[v] - self.Y[y]) * ny).sum(1)
        w = 1 / (1 + (r / (0.3 * xa)) ** 2)
        XB = np.einsum("bij,nj->nbi", M[:, :, :3], th.V[c]) + M[:, :, 3]  # n×b×3: điểm theo từng xương
        cot, ten = [np.ones((1, 1)) * ny], []
        for b in mo:
            s = self.duoi_cay[b]
            q = np.einsum("nc,nci->ni", W[:, s], XB[:, s] - dau[b])[v]
            cot.append(np.cross(q, ny))
        for b in co_gian:
            u = self.R[b] @ (th.duoi[b] - th.dau[b])
            e = u / np.linalg.norm(u)
            s = self.duoi_cay[b].copy()
            s[b] = False
            t = W[:, s].sum(1) * np.linalg.norm(u) * self.g + W[:, b] * ((XB[:, b] - dau[b]) @ e)
            cot.append((t[v] * (ny @ e))[:, None])
        J = np.hstack(cot)
        D = np.concatenate([np.full(3, 1e-3), np.full(3 * len(mo), phat), np.full(len(co_gian), phat)]) * len(v)
        gq = np.zeros(J.shape[1])
        gq[3 + 3 * len(mo):] = (self.s[co_gian] - 1) * phat * len(v)
        lech = np.array([self.R[p] @ log(self.R[p].T @ self.R[b]) if (p := th.cha[b]) >= 0 else np.zeros(3) for b in mo])
        giu = GIU * np.array([W[:, self.duoi_cay[b]].sum(1)[v].sum() for b in mo])  # theo số điểm mỗi xương đang chở
        D[3:3 + 3 * len(mo)] += np.repeat(giu, 3)  # kéo nhẹ về dáng nghỉ: hướng mặt không xác định (vặn thân) thì đứng yên
        gq[3:3 + 3 * len(mo)] = (giu[:, None] * lech).ravel()
        z = -np.linalg.solve((J * w[:, None]).T @ J + np.diag(D), J.T @ (w * r) + gq)
        self.goc += z[:3]
        om = dict(zip(mo, z[3:3 + 3 * len(mo)].reshape(-1, 3)))
        R0 = self.R.copy()
        for b, p in enumerate(th.cha):
            o = mu(om[b]) if b in om else np.eye(3)
            self.R[b] = (o if p < 0 else self.R[p] @ R0[p].T @ o) @ R0[b] if p >= 0 else o @ R0[b]
        self.s[co_gian] = np.clip(self.s[co_gian] + z[3 + 3 * len(mo):], 0.7, 1.4)
        return np.sqrt((w * r * r).sum() / w.sum())


def theo_mat(th: Than, V, T, luoi: list[dict]):
    """Nguồn không xương: như `theo_xuong`, trọng số lấy từ Antonia đã khớp vào thân gốc."""
    k = KhopMat(th, V, T, (V[:, 1].max() - V[:, 1].min()) / np.ptp(th.V[:, 1]))
    chinh = [b for b, t in enumerate(th.ten) if not t.startswith(NGON + ("forearm_xoan", "toe", "hand"))]
    ngon = [b for b, t in enumerate(th.ten) if t.startswith(NGON)]
    ban = [b for b, t in enumerate(th.ten) if t.startswith("hand")]
    dai = [b for b, t in enumerate(th.ten) if t.startswith(("spine", "upper_arm", "forearm.", "thigh", "shin", "neck", "shoulder"))]
    lui = [k.buoc(chinh, [], 0.25, 3e-4) for _ in range(12)]
    lui += [k.buoc(chinh + ban, dai, 0.12, 3e-5) for _ in range(15)]
    lui += [k.buoc(chinh + ban + ngon, dai, 0.05, 1e-5) for _ in range(20)]
    M, _ = k.ma_tran()
    S = lbs(th.V, th.W, M)
    N = np.zeros((len(M), 3, 4))
    N[:, :, :3] = np.linalg.inv(M[:, :, :3])
    N[:, :, 3] = -np.einsum("bij,bj->bi", N[:, :, :3], M[:, :, 3])
    cay, G = cKDTree(S), th.nhom()
    ra = []
    for m in luoi:
        d, i = cay.query(m["dinh"], workers=-1)
        W = tron(m["dinh"], S, th.W, 0.01 + 0.5 * d, G[i], G)
        ra.append((lbs(m["dinh"], W, N), W))
    return ra, dict(ti_le=k.g, sai_so_mm=np.round(1000 * np.array([lui[0], lui[11], lui[26], lui[-1]]), 1).tolist())
