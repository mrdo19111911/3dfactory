"""Sinh golden DA-5.1 (miền NGUON cấp cho DA): 2 dáng cực trị thanh trượt của Antonia (nguồn mặc định).

Chạy từ D:\\single-person-v4 (env: OPENBLAS_NUM_THREADS=1 PYTHONIOENCODING=utf-8 PYTHONPATH=D:/single-person-v4):
    python xuong/vang_py/sinh_nguon_dang.py
Ra (ghi đè chính các file này, không đụng file khác):
    xuong/vang/da/dang_cuc_tri_{1,2}.npz   định dạng xuong.vang v1, hệ glTF ((x,y,z)py → (x,z,−y)), CÙNG khoá vao.*
        với lbs_antonia.npz (dinh, tam, da.{con_tro,xuong,trong_so}, khung.{ten,cha,nghi,dai,lop,vrm_ten,vrm_xuong});
        da GỐC không cắt (so_xuong_moi_dinh=0), ha_tay_do=50 như lbs_antonia. Thêm ra.{chieu_cao_m, cao_dau_m,
        ti_le_dau, thanh.ten, thanh.gia_tri} (hệ Python: số vô hướng, không đổi trục).
    xuong/vang/da/dang_cuc_tri_{1,2}.json  tham số newcharmorph.tham_so v1 (gia_tri, khoá xếp theo tên)
Tất định: _mo_ta.ngay và giờ trong zip = ngày sửa của antonia_e.npz → chạy lại trùng md5.
Tự kiểm: dáng mặc định dựng bằng cùng đường ống phải trùng vao.* của lbs_antonia.npz; mỗi dáng cùng số đỉnh, cùng tam
giác, không NaN, mọi thanh trong [nho_nhat, lon_nhat], tam giác đảo pháp tuyến so mặc định ≤ 0,1 %. Dòng cuối `OK`.
"""
from __future__ import annotations

import datetime as dt
import json
import os
import sys
import time
from pathlib import Path

import numpy as np

VP = Path(__file__).resolve().parent
GOC = Path(os.environ.get("SP4_GOC") or VP.parents[1])
sys.path[:0] = [str(VP), str(GOC)]

import chung  # noqa: E402
import _sinh_nguon_dang_chon as C  # noqa: E402
from _sinh_da_phu_lbs import vao_nhan_vat  # noqa: E402
from _sinh_loi_fk import doi_truc_nv  # noqa: E402
from sinh_nguon_tham_so import _gio_co_dinh  # noqa: E402

LENH = "python xuong/vang_py/sinh_nguon_dang.py"
TEP_SINH = ["sinh_nguon_dang.py", "_sinh_nguon_dang_chon.py", "chung.py", "_sinh_da_phu_lbs.py", "_sinh_loi_fk.py",
            "sinh_nguon_tham_so.py"]
PY_NGUON = ["bo_xuong/tu_ncm.py", "bo_xuong/_tu_ncm_khung.py", "bo_xuong/ghep.py", "bo_xuong/ten_vrm.py",
            "newcharmorph/may_numpy.py", "newcharmorph/_may_numpy_hinh.py", "newcharmorph/du_lieu/antonia_e.npz"]
MO_TA_DANG = {1: "cao, to, đầy đặn ở mức tối đa hợp lệ", 2: "thấp, mảnh ở mức tối thiểu hợp lệ (người lớn)"}


def _tep_antonia() -> Path:
    return GOC / "newcharmorph" / "du_lieu" / "antonia_e.npz"


def _mo_ta_co_dinh(ngay: str, **them) -> dict:
    cu = os.getcwd()
    os.chdir(GOC)
    try:
        tep = [str((VP / t).relative_to(GOC)).replace("\\", "/") for t in TEP_SINH] + PY_NGUON
        mt = chung.mo_ta_chuan(LENH, tep)
    finally:
        os.chdir(cu)
    mt.update(ngay=ngay, numpy=np.__version__, **them)
    return mt


def _kiem_mac_dinh(k0) -> None:
    """Dáng mặc định qua cùng đường ống == vao.* của lbs_antonia.npz (tuyệt đối, đúng dtype)."""
    vao_g, _, _, _ = chung.doc_vang("da", "lbs_antonia")
    moi = {t: chung._chuan_hoa(t, v) for t, v in vao_nhan_vat(doi_truc_nv(k0)).items()}
    lech = [t for t, v in moi.items() if t not in vao_g or vao_g[t].dtype != v.dtype or not np.array_equal(vao_g[t], v)]
    if lech:
        raise RuntimeError(f"dáng mặc định không trùng lbs_antonia ở khoá {lech}")


def _ghi_tham_so(p: Path, gia_tri: dict) -> None:
    from newcharmorph.kieu import ThamSo
    from newcharmorph.tham_so import luu_tham_so, nap_tham_so
    luu_tham_so(str(p), ThamSo(gia_tri={t: gia_tri[t] for t in sorted(gia_tri)}), ghi_de=True)
    if nap_tham_so(str(p)).gia_tri != {t: float(x) for t, x in gia_tri.items()}:
        raise RuntimeError(f"{p}: nạp lại tham số không trùng")


def mot_dang(so, nv, k0, gia_tri, chon, ngay, giay, so_mac_dinh) -> dict:
    ca = f"dang_cuc_tri_{so}"
    k = C.dung(nv, gia_tri)
    bao, so_do = C.kiem(nv, k, k0, gia_tri), C.do(k)
    ten = sorted(gia_tri)
    ra = {"chieu_cao_m": so_do["chieu_cao_m"], "cao_dau_m": so_do["cao_dau_m"], "ti_le_dau": so_do["ti_le_dau"],
          "thanh.ten": ten, "thanh.gia_tri": np.array([gia_tri[t] for t in ten], np.float64)}
    mt = _mo_ta_co_dinh(ngay, dang=MO_TA_DANG[so], tu_kiem=bao, so_do=so_do, so_do_mac_dinh=so_mac_dinh, chon=chon,
                        tham_so_json=f"xuong/vang/da/{ca}.json",
                        nhan_vat="nguồn mặc định ghep.nap_nguon; tu_newcharmorph(gia_tri, ha_tay_do=50, "
                                 "so_xuong_moi_dinh=0) — như lbs_antonia, chỉ khác thanh trượt",
                        quy_uoc="vao.* hệ glTF, cùng khoá/dtype với lbs_antonia; ra.* là số đo hệ Python (mét)")
    with _gio_co_dinh(giay):
        p = chung.ghi_vang("da", ca, vao_nhan_vat(doi_truc_nv(k)), ra, mt)
    pj = p.with_suffix(".json")
    _ghi_tham_so(pj, gia_tri)
    return {"ca": ca, **so_do, "ti_le_dau_so_mac_dinh": so_do["ti_le_dau"] / so_mac_dinh["ti_le_dau"],
            "so_thanh": len(gia_tri), **bao, "npz": chung.bam_tep(p), "json": chung.bam_tep(pj)}


def main() -> None:
    t0 = time.perf_counter()
    nv = C.nap_nguon_mac_dinh()
    k0 = C.dung(nv, {})
    _kiem_mac_dinh(k0)
    so_mac_dinh = C.do(k0)
    ngay = dt.date.fromtimestamp(_tep_antonia().stat().st_mtime).isoformat()
    giay = time.mktime(dt.datetime.fromisoformat(ngay).timetuple())
    print(f"mặc định: {json.dumps(so_mac_dinh)}")
    for so, (gt, chon) in ((1, C.thanh_dang_1(nv)), (2, C.thanh_dang_2(nv, k0))):
        kq = mot_dang(so, nv, k0, gt, chon, ngay, giay, so_mac_dinh)
        print(json.dumps({**kq, "alpha_dai": chon["alpha_dai"]}, ensure_ascii=False))
    print(f"Thời gian: {time.perf_counter() - t0:.1f} s")
    print("OK")


if __name__ == "__main__":
    main()
