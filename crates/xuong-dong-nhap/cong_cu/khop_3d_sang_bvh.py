"""Khop 3D (JSON cua nang_3d) -> BVH ten xuong VRM, doc duoc bang `xuong-dong-nhap` (bvh_doc + bvh_sang_cd).

Cach goi:  python khop_3d_sang_bvh.py <3d.json> <ra.bvh> [--de]

Quy uoc (giong fbx_sang_bvh.py; nhap lai bang bvh_sang_cd(&b, 1.0, DoiTruc::GiuNguyen)):
  * Don vi met; Y len; nguoi nhin +Z; trai nguoi +X.
  * Tu the nghi: CHU T (xem bvh_khung_xuong.py). He khop luc nghi trung truc the gioi.
  * Xoay: CHANNELS 'Zrotation Xrotation Yrotation' (R = Rz.Rx.Ry), do; xoay cuc bo = D_cha^T . D_con.
  * Goc 'hips' 6 kenh (vi tri tuyet doi), con lai 3 kenh.
  * Ten xuong VRM: hips spine chest neck head, left/right Shoulder UpperArm LowerArm Hand,
    left/right UpperLeg LowerLeg Foot (tra_ten cua ten_xuong.rs nhan thang).
"""
import argparse
import json
import os
import sys

import numpy as np

import bvh_khung_xuong as kx


def euler_zxy(r):
    """R [T,3,3] = Rz(a).Rx(b).Ry(c) -> [T,3] (a, b, c) do, da go buoc nhay 360."""
    b = np.arcsin(np.clip(r[:, 2, 1], -1, 1))
    c = np.arctan2(-r[:, 2, 0], r[:, 2, 2])
    a = np.arctan2(-r[:, 0, 1], r[:, 1, 1])
    g = np.stack([a, b, c], axis=-1)
    return np.degrees(np.unwrap(g, axis=0))


def so(x):
    return "%.6f" % x if abs(x) > 5e-7 else "0"


def tieu_de(ds):
    con = {i: [j for j, x in enumerate(ds) if x[1] == i] for i in range(len(ds))}
    d = ["HIERARCHY"]

    def viet(i, sau):
        tab = "  " * sau
        ten, cha, off, end = ds[i]
        d.append("%s%s %s" % (tab, "ROOT" if cha is None else "JOINT", ten))
        d.append(tab + "{")
        d.append("%s  OFFSET %s" % (tab, " ".join(so(v) for v in off)))
        if cha is None:
            d.append(tab + "  CHANNELS 6 Xposition Yposition Zposition Zrotation Xrotation Yrotation")
        else:
            d.append(tab + "  CHANNELS 3 Zrotation Xrotation Yrotation")
        for j in con[i]:
            viet(j, sau + 1)
        if not con[i]:
            e = end if end is not None else off * 0.2 + 1e-3 * kx.Y
            d.extend([tab + "  End Site", tab + "  {", "%s    OFFSET %s" % (tab, " ".join(so(v) for v in e)),
                      tab + "  }"])
        d.append(tab + "}")

    viet(0, 0)
    return d


def doc_3d(duong):
    with open(duong, encoding="utf-8") as f:
        j = json.load(f)
    ten = j["ten_khop"]
    thieu = [t for t in kx.CAN if t not in ten]
    if thieu:
        raise ValueError("3d.json thieu khop: " + ", ".join(thieu))
    p = np.asarray(j["khung"], dtype=float)[:, [ten.index(t) for t in kx.CAN]]
    if p.ndim != 3 or not np.isfinite(p).all():
        raise ValueError("khung 3D khong hop le (NaN/sai kich thuoc)")
    return float(j.get("fps") or 30.0), p


def chuyen(duong_vao, duong_ra):
    fps, p = doc_3d(duong_vao)
    d = kx.diem_dan_xuat(p)
    dd = kx.do_dai(d)
    ds = kx.khung_nghi(dd)
    D = kx.xoay_the_gioi(d, ds)  # [T, nb, 3, 3]
    cot = [d["hong_giua"]]
    for i, (_, cha, _, _) in enumerate(ds):
        cuc_bo = D[:, i] if cha is None else np.swapaxes(D[:, cha], 1, 2) @ D[:, i]
        cot.append(euler_zxy(cuc_bo))
    du_lieu = np.concatenate(cot, axis=1)
    van = tieu_de(ds) + ["MOTION", "Frames: %d" % len(p), "Frame Time: %.8f" % (1.0 / fps)]
    van += [" ".join(so(v) for v in hang) for hang in du_lieu]
    with open(duong_ra, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(van) + "\n")
    return dd, len(p), len(ds)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("vao")
    ap.add_argument("ra")
    ap.add_argument("--de", action="store_true", help="cho ghi de file ra")
    a = ap.parse_args()
    if os.path.exists(a.ra) and not a.de:
        sys.exit("file ra da ton tai (dung --de): " + a.ra)
    dd, n, nb = chuyen(a.vao, a.ra)
    print("Xong %d khung, %d xuong, cao uoc %.3f m -> %s" % (n, nb, dd["cao"], a.ra))


if __name__ == "__main__":
    main()
