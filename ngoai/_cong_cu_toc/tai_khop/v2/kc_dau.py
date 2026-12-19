"""Khoang cach co dau tu diem toi mat da dau (am = chim). Diem ngoai: khoang cach chinh xac diem-tam giac (cat_tai._kc), chi xet tam giac trong hop +-CAP;
dau theo chan le tia +dau*x (cat_tai._chan_le). Diem khong co tam giac nao trong CAP -> tra +-CAP (cat), nen |h| bi chan o CAP.
Sai so: chinh xac den lam tron f32 (<1e-6 m); dau sai chi khi diem nam sat be mat (< ~1e-7) hoac tia cham canh tam giac."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
import numpy as np
import chung as c, cat_tai as ct

CAP = 0.03


def co_dau(P, V, Th, dau, khoi=200):
    """P (n,3) toan bo cung ben dau. Tra h (n,)."""
    A = V[Th]
    lo, hi = A.min(1), A.max(1)
    cel = np.floor(P[:, 1:3] / 0.012).astype(np.int64)
    order = np.lexsort((cel[:, 1], cel[:, 0]))
    h = np.full(len(P), CAP)
    for a in range(0, len(P), khoi):
        ix = order[a:a + khoi]; q = P[ix]
        ql, qh = q.min(0), q.max(0)
        k = np.all((hi >= ql - CAP) & (lo <= qh + CAP), 1)
        if not k.any():
            continue
        d = ct._kc(q, A[k])
        d = np.minimum(d, CAP)
        # parity: tam giac phu (y, z) cua chunk va nam o phia dau
        kp = (hi[:, 1] >= ql[1] - 1e-6) & (lo[:, 1] <= qh[1] + 1e-6) & (hi[:, 2] >= ql[2] - 1e-6) & (lo[:, 2] <= qh[2] + 1e-6)
        kp &= (hi[:, 0] > ql[0]) if dau > 0 else (lo[:, 0] < qh[0])
        cnt = ct._chan_le(q, A[kp], dau) if kp.any() else np.zeros(len(q), int)
        h[ix] = np.where(cnt % 2 == 1, -d, d)
    return h
