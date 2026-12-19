"""Đợt 13 (đổi cổng da) — golden tư thế `nam_tay` MỚI của cổng (Python dựng độc lập, để Rust đối chiếu):
`xuong/vang/da/tu_the_nam_tay_moi.npz`.

    python xuong/vang_py/_sinh_da_nam_tay_moi.py [--ghi-de]      (từ D:\\single-person-v4, PYTHONPATH=D:/single-person-v4)

Khoá: vao.xoay.nam_tay (ChuyenDong.xoay, hệ XƯƠNG, (x,y,z,w); không đổi trục), vao.xoay.nam_tay_cu (tư thế cũ, tự kiểm),
ra.the_gioi.nam_tay (C4·W, hệ glTF). Tự kiểm: tư thế CŨ dựng lại = `lbs_antonia` (vao.xoay.nam_tay) ≤ 1e-12, nếu không → LOI.
Golden cũ (`lbs_antonia`, `phu*_antonia_f32`, nền v4/v5) KHÔNG sinh lại (chúng đo trên tư thế cũ). Rust đối chiếu:
`xuong-do-da/tests/nam_tay_cai_cong.rs::trung_golden_python`. Dòng cuối `OK`.
"""
from __future__ import annotations

import argparse
import os
import sys
from pathlib import Path

import numpy as np

VP = Path(__file__).resolve().parent
GOC = Path(os.environ.get("SP4_GOC") or VP.parents[1])
sys.path[:0] = [str(VP), str(GOC)]

import chung  # noqa: E402
import _sinh_da_phu_tu_the as TT  # noqa: E402

CA = "tu_the_nam_tay_moi"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--ghi-de", action="store_true")
    a = ap.parse_args()
    if (chung.thu_muc_goc() / "da" / f"{CA}.npz").exists() and not a.ghi_de:
        print(f"{CA}.npz đã có — không ghi đè\nLOI")
        return 1
    from bo_xuong.dong_hoc import the_gioi
    from sinh_da_phu import antonia, tep_nguon_mac_dinh
    kh = antonia().khung
    f = TT.TU_THE_CHUAN.index("nam_tay")
    cd_cu, _ = TT.dung_chuan(kh)
    cd, ghi = TT.dung_chuan(kh, nam_tay_moi=True)
    vang = chung.doc_vang("da", "lbs_antonia")[0]["xoay.nam_tay"]
    lech_cu = float(np.abs(cd_cu.xoay[f] - vang).max())
    if lech_cu > 1e-12:
        print(f"tự kiểm: tư thế cũ lệch lbs_antonia {lech_cu:.3g}\nLOI")
        return 1
    khac = [kh.ten[i] for i in range(kh.so_xuong) if np.any(cd.xoay[f, i] != cd_cu.xoay[f, i])]
    if sorted(khac) != sorted(kh.ten_vrm[b + "Thumb" + d] for b in TT.BEN for d in ("Metacarpal", "Proximal", "Distal")):
        print(f"xương đổi khác 6 xương ngón cái: {khac}\nLOI")
        return 1
    W = chung.doi_truc_ma_tran(the_gioi(kh, cd)[f])
    nguon = [VP / "_sinh_da_nam_tay_moi.py", VP / "_sinh_da_phu_tu_the.py", VP / "sinh_da_phu.py", VP / "chung.py",
             GOC / "bo_xuong" / "dong_hoc.py", tep_nguon_mac_dinh()]
    mt = chung.mo_ta_chuan("python xuong/vang_py/_sinh_da_nam_tay_moi.py", nguon)
    mt.update(tu_the={"nam_tay": ghi["nam_tay"]}, tu_kiem_cu_vs_lbs_antonia=lech_cu,
              ghi_chu="ngón cái theo trục bảng xuong-dong/src/gioi_han.rs (TT.GOC_CAI_MOI); 4 ngón dài như cũ")
    p = chung.ghi_vang("da", CA, {"xoay.nam_tay": cd.xoay[f], "xoay.nam_tay_cu": cd_cu.xoay[f]}, {"the_gioi.nam_tay": W}, mt)
    print(f"{p.name}: 6 xương ngón cái đổi; tự kiểm tư thế cũ {lech_cu:.1e}\nOK")
    return 0


if __name__ == "__main__":
    sys.exit(main())
