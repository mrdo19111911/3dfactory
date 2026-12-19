"""Tự kiểm thước đo trên ca có đáp số biết trước. Chạy: python xuong/vang_py/kiem_da_phu/tu_kiem.py"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import thuoc as T  # noqa: E402


def tru(r=0.05, h=0.2, n=64, m=20, kin=False):
    a = np.arange(n) * 2 * np.pi / n
    z = np.linspace(0, h, m + 1)
    x = np.array([[r * np.cos(t), r * np.sin(t), zz] for zz in z for t in a])
    tam = []
    for j in range(m):
        for i in range(n):
            p, q = j * n + i, j * n + (i + 1) % n
            tam += [[p, q, q + n], [p, q + n, p + n]]
    if kin:
        x = np.vstack([x, [0, 0, 0], [0, 0, h]])
        c0, c1 = len(x) - 2, len(x) - 1
        for i in range(n):
            tam += [[c0, (i + 1) % n, i], [c1, m * n + i, m * n + (i + 1) % n]]
    return x, np.array(tam)


def main():
    dung = 0.5 * 64 * 0.05 ** 2 * np.sin(2 * np.pi / 64) * 0.2
    xh, th = tru()
    xk, tk = tru(kin=True)
    vh, vk = T.the_tich_nap(xh, th), T.the_tich_nap(xk, tk)
    print(f"trụ hở {vh:.9e}  trụ kín {vk:.9e}  đáp số {dung:.9e}  lệch {abs(vh/dung-1):.2e} / {abs(vk/dung-1):.2e}")
    print(f"so với πr²h: lệch {abs(vk/(np.pi*0.05**2*0.2)-1)*100:.3f} %")
    assert abs(vh / dung - 1) < 1e-9 and abs(vk / dung - 1) < 1e-9
    assert abs(T.the_tich_nap(xh, th[:, ::-1]) / dung - 1) < 1e-9          # đảo chiều lưới
    # trụ dời đi xa gốc: kết quả không đổi
    assert abs(T.the_tich_nap(xh + 5.0, th) / dung - 1) < 1e-9
    # tự xuyên: hai tam giác cắt chéo nhau = 1 cặp; dời ra xa = 0
    x = np.array([[0, 0, 0], [1, 0, 0], [0, 1, 0], [0.2, 0.2, -0.5], [0.2, 0.2, 0.5], [0.9, 0.9, 0.0]], float)
    t = np.array([[0, 1, 2], [3, 4, 5]])
    assert T.cap_xuyen(x, t)[1] == 1
    x2 = x.copy()
    x2[3:, 0] += 3
    assert T.cap_xuyen(x2, t)[1] == 0
    assert T.cap_xuyen(xk, tk)[1] == 0                                        # trụ kín sạch
    # lật: tam giác đảo chiều đếm 1
    n0 = T.phap_tuyen(x, t[:1])
    assert T.dem_lat(n0, -n0, np.eye(3)[None]).sum() == 1 and T.dem_lat(n0, n0, np.eye(3)[None]).sum() == 0
    # nếp mới: dải hai tam giác phẳng gập 90° → 1 cạnh; gập 20° → 0
    x0 = np.array([[0, 0, 0], [1, 0, 0], [0, 1, 0], [1, 1, 0]], float)
    t2 = np.array([[0, 1, 2], [1, 3, 2]])
    x1 = x0.copy()
    x1[3] = [0.5, 0.5, 0.7071]
    assert T.nep_moi(x0, x1, t2)[0] == 1
    assert T.nep_moi(x0, x0, t2)[0] == 0
    # giãn: phóng 2 lần mọi chiều → diện tích ×4
    g = T.gian(xh, xh * 2, th)
    assert abs(g["canh_max"] - 2) < 1e-12 and g["gian2"] == len(th) and g["bep05"] == 0
    print("tu_kiem: OK")


if __name__ == "__main__":
    main()
