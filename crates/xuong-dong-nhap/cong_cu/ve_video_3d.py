"""Anh xem: khung hinh video co diem YOLO + khop BVH chieu lai, canh khung que 3D BVH (nhin theo huong camera / vuong goc).

Cach goi (python cua _moi_truong_yolo):
  python ve_video_3d.py <video> <ra.bvh> <anh.png> [--so-khung 6]
Mau: xanh la = diem YOLO tin cay >= 0.3, do = tin cay thap; xanh duong = khop BVH chieu lai (camera co dinh).
Khung que 3D: trai nguoi = mau cam, phai nguoi = xanh duong; vach xam = mat san y = 0.
"""
import argparse
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bvh_fk  # noqa: E402
import do_sai_so_ham as h  # noqa: E402
import nang_tien_xu_ly as tx  # noqa: E402

CAO = 360
CANH_COCO = [(5, 7), (7, 9), (6, 8), (8, 10), (5, 6), (11, 12), (5, 11), (6, 12), (11, 13), (13, 15),
             (12, 14), (14, 16)]


def doc_khung(video, chon):
    import cv2
    cap, ra, i = cv2.VideoCapture(video), {}, 0
    while len(ra) < len(chon):
        ok, a = cap.read()
        if not ok:
            break
        if i in chon:
            ra[i] = a
        i += 1
    return ra


def ve_anh(cv2, a, c, chieu):
    s = CAO / a.shape[0]
    a = cv2.resize(a, (int(a.shape[1] * s), CAO))
    if c is not None and np.isfinite(c).all():
        for i, j in CANH_COCO:
            cv2.line(a, tuple(int(v) for v in c[i, :2] * s), tuple(int(v) for v in c[j, :2] * s), (0, 200, 0), 1)
        for x, y, tc in c:
            cv2.circle(a, (int(x * s), int(y * s)), 3, (0, 220, 0) if tc >= 0.3 else (0, 0, 255), -1)
    for x, y in chieu:
        cv2.circle(a, (int(x * s), int(y * s)), 4, (255, 80, 0), 1)
    return a


def ve_que(cv2, p, cha, ten, truc, mien):
    """p [nb,3] -> anh CAO x CAO chieu vuong goc len (truc ngang, Y)."""
    a = np.full((CAO, CAO, 3), 255, np.uint8)
    lo, hi = mien
    k = (CAO - 40) / (hi - lo)
    d = lambda q: (int(20 + (q[truc] - lo) * k), int(CAO - 20 - q[1] * k))
    cv2.line(a, (0, CAO - 20), (CAO, CAO - 20), (180, 180, 180), 1)
    for j, c in enumerate(cha):
        if c >= 0:
            mau = (0, 140, 255) if ten[j].startswith("left") else (200, 80, 0) if ten[j].startswith(
                "right") else (60, 60, 60)
            cv2.line(a, d(p[c]), d(p[j]), mau, 2)
    cv2.circle(a, d(p[ten.index("head")]), 8, (60, 60, 60), 1)
    return a


def main():
    import cv2
    ap = argparse.ArgumentParser()
    ap.add_argument("video")
    ap.add_argument("bvh")
    ap.add_argument("ra")
    ap.add_argument("--so-khung", type=int, default=6)
    a = ap.parse_args()
    goc = os.path.splitext(a.bvh)[0]
    _, _, _, coco = tx.doc_2d(goc + ".2d.json")
    ten, cha, vt, _ = bvh_fk.fk(a.bvh)
    x = np.nan_to_num(coco[:, h.COCO_12, :2])
    w = (np.nan_to_num(coco[:, h.COCO_12, 2]) >= h.NGUONG).astype(float)
    chieu = h.camera_co_dinh(vt[:, [ten.index(t) for t in h.BVH_12]], x, w)
    chon = [int(f) for f in np.linspace(0, len(vt) - 1, a.so_khung)]
    anh = doc_khung(a.video, set(chon))
    cao = float(vt[..., 1].max()) + 0.1
    hang = []
    for f in chon:
        p = vt[f]
        o = p[ten.index("hips")]
        mien_x = (o[0] - cao / 2, o[0] + cao / 2)
        mien_z = (o[2] - cao / 2, o[2] + cao / 2)
        trai = ve_anh(cv2, anh[f].copy(), coco[f], chieu[f])
        q1 = ve_que(cv2, p, cha, ten, 0, (mien_x[0], mien_x[1]))
        q2 = ve_que(cv2, p, cha, ten, 2, (mien_z[0], mien_z[1]))
        cv2.putText(trai, "khung %d" % f, (5, 20), cv2.FONT_HERSHEY_SIMPLEX, 0.6, (0, 255, 255), 2)
        cv2.putText(q1, "huong camera (X-Y)", (5, 20), cv2.FONT_HERSHEY_SIMPLEX, 0.5, (0, 0, 0), 1)
        cv2.putText(q2, "vuong goc camera (Z-Y)", (5, 20), cv2.FONT_HERSHEY_SIMPLEX, 0.5, (0, 0, 0), 1)
        hang.append(np.hstack([trai, q1, q2]))
    rong = max(r.shape[1] for r in hang)
    hang = [np.pad(r, ((0, 4), (0, rong - r.shape[1]), (0, 0)), constant_values=255) for r in hang]
    os.makedirs(os.path.dirname(os.path.abspath(a.ra)), exist_ok=True)
    cv2.imwrite(a.ra, np.vstack(hang))
    print("Da ghi", a.ra)


if __name__ == "__main__":
    main()
