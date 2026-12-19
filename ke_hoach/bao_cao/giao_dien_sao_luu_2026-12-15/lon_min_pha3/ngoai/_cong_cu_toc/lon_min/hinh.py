"""Bien doi hinh hoc toc dai bang (ham thuan, tat dinh theo hat giong):
- nhan_lop: them ban sao dai doi ra ngoai theo phap tuyen (lop ngoai dung tang duoi cua anh ghep, lop lot tang tren);
- xe_dai: cat moi dai doc theo soi thanh nhieu dai manh, moi dai manh doi ra ngoai ngau nhien tang dan tu goc toi ngon."""
import numpy as np

from dao_uv import MM, phap_ra_ngoai, toa_do


def nhieu_muot(P, hat, tan=6.0, so=4):
    """Nhieu muot -1..1 theo vi tri 3D (tong song sin huong ngau nhien)."""
    rng = np.random.default_rng(hat)
    d = rng.normal(size=(so, 3))
    d /= np.linalg.norm(d, axis=1)[:, None]
    ph = rng.uniform(0, 2 * np.pi, size=so)
    return np.sin(P @ d.T * tan + ph).mean(1) * np.sqrt(2.0)


def nhan_lop(P, UV, I, dao_dinh, truc, mmpx, W, H, tam, hat, so_lop=2, buoc_mm=2.5, buoc_soi_mm=1.5):
    """-> P2, UV2, I2. UV2 theo anh ghep 2 tang (W x 2H): lop 0 = goc (tang tren), lop 1..so_lop = ngoai (tang duoi),
    lop k doi k*buoc_mm (+-35 % nhieu) va dich UV ngang ~0,37 buoc soi * k de soi cac lop khong trung nhau."""
    N = phap_ra_ngoai(P, I, tam)
    ax = truc[dao_dinh]
    vuong = np.column_stack([-ax[:, 1], ax[:, 0]])
    Ps, UVs, Is = [], [], []
    for k in range(so_lop + 1):
        nz = nhieu_muot(P, hat + k)
        d = k * buoc_mm * (1.0 + 0.35 * nz) / MM
        Ps.append(P + N * d[:, None])
        uvpx = UV * [W, H]
        if k > 0:
            s = (0.37 * k) * buoc_soi_mm / np.maximum(mmpx[dao_dinh], 1e-6)
            uvpx = uvpx + vuong * s[:, None]
        uv = np.column_stack([uvpx[:, 0] / W, (uvpx[:, 1] / H) * 0.5 + (0.5 if k > 0 else 0.0)])
        UVs.append(uv)
        Is.append(I + k * len(P))
    return np.concatenate(Ps), np.concatenate(UVs), np.concatenate(Is)


def _cat(poly, ngang, c, giu_lon):
    """Sutherland-Hodgman mot nua mat phang ngang >= c (giu_lon) hoac <= c. poly = list (diem, ngang)."""
    ra = []
    n = len(poly)
    for i in range(n):
        a, ca = poly[i]
        b, cb = poly[(i + 1) % n]
        ia = ca >= c if giu_lon else ca <= c
        ib = cb >= c if giu_lon else cb <= c
        if ia:
            ra.append((a, ca))
        if ia != ib:
            t = (c - ca) / (cb - ca)
            ra.append((a + (b - a) * t, c))
    return ra


def _manh(X, I, ngang, bw_dinh):
    """Cat tam giac theo dai ngang [k*bw, (k+1)*bw). -> list (k dai, mang dinh (m, cot cua X))."""
    out = []
    for t in I.tolist():
        bw = bw_dinh[t[0]]
        c = ngang[t]
        k0, k1 = int(np.floor(c.min() / bw)), int(np.floor(c.max() / bw))
        poly0 = [(X[j], ngang[j]) for j in t]
        if k0 == k1:
            out.append((k0, X[t]))
            continue
        for k in range(k0, k1 + 1):
            pl = _cat(_cat(poly0, ngang, k * bw, True), ngang, (k + 1) * bw, False)
            if len(pl) >= 3:
                out.append((k, np.array([p for p, _ in pl])))
    return out


def xe_dai(P, UV, I, dao_dinh, truc, mmpx, W, H, tam, hat, rong_mm=6.0, doi_mm=8.0):
    """-> P2, UV2, I2, dao2: dai manh rong ~rong_mm (theo truc ngang cua dao), doi ra ngoai r*doi_mm*t^1.2
    (t = 0 o goc, 1 o ngon dao; r ngau nhien -0,25..1 moi dai manh). Dinh cung dai manh + cung vi tri/uv duoc han."""
    uvpx = UV * [W, H]
    _, ngang = toa_do(uvpx, truc[dao_dinh])
    bw = rong_mm / np.maximum(mmpx[dao_dinh], 1e-6)
    X = np.column_stack([P, UV, dao_dinh.astype(np.float64)])
    manh = _manh(X, I, ngang, bw)
    ks, poly = zip(*manh)
    nv = [len(p) for p in poly]
    V = np.concatenate(poly)
    K = np.repeat(np.array(ks, dtype=np.int64), nv)
    goc = np.cumsum([0] + nv[:-1])
    tris = np.array([(g, g + j, g + j + 1) for g, n in zip(goc, nv) for j in range(1, n - 1)], dtype=np.int64)
    key = np.column_stack([K.astype(np.float64), np.round(V, 6)])
    _, first, inv = np.unique(key, axis=0, return_index=True, return_inverse=True)
    inv = inv.ravel()
    V, K = V[first], K[first]
    I2 = inv[tris]
    I2 = I2[(I2[:, 0] != I2[:, 1]) & (I2[:, 1] != I2[:, 2]) & (I2[:, 0] != I2[:, 2])]
    P2, UV2, d = V[:, :3], V[:, 3:5], np.round(V[:, 5]).astype(np.int64)
    # doi tung dai manh: t chuan hoa theo toa do doc trong dao
    rng = np.random.default_rng(hat)
    N = phap_ra_ngoai(P2, I2, tam)
    doc, _ = toa_do(UV2 * [W, H], truc[d])
    lo = np.full(d.max() + 1, np.inf)
    hi = np.full(d.max() + 1, -np.inf)
    np.minimum.at(lo, d, doc)
    np.maximum.at(hi, d, doc)
    t = np.clip((doc - lo[d]) / np.maximum(hi[d] - lo[d], 1e-9), 0, 1)
    _, kinv = np.unique(d * (1 << 32) + K, return_inverse=True)
    r = rng.uniform(-0.25, 1.0, size=kinv.max() + 1)[kinv.ravel()]
    P2 = P2 + N * (r * doi_mm / MM * t ** 1.2)[:, None]
    return P2, UV2, I2, d
