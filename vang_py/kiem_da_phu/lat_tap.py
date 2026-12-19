"""Vòng 2: lời khai "LBS thuần cũng lật đúng các tam giác đó khi đi bộ" — so TẬP chỉ số tam giác lật (bên trái và
phải) của LBS thuần và bản có phụ ở từng khung. Thước lật như vòng 1 (xương trội của da GỐC)."""
import json
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import nap as N  # noqa: E402
import thuoc as T  # noqa: E402
import vung as V  # noqa: E402
from bo_xuong import dong_hoc as dh, dong_tac  # noqa: E402

RA = os.environ.get("KIEM_RA") or r"D:\single-person-v4\xuong\_thu\da\kiem_phu"


def main():
    G = N.nap()
    nv = G["nv"]
    cd = dong_tac.di_bo(nv.khung)
    M = dh.the_gioi(nv.khung, cd) @ np.linalg.inv(nv.khung.nghi)[None]
    n0 = T.phap_tuyen(nv.dinh, nv.tam)
    cx = nv.dinh[nv.tam].mean(1)[:, 0]
    ra = {"khung": []}
    for f in range(cd.so_khung):
        Rt = V.R_troi(nv, M[f])[nv.tam].mean(1)
        tap = {}
        for pa in ("lbs", "moi"):
            lat = T.dem_lat(n0, T.phap_tuyen(N.bien_dang(G, pa, cd, 4, f), nv.tam), Rt)
            tap[pa] = {b: sorted(np.nonzero(lat & ((cx > 0.02) if b == "L" else (cx < -0.02)))[0].tolist()) for b in "LR"}
        m, l = set(tap["moi"]["L"]), set(tap["lbs"]["L"])
        ra["khung"].append({"moi_L": tap["moi"]["L"], "moi_R": tap["moi"]["R"], "lbs_L_so": len(l),
                            "lbs_R_so": len(tap["lbs"]["R"]), "moi_L_thuoc_lbs_L": m <= l, "moi_L_ngoai_lbs": sorted(m - l)})
    tat = sorted({t for k in ra["khung"] for t in k["moi_L"]})
    ra["moi_L_hop"] = tat
    ra["toa_do_moi_L"] = nv.dinh[nv.tam[tat]].mean(1).round(3).tolist() if tat else []
    ra["moi_L_luon_thuoc_lbs_L"] = all(k["moi_L_thuoc_lbs_L"] for k in ra["khung"])
    print(json.dumps({k: v for k, v in ra.items() if k != "khung"}, ensure_ascii=False))
    for f, k in enumerate(ra["khung"][:32:4]):
        print(f * 4, k["moi_L"], k["moi_R"], "lbs L/R", k["lbs_L_so"], k["lbs_R_so"], "ngoài LBS:", k["moi_L_ngoai_lbs"])
    with open(os.path.join(RA, "lat_tap.json"), "w", encoding="utf-8") as fp:
        json.dump(ra, fp, ensure_ascii=False, indent=1)


if __name__ == "__main__":
    main()
