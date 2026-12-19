"""Đi bộ: đếm tam giác lật theo TỪNG BÊN, từng khung (thước riêng: xoay kỳ vọng = xương trội của da GỐC).
Thêm: tam giác lật nằm ở đâu, xương nào trội trên da có phụ; so trái ở khung f với phải ở khung f + F/2."""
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
    nv, p = G["nv"], G["moi"]
    kh = nv.khung
    cd = dong_tac.di_bo(kh)
    F = cd.so_khung
    W = dh.the_gioi(kh, cd)
    M = W @ np.linalg.inv(kh.nghi)[None]
    n0 = T.phap_tuyen(nv.dinh, nv.tam)
    ben = {b: nv.dinh[nv.tam].mean(1)[:, 0] * (1 if b == "L" else -1) > 0.02 for b in "LR"}
    kq = {"F": F}
    for pa in ("lbs", "cu", "moi"):
        for k in (0, 4):
            dem = {"L": [], "R": []}
            vi_tri = []
            for f in range(F):
                x = N.bien_dang(G, pa, cd, k, f)
                Rt = V.R_troi(nv, M[f])[nv.tam].mean(1)
                lat = T.dem_lat(n0, T.phap_tuyen(x, nv.tam), Rt)
                for b in "LR":
                    dem[b].append(int((lat & ben[b]).sum()))
                vi_tri += list(np.nonzero(lat)[0])
            kq[f"{pa}_k{k}"] = dem
            print(pa, k, "L", dem["L"], "\n        R", dem["R"], flush=True)
            if pa == "moi":
                ids = np.unique(vi_tri)
                kq[f"{pa}_k{k}_tam_lat"] = ids.tolist()
    # xương trội (da có phụ) của tam giác lật ở bản mới
    ids = np.array(kq["moi_k4_tam_lat"] or kq["moi_k0_tam_lat"], int)
    if len(ids):
        k4 = N.cat_k(p, 4)
        tro = k4.da.chi_so[nv.tam[ids], 0]
        kq["xuong_troi_tam_lat_moi"] = sorted({p.khung.ten[j] for j in tro.ravel()})
        kq["tam_lat_toa_do"] = nv.dinh[nv.tam[ids]].mean(1).round(3).tolist()
        print("xương trội:", kq["xuong_troi_tam_lat_moi"])
        print("toạ độ:", kq["tam_lat_toa_do"][:12])
    h = F // 2
    kq["L_f_vs_R_f+F/2_moi_k4"] = [kq["moi_k4"]["L"][f] - kq["moi_k4"]["R"][(f + h) % F] for f in range(F)]
    print("L(f) - R(f+F/2):", kq["L_f_vs_R_f+F/2_moi_k4"])
    with open(os.path.join(RA, "di_bo.json"), "w", encoding="utf-8") as fp:
        json.dump(kq, fp, ensure_ascii=False, indent=1)


if __name__ == "__main__":
    main()
