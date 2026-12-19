"""Vòng 2: ca biên của _phu_guong (chạy với PYTHONPATH trỏ bản kiểm v2). Không sửa code tác giả.
  a) chỉ còn một bên trong ten_vrm  b) hai bên không phải ảnh gương (dời đầu cánh tay phải 5 cm)  c) không có ten_vrm."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from bo_xuong import ghep, phu, tu_ncm  # noqa: E402
from bo_xuong._phu_guong import cap_guong  # noqa: E402

print("bo_xuong =", phu.__file__)
nv = tu_ncm.tu_newcharmorph(ghep.nap_nguon(), None, ha_tay_do=50.0, so_xuong_moi_dinh=8)
kh = nv.khung


def bk(p):
    return {l["duoi"]: round(l["ban_kinh"] * 1000, 3) for l in p.khung.meta["phu"]["sua"]}


def chay(ten, k2):
    q = type(nv)(nv.dinh, nv.tam, k2, nv.da, {}, dict(nv.meta))
    try:
        p = phu.them_sua_khop(phu.them_xoan(q))
        print(ten, "OK so_xuong", p.khung.so_xuong, bk(p))
    except Exception as e:  # noqa: BLE001
        print(ten, "LỖI", type(e).__name__, e)


print("thật:", {t: cap_guong(kh, kh.ten_vrm["left" + t]) for t in ("UpperArm", "LowerArm", "UpperLeg", "LowerLeg")})
# a) bỏ các khoá right* khỏi ten_vrm
v1 = {k: v for k, v in kh.ten_vrm.items() if not k.startswith("right")}
chay("a) một bên", type(kh)(list(kh.ten), kh.cha, kh.nghi, kh.dai, list(kh.lop), v1, dict(kh.meta)))
# b) dời cả nhánh cánh tay phải 5 cm ra ngoài (chỉ khung, không phải gương nữa)
ng = kh.nghi.copy()
i = kh.vi_tri(kh.ten_vrm["rightUpperArm"])
nhanh = np.zeros(kh.so_xuong, bool)
nhanh[i] = True
for j in range(i + 1, kh.so_xuong):
    nhanh[j] = kh.cha[j] >= 0 and nhanh[kh.cha[j]]
ng[nhanh, 0, 3] -= 0.05
kb = type(kh)(list(kh.ten), kh.cha, ng, kh.dai, list(kh.lop), dict(kh.ten_vrm), dict(kh.meta))
print("b) cap_guong UpperArm:", cap_guong(kb, kb.ten_vrm["leftUpperArm"]))
chay("b) không gương", kb)
# c) không có tên VRM
chay("c) không ten_vrm", type(kh)(list(kh.ten), kh.cha, kh.nghi, kh.dai, list(kh.lop), {}, dict(kh.meta)))
