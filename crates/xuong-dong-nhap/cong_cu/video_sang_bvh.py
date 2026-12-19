"""Chay ca chuoi mot lenh: video -> 2d.json (YOLO pose) -> 3d.json (MotionBERT-Lite) -> BVH (ten VRM).

Cach goi (python cua _moi_truong_yolo):
  python video_sang_bvh.py <video> <ra.bvh> [--fps N] [--cao 1.70] [--cat-hz 6] [--giu-truc] [--de]
File trung gian ghi canh file ra: <ra>.2d.json, <ra>.3d.json. Tat ca chay cuc bo, khong gui gi ra ngoai.
"""
import argparse
import os
import sys
import time

os.environ.setdefault("YOLO_OFFLINE", "1")
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import do_dang_video  # noqa: E402
import khop_3d_sang_bvh  # noqa: E402
import nang_3d  # noqa: E402


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("video")
    ap.add_argument("ra")
    ap.add_argument("--fps", type=float, default=0, help="lay mau lai video (0 = giu fps goc)")
    ap.add_argument("--cao", type=float, default=1.70, help="chieu cao nguoi (m) de dat ti le")
    ap.add_argument("--cat-hz", type=float, default=6.0, help="tan so cat loc thong thap (Hz)")
    ap.add_argument("--giu-truc", action="store_true", help="khong bu camera nghieng")
    ap.add_argument("--de", action="store_true", help="cho ghi de file ra")
    a = ap.parse_args()
    if os.path.exists(a.ra) and not a.de:
        sys.exit("file ra da ton tai (dung --de): " + a.ra)
    goc = os.path.splitext(a.ra)[0]
    j2, j3 = goc + ".2d.json", goc + ".3d.json"
    t0 = time.time()
    do_dang_video.do_dang(a.video, j2, a.fps, do_dang_video.TRONG_SO_MAC_DINH)
    t1 = time.time()
    p, tb = nang_3d.nang(j2, j3, a.cao, a.cat_hz, a.giu_truc)
    t2 = time.time()
    dd, n, nb = khop_3d_sang_bvh.chuyen(j3, a.ra)
    print("2D %.1fs | 3D %.1fs (%s) | BVH %.1fs | %d khung, %d xuong -> %s"
          % (t1 - t0, t2 - t1, tb, time.time() - t2, n, nb, a.ra))


if __name__ == "__main__":
    main()
