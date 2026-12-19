"""Bước 2 + 3: MỘT trường dời trơn đưa mặt thân gốc trùng da Antonia, áp y hệt cho đồ; rồi đẩy nhẹ và đo phủ da."""
from __future__ import annotations

import numpy as np
from scipy.sparse import csr_matrix
from scipy.spatial import cKDTree

from hinh import bi_che, canh_bien, gan_nhat, lun, phap_dinh, tron

BAC = (0.08, 0.06, 0.045, 0.035, 0.025, 0.02, 0.015, 0.015)  # bán kính làm mượt, mét


def truong_doi(th, S, TS, WS, P, WP, bac=BAC):
    """S, TS: thân gốc đã về dáng Antonia; P: mọi đỉnh đồ. Trả đỉnh đồ sau khi dời."""
    S, P = S.copy(), P.copy()
    GT, GS, GP = th.nhom(), th.nhom(WS), th.nhom(WP)
    mep = canh_bien(S, TS)
    _, dai_dien = np.unique(np.round(S / 0.004), axis=0, return_index=True)  # đỉnh thân gốc thưa bớt còn ~4 mm
    _, dt = np.unique(np.round(th.V / 0.006), axis=0, return_index=True)
    cayT = cKDTree(np.hstack([th.V, 0.06 * th.N, 0.06 * GT]))
    for s in bac:
        N = phap_dinh(S, TS)
        k = dai_dien[~mep[dai_dien]]
        d1, i = cayT.query(np.hstack([S[k], 0.06 * N[k], 0.06 * GS[k]]), workers=-1)
        d2, j = cKDTree(np.hstack([S, 0.06 * N, 0.06 * GS])).query(np.hstack([th.V[dt], 0.06 * th.N[dt], 0.06 * GT[dt]]), workers=-1)
        tot = ~mep[j]  # da Antonia ứng với chỗ thân gốc bị khuyết thì bỏ, để trường tự nội suy
        goc = np.concatenate([S[k], S[j[tot]]])
        dich = np.concatenate([((th.V[i] - S[k]) * th.N[i]).sum(1)[:, None] * th.N[i], ((th.V[dt] - S[j]) * th.N[dt]).sum(1)[tot][:, None] * th.N[dt][tot]])
        tin = np.concatenate([np.exp(-(d1 / (2 * s + 0.02)) ** 2), np.exp(-(d2 / (2 * s + 0.02)) ** 2)[tot]])
        G = np.concatenate([GS[k], GS[j[tot]]])
        xa = cKDTree(S).query(P, workers=-1)[0]
        P += tron(P, goc, dich, np.hypot(s, 0.5 * xa), GP, G, tin)
        S += tron(S, goc, dich, s, GS, G, tin)
    return P, S


THUA = (0.005, 0.008, 0.012, 0.018, 0.027, 0.04)  # các cỡ ô làm thưa đỉnh thân, mét


def gan_ket(th, P, k=64):
    """Ma trận thưa B (đỉnh đồ × đỉnh thân, đúng k số mỗi hàng): trọng số đồ = B·W, kéo thanh trượt thì đồ dời B·ΔV.
    Vải sát da theo đúng chỗ da dưới nó; càng xa da càng trải rộng, và lấy đỉnh thân thưa hơn để k đỉnh vẫn phủ hết vùng trải."""
    G = th.nhom()
    xa, i = cKDTree(th.V).query(P, workers=-1)
    GP = tron(P, th.V, G, 0.004 + 0.7 * xa, G[i], G)
    s = 0.003 + 0.5 * xa
    bac = np.searchsorted(THUA, 0.55 * s).clip(0, len(THUA) - 1)
    w, cot = np.zeros((len(P), k)), np.zeros((len(P), k), int)
    for b in np.unique(bac):
        r = np.flatnonzero(bac == b)
        c = np.unique(np.round(th.V / THUA[b]) @ [1, 1000, 1000000], return_index=True)[1]
        d, j = cKDTree(th.V[c]).query(P[r], k=k, workers=-1)
        cot[r] = c[j]
        w[r] = np.exp(-0.5 * (d ** 2 - d[:, :1] ** 2) / s[r, None] ** 2) * (np.einsum("ng,nkg->nk", GP[r], G[c[j]]) + 1e-4)
    w /= w.sum(1, keepdims=True)
    return csr_matrix((w.ravel(), cot.ravel(), np.arange(0, w.size + 1, k)), (len(P), len(th.V)))


def day_nhe(th, P, WP, khe, tam, khuat, vong=12, choc_xa=0.012, du=0.002):
    """Đẩy đồ ra khỏi da bằng trường trơn (các lớp dời cùng nhau), nhìn từ HAI phía:
    đỉnh đồ cách da < khe, và đỉnh da chọc qua GIỮA một tam giác vải đục (lưới thưa thì ba đỉnh vải ngoài da vẫn chưa đủ).
    tam: tam giác vải đục; khuat: đỉnh vốn chìm sâu trong thân gốc, không cho kéo đồ quanh nó. Trả (P, độ dời)."""
    G, GP, P0 = th.nhom(), th.nhom(WP), P.copy()
    for _ in range(vong):
        d, _, n = lun(P, th.V, th.tam, th.N)
        thieu = np.where(khuat, 0, np.clip(khe - d, 0, None))
        t, _, q = gan_nhat(th.V, P, tam)
        e = q - th.V
        h = (e * th.N).sum(1)
        ngang = np.linalg.norm(e - h[:, None] * th.N, axis=1)
        choc = (h < 2e-4) & (h > -choc_xa) & (ngang < 0.003) & ~khuat[tam[t]].any(1)
        if not (thieu > 2e-4).any() and not choc.any():
            break
        gan = (d < 0.03) & ~khuat
        dich = np.concatenate([thieu[gan][:, None] * n[gan], (du - h[choc])[:, None] * th.N[choc]])
        tin = np.concatenate([0.05 + (thieu[gan] > 0), np.ones(choc.sum())])
        P = P + tron(P, np.concatenate([P[gan], q[choc]]), dich, 0.012, GP, np.concatenate([GP[gan], G[choc]]), tin)
    for _ in range(4):  # đỉnh còn sót, gồm đỉnh khuất: đưa riêng từng đỉnh ra mặt da
        d, _, n = lun(P, th.V, th.tam, th.N)
        k = d < khe / 3
        P[k] += (khe - d[k])[:, None] * n[k]
    return P, np.linalg.norm(P - P0, axis=1)


def bi_phu(V, N, do: list[tuple[np.ndarray, np.ndarray]], mep=0.01):
    """Đỉnh da bị vải đục che và cách mép vải > `mep` → ẩn được. do = [(đỉnh, tam giác đục)]."""
    o = np.cumsum([0] + [len(x) for x, _ in do])
    X, T = np.concatenate([x for x, _ in do]), np.concatenate([t + k for (_, t), k in zip(do, o)])
    T = T[np.isfinite(X[T]).all((1, 2))]
    che = bi_che(V, N, X, T)
    ho = cKDTree(V[~che]).query(V, distance_upper_bound=mep, workers=-1)[0]
    return che & (ho > mep)


def da_duoi_vai(V, N, do: list[tuple[np.ndarray, np.ndarray]], khe=(0.005, 0.01, 0.015, 0.02, 0.03), mep=0.01):
    """Mặt nạ da ẩn của tệp `.gan`: vải cách da `t` thì đỉnh da phải cách mép vải > mep + t, để nhìn xéo 45 độ qua khe không thấy lỗ."""
    o = np.cumsum([0] + [len(x) for x, _ in do])
    X, T = np.concatenate([x for x, _ in do]), np.concatenate([t + k for (_, t), k in zip(do, o)])
    an = np.zeros(len(V), bool)
    for t in khe:
        che = bi_che(V, N, X, T, t1=t)
        an |= che & (cKDTree(V[~che]).query(V, distance_upper_bound=mep + t, workers=12)[0] > mep + t)
    return an
