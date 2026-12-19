"""Đo lại độc lập: mọi tư thế × {lbs, cu, moi} × {k=0, k=4}. Ghi JSON + npz (ảnh) vào xuong/_thu/da/kiem_phu/.
Chạy (từ D:\\single-person-v4, env chuẩn): python xuong/vang_py/kiem_da_phu/chay.py
"""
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
ANH = ("khuyu_120", "goi_120", "hang_90", "vai_150")


def main():
    G = N.nap()
    nv = G["nv"]
    kq = {"giay_xoan": G["giay_xoan"], "giay_sua": G["giay_sua"], "tu_the": {}}
    luu = {}
    for ten in TT.TU_THE:
        cd = TT.tao(nv.khung, ten, N.kieu_moi.chuyen_dong_nghi)
        W = dh.the_gioi(nv.khung, cd)[0]
        vg = Vung(nv, ten)
        vgR = Vung(nv, ten, "right")
        dong = {"goc_do_lai": TT.goc_kiem(nv.khung, W, ten), "so_tam": len(vg.tam), "so_tam_V": len(vg.tam_V)}
        for k in (0, 4):
            x_lbs = N.bien_dang(G, "lbs", cd, k)
            for pa in ("lbs", "cu", "moi"):
                x = x_lbs if pa == "lbs" else N.bien_dang(G, pa, cd, k)
                s = do(nv, vg, cd, x, x_lbs)
                m = s.pop("_mask")
                dong[f"{pa}_k{k}"] = s
                sR = do(nv, vgR, cd, x, x_lbs)
                sR.pop("_mask")
                dong[f"{pa}_k{k}_R"] = sR
                if ten in ANH and k == 4:
                    luu[f"{ten}|{pa}|x"] = x
                    for t, v in m.items():
                        luu[f"{ten}|{pa}|{t}"] = v
            if ten in ANH:
                luu[f"{ten}|tam"] = vg.tam
                luu[f"{ten}|c1"] = W[nv.khung.vi_tri(nv.khung.ten_vrm[vg.duoi]), :3, 3]
        kq["tu_the"][ten] = dong
        s = dong
        print(f"{ten:10s} góc {s['goc_do_lai']:6.1f}  " + "  ".join(
            f"{pa}: V={s[pa + '_k4']['V']:.3f} lat={s[pa + '_k4']['lat']} xu={s[pa + '_k4']['xuyen']} "
            f"loi={s[pa + '_k4']['loiR']:.1f}" for pa in ("lbs", "cu", "moi")), flush=True)
    luu["dinh0"], luu["tam_all"] = nv.dinh, nv.tam
    np.savez_compressed(os.path.join(RA, "anh_du_lieu.npz"), **luu)
    with open(os.path.join(RA, "so_do.json"), "w", encoding="utf-8") as f:
        json.dump(kq, f, ensure_ascii=False, indent=1)


if __name__ == "__main__":
    main()
