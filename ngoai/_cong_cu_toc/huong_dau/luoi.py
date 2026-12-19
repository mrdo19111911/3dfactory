"""Han dinh + va lo nhu KcHop Rust (han_dinh 1e-6, va_lo: quat ve trong tam moi vong bien)."""
import numpy as np


def han(V, T, tol=1e-6):
    k = np.round(V / tol).astype(np.int64)
    inv = np.unique(k, axis=0, return_inverse=True)[1]
    inv = inv.ravel()
    n = inv.max() + 1
    V2 = np.zeros((n, 3)); V2[inv] = V
    T2 = inv[T]
    ok = (T2[:, 0] != T2[:, 1]) & (T2[:, 1] != T2[:, 2]) & (T2[:, 0] != T2[:, 2])
    return V2, T2[ok]


def va_lo(V, T):
    """Moi vong canh bien (a -> b theo tam giac) dong bang quat (b, a, tam vong)."""
    e = np.concatenate([T[:, [0, 1]], T[:, [1, 2]], T[:, [2, 0]]])
    key = np.minimum(e[:, 0], e[:, 1]) * (len(V) + 1) + np.maximum(e[:, 0], e[:, 1])
    u, cnt = np.unique(key, return_counts=True)
    bien = e[np.isin(key, u[cnt == 1])]
    if not len(bien):
        return V, T
    nxt = {int(a): int(b) for a, b in bien}
    da = set()
    Vm, Tm = [V], [T]
    nv = len(V)
    for a0 in sorted(nxt):
        if a0 in da:
            continue
        vong, a = [], a0
        while a in nxt and a not in da:
            da.add(a); vong.append(a); a = nxt[a]
        if len(vong) < 3 or a != a0:
            continue
        c = V[vong].mean(0)
        Vm.append(c[None]);
        vv = np.array(vong)
        Tm.append(np.stack([np.roll(vv, -1), vv, np.full(len(vv), nv)], 1))
        nv += 1
    return np.concatenate(Vm), np.concatenate(Tm)


def kin(V, T):
    return va_lo(*han(V, T))
