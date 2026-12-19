"""Kiểm độc lập DA-2.1: gọi thẳng bo_xuong (ống, vai, háng, khung tay), tự đổi trục, so với xuong/vang/da/gia_*.npz.

Chạy từ D:\\single-person-v4:  python xuong/vang_py/kiem_da_2_1/kiem_gia.py [thư_mục_golden]
In lệch lớn nhất từng mảng; dòng cuối OK/LOI.
"""
from __future__ import annotations

import sys
from pathlib import Path

import numpy as np

from bo_xuong import _dong_gia as dg, _phu_khop_gia as pkg, _phu_ong as po
from bo_xuong.dong_hoc import khung_xuong_tu_dau_duoi

GOLDEN = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parents[2] / "vang" / "da"
C = np.array([[1.0, 0, 0], [0, 0, 1.0], [0, -1.0, 0]])   # (x, y, z) -> (x, z, -y), viết lại riêng


def diem(p):
    return np.asarray(p, np.float64) @ C.T


def ma_tran(M):
    C4 = np.eye(4)
    C4[:3, :3] = C
    return np.einsum("ij,njk->nik", C4, np.asarray(M, np.float64))


def lech(a, b):
    a, b = np.asarray(a, np.float64), np.asarray(b, np.float64)
    if a.shape != b.shape:
        return f"KHÁC HÌNH {a.shape} vs {b.shape}"
    return float(np.max(np.abs(a - b))) if a.size else 0.0


def tap_da(chi, w):
    """Mỗi đỉnh: dict xương->w (bỏ w<=0) — so như tập."""
    return [{int(c): float(x) for c, x in zip(rc, rw) if x > 0} for rc, rw in zip(chi, w)]


def so_da(nv, z, loi):
    a, b = tap_da(nv.da.chi_so, nv.da.trong_so), tap_da(z["ra.da.chi_so"], z["ra.da.trong_so"])
    if any(x.keys() != y.keys() for x, y in zip(a, b)) or len(a) != len(b):
        loi.append("da: tập xương khác")
        return "TẬP KHÁC"
    return max(abs(x[k] - y[k]) for x, y in zip(a, b) for k in x)


def so_khung(kh, z, loi, ca):
    kq = {}
    kq["ten"] = "trung" if list(kh.ten) == list(z["ra.khung.ten"]) else "KHAC"
    kq["cha"] = lech(kh.cha, z["ra.khung.cha"])
    kq["nghi"] = lech(ma_tran(kh.nghi), z["ra.khung.nghi"])
    kq["dai"] = lech(kh.dai, z["ra.khung.dai"])
    vrm = sorted(kh.ten_vrm.items())
    kq["vrm_ten"] = "trung" if [v for v, _ in vrm] == list(z["ra.khung.vrm_ten"]) else "KHAC"
    kq["vrm_xuong"] = lech([kh.vi_tri(x) for _, x in vrm], z["ra.khung.vrm_xuong"])
    return kq


def ca_luoi(ten, nv, loi):
    z = np.load(GOLDEN / f"{ten}.npz", allow_pickle=False)
    assert str(z["_truc"]) == "gltf", ten
    kq = so_khung(nv.khung, z, loi, ten)
    kq["dinh"] = lech(diem(nv.dinh), z["ra.dinh"])
    kq["tam"] = lech(nv.tam, z["ra.tam"])
    kq["da_f32"] = so_da(nv, z, loi)
    # w64 golden phải trùng w f32 của Python sau khi ép
    kq["w64->f32"] = lech(np.asarray(z["ra.da.w64"], np.float32), z["ra.da.trong_so"])
    return kq


def ca_tay(loi):
    z = np.load(GOLDEN / "gia_tay.npz", allow_pickle=False)
    hang = [("LowerArm", "cang_tay", None, dg._KHUYU, dg._CO_TAY), ("Hand", "ban_tay", "LowerArm", dg._CO_TAY, dg._BAN)]
    hang += dg._ds_ngon()
    dau, duoi, ten = [], [], []
    for hau, sx in (("_T", 1.0), ("_P", -1.0)):
        for v, n, c, a, b in hang:
            m = np.array([sx, 1.0, 1.0])
            dau.append(np.asarray(a) * m), duoi.append(np.asarray(b) * m), ten.append(n + hau)
    N = z["ra.khung.nghi"]
    goc = N[:, :3, 3]
    y = N[:, :3, 1]
    kq = {"ten": "trung" if ten == list(z["ra.khung.ten"]) else "KHAC",
          "so_xuong": len(ten), "dau": lech(diem(dau), goc)}
    huong = diem(np.array(duoi) - np.array(dau))
    kq["truc_y"] = lech(huong / np.linalg.norm(huong, axis=1, keepdims=True), y)
    kq["dai"] = lech(np.linalg.norm(huong, axis=1), z["ra.khung.dai"])
    # roll mặc định: so cả ma trận với khung_xuong_tu_dau_duoi(a, b) mặc định
    kq["nghi_roll_md"] = lech(ma_tran(np.stack([khung_xuong_tu_dau_duoi(a, b) for a, b in zip(dau, duoi)])), N)
    return kq


def main():
    loi = []
    bang = {"gia_ong": ca_luoi("gia_ong", po.ong_thu(), loi),
            "gia_vai": ca_luoi("gia_vai", pkg.vai_gia(), loi),
            "gia_hang": ca_luoi("gia_hang", pkg.hang_gia(), loi),
            "gia_tay": ca_tay(loi)}
    for ca, kq in bang.items():
        print(ca, kq)
        for k, v in kq.items():
            if isinstance(v, float) and v > 1e-12:
                loi.append(f"{ca}.{k}={v:e}")
            if isinstance(v, str) and v not in ("trung",):
                loi.append(f"{ca}.{k}={v}")
    print("LOI" if loi else "OK", loi)


if __name__ == "__main__":
    main()
