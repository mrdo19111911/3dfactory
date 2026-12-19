"""Tu kiem giao_tt: ca gia co dap an."""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import giao_tt as g

T = lambda *p: np.array(p, float)
X = T(T(0, 0, 0), T(1, 0, 0), T(0, 1, 0))
cas = [  # (tam giac Y, dap an)
    (T(T(.2, .2, -1), T(.4, .2, 1), T(.2, .4, 1)), True),    # xuyen giua
    (T(T(2, 2, -1), T(2, 2, 1), T(3, 2, 1)), False),          # xa
    (T(T(0, 0, .001), T(1, 0, .001), T(0, 1, .001)), False),  # song song cach 1 mm
    (T(T(.9, .9, -1), T(.9, .9, 1), T(1.5, .9, 1)), False),   # canh ngoai tam giac X (x+y>1)
    (T(T(.45, .45, -1), T(.45, .45, 1), T(.3, .3, 1)), True), # cham sat canh huyen, vao trong
]
ok = True
for Y, da in cas:
    r = bool(g.cat_cap(X[None], Y[None])[0])
    ok &= (r == da)
    print('ca', da, r)

# Luoi N x N o vuong (2 tam giac / o) tai z = 0 va mot tam giac thang dung y = 2.3 cat z = 0 doc doan x in [x1, x2].
N = 8
tg = []
for i in range(N):
    for j in range(N):
        tg.append([[i, j, 0], [i + 1, j, 0], [i + 1, j + 1, 0]]); tg.append([[i, j, 0], [i + 1, j + 1, 0], [i, j + 1, 0]])
G = np.array(tg, float)
Y = T(T(.3, 2.3, -1), T(N - .3, 2.3, -1), T(N / 2, 2.3, 1))
x1, x2 = (.3 + N / 2) / 2, (N - .3 + N / 2) / 2
xs = np.linspace(x1 + 1e-9, x2 - 1e-9, 200001); ys = np.full_like(xs, 2.3)
# dap an doc lap: diem tren doan nam trong tam giac nao (2D, barycentric)
da = set()
for k, t in enumerate(G):
    a, b, c = t[:, :2]
    m = np.array([b - a, c - a]).T
    uv = np.linalg.solve(m, (np.stack([xs, ys], 1) - a).T).T
    if np.any((uv[:, 0] > 1e-9) & (uv[:, 1] > 1e-9) & (uv.sum(1) < 1 - 1e-9)):
        da.add(k)
si, hi = g.giao_nhau(G, Y[None])
print('luoi: dap an doc lap', len(da), 'giao_tt', len(set(si.tolist())))
ok &= (da <= set(si.tolist()))  # giao_tt co the hon cac tam giac chi cham tai canh (<=), khong duoc thieu
ok &= (len(set(si.tolist())) - len(da) <= 2)
print('TU_KIEM', 'DAT' if ok else 'HONG')
