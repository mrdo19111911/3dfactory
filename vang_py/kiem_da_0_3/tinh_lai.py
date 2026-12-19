"""Kiểm DA-0.3 việc 3: tính lại độc lập từ vao.* của golden, so với ra.*. Chạy: python tinh_lai.py [tư_thế ...]
Không import code tác giả / bo_xuong; chỉ numpy + hinh.py + vung.py cùng thư mục."""
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import hinh  # noqa: E402
import vung  # noqa: E402

DA = Path(__file__).resolve().parents[2] / "vang" / "da"
MAC_DINH = ["khuyu_gap_90", "khuyu_tn_tong70", "dui_90", "tay_cao_150", "co_cui_40"]
lech = {}


def ghi(ten, a, b, tuong_doi=False):
    a, b = np.asarray(a, float).ravel(), np.asarray(b, float).ravel()
    if a.shape != b.shape:
        d = float("inf")
    elif np.isnan(a).all() and np.isnan(b).all():
        d = 0.0
    else:
        d = float(np.nanmax(np.abs(a - b) / (np.abs(b) if tuong_doi else 1)))
    lech[ten] = max(lech.get(ten, 0.0), d)
    return d


def kiem(ten):
    z = dict(np.load(DA / f"do_{ten}.npz", allow_pickle=False))
    p, tam = z["vao.dinh_nghi"], z["vao.tam"]
    nhom = sorted({k.split(".")[2] for k in z if k.startswith("vao.nhom.")})
    for bien in ("tat", "bat"):
        kh = {k: z[f"vao.{bien}.khung.{k}"] for k in ("cha", "lop", "nghi", "dai")}
        da = (z[f"vao.{bien}.da.con_tro"], z[f"vao.{bien}.da.xuong"], z[f"vao.{bien}.da.trong_so"])
        M = z[f"vao.{bien}.ma_tran_da"]
        x = hinh.lbs_csr(p, *da, M)
        ghi("lbs_m", x, z[f"vao.{bien}.dinh_moi"])
        x = z[f"vao.{bien}.dinh_moi"]
        R = hinh.xoay_dinh(len(p), *da, M)
        for g in nhom:
            pre, chon = f"ra.{bien}.nhom.{g}.", z[f"vao.nhom.{g}.tam"]
            t = tam[chon]
            lat, dt, canh = hinh.lat_gian(p, x, t, R)
            for k, m in (("lat", lat), ("bep", dt < 0.5), ("gian", dt > 2)):
                ghi("dem_" + k, m.sum(), z[pre + k]); ghi("mat_na_" + k, m, z[pre + "mat_na_" + k])
            ghi("ti_le_dt_tuong_doi", dt, z[pre + "ti_le_dien_tich"], True)
            ghi("ti_le_canh_tuong_doi", canh, z[pre + "ti_le_canh"], True)
            ghi("canh_min_max", [canh.min(), canh.max()], [z[pre + "canh_min"][0], z[pre + "canh_max"][0]])
            c0 = chon[hinh.cap_xuyen(p, t)]
            c1 = chon[hinh.cap_xuyen(x, t)]
            k1 = {tuple(sorted(c)) for c in c1}
            ghi("xuyen_tap_moi", len(k1 ^ {tuple(c) for c in z[pre + "xuyen_moi"]}), 0)
            ghi("xuyen_tap_nghi", len({tuple(sorted(c)) for c in c0} ^ {tuple(c) for c in z[f"ra.nhom.{g}.xuyen_nghi"]}), 0)
            ghi("xuyen_them(hieu_so)", len(c1) - len(c0), z[pre + "xuyen_them"])
            print(f"  {ten} {bien} {g}: T={len(t)} xuyen moi {len(c1)} nghi {len(c0)}; hieu so {len(c1)-len(c0)}, "
                  f"hieu tap {len(k1 - {tuple(sorted(c)) for c in c0})}")
            g0, nh0 = hinh.nhi_dien(p, t)
            g1, nh1 = hinh.nhi_dien(x, t)
            nep = sorted(k for k in g1 if g1[k] > 60 and g0[k] < 30)
            ghi("nep_dem", len(nep), z[pre + "nep_moi"])
            ghi("nep_canh_tap", len(set(nep) ^ {tuple(c) for c in z[pre + "nep_canh"]}), 0)
            ghi("nhi_dien_max", max(g1.values()), z[pre + "nhi_dien_max"])
            if nh0 or nh1:
                print("   canh >2 tam giac:", nh0, nh1)
            i = int(z[f"vao.nhom.{g}.xuong"][0])
            c_n, c_m = z[f"vao.nhom.{g}.tam_khop_nghi"], z["vao.bat.the_gioi"][i, :3, 3]
            dv = np.unique(t)
            r0, r1 = np.linalg.norm(p[dv] - c_n, axis=1), np.linalg.norm(x[dv] - c_m, axis=1)
            gan = r0 < 0.07
            lo = [(r1[gan] - r0[gan]).max() * 1e3, (r1[gan] - r0[gan]).min() * 1e3] if gan.any() else [np.nan] * 2
            ghi("loi_lom_mm", lo, [z[pre + "loi_mm"][0], z[pre + "lom_mm"][0]])
            ghi("cung_ten_xuong_tat_bat", z["vao.tat.khung.ten"][i] != z["vao.bat.khung.ten"][i], 0)
        dvl, doi = z["vao.dinh_lech_tp"], z["vao.doi_xung"]
        ghi("lech_tp_mm", np.linalg.norm(x[doi[dvl]] * [-1, 1, 1] - x[dvl], axis=1).max() * 1e3, z[f"ra.{bien}.lech_tp_mm"])
        for k in [k for k in z if k.startswith(f"vao.vung.") and k.endswith(f".{bien}.tam")]:
            v = k.split(".")[2]
            i, tu, den = (z[f"vao.vung.{v}.{bien}.{s}"][0] for s in ("xuong", "tu", "den"))
            tt = vung.tam_doan(p, tam, kh, da, int(i), tu, den)
            ghi("vung_tap_tam", len(set(tt) ^ set(z[k])), 0)
            (v0, n0), (v1, _) = hinh.the_tich(p, tam[tt]), hinh.the_tich(x, tam[tt])
            d = ghi("V_tuong_doi", v1 / v0, z[f"ra.{bien}.vung.{v}.V"], True)
            print(f"  {ten} {bien} vung {v}: V {v1/v0:.6f} (golden {z[f'ra.{bien}.vung.{v}.V'][0]:.6f}, lech {d:.1e}), {n0} vong bien")
        for k in [k for k in z if k.startswith("vao.ban_kinh.") and k.endswith(f".{bien}.xuong")]:
            r = k.split(".")[2]
            i = int(z[k][0])
            r0, dv, lat = vung.ban_kinh_min(p, p, kh, da, i)
            r1, _, _ = vung.ban_kinh_min(p, x, kh, da, i)
            ghi("ban_kinh_dinh_lat", (not np.array_equal(dv, z[f"vao.ban_kinh.{r}.{bien}.dinh"])) +
                (not np.array_equal(lat, z[f"vao.ban_kinh.{r}.{bien}.lat"])), 0)
            ghi("r0_r1_tuong_doi", [r0, r1], [z[f"ra.{bien}.ban_kinh.{r}.r0"][0], z[f"ra.{bien}.ban_kinh.{r}.r1"][0]], True)


if __name__ == "__main__":
    for ten in sys.argv[1:] or MAC_DINH:
        kiem(ten)
    for k, v in lech.items():
        print(f"{k:28s} {v:.3e}")
