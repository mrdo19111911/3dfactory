"""Ban sao Python cua duong phap tuyen toc trong app: phap_sau (GLB normal xoay theo m) + phap_khoi (toc_the_kieu.rs:64) + phap_toc (toc.wgsl)."""
import numpy as np
import co_so as cs, glb_nrm
O_KHOI = 0.08

def ma_tran(P, G):
    X = np.c_[P, np.ones(len(P))]
    M = np.linalg.lstsq(X, G, rcond=None)[0]
    return M[:3, :3]

def phap_sau(id_):
    P, N, U = glb_nrm.doc(id_)
    a, s, T, uv = cs.hinh(id_, 'g')
    R = ma_tran(P, a)
    n = N @ R
    l = np.linalg.norm(n, axis=1, keepdims=True)
    return np.where(l > 1e-12, n / np.maximum(l, 1e-12), [0, 1, 0]), N

def phap_khoi(dinh, phap):
    q = dinh / O_KHOI
    o = np.floor(q)
    nut = []; ws = []
    for k in range(8):
        d = np.array([k & 1, k >> 1 & 1, k >> 2], float)
        w = np.prod(1.0 - np.abs(q - o - d), axis=1)
        nut.append((o + d).astype(np.int64)); ws.append(w)
    keys = np.concatenate(nut)
    uniq, inv = np.unique(keys, axis=0, return_inverse=True)
    inv = inv.reshape(-1)
    W = np.concatenate(ws)
    Pw = np.tile(dinh, (8, 1)) * W[:, None]
    cP = np.zeros((len(uniq), 3)); cW = np.zeros(len(uniq))
    np.add.at(cP, inv, Pw); np.add.at(cW, inv, W)
    n8 = len(dinh)
    sP = np.zeros((n8, 3)); sW = np.full(n8, 1e-6)
    for k in range(8):
        i = inv[k * n8:(k + 1) * n8]
        sP += cP[i] * ws[k][:, None]
        sW += cW[i] * ws[k]
    ra = (dinh - sP / sW[:, None]) / (0.3 * O_KHOI)
    ra = ra / np.maximum(np.linalg.norm(ra, axis=1, keepdims=True), 1.0)
    v = phap * (0.6 * np.clip(3.0 * (phap * ra).sum(1), -1, 1))[:, None] + ra
    l = np.linalg.norm(v, axis=1, keepdims=True)
    return np.where(l > 1e-12, v / np.maximum(l, 1e-12), phap), ra

def phan_toc(n, e):
    """toc.wgsl phap_toc voi soi>0 (n da chuan hoa)."""
    return n - 2.0 * np.minimum((n * e).sum(-1, keepdims=True), 0.0) * e
