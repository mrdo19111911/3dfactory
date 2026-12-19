"""Kiểm LUẬT + tất định + thời gian + nghỉ + so gương trái/phải của xương sửa (gói mới). Ghi luat.json."""
import hashlib
import json
import os
import sys
import time

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import nap as N  # noqa: E402
import vung as V  # noqa: E402
from bo_xuong import phu  # noqa: E402

RA = os.environ.get("KIEM_RA") or r"D:\single-person-v4\xuong\_thu\da\kiem_phu"
S = np.diag([-1.0, 1.0, 1.0])


def bam(p):
    h = hashlib.md5()
    for a in (p.da.chi_so, p.da.trong_so, p.khung.nghi, p.khung.dai):
        h.update(np.ascontiguousarray(a).tobytes())
    h.update(json.dumps(p.khung.meta.get("phu"), sort_keys=True).encode())
    return h.hexdigest()


def cot(p, j):
    """(N,) trọng số của xương j."""
    return (p.da.trong_so.astype(np.float64) * (p.da.chi_so == j)).sum(1)


def so_guong(p, nv):
    kh, ra = p.khung, []
    a, b = V.ban_doi_xung(nv)
    for i, t in enumerate(kh.ten):
        if kh.lop[i] != "sua" or ".L" not in t:
            continue
        tr = t.replace(".L", ".R")
        nhom = t.rsplit("_", 1)[0]
        Mi = kh.nghi[i]
        # ứng viên bên phải: cùng nhóm, cùng vòng (cùng phần góc) — chọn theo hướng Y gương gần nhất
        ung = [j for j, u in enumerate(kh.ten) if u.startswith(nhom.replace(".L", ".R")) and kh.lop[j] == "sua"]
        j = max(ung, key=lambda j: (S @ kh.nghi[j, :3, 1]) @ Mi[:3, 1] - 10 * abs(kh.dai[j] - kh.dai[i])
                - 10 * abs(int(kh.ten[j].rsplit("khop", 1)[-1].rsplit("sua", 1)[-1]) - 1 - (int(t.rsplit("khop", 1)[-1].rsplit("sua", 1)[-1]) - 1)) // 4)
        dp = np.linalg.norm(S @ kh.nghi[j, :3, 3] - Mi[:3, 3]) * 1000
        dy = np.degrees(np.arccos(np.clip((S @ kh.nghi[j, :3, 1]) @ Mi[:3, 1], -1, 1)))
        wl, wr = cot(p, i), cot(p, j)
        dw = float(np.abs(wl[a] - wr[b]).max())
        ra.append({"L": t, "R_cung_huong": kh.ten[j], "R_cung_ten": tr, "lech_dau_mm": float(dp),
                   "lech_truc_Y_do": float(dy), "lech_trong_so_max": dw, "tong_w_L": float(wl.sum()),
                   "tong_w_R": float(wr.sum())})
    return ra


def main():
    G = N.nap()
    nv, p = G["nv"], G["moi"]
    kh = p.khung
    lop = {l: kh.lop.count(l) for l in set(kh.lop)}
    sua = kh.meta["phu"]["sua"]
    K = np.array([np.abs(np.array(l["bang_k"])).max() for l in sua])
    kq = {"so_xuong": kh.so_xuong, "theo_lop": lop,
          "luat": [{"duoi": l["duoi"], "kieu": l.get("kieu", "ban_le"), "so": len(l["ten"]), "phan": l["phan"],
                    "rong_tren_r": l["rong"] / l["ban_kinh"], "ban_kinh_mm": l["ban_kinh"] * 1000,
                    "K_max": float(np.abs(np.array(l["bang_k"])).max()), "bang_k": l["bang_k"]} for l in sua],
          "K_max_tat_ca": float(K.max())}
    tg = []
    for _ in range(3):
        t = time.perf_counter()
        p2 = phu.them_sua_khop(G["x_moi"])
        tg.append(time.perf_counter() - t)
    kq["giay_them_sua_khop"] = tg
    kq["tat_dinh"] = {"bam_1": bam(p), "bam_2": bam(p2), "trung_bit": bam(p) == bam(p2)}
    ts = p.da.trong_so.astype(np.float64).sum(1)
    kq["tong_trong_so_lech_max"] = float(np.abs(ts - 1).max())
    cd = N.cd_nghi(nv.khung)
    for pa in ("lbs", "cu", "moi"):
        for k in (0, 4):
            x = N.bien_dang(G, pa, cd, k)
            kq[f"nghi_{pa}_k{k}_lech_m"] = float(np.abs(x - nv.dinh).max())
    a, b = V.ban_doi_xung(nv)
    kq["dinh_co_cap_guong"] = [int(len(a)), int((nv.dinh[:, 0] > 1e-4).sum())]
    kq["guong_nv_goc_lech_w"] = float(max(np.abs(cot(nv, i)[a] - cot(nv, nv.khung.vi_tri(t.replace(".L", ".R")))[b]).max()
                                          for i, t in enumerate(nv.khung.ten) if ".L" in t))
    kq["guong_sua"] = so_guong(p, nv)
    with open(os.path.join(RA, "luat.json"), "w", encoding="utf-8") as f:
        json.dump(kq, f, ensure_ascii=False, indent=1)
    print(json.dumps({k: v for k, v in kq.items() if k not in ("luat", "guong_sua")}, ensure_ascii=False, indent=1))
    for l in kq["luat"]:
        print(l["duoi"], l["kieu"], l["so"], l["phan"][::4], round(l["rong_tren_r"], 3), round(l["ban_kinh_mm"], 1),
              round(l["K_max"], 4))
    for g in kq["guong_sua"]:
        print({k: (round(v, 6) if isinstance(v, float) else v) for k, v in g.items()})


if __name__ == "__main__":
    main()
