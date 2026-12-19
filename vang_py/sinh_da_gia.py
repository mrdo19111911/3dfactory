"""Sinh golden dữ liệu GIẢ của miền DA (mục DA-2.1): xuong/vang/da/{gia_ong, gia_vai, gia_hang, gia_tay}.npz.

Chạy từ D:\\single-person-v4 (env: OPENBLAS_NUM_THREADS=1 PYTHONIOENCODING=utf-8 PYTHONPATH=D:/single-person-v4):
    python xuong/vang_py/sinh_da_gia.py
Đáp án (chỉ đọc): bo_xuong._phu_ong.ong_thu, bo_xuong._phu_khop_gia.vai_gia / hang_gia, điểm khung tay của
bo_xuong._dong_gia (_KHUYU, _CO_TAY, _BAN, _ds_ngon, _doi_xung) dựng bằng dong_hoc.khung_xuong_tu_dau_duoi với roll
MẶC ĐỊNH (Python dùng roll ngẫu nhiên; không có lưới tay → chỉ golden khung). Đã đổi trục sang glTF (_truc = "gltf").
Trọng số f64 trước khi Da ép f32 được bắt bằng lớp con của Da gắn tạm vào module (không sửa bo_xuong).
"""
from __future__ import annotations

import os
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
GOC = Path(os.environ.get("SP4_GOC") or Path(__file__).resolve().parents[2])
sys.path.insert(0, str(GOC))

import chung  # noqa: E402
from bo_xuong import _dong_gia as dg, _phu_khop_gia as pkg, _phu_ong as po  # noqa: E402
from bo_xuong.dong_hoc import khung_xuong_tu_dau_duoi  # noqa: E402
from bo_xuong.kieu import Da  # noqa: E402

LENH = "python xuong/vang_py/sinh_da_gia.py"
TEP = ["_phu_ong", "_phu_khop_gia", "_dong_gia", "dong_hoc", "kieu"]


class DaGhi(Da):
    """Da ghi lại trọng số f64 trước khi ép f32."""
    cuoi = None

    def __init__(self, chi_so, trong_so):
        DaGhi.cuoi = np.array(trong_so, np.float64, copy=True)
        super().__init__(chi_so, trong_so)


def _mo_ta(ca, **them):
    tep = [GOC / "bo_xuong" / f"{t}.py" for t in TEP] + [Path(__file__).resolve(), Path(chung.__file__).resolve()]
    mt = chung.mo_ta_chuan(f"{LENH}  # ca {ca}", tep)
    mt["md5_nguon"] = {Path(t["duong_dan"]).name: t["bam"].split("md5=")[1] for t in mt["tep_nguon"]}
    mt.update(numpy=np.__version__, **them)
    return mt


def _khung(kh) -> dict:
    vrm = sorted(kh.ten_vrm.items())
    return {"khung.ten": list(kh.ten), "khung.cha": kh.cha.astype(np.int32),
            "khung.nghi": chung.doi_truc_ma_tran(kh.nghi), "khung.dai": kh.dai.astype(np.float64),
            "khung.vrm_ten": [v for v, _ in vrm], "khung.vrm_xuong": np.array([kh.vi_tri(x) for _, x in vrm], np.int32)}


def _nhan_vat(nv) -> dict:
    ra = {"dinh": chung.doi_truc_diem(nv.dinh), "tam": nv.tam.astype(np.int32), "da.chi_so": nv.da.chi_so,
          "da.trong_so": nv.da.trong_so, "da.w64": DaGhi.cuoi, **_khung(nv.khung)}
    assert DaGhi.cuoi.shape == nv.da.trong_so.shape
    return ra


def _goi(ham):
    cu = (po.Da, pkg.Da)
    po.Da = pkg.Da = DaGhi
    try:
        return ham()
    finally:
        po.Da, pkg.Da = cu


def ca_tay() -> dict:
    """Khung hai tay, 17 xương/tay (cang_tay, ban_tay, 15 đốt), thứ tự và tên như gia_tay.rs."""
    hang = [("LowerArm", "cang_tay", None, dg._KHUYU, dg._CO_TAY), ("Hand", "ban_tay", "LowerArm", dg._CO_TAY, dg._BAN)]
    hang += dg._ds_ngon()
    ten, cha, nghi, dai, vrm_ten, vrm_xuong = [], [], [], [], [], []
    for ben, hau, lat in (("left", "_T", lambda p: np.asarray(p, float)), ("right", "_P", dg._doi_xung)):
        vt = {}
        for v, n, c, a, b in hang:
            a, b = lat(a), lat(b)
            vt[v] = len(ten)
            cha.append(-1 if c is None else vt[c])
            nghi.append(khung_xuong_tu_dau_duoi(a, b))
            dai.append(float(np.linalg.norm(b - a)))
            vrm_ten.append(ben + v), vrm_xuong.append(len(ten))
            ten.append(n + hau)
    thu_tu = np.argsort(vrm_ten, kind="stable")
    return {"khung.ten": ten, "khung.cha": np.array(cha, np.int32), "khung.nghi": chung.doi_truc_ma_tran(np.stack(nghi)),
            "khung.dai": np.array(dai), "khung.vrm_ten": [vrm_ten[i] for i in thu_tu],
            "khung.vrm_xuong": np.array([vrm_xuong[i] for i in thu_tu], np.int32)}


def main():
    ts = dict(dai=(0.45, 0.42, 0.15), ban_truc=(0.08, 0.06), rong_tron=0.12, so_vong=20, so_tang=61)
    ra = _nhan_vat(_goi(lambda: po.ong_thu(**ts)))
    print(chung.ghi_vang("da", "gia_ong", {k: np.asarray(v, np.float64) if k != "so_vong" and k != "so_tang"
                                         else v for k, v in ts.items()}, ra, _mo_ta("gia_ong")))
    for ca, ham in (("gia_vai", pkg.vai_gia), ("gia_hang", pkg.hang_gia)):
        print(chung.ghi_vang("da", ca, {}, _nhan_vat(_goi(ham)), _mo_ta(ca)))
    print(chung.ghi_vang("da", "gia_tay", {"hai_tay": True}, ca_tay(),
                         _mo_ta("gia_tay", ghi_chu="chỉ khung; roll mặc định; lưới tay tự dựng ở Rust")))
    print("OK")


if __name__ == "__main__":
    main()
