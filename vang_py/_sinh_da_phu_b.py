"""Nhóm B (TẠM, "chốt sau"): golden xương phụ theo bản `bo_xuong/phu.py` + `_phu_*.py` HIỆN TẠI.

    kiem_python() -> (ok, loi)        import phu + pytest `bo_xuong/tests -k phu`; trượt → bỏ nhóm B, trả nguyên văn lỗi
    md5_phu() -> dict                 md5 của phu.py và mọi _phu_*.py
    ca_phu(nv_py, cd_py, ds_ten) -> (vao, ra, bao, so)   khung có xương phụ, da bộ ba, chuyển động đã nướng, đỉnh LBS
    TU_THE_ONG / TU_THE_VAI / TU_THE_HANG   {tên: [(xương, trục CỤC BỘ, góc độ)]} cho ống / vai / háng giả
"""
from __future__ import annotations

import hashlib, json, os, subprocess, sys  # noqa: E401
from pathlib import Path

import numpy as np

import _sinh_da_phu_lbs as L

GOC = Path(os.environ.get("SP4_GOC") or Path(__file__).resolve().parents[2])
X, Y, Z = (1, 0, 0), (0, 1, 0), (0, 0, 1)
TU_THE_ONG = {"goi_45": [("ong_chan", X, 45)], "goi_90": [("ong_chan", X, 90)], "goi_120": [("ong_chan", X, 120)],
              "goi_140": [("ong_chan", X, 140)], "van_ong_chan_90": [("ong_chan", Y, 90)],
              "van_dui_45": [("dui", Y, 45)], "dui_60_goi_90": [("dui", X, 60), ("ong_chan", X, 90)],
              "co_chan_30": [("ban_chan", X, 30)], "goi_90_lech": [("ong_chan", (1, 0, 0.5), 90)]}
TU_THE_VAI = {"vai_30": [("canh_tay", X, 30)], "vai_60": [("canh_tay", X, 60)], "vai_90": [("canh_tay", X, 90)],
              "vai_120": [("canh_tay", X, 120)], "vai_150": [("canh_tay", X, 150)],
              "vai_z_90": [("canh_tay", Z, 90)], "van_canh_tay_90": [("canh_tay", Y, 90)],
              "khuyu_90": [("cang_tay", X, 90)], "vai_90_khuyu_90": [("canh_tay", X, 90), ("cang_tay", X, 90)]}
TU_THE_HANG = {"hang_30": [("dui", X, 30)], "hang_60": [("dui", X, 60)], "hang_90": [("dui", X, 90)],
               "hang_120": [("dui", X, 120)], "hang_z_45": [("dui", Z, 45)], "van_dui_45": [("dui", Y, 45)],
               "goi_90": [("ong_chan", X, 90)], "hang_90_goi_120": [("dui", X, 90), ("ong_chan", X, 120)]}


def md5_phu() -> dict:
    ds = [GOC / "bo_xuong" / "phu.py"] + sorted((GOC / "bo_xuong").glob("_phu_*.py"))
    return {f"bo_xuong/{p.name}": hashlib.md5(p.read_bytes()).hexdigest() for p in ds}


def tep_phu() -> list:
    return [GOC / "bo_xuong" / "phu.py"] + sorted((GOC / "bo_xuong").glob("_phu_*.py"))


def kiem_python(timeout=100):
    try:
        from bo_xuong import phu  # noqa: F401
    except Exception as e:  # noqa: BLE001
        return False, f"import bo_xuong.phu lỗi: {type(e).__name__}: {e}"
    lenh = [sys.executable, "-m", "pytest", "-q", "-p", "no:cacheprovider", "bo_xuong/tests", "-k", "phu"]
    try:
        r = subprocess.run(lenh, cwd=GOC, capture_output=True, text=True, encoding="utf-8", errors="replace",
                           timeout=timeout)
    except subprocess.TimeoutExpired:
        return False, f"pytest quá {timeout} s"
    dong = (r.stdout + r.stderr).strip().splitlines()
    return r.returncode == 0, "\n".join(dong[-15:] if r.returncode else dong[-1:])


def _json_phu(meta) -> str:
    return json.dumps(meta.get("phu", {}), ensure_ascii=False, default=lambda o: np.asarray(o).tolist())


def ca_phu(nv_py, cd_py, ds_ten):
    """nv_py, cd_py ở hệ Python (cd viết cho bộ xương gốc). Trả (vao, ra, bao, so_xuong_phu)."""
    from bo_xuong import phu
    from bo_xuong._phu_da import da_bo_ba
    p_py = phu.them_sua_khop(phu.them_xoan(nv_py))
    cd_phu_py = phu.nuong(nv_py, p_py, cd_py)
    if np.abs(p_py.dinh - nv_py.dinh).max() != 0:
        raise RuntimeError("them_* đổi lưới nghỉ")
    nv_g, cd_g, W, Mda, dinh, bao = L.tinh(p_py, cd_phu_py)
    goc_g = L.doi_truc_nv(nv_py)
    vao = L.vao_nhan_vat(goc_g)
    vt, _ = L.ra_tu_the(ds_ten, L.doi_truc_cd(nv_py.khung, cd_py), W, Mda, dinh, False)
    vao.update(vt)
    nvp = L.vao_nhan_vat(nv_g)
    ra = {"khung_phu." + k[6:]: v for k, v in nvp.items() if k.startswith("khung.")}
    ra.update({"da_phu." + k[3:]: v for k, v in nvp.items() if k.startswith("da.")})
    hang, cot, gt = da_bo_ba(p_py.da)
    ra.update({"da.dinh": hang.astype(np.int32), "da.xuong": cot.astype(np.int32),
               "da.w": gt.astype(np.float32), "phu_json": _json_phu(p_py.khung.meta)})
    for f, t in enumerate(ds_ten):
        ra[f"xoay.{t}"], ra[f"tinh_tien.{t}"] = cd_g.xoay[f], cd_g.tinh_tien[f]
        ra[f"the_gioi.{t}"], ra[f"ma_tran_da.{t}"], ra[f"dinh.{t}"] = W[f], Mda[f], dinh[f]
    if np.abs(ra["da.w"].astype(np.float64) - gt).max() != 0:
        raise RuntimeError("trọng số bộ ba không phải float32 chính xác")
    return vao, ra, bao, p_py.khung.so_xuong - nv_py.khung.so_xuong

