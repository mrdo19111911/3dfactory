"""Ghép ba bước thành một hàm: bộ đồ trong tệp gốc → đồ nằm trên thân Antonia + ma trận gắn kết (trọng số, thanh trượt)."""
from __future__ import annotations

import time

import numpy as np

from khop_xuong import theo_mat, theo_xuong
from nguon import gop
from truong_doi import day_nhe, gan_ket, truong_doi

KHE = 0.003  # hở tối thiểu giữa da và lớp trong cùng, mét


def mac(th, bo: dict) -> dict:
    """X: đỉnh từng mảnh ở dáng nghỉ Antonia; W: trọng số; tg: giây từng bước."""
    tg, t = {}, time.time()
    L = bo["than"] + bo["thay"] + bo["do"]
    V, T, _ = gop(bo["than"] + bo["thay"])
    kq, tt = theo_xuong(th, bo["glb"], L) if "khop" in L[0] else theo_mat(th, V, T, L)
    n = len(bo["than"])
    S, WS = (np.concatenate([x[i] for x in kq[:n]]) for i in (0, 1))
    TS = gop(bo["than"])[1]
    do = kq[n + len(bo["thay"]):]
    P, WP = (np.concatenate([x[i] for x in do]) for i in (0, 1))
    tg["khop_xuong"], t = round(time.time() - t, 2), time.time()
    P1, S1 = truong_doi(th, S, TS, WS, P, WP)
    tg["truong_doi"], t = round(time.time() - t, 2), time.time()
    P2, doi = day_nhe(th, P1, WP, KHE)
    tg["day_nhe"], t = round(time.time() - t, 2), time.time()
    B = gan_ket(th, P2, WP)
    W = B @ th.W
    tg["gan_ket"] = round(time.time() - t, 2)
    o = np.cumsum([0] + [len(m["dinh"]) for m in bo["do"]])
    chia = lambda A: [A[a:b] for a, b in zip(o, o[1:])]
    return dict(X=chia(P2), X1=chia(P1), X0=chia(P), W=chia(W), B=B, WP=chia(WP), S=S1, TS=TS, tg=tg, tt=tt, doi=doi)
