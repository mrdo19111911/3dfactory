"""Chon manh can chia (phan loai VONG theo G-10 pha 1) + nang dinh khong vuot lop tren (tran lop theo muc nang hien tai cua lop tren)."""
import numpy as np
import chia as ch

KHE = 0.0005; CANH_BO_QUA = 0.008; BUOC_MAU = 0.010; CHIA_TOI_DA = 8; BK_CONG = 0.050
NANG_TRAN = 0.008; HIEU_QUA = 0.7; THIEU_BO = 1e-5
GAP_CUNG = None   # None: hai mat cung lop khong chan nhau (V4); so: chan voi khe nay (V6)
KHE_LOP = 0.0003; TAM_LOP = NANG_TRAN + 0.0003; SONG_SONG = 0.9; LUOT_LOP = 8


def luoi_mau(m):
    """Toa do trong tam (m+1)(m+2)/2 diem tru 3 dinh."""
    b = [(i, j, m - i - j) for i in range(m + 1) for j in range(m + 1 - i)]
    b = np.array([x for x in b if max(x) != m], float) / m
    return b


def _xem(P, n, kc, da, bk, khe=KHE):
    """Thieu + hq cua cac manh cung luc. P,n (k,3,3); kc (k,3). Tra thieu(k), hq(k), (ds mau)."""
    k = len(P)
    L = np.max([np.linalg.norm(P[:, (i + 1) % 3] - P[:, i], axis=1) for i in range(3)], 0)
    m = np.clip(np.ceil(L / BUOC_MAU).astype(int), 2, CHIA_TOI_DA)
    thieu = np.zeros(k); hq = np.ones(k)
    for mv in np.unique(m):
        sel = np.flatnonzero(m == mv)
        B = luoi_mau(int(mv))
        p = np.einsum('sb,kbd->ksd', B, P[sel]).reshape(-1, 3)
        kcm, g, _ = da.truy(p)
        kcm = kcm.reshape(len(sel), -1); g = g.reshape(len(sel), -1, 3)
        thieu[sel] = khe - np.minimum(khe, kcm.min(1))
        gan = kcm < khe + NANG_TRAN
        ng = np.einsum('sb,kbd->ksd', B, n[sel])          # sum b_i n_i (khong chuan hoa)
        h = (ng * g).sum(2)
        # sum b_i (n_i . g) = (sum b_i n_i) . g
        h = np.where(gan, h, np.inf)
        hh = h.min(1)
        hq[sel] = np.where(np.isfinite(hh), hh, 1.0)
    return thieu, hq, L


def chon_chia(V, T, da):
    """True cho tam giac VONG thieu khe (de chia). Tra (mask, thong ke)."""
    P = V[T]
    L = np.max([np.linalg.norm(P[:, (i + 1) % 3] - P[:, i], axis=1) for i in range(3)], 0)
    ung = np.flatnonzero(L >= CANH_BO_QUA)
    kcv, nv, _ = da.truy(V)
    kcm = kcv[T[ung]].min(1)
    ung = ung[(kcm - L[ung]) < KHE]
    ung = ung[np.isfinite(kcv[T[ung]]).all(1)]
    n3 = nv[T[ung]]
    th, hq, Lu = _xem(P[ung], n3, kcv[T[ung]], da, BK_CONG)
    thieu_ = th > THIEU_BO
    xuyen = thieu_ & ((th > Lu ** 2 / (6 * BK_CONG)) | (hq < HIEU_QUA))
    # nang thu
    cand = np.flatnonzero(thieu_ & ~xuyen)
    if len(cand):
        mv = np.minimum(th[cand] / hq[cand], NANG_TRAN)
        Pt = P[ung[cand]] + n3[cand] * mv[:, None, None]
        th2, hq2, _ = _xem(Pt, n3[cand], kcv[T[ung[cand]]], da, BK_CONG)
        xuyen[cand[hq2 < HIEU_QUA]] = True
    vong = thieu_ & ~xuyen
    mask = np.zeros(len(T), bool); mask[ung[vong]] = True
    return mask, dict(xet=len(ung), thieu=int(thieu_.sum()), xuyen=int(xuyen.sum()), vong=int(vong.sum()), thieu_max=float(th.max()) if len(th) else 0.0)


def giao_tia(O, D, tmax, V, T, loai=None):
    """Moi giao (tia, t, tam giac, u, v) cua doan [O, O + tmax D] voi luoi (V,T); luoi o 12 mm."""
    cell = 0.012
    P = V[T]
    lo_w = V.min(0) - 0.02
    lo = np.floor((P.min(1) - tmax - lo_w) / cell).astype(np.int64)
    hi = np.floor((P.max(1) + tmax - lo_w) / cell).astype(np.int64)
    dim = np.floor((V.max(0) + 0.02 - lo_w) / cell).astype(np.int64) + 2
    lo, hi = np.clip(lo, 0, dim - 1), np.clip(hi, 0, dim - 1)
    n = hi - lo + 1; tot = n.prod(1)
    tg = np.repeat(np.arange(len(P)), tot)
    k = np.arange(len(tg)) - np.repeat(np.cumsum(tot) - tot, tot)
    iz, iy, ix = k % n[tg, 2], (k // n[tg, 2]) % n[tg, 1], k // (n[tg, 2] * n[tg, 1])
    c = lo[tg] + np.stack([ix, iy, iz], 1)
    key = (c[:, 0] * dim[1] + c[:, 1]) * dim[2] + c[:, 2]
    o = np.argsort(key, kind='stable'); key, tg = key[o], tg[o]
    cq = np.clip(np.floor((O - lo_w) / cell).astype(np.int64), 0, dim - 1)
    kq = (cq[:, 0] * dim[1] + cq[:, 1]) * dim[2] + cq[:, 2]
    a, b = np.searchsorted(key, kq, 'left'), np.searchsorted(key, kq, 'right')
    cnt = b - a
    out = []
    ch_ = 400000
    s0 = 0
    cs = np.cumsum(cnt)
    while s0 < len(O):
        s1 = int(np.searchsorted(cs, (cs[s0 - 1] if s0 else 0) + ch_, 'right')); s1 = max(s1, s0 + 1)
        cc = cnt[s0:s1]; tot2 = int(cc.sum())
        if tot2:
            qi = np.repeat(np.arange(s0, s1), cc)
            kk = np.arange(tot2) - np.repeat(np.cumsum(cc) - cc, cc)
            tj = tg[np.repeat(a[s0:s1], cc) + kk]
            v0, e1, e2 = P[tj, 0], P[tj, 1] - P[tj, 0], P[tj, 2] - P[tj, 0]
            d = D[qi]
            p = np.cross(d, e2)
            det = (e1 * p).sum(1)
            ok = np.abs(det) > 1e-14
            inv = np.where(ok, 1.0 / np.where(ok, det, 1.0), 0.0)
            s_ = O[qi] - v0
            u = (s_ * p).sum(1) * inv
            q = np.cross(s_, e1)
            v = (d * q).sum(1) * inv
            t = (e2 * q).sum(1) * inv
            ok &= (u >= 0) & (v >= 0) & (u + v <= 1) & (t > 0) & (t < tmax)
            out.append(np.stack([qi[ok], t[ok], tj[ok], u[ok], v[ok]], 1))
        s0 = s1
    return np.concatenate(out) if out else np.zeros((0, 5))


def tran_lop(PU, nU, want, V, T, wid, cap_lop=True):
    """Muc nang y (nu,) tung vi tri: y = want, roi (neu cap_lop) y <= t + muc nang hien tai cua tam giac tren dau tien - KHE_LOP; lap tu ngoai vao trong."""
    y = want.copy()
    info = dict(chan=0, ray=0, lap=0)
    idx = np.flatnonzero(want > 0)
    if not cap_lop or len(idx) == 0:
        return y, info
    h = giao_tia(PU[idx], nU[idx], TAM_LOP, V, T)
    info['ray'] = len(idx)
    r = h[:, 0].astype(np.int64); tg = h[:, 2].astype(np.int64); t = h[:, 1]
    # bo tam giac cua chinh dinh do (cung id vi tri)
    own = (wid[T[tg]] == idx[r][:, None]).any(1)
    Pt = V[T[tg]]
    nt = np.cross(Pt[:, 1] - Pt[:, 0], Pt[:, 2] - Pt[:, 0])
    nt /= np.maximum(np.linalg.norm(nt, axis=1, keepdims=True), 1e-18)
    cung = (t < KHE_LOP) & (np.abs((nt * nU[idx][r]).sum(1)) > SONG_SONG)   # cung mot lop
    ok = ~own & (~cung if GAP_CUNG is None else True)
    kh = np.where(cung, GAP_CUNG if GAP_CUNG is not None else KHE_LOP, KHE_LOP)
    r, tg, t, u, v, kh = r[ok], tg[ok], t[ok], h[ok, 3], h[ok, 4], kh[ok]
    o = np.lexsort((t, r)); r, tg, t, u, v, kh = r[o], tg[o], t[o], u[o], v[o], kh[o]
    dau = np.ones(len(r), bool); dau[1:] = r[1:] != r[:-1]
    r, tg, t, u, v, kh = r[dau], tg[dau], t[dau], u[dau], v[dau], kh[dau]
    W3 = wid[T[tg]]                                   # (k,3) id vi tri 3 dinh tam giac tren
    b = np.stack([1 - u - v, u, v], 1)
    hdir = nU[idx][r]
    c = b * np.einsum('kid,kd->ki', nU[W3], hdir)     # he so muc nang doc theo huong tia
    thay = idx[r]
    for it in range(LUOT_LOP):
        nang = (c * y[W3]).sum(1)
        cap = np.clip(t + nang - kh, 0.0, NANG_TRAN)
        yn = want.copy()
        yn[thay] = np.minimum(want[thay], cap)
        info['lap'] = it + 1
        if np.abs(yn - y).max() < 1e-9:
            y = yn; break
        y = yn
    info['chan'] = int((y < want - 5e-5).sum())
    return y, info


def nang_dinh(V, T, UV, cha, wid, da, cap_lop):
    """Nang moi dinh (theo vi tri) theo phap tuyen da toi cao hon da KHE, toi da NANG_TRAN; cap_lop = khong vuot lop tren."""
    nu = int(wid.max()) + 1
    PU = np.zeros((nu, 3)); PU[wid] = V
    kc, nU, xa = da.truy(PU)
    want = np.clip(KHE - kc, 0.0, NANG_TRAN)
    want[~np.isfinite(want)] = 0
    y, info = tran_lop(PU, nU, want, V, T, wid, cap_lop)
    V2 = V + nU[wid] * y[wid][:, None]
    info.update(xa=xa, want_n=int((want > 0).sum()), nang_n=int((y > 1e-9).sum()), nang_max=float(y.max()) if len(y) else 0.0)
    return V2, y[wid], info
