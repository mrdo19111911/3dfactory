"""Tách phần do XƯƠNG PHỤ ở vai: vai 90°/150° × {không chia đòn, chia 1/3 cho xương đòn} × {lbs, cu, moi} × {k0, k4}.
Chia đòn: xương đòn (VRM Shoulder) xoay G/3 quanh cùng trục thế giới, cánh tay xoay thêm 2G/3 → tổng vẫn G."""
import json
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import nap as N  # noqa: E402
import tu_the as TT  # noqa: E402
from do import Vung, do  # noqa: E402
from bo_xuong import dong_hoc as dh  # noqa: E402

RA = os.environ.get("KIEM_RA") or r"D:\single-person-v4\xuong\_thu\da\kiem_phu"


def tao_vai(kh, goc, chia_don):
    cd = N.kieu_moi.chuyen_dong_nghi(kh, 1, 30.0, f"vai_{goc}_{chia_don}")
    for ben in ("left", "right"):
        d = TT._dau(kh, ben + "LowerArm") - TT._dau(kh, ben + "UpperArm")
        g0 = np.degrees(np.arccos(np.clip(-d[2] / np.linalg.norm(d), -1, 1)))
        truc, G = np.cross(d, TT.LEN), goc - g0
        if chia_don:
            TT._dat(kh, cd, ben + "Shoulder", truc, G / 3)
            TT._dat(kh, cd, ben + "UpperArm", truc, 2 * G / 3)
        else:
            TT._dat(kh, cd, ben + "UpperArm", truc, G)
    return cd


def main():
    G = N.nap()
    nv = G["nv"]
    kq = {}
    for goc in (90, 150):
        vg = Vung(nv, f"vai_{goc}")
        vgR = Vung(nv, f"vai_{goc}", "right")
        for chia in (False, True):
            cd = tao_vai(nv.khung, goc, chia)
            W = dh.the_gioi(nv.khung, cd)[0]
            ten = f"vai_{goc}_{'chia13' if chia else 'khong_chia'}"
            dong = {"goc_do_lai": TT.goc_kiem(nv.khung, W, f"vai_{goc}")}
            for k in (0, 4):
                x_lbs = N.bien_dang(G, "lbs", cd, k)
                for pa in ("lbs", "cu", "moi"):
                    x = x_lbs if pa == "lbs" else N.bien_dang(G, pa, cd, k)
                    s = do(nv, vg, cd, x, x_lbs)
                    s.pop("_mask")
                    dong[f"{pa}_k{k}"] = s
                    sR = do(nv, vgR, cd, x, x_lbs)
                    sR.pop("_mask")
                    dong[f"{pa}_k{k}_R"] = sR
            kq[ten] = dong
            print(ten, f"góc {dong['goc_do_lai']:.1f}", "  ".join(
                f"{pa}: V={dong[pa + '_k4']['V']:.3f} lat={dong[pa + '_k4']['lat']} xu={dong[pa + '_k4']['xuyen']} "
                f"g2={dong[pa + '_k4']['gian2']} b05={dong[pa + '_k4']['bep05']} cmax={dong[pa + '_k4']['canh_max']:.2f} "
                f"loi={dong[pa + '_k4']['loiR']:.1f} dx={dong[pa + '_k4']['doi_xung_mm']:.2f}"
                for pa in ("lbs", "cu", "moi")), flush=True)
    with open(os.path.join(RA, "vai.json"), "w", encoding="utf-8") as f:
        json.dump(kq, f, ensure_ascii=False, indent=1)


if __name__ == "__main__":
    main()
