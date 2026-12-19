"""Chia nho tam giac: chia doi CANH DAI NHAT cua tam giac duoc danh dau, lap den khi moi canh <= nguong. Diem chia dung chung theo CANH
(khoa canh = cap id VI TRI, nen dung ca khi GLB tach dinh o duong may UV) => manh ke cung bi chia o canh chung, khong nut / dinh treo.
Tra V, T, UV, cha (tam giac goc cua moi tam giac moi), wid (id vi tri cua moi dinh)."""
import numpy as np


def hop_vi_tri(V):
    """id vi tri: dinh trung vi tri TUNG BIT (float32) cung id."""
    _, wid = np.unique(np.ascontiguousarray(V.astype(np.float32)).view(np.void(12)), return_inverse=True)
    return wid.reshape(-1).astype(np.int64)


def _vong(V, T, UV, wid, cha, dd, nguong):
    P = V[T]
    cd = np.stack([np.linalg.norm(P[:, (i + 1) % 3] - P[:, i], axis=1) for i in range(3)], 1)
    dai = cd.argmax(1)
    xin = dd & (cd.max(1) > nguong)
    if not xin.any():
        return None
    nw = int(wid.max()) + 1
    a = wid[T]
    key = np.stack([np.minimum(a[:, i], a[:, (i + 1) % 3]) * nw + np.maximum(a[:, i], a[:, (i + 1) % 3]) for i in range(3)], 1)
    tach = np.unique(key[xin, dai[xin]])
    s = np.isin(key, tach)                      # (m,3) canh nao bi chia
    dem = s.sum(1)
    # dinh moi: mot id vi tri cho moi khoa canh; mot chi so dinh cho moi (khoa, uv trung diem)
    ti, ei = np.nonzero(s)
    ia, ib = T[ti, ei], T[ti, (ei + 1) % 3]
    uvm = (UV[ia] + UV[ib]) / 2
    kk = key[ti, ei]
    uk, kinv = np.unique(kk, return_inverse=True)
    pos_k = np.zeros((len(uk), 3)); pos_k[kinv] = (V[ia] + V[ib]) / 2
    wid_k = nw + np.arange(len(uk))
    tup = np.concatenate([kinv[:, None].astype(np.float64), np.round(uvm * 1e7)], 1)
    ut, tinv = np.unique(tup, axis=0, return_inverse=True)
    tinv = tinv.reshape(-1)
    first = np.zeros(len(ut), np.int64); first[tinv] = np.arange(len(tinv))
    nv = len(V)
    V2 = np.concatenate([V, pos_k[kinv[first]]])
    UV2 = np.concatenate([UV, uvm[first]])
    wid2 = np.concatenate([wid, wid_k[kinv[first]]])
    mid = np.full((len(T), 3), -1, np.int64)
    mid[ti, ei] = nv + tinv
    out_t, out_c, out_d = [], [], []
    keep = dem == 0
    out_t.append(T[keep]); out_c.append(cha[keep]); out_d.append(dd[keep])

    def them(tri, idx):
        out_t.append(tri); out_c.append(cha[idx]); out_d.append(dd[idx])
    # 1 canh
    i1 = np.flatnonzero(dem == 1)
    if len(i1):
        r = s[i1].argmax(1)
        v = np.stack([T[i1, (k + r) % 3] for k in range(3)], 1)
        m = mid[i1, r]
        them(np.concatenate([np.stack([v[:, 0], m, v[:, 2]], 1), np.stack([m, v[:, 1], v[:, 2]], 1)]), np.concatenate([i1, i1]))
    i2 = np.flatnonzero(dem == 2)
    if len(i2):
        u = (~s[i2]).argmax(1)
        r = (u + 1) % 3
        v = np.stack([T[i2, (k + r) % 3] for k in range(3)], 1)
        m0, m1 = mid[i2, r % 3], mid[i2, (1 + r) % 3]
        Pv = lambda x: V2[x]
        dg1 = np.linalg.norm(Pv(m0) - Pv(v[:, 2]), axis=1)
        dg2 = np.linalg.norm(Pv(v[:, 0]) - Pv(m1), axis=1)
        c1 = (dg1 <= dg2)[:, None]
        q1 = np.where(c1, np.stack([v[:, 0], m0, v[:, 2]], 1), np.stack([v[:, 0], m0, m1], 1))
        q2 = np.where(c1, np.stack([m0, m1, v[:, 2]], 1), np.stack([v[:, 0], m1, v[:, 2]], 1))
        q3 = np.stack([m0, v[:, 1], m1], 1)
        them(np.concatenate([q1, q2, q3]), np.concatenate([i2, i2, i2]))
    i3 = np.flatnonzero(dem == 3)
    if len(i3):
        v = T[i3]; m0, m1, m2 = mid[i3, 0], mid[i3, 1], mid[i3, 2]
        them(np.concatenate([np.stack([v[:, 0], m0, m2], 1), np.stack([m0, v[:, 1], m1], 1), np.stack([m2, m1, v[:, 2]], 1), np.stack([m0, m1, m2], 1)]), np.concatenate([i3] * 4))
    return V2, np.concatenate(out_t), UV2, wid2, np.concatenate(out_c), np.concatenate(out_d)


def chia(V, T, UV, danh_dau, nguong, vong_max=14):
    wid = hop_vi_tri(V)
    cha = np.arange(len(T))
    dd = danh_dau.copy()
    for _ in range(vong_max):
        r = _vong(V, T, UV, wid, cha, dd, nguong)
        if r is None:
            break
        V, T, UV, wid, cha, dd = r
    return V, T, UV, cha, wid, dd


if __name__ == '__main__':
    V = np.array([[0, 0, 0], [0.06, 0, 0], [0, 0.06, 0], [0.06, 0.06, 0.01]], float)
    T = np.array([[0, 1, 2], [1, 3, 2]]); UV = V[:, :2] * 10
    V2, T2, UV2, cha, wid, dd = chia(V, T, UV, np.array([True, False]), 0.008)
    P = V2[T2]
    L = max(np.linalg.norm(P[:, (i + 1) % 3] - P[:, i], axis=1).max() for i in range(3))
    ar = lambda P: 0.5 * np.linalg.norm(np.cross(P[:, 1] - P[:, 0], P[:, 2] - P[:, 0]), axis=1)
    print(len(V2), len(T2), 'dien tich', ar(P).sum(), ar(V[T]).sum(), 'canh max', L)
    # kin: moi canh (theo wid) duoc dung boi <= 2 tam giac, dinh treo: moi canh ngan co doi
    from collections import Counter
    c = Counter()
    for t in T2:
        for i in range(3):
            a, b = wid[t[i]], wid[t[(i + 1) % 3]]; c[(min(a, b), max(a, b))] += 1
    print('canh > 2 tam giac', sum(1 for v in c.values() if v > 2), 'canh bien', sum(1 for v in c.values() if v == 1))
