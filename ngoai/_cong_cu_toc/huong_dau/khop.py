"""Khop cung quanh O bang Gauss-Newton tren kc co dau (diem -> mat phang): quay (+ doi, + co tuy chon); mat phang doi xung."""
import numpy as np


def quay(w):
    """Ma tran quay tu vec-to quay w (rad), Rodrigues."""
    a = np.linalg.norm(w)
    if a < 1e-15:
        return np.eye(3)
    k = w / a
    K = np.array([[0, -k[2], k[1]], [k[2], 0, -k[0]], [-k[1], k[0], 0]])
    return np.eye(3) + np.sin(a) * K + (1 - np.cos(a)) * K @ K


def bien(P, O, x):
    """x = [wx, wy, wz, tx, ty, tz, ln s]: p -> O + s R (p - O) + t."""
    return O + np.exp(x[6]) * (P - O) @ quay(x[:3]).T + x[3:6]


def mau_mat(V, T, n=8000, seed=1):
    """n diem ngau nhien deu theo dien tich tren luoi (V, T)."""
    P = V[T]
    a = np.linalg.norm(np.cross(P[:, 1] - P[:, 0], P[:, 2] - P[:, 0]), axis=1)
    rng = np.random.default_rng(seed)
    k = rng.choice(len(T), n, p=a / a.sum())
    u, v = rng.random(n), rng.random(n)
    f = u + v > 1
    u[f], v[f] = 1 - u[f], 1 - v[f]
    return P[k, 0] + u[:, None] * (P[k, 1] - P[k, 0]) + v[:, None] * (P[k, 2] - P[k, 0])


def khop(P, da, O, tu_do, lap=40, kep=0.010):
    """tu_do: danh sach chi so tham so duoc thay doi (0..6). Tra (x, rms_mm, so diem dung). Bo diem |d| > kep (bat ngoai le).
    Levenberg-Marquardt nhe (giam buoc khi tong binh phuong tang)."""
    x = np.zeros(7)
    tu_do = list(tu_do)
    for _ in range(lap):
        d0 = da.truy(bien(P, O, x))[0]
        ok = np.abs(d0) < kep
        J = np.zeros((len(P), len(tu_do)))
        for k, i in enumerate(tu_do):
            e = np.zeros(7); e[i] = 1e-5
            J[:, k] = (da.truy(bien(P, O, x + e))[0] - d0) / 1e-5
        A = J[ok].T @ J[ok]
        dx = np.linalg.solve(A + 1e-3 * np.diag(np.diag(A)) + 1e-12 * np.eye(len(tu_do)), -J[ok].T @ d0[ok])
        lim = np.where(np.array(tu_do) < 3, 0.02, 0.002)   # buoc toi da: 1,1 do / 2 mm / 0,2 %
        dx = np.clip(dx, -lim, lim)
        x[tu_do] += dx
        if np.abs(dx).max() < 1e-7:
            break
    d = da.truy(bien(P, O, x))[0]
    ok = np.abs(d) < kep
    return x, float(np.sqrt((d[ok] ** 2).mean()) * 1000), int(ok.sum())


def doi_xung(P, da, lap=30):
    """Mat phang doi xung n.p = c, n ~ (1, a, b): phan chieu P qua mat, kc toi chinh da. Tra (n, c, rms_mm)."""
    th = np.zeros(3)   # a, b, c

    def phan(t):
        n = np.array([1.0, t[0], t[1]]); n /= np.linalg.norm(n)
        return P - 2 * ((P @ n) - t[2])[:, None] * n, n

    for _ in range(lap):
        q, n = phan(th)
        d0 = da.truy(q)[0]
        ok = np.abs(d0) < 0.006
        J = np.zeros((len(P), 3))
        for k in range(3):
            e = np.zeros(3); e[k] = 1e-5
            J[:, k] = (da.truy(phan(th + e)[0])[0] - d0) / 1e-5
        dx = np.linalg.lstsq(J[ok], -d0[ok], rcond=None)[0]
        th += dx
        if np.abs(dx).max() < 1e-8:
            break
    q, n = phan(th)
    d = da.truy(q)[0]
    return n, th[2], float(np.sqrt((d[np.abs(d) < 0.006] ** 2).mean()) * 1000)


def goc_do(R):
    """(nghieng truoc-sau quanh x, xoay quanh truc doc y, nghieng trai-phai quanh z) do, tu vec-to quay cua R."""
    c = np.clip((np.trace(R) - 1) / 2, -1, 1)
    a = np.arccos(c)
    if a < 1e-12:
        return np.zeros(3)
    w = np.array([R[2, 1] - R[1, 2], R[0, 2] - R[2, 0], R[1, 0] - R[0, 1]]) / (2 * np.sin(a)) * a
    return np.degrees(w)
