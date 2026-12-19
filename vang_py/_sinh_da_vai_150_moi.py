"""Đợt 13 lượt 2 (đổi cổng da) — golden tư thế `vai_150` MỚI của cổng (nhịp vai–đòn đúng `xuong_don.rs`: trục đòn + lăn ra sau; lượt 3) (Python dựng độc lập, để Rust đối chiếu):
`xuong/vang/da/tu_the_vai_150_moi.npz`.

    python xuong/vang_py/_sinh_da_vai_150_moi.py [--ghi-de]      (từ D:\\single-person-v4, PYTHONPATH=D:/single-person-v4)

Khoá: vao.xoay.vai_150 (ChuyenDong.xoay, hệ XƯƠNG, (x,y,z,w); không đổi trục), vao.xoay.vai_150_cu (tư thế cũ, tự kiểm),
ra.the_gioi.vai_150 (C4·W, hệ glTF). Tự kiểm: tư thế CŨ dựng lại = `lbs_antonia` (vao.xoay.vai_150) ≤ 1e-12, nếu không → LOI;
chỉ 4 xương (đòn + cánh tay hai bên) đổi; tổng nâng 150° hai bên.
Golden cũ (`lbs_antonia`, `phu*_antonia_f32`, nền v4/v5) KHÔNG sinh lại (chúng đo trên tư thế cũ). Rust đối chiếu:
`xuong-do-da/tests/vai_150_cong.rs::trung_golden_python`. Dòng cuối `OK`.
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

CA = "tu_the_vai_150_moi"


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
    f = TT.TU_THE_CHUAN.index("vai_150")
    cd_cu, _ = TT.dung_chuan(kh)
    cd, ghi = TT.dung_chuan(kh, vai_150_moi=True)
    vang = chung.doc_vang("da", "lbs_antonia")[0]["xoay.vai_150"]
    lech_cu = float(np.abs(cd_cu.xoay[f] - vang).max())
    if lech_cu > 1e-12:
        print(f"tự kiểm: tư thế cũ lệch lbs_antonia {lech_cu:.3g}\nLOI")
        return 1
    khac = [kh.ten[i] for i in range(kh.so_xuong) if np.any(cd.xoay[f, i] != cd_cu.xoay[f, i])]
    if sorted(khac) != sorted(kh.ten_vrm[b + d] for b in TT.BEN for d in ("Shoulder", "UpperArm")):
        print(f"xương đổi khác đòn + cánh tay: {khac}\nLOI")
        return 1
    Wp = the_gioi(kh, cd)[f]
    for b in TT.BEN:
        i, j = (kh.vi_tri(kh.ten_vrm[b + x]) for x in ("UpperArm", "LowerArm"))
        g = TT._goc(Wp[j, :3, 3] - Wp[i, :3, 3], -TT.LEN)
        if abs(g - 150.0) > 1e-6:
            print(f"{b}: tổng nâng {g} ≠ 150\nLOI")
            return 1
    W = chung.doi_truc_ma_tran(Wp)
    nguon = [VP / "_sinh_da_vai_150_moi.py", VP / "_sinh_da_phu_tu_the.py", VP / "sinh_da_phu.py", VP / "chung.py",
             GOC / "bo_xuong" / "dong_hoc.py", tep_nguon_mac_dinh()]
    mt = chung.mo_ta_chuan("python xuong/vang_py/_sinh_da_vai_150_moi.py", nguon)
    mt.update(tu_the={"vai_150": ghi["vai_150"]}, tu_kiem_cu_vs_lbs_antonia=lech_cu,
              ghi_chu="đòn + cánh tay đúng xuong_don.rs::dat_canh_tay_thuan (nâng quanh đòn × lên + lăn ra sau; mỗi bên hướng nghỉ riêng); lượt 2 cũ: tu_the_vai_150_moi_a.npz")
    p = chung.ghi_vang("da", CA, {"xoay.vai_150": cd.xoay[f], "xoay.vai_150_cu": cd_cu.xoay[f]}, {"the_gioi.vai_150": W}, mt)
    print(f"{p.name}: đòn + cánh tay đổi, tổng nâng 150°; tự kiểm tư thế cũ {lech_cu:.1e}\nOK")
    return 0


if __name__ == "__main__":
    sys.exit(main())
