"""Vì sao ban_kinh vai trái 48,4 mm ≠ phải 50,5 mm? Tính lại đúng công thức của _phu_khop.them_khop_cau (đọc, không sửa)
trên (a) mọi đỉnh, (b) chỉ đỉnh có cặp gương, và liệt kê đỉnh KHÔNG có cặp gương dính vùng trộn vai."""
import json
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import nap as N  # noqa: E402
import vung as V  # noqa: E402
from bo_xuong import _phu_da as pd, phu  # noqa: E402

RA = os.environ.get("KIEM_RA") or r"D:\single-person-v4\xuong\_thu\da\kiem_phu"


def main():
    G = N.nap()
    nv = G["nv"]
    q = phu.them_sua_khop(G["x_moi"], None, None, False)       # đúng đầu vào mà them_khop_cau nhận
    kh, Nn = q.khung, len(q.dinh)
    bo_ba = pd.da_bo_ba(q.da)
    luat = phu.luat_khop_mac_dinh(kh)
    chi = np.zeros(kh.so_xuong, bool)
    for l in luat:
        chi |= V.cay_con(kh, kh.vi_tri(l.duoi))
    w_than = pd.tong_theo_dinh(bo_ba, np.where(~chi)[0], Nn)
    ho = {l.duoi: [kh.vi_tri(l.duoi)] + [j for j in range(kh.so_xuong) if kh.cha[j] == kh.vi_tri(l.duoi)
                                          and kh.lop[j] != "chinh"] for l in luat}
    wd = {t: pd.tong_theo_dinh(bo_ba, h, Nn) for t, h in ho.items()}
    tong = sum(wd.values())
    a_idx, b_idx = V.ban_doi_xung(nv)
    co_cap = np.zeros(Nn, bool)
    co_cap[a_idx] = co_cap[b_idx] = True
    co_cap |= np.abs(nv.dinh[:, 0]) <= 1e-4
    kq = {}
    for t in ("upper_arm.L", "upper_arm.R"):
        a = w_than * wd[t] / np.where(tong > 0, tong, 1.0)
        nh = np.minimum(wd[t], a)
        _, _, r = pd.mui(kh, q.dinh, kh.vi_tri(t))
        bk = lambda m: float((r * nh)[m].sum() / nh[m].sum() * 1000)  # noqa: E731
        le = np.nonzero((nh > 0) & ~co_cap)[0]
        kq[t] = {"ban_kinh_mm_moi_dinh": bk(np.ones(Nn, bool)), "ban_kinh_mm_chi_dinh_co_cap": bk(co_cap),
                 "so_dinh_vung_tron": int((nh > 0).sum()), "so_dinh_vung_tron_khong_cap": int(len(le)),
                 "tong_nhuong_khong_cap / tong": float(nh[le].sum() / nh.sum()),
                 "toa_do_dinh_khong_cap_mau": nv.dinh[le[:8]].round(4).tolist()}
    le_all = np.nonzero(~co_cap)[0]
    kq["dinh_khong_cap_theo_vung_z"] = np.histogram(nv.dinh[le_all, 2], bins=[0, 0.5, 1.0, 1.3, 1.5, 2.0])[0].tolist()
    kq["dinh_khong_cap_x>0 / x<0"] = [int((nv.dinh[le_all, 0] > 0).sum()), int((nv.dinh[le_all, 0] < 0).sum())]
    print(json.dumps(kq, ensure_ascii=False, indent=1))
    with open(os.path.join(RA, "guong2.json"), "w", encoding="utf-8") as f:
        json.dump(kq, f, ensure_ascii=False, indent=1)


if __name__ == "__main__":
    main()
