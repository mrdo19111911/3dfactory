"""Ảnh trước/sau (LBS thuần | phụ CŨ | phụ MỚI, cắt 4 xương/đỉnh) của vùng khớp, đỏ = lật, tím = tự xuyên, cam = nếp mới.
Đọc anh_du_lieu.npz do chay.py ghi."""
import os

import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt  # noqa: E402
import numpy as np  # noqa: E402
from matplotlib.collections import PolyCollection  # noqa: E402

RA = os.environ.get("KIEM_RA") or r"D:\single-person-v4\xuong\_thu\da\kiem_phu"
# hướng nhìn (từ mắt tới vật) cho mỗi tư thế, và hai góc nhìn
NHIN = {"khuyu_120": [("ngoai", [-1, 0, 0]), ("trong", [1, 0, 0])],
        "goi_120": [("ben", [-1, 0, 0]), ("sau", [0, -1, 0])],
        "hang_90": [("ben", [-1, 0, 0]), ("truoc", [0, 1, 0])],
        "vai_150": [("truoc", [0, 1, 0]), ("sau", [0, -1, 0])]}


def ve(ax, x, tam, mau_dac, v, tieu_de):
    v = np.asarray(v, float)
    v /= np.linalg.norm(v)
    u = np.cross(v, [0, 0, 1.0]) if abs(v[2]) < 0.9 else np.array([1.0, 0, 0])
    u /= np.linalg.norm(u)
    w = np.cross(u, v)
    P = x[tam]
    n = np.cross(P[:, 1] - P[:, 0], P[:, 2] - P[:, 0])
    n /= np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-30)
    sang = 0.25 + 0.75 * np.abs(n @ v)
    sau = (P.mean(1) @ v)
    thu = np.argsort(-sau)                     # vẽ xa trước, gần sau
    xy = np.stack([P @ u, P @ w], -1)[thu]
    mau = np.stack([sang, sang, sang], 1)[thu] * 0.85
    for ten, c in (("nep", (1.0, 0.55, 0.0)), ("xuyen", (0.6, 0.0, 0.8)), ("lat", (1.0, 0.0, 0.0))):
        m = mau_dac[ten][thu]
        mau[m] = c
    ax.add_collection(PolyCollection(xy, facecolors=mau, edgecolors=(0, 0, 0, 0.25), linewidths=0.2))
    ax.autoscale()
    ax.set_aspect("equal")
    ax.set_xticks([])
    ax.set_yticks([])
    ax.set_title(tieu_de, fontsize=9)


def main():
    d = np.load(os.path.join(RA, "anh_du_lieu.npz"))
    for ten, goc_nhin in NHIN.items():
        tam = d[f"{ten}|tam"]
        for nhan, v in goc_nhin:
            fig, axs = plt.subplots(1, 3, figsize=(15, 5.6))
            for ax, pa in zip(axs, ("lbs", "cu", "moi")):
                x = d[f"{ten}|{pa}|x"]
                m = {t: d[f"{ten}|{pa}|{t}"] for t in ("lat", "xuyen", "nep")}
                ve(ax, x, tam, m, v, f"{ten} · {pa} · lật {m['lat'].sum()} · tam xuyên {m['xuyen'].sum()} · nếp {m['nep'].sum()}")
            fig.suptitle(f"{ten} nhìn {nhan} (đỏ lật, tím tự xuyên, cam nếp mới; cắt 4 xương/đỉnh)")
            fig.tight_layout()
            fig.savefig(os.path.join(RA, f"{ten}_{nhan}.png"), dpi=110)
            plt.close(fig)
            print("ghi", f"{ten}_{nhan}.png")


if __name__ == "__main__":
    main()
