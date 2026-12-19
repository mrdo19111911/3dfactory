"""Ca chuan co dap an: dung video tong hop tu BVH biet truoc (hinh nguoi don gian, camera phoi canh) + npz dap an.

Cach goi (python cua _moi_truong_yolo):
  python ca_chuan_tong_hop.py <dap_an.bvh> <ra.mp4> [--lap 8] [--goc 70]
Ra: <ra.mp4> 1280x720 va <ra>.dap_an.npz ('khop' [T,12,3] m theo do_sai_so_ham.TEN_12, 'fps').
BVH vao: ten xuong VRM, met, Y len (vd sinh bang tests/sinh_bvh_8_2.rs). Camera: cach 3.2 m, cao 1.0 m,
xoay --goc do quanh truc Y so voi huong nhin chinh dien (90 = nhin nghieng hoan toan), nhin vao (0, 0.9, 0).
"""
import argparse
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bvh_fk  # noqa: E402
import do_sai_so_ham as h  # noqa: E402

R_, C_ = 1280, 720
TIEU_CU = 900.0
# (dau, cuoi, be day m); cuoi None = dau->con dau tien; ve theo thu tu xa -> gan
DOAN = [("UpperLeg", "LowerLeg", 0.17), ("LowerLeg", "Foot", 0.12), ("UpperArm", "LowerArm", 0.10),
        ("LowerArm", "Hand", 0.085)]


def camera(goc):
    a = np.radians(goc)
    tam = np.array([0.0, 0.9, 0.0])
    c = tam + 3.2 * np.array([np.sin(a), 0.0, np.cos(a)]) + np.array([0, 0.1, 0])
    z = tam - c
    z /= np.linalg.norm(z)
    x = np.cross(z, [0, 1.0, 0])
    x /= np.linalg.norm(x)
    y = np.cross(x, z)
    return c, np.stack([x, y, z])


def chieu(p, c, R):
    q = (p - c) @ R.T
    return np.stack([TIEU_CU * q[..., 0] / q[..., 2] + R_ / 2, -TIEU_CU * q[..., 1] / q[..., 2] + C_ / 2], -1), q[..., 2]


def ve_khung(cv2, p, ten, c, R):
    a = np.full((C_, R_, 3), 205, np.uint8)
    a[int(C_ * 0.62):] = (150, 160, 165)
    g = lambda t: p[ten.index(t)]
    nen = []  # (do sau, ham ve)
    for ben, mau in (("left", (90, 120, 200)), ("right", (60, 80, 150))):
        for d0, d1, w in DOAN:
            a0, a1 = g(ben + d0), g(ben + d1)
            nen.append(((a0 + a1) / 2, "doan", a0, a1, w, mau))
        foot = g(ben + "Foot")
        nen.append((foot, "doan", foot, foot + np.array([0, -0.06, 0.16]), 0.08, (40, 40, 40)))
    than = [g("leftUpperArm"), g("rightUpperArm"), g("rightUpperLeg"), g("leftUpperLeg")]
    nen.append((np.mean(than, 0), "than", than, None, 0, (170, 110, 60)))
    giua_hong = (g("leftUpperLeg") + g("rightUpperLeg")) / 2
    nen.append((np.mean(than, 0), "doan", giua_hong, g("neck"), 0.26, (170, 110, 60)))
    dau = g("head") + np.array([0, 0.09, 0])
    nen.append((dau, "dau", dau, None, 0.11, (120, 160, 210)))
    nen.sort(key=lambda e: -float((e[0] - c) @ R[2]))
    for _, loai, a0, a1, w, mau in nen:
        if loai == "doan":
            (u, v), z = chieu(np.stack([a0, a1]), c, R)
            cv2.line(a, tuple(int(t) for t in u), tuple(int(t) for t in v), mau, max(2, int(TIEU_CU * w / z.mean())))
        elif loai == "than":
            uv, _ = chieu(np.stack(a0), c, R)
            cv2.fillConvexPoly(a, uv.astype(np.int32), mau)
        else:
            uv, z = chieu(a0, c, R)
            cv2.circle(a, (int(uv[0]), int(uv[1])), int(TIEU_CU * w / z), mau, -1)
    return a


def main():
    import cv2
    ap = argparse.ArgumentParser()
    ap.add_argument("bvh")
    ap.add_argument("ra")
    ap.add_argument("--lap", type=int, default=8)
    ap.add_argument("--goc", type=float, default=70.0)
    a = ap.parse_args()
    ten, _, vt, fps = bvh_fk.fk(a.bvh)
    vt = np.concatenate([vt] * a.lap)
    c, R = camera(a.goc)
    w = cv2.VideoWriter(a.ra, cv2.VideoWriter_fourcc(*"mp4v"), fps, (R_, C_))
    for p in vt:
        w.write(ve_khung(cv2, p, ten, c, R))
    w.release()
    np.savez(os.path.splitext(a.ra)[0] + ".dap_an.npz", khop=vt[:, [ten.index(t) for t in h.BVH_12]], fps=fps)
    print("Da ghi %s (%d khung, %.0f fps) va dap an" % (a.ra, len(vt), fps))


if __name__ == "__main__":
    main()
