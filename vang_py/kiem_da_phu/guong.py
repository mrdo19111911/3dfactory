"""Tìm nguồn lệch trái/phải của xương sửa khớp cầu vai.
1) Da GỐC (nv, chưa phụ) đã lệch trái/phải ở đâu, bao nhiêu (theo xương, gần vai).
2) Thí nghiệm quyết định: làm da gốc ĐỐI XỨNG (chép bên trái sang phải qua gương) rồi chạy them_sua_khop (gói thật,
   không sửa) → xương upper_arm.L_khop* có còn lệch ảnh gương của upper_arm.R_khop* không.
"""
import json
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import nap as N  # noqa: E402
import vung as V  # noqa: E402
from bo_xuong import phu  # noqa: E402

RA = os.environ.get("KIEM_RA") or r"D:\single-person-v4\xuong\_thu\da\kiem_phu"


def doi_ten(t):
    return t.replace(".L", ".#").replace(".R", ".L").replace(".#", ".R")


def w_day(nv):
    W = np.zeros((len(nv.dinh), nv.khung.so_xuong))
    for k in range(nv.da.chi_so.shape[1]):
        np.add.at(W, (np.arange(len(nv.dinh)), nv.da.chi_so[:, k]), nv.da.trong_so[:, k].astype(np.float64))
    return W


def hoan_vi(kh):
    return np.array([kh.vi_tri(doi_ten(t)) if doi_ten(t) in kh.ten else i for i, t in enumerate(kh.ten)])


def lech_da(nv, a, b, pv):
    W = w_day(nv)
    D = np.abs(W[a] - W[b][:, pv])                      # trái so với ảnh gương của phải
    theo_xuong = {nv.khung.ten[j]: float(D[:, j].max()) for j in range(nv.khung.so_xuong) if D[:, j].max() > 1e-4}
    v = a[D.max(1) > 0.01]
    return theo_xuong, v, W


def doi_xung_hoa(nv, a, b, W, pv):
    """Da mới: đỉnh bên phải b = gương của đỉnh trái a (cột hoán vị); giữ 8 ô lớn nhất."""
    W2 = W.copy()
    W2[b] = W[a][:, pv]
    thu = np.argsort(-W2, axis=1, kind="stable")[:, :8]
    w = np.take_along_axis(W2, thu, 1)
    w /= w.sum(1, keepdims=True)
    return type(nv)(nv.dinh, nv.tam, nv.khung, type(nv.da)(thu.astype(np.int32), w.astype(np.float32)), dict(nv.hinh),
                    dict(nv.meta))


def so_sua(p, a, b):
    kh = p.khung
    pv = hoan_vi(kh)
    W = w_day(p)
    ra = {}
    for luat in kh.meta["phu"]["sua"]:
        if ".L" not in luat["duoi"]:
            continue
        for t in luat["ten"]:
            i = kh.vi_tri(t)
            so = int(t.rsplit("khop", 1)[-1].rsplit("sua", 1)[-1])
            # múi ±X đổi chỗ qua gương: múi 1 ↔ 3 trong cùng vòng (xem luat.json: trục Y lệch 180°)
            so_r = so if so % 2 == 0 else (so + 2 if (so - 1) % 4 == 0 else so - 2)
            j = kh.vi_tri(doi_ten(t).rsplit("khop", 1)[0] + "khop" + str(so_r)) if "khop" in t else \
                kh.vi_tri(doi_ten(t).rsplit("sua", 1)[0] + "sua" + str(so_r))
            ra[t] = round(float(np.abs(W[a, i] - W[b, j]).max()), 6)
        lr = [l for l in kh.meta["phu"]["sua"] if l["duoi"] == doi_ten(luat["duoi"])][0]
        ra[luat["duoi"] + "|ban_kinh_mm L/R"] = [luat["ban_kinh"] * 1000, lr["ban_kinh"] * 1000]
        ra[luat["duoi"] + "|bang_k L-R max"] = float(np.abs(np.array(luat["bang_k"]) - np.array(lr["bang_k"])[:, [0, 7, 6, 5, 4, 3, 2, 1]]).max())
        ra[luat["duoi"] + "|bang_k L-R (psi->-psi) / (psi->pi-psi)"] = [
            float(np.abs(np.array(luat["bang_k"]) - np.array(lr["bang_k"])[:, [0, 7, 6, 5, 4, 3, 2, 1]]).max()),
            float(np.abs(np.array(luat["bang_k"]) - np.array(lr["bang_k"])[:, [4, 3, 2, 1, 0, 7, 6, 5]]).max())]
    return ra


def main():
    G = N.nap()
    nv = G["nv"]
    a, b = V.ban_doi_xung(nv)
    pv = hoan_vi(nv.khung)
    lx, v_lech, W = lech_da(nv, a, b, pv)
    kh = nv.khung
    c = {s: kh.nghi[kh.vi_tri(kh.ten_vrm["left" + s]), :3, 3] for s in ("UpperArm", "UpperLeg", "LowerArm")}
    kq = {"da_goc_lech_theo_xuong": lx, "so_dinh_lech_w>0.01": int(len(v_lech)),
          "dinh_lech_gan_vai_<0.18m": int((np.linalg.norm(nv.dinh[v_lech] - c["UpperArm"], axis=1) < 0.18).sum()),
          "dinh_lech_gan_hang_<0.22m": int((np.linalg.norm(nv.dinh[v_lech] - c["UpperLeg"], axis=1) < 0.22).sum()),
          "toa_do_dinh_lech_mau": nv.dinh[v_lech[:10]].round(3).tolist(),
          "dau_xuong_lech_guong_mm": {t: float(np.linalg.norm(kh.nghi[i, :3, 3] * [-1, 1, 1] -
                                                              kh.nghi[pv[i], :3, 3]) * 1000)
                                      for i, t in enumerate(kh.ten) if ".L" in t and
                                      np.linalg.norm(kh.nghi[i, :3, 3] * [-1, 1, 1] - kh.nghi[pv[i], :3, 3]) > 1e-6},
          "dinh_khong_co_cap_guong": int((nv.dinh[:, 0] > 1e-4).sum() - len(a))}
    kq["sua_that"] = so_sua(G["moi"], a, b)
    nv_dx = doi_xung_hoa(nv, a, b, W, pv)
    kq["da_dx_lech_lai"] = len(lech_da(nv_dx, a, b, pv)[0])
    kq["sua_tren_da_doi_xung"] = so_sua(phu.them_sua_khop(phu.them_xoan(nv_dx)), a, b)
    with open(os.path.join(RA, "guong.json"), "w", encoding="utf-8") as f:
        json.dump(kq, f, ensure_ascii=False, indent=1)
    print(json.dumps(kq, ensure_ascii=False, indent=1))


if __name__ == "__main__":
    main()
