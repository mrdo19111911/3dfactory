"""Do sai so chuoi video -> BVH theo cac tieu chuan DO DUOC, in bang (python cua _moi_truong_yolo).

Cach goi:
  python do_sai_so_video.py <ra.bvh> [--toc-do <video_dai>] [--dap-an <dap_an.npz>]
Can <ra>.2d.json va <ra>.3d.json canh BVH (video_sang_bvh.py sinh ra).
  (a) sai so chieu lai BVH -> anh (camera uoc luong) so voi diem YOLO; (b) gia toc p95 truoc/sau lam muot;
  (c) truot chan; (d) CV% do dai xuong 3D truoc ep khung; (e) doi xung T/P; (f) khung thieu/tin cay thap;
  (g) toc do (--toc-do); (h) sai so mm so dap an (--dap-an: npz 'khop' [T,12,3] m theo TEN_12, 'fps').
KHONG do duoc tren video that: sai so 3D tuyet doi (khong co dap an 3D), do sau/ti le that (chieu cao gia dinh).
"""
import argparse
import json
import os
import sys
import tempfile
import time

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bvh_fk  # noqa: E402
import do_sai_so_ham as h  # noqa: E402
import nang_tien_xu_ly as tx  # noqa: E402


def nap(duong_bvh):
    goc = os.path.splitext(duong_bvh)[0]
    with open(goc + ".2d.json", encoding="utf-8") as f:
        j2 = json.load(f)
    with open(goc + ".3d.json", encoding="utf-8") as f:
        p3 = np.asarray(json.load(f)["khung"])
    ten, _, vt, fps = bvh_fk.fk(duong_bvh)
    b12 = vt[:, [ten.index(t) for t in h.BVH_12]]
    return goc, j2, p3, ten, vt, b12, fps


def bang_chieu(goc, b12, p3):
    _, _, _, coco = tx.doc_2d(goc + ".2d.json")
    x = coco[:, h.COCO_12, :2]
    w = (np.nan_to_num(coco[:, h.COCO_12, 2]) >= h.NGUONG).astype(float)
    x = np.nan_to_num(x)
    cao = h.cao_nguoi_px(coco)
    cao = np.where(np.isfinite(cao), cao, np.nanmedian(cao))
    dong = []
    for ten, X in (("BVH (sau ep khung)", b12), ("3D tho (3d.json)", p3[:, h.H36M_12])):
        for tk in (False, True):
            px, pc = h.sai_so_chieu(X, x, w, cao, tk)
            dong.append((ten, "tung khung" if tk else "co dinh", px, pc))
    print("\n(a) SAI SO CHIEU LAI (12 khop tin cay >= 0.3; chieu vuong goc co ti le; nguoi cao ~%.0f px)"
          % np.median(cao))
    print("  %-20s %-11s %9s %9s %9s %9s" % ("3D", "camera", "TV px", "p95 px", "TV %cao", "p95 %cao"))
    for ten, cam, px, pc in dong:
        print("  %-20s %-11s %9.1f %9.1f %9.2f %9.2f" % (ten, cam, np.median(px), np.percentile(px, 95),
                                                         np.median(pc), np.percentile(pc, 95)))


def bang_rung(goc, p3, b12, fps, cao):
    import nang_3d
    tho = os.path.join(tempfile.gettempdir(), "xuong_video_tho.3d.json")
    p_tho, _ = nang_3d.nang(goc + ".2d.json", tho, cao, 1e9)  # 1e9 Hz = khong loc
    print("\n(b) DO RUNG: gia toc khop p95 (m/s^2), 12 khop")
    print("  truoc lam muot %.1f | sau lam muot (3d.json) %.1f | BVH %.1f" % (
        h.gia_toc_p95(p_tho[:, h.H36M_12], fps), h.gia_toc_p95(p3[:, h.H36M_12], fps), h.gia_toc_p95(b12, fps)))


def bang_xuong(p3, j2):
    dd = h.do_dai_xuong(p3)
    print("\n(d) DO DAI XUONG 3D truoc ep khung (3d.json): trung vi m / CV%")
    print("  " + " | ".join("%s %.3f/%.1f" % (k, v[0], v[1]) for k, v in dd.items()))
    cv = [v[1] for v in dd.values()]
    print("  CV trung vi %.1f%%, lon nhat %.1f%%" % (np.median(cv), max(cv)))
    dx = h.doi_xung(dd)
    print("\n(e) DOI XUNG T/P (|T-P|/TB %): " + " | ".join("%s %.1f" % kv for kv in dx.items()))
    a, b = h.ti_le_thieu(j2["khung"])
    print("\n(f) KHUNG KHONG CO NGUOI %.1f%% | TIN CAY THAP %.1f%% (tren %d khung)" % (a, b, len(j2["khung"])))


def bang_toc_do(video, cao):
    import do_dang_video
    import nang_3d
    d = tempfile.gettempdir()
    j2, j3 = os.path.join(d, "xuong_toc_do.2d.json"), os.path.join(d, "xuong_toc_do.3d.json")
    t0 = time.time()
    do_dang_video.do_dang(video, j2, 0, do_dang_video.TRONG_SO_MAC_DINH)
    t1 = time.time()
    p, tb = nang_3d.nang(j2, j3, cao)
    t2 = time.time()
    n = len(p)
    print("\n(g) TOC DO (%s, %d khung, tinh ca nap mo hinh): 2D %.1f khung/s | 3D %.0f khung/s (%s) | "
          "tong %.1f khung/s" % (os.path.basename(video), n, n / (t1 - t0), n / (t2 - t1), tb, n / (t2 - t0)))


def bang_dap_an(duong, p3, b12, khung2d):
    da = np.load(duong)["khop"]
    n = min(len(da), len(b12))
    co = np.array([k.get("diem") is not None for k in khung2d[:n]])
    print("\n(h) CA CHUAN (%s, %d khung), mm: MPJPE can goc + 1 xoay chung | + 1 ti le chung | PA-MPJPE" % (
        os.path.basename(duong), n))
    for ten, du in (("BVH", b12), ("3D tho", p3[:, h.H36M_12])):
        print("  %-7s moi khung        %.0f | %.0f | %.0f" % ((ten,) + h.mpjpe(du[:n], da[:n])))
        if 0 < co.sum() < n:
            print("  %-7s khung co YOLO(%d) %.0f | %.0f | %.0f" % ((ten, co.sum()) + h.mpjpe(du[:n][co], da[:n][co])))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("bvh")
    ap.add_argument("--toc-do", default="")
    ap.add_argument("--dap-an", default="")
    ap.add_argument("--cao", type=float, default=1.70)
    a = ap.parse_args()
    goc, j2, p3, ten, vt, b12, fps = nap(a.bvh)
    print("== %s: %d khung, %.2f fps" % (os.path.basename(a.bvh), len(vt), fps))
    bang_chieu(goc, b12, p3)
    bang_rung(goc, p3, b12, fps, a.cao)
    tr, ph = vt[:, ten.index("leftFoot")], vt[:, ten.index("rightFoot")]
    m, p95 = h.truot_chan(tr, ph)
    print("\n(c) TRUOT CHAN (ban chan thap hon, toc do ngang BVH): trung vi %.1f mm/khung, p95 %.1f" % (m, p95))
    bang_xuong(p3, j2)
    if a.toc_do:
        bang_toc_do(a.toc_do, a.cao)
    if a.dap_an:
        bang_dap_an(a.dap_an, p3, b12, j2["khung"])


if __name__ == "__main__":
    main()
