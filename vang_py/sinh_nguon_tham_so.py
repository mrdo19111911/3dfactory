"""Sinh golden NGUON-2.3: xuong/vang/nguon/tham_so.npz — giá trị Python của 9 file
newcharmorph/du_lieu/tham_so_*.json, đọc bằng `json` chuẩn + `float()` như `newcharmorph.tham_so.nap_tham_so`.

Chạy từ D:\\single-person-v4 (env: OPENBLAS_NUM_THREADS=1 PYTHONIOENCODING=utf-8 PYTHONPATH=D:/single-person-v4):
    python xuong/vang_py/sinh_nguon_tham_so.py
Tất định: `_mo_ta.ngay` = ngày sửa mới nhất của file nguồn (không phải giờ chạy) → chạy lại trùng md5
(nếu numpy ghi giờ vào zip thì cố định giờ zip bằng ngày đó, xem `_gio_co_dinh`).
Khoá (<ca> = tên file bỏ "tham_so_" và ".json"); tên xếp theo điểm mã (= thứ tự BTreeMap<String> của Rust):
    vao.tep (9,) <U         đường dẫn tương đối từ gốc dự án (sha256+md5 trong _mo_ta.tep_nguon)
    vao.ca (9,) <U          <ca> theo thứ tự vao.tep
    ra.<ca>.phien_ban (1,)  int64
    ra.<ca>.gia_tri_ten (K,) <U, ra.<ca>.gia_tri (K,) f64
    ra.<ca>.meta_ten (E,) <U, ra.<ca>.meta (E,) f64
    ra.<ca>.kieu () <U, ra.<ca>.ti_le (1,) f64, ra.<ca>.tinh_tien (3,) f64
    ra.<ca>.tu_the_ten (B,) <U, ra.<ca>.tu_the (B, 3) f64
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
sys.path[:0] = [str(VP)]

import chung  # noqa: E402

GOC = Path(os.environ.get("SP4_GOC") or VP.parents[1])
LENH = "python xuong/vang_py/sinh_nguon_tham_so.py"


def _mot_file(p: Path) -> tuple[str, dict, int]:
    with open(p, encoding="utf-8") as f:
        d = json.load(f)
    ca = p.stem.removeprefix("tham_so_")
    gt, mt, tt = d.get("gia_tri", {}), d.get("meta", {}), d.get("tu_the", {})
    ten_gt, ten_mt, ten_tt = sorted(gt), sorted(mt), sorted(tt)
    ra = {
        f"{ca}.phien_ban": np.array([d["phien_ban"]], np.int64),
        f"{ca}.gia_tri_ten": np.array(ten_gt, dtype=np.str_),
        f"{ca}.gia_tri": np.array([float(gt[t]) for t in ten_gt], np.float64),
        f"{ca}.meta_ten": np.array(ten_mt, dtype=np.str_),
        f"{ca}.meta": np.array([float(mt[t]) for t in ten_mt], np.float64),
        f"{ca}.kieu": str(d.get("kieu", "")),
        f"{ca}.ti_le": np.array([float(d.get("ti_le", 1.0))], np.float64),
        f"{ca}.tinh_tien": np.array([float(x) for x in d.get("tinh_tien", (0.0, 0.0, 0.0))], np.float64),
        f"{ca}.tu_the_ten": np.array(ten_tt, dtype=np.str_),
        f"{ca}.tu_the": np.array([[float(x) for x in tt[t]] for t in ten_tt], np.float64).reshape(-1, 3),
    }
    so_so = len(ten_gt) + len(ten_mt) + 1 + 3 + 3 * len(ten_tt)
    return ca, ra, so_so


class _gio_co_dinh:
    """Cố định time.localtime/time.time khi numpy ghi zip (giờ mục zip = ngày nguồn) để file tất định."""

    def __init__(self, giay: float):
        self.giay = giay

    def __enter__(self):
        self.goc = (time.time, time.localtime)
        time.time = lambda: self.giay
        time.localtime = lambda s=None: self.goc[1](self.giay if s is None else s)

    def __exit__(self, *_):
        time.time, time.localtime = self.goc


def main() -> None:
    tep = sorted((GOC / "newcharmorph" / "du_lieu").glob("tham_so_*.json"))
    if len(tep) != 9:
        sys.exit(f"cần 9 file tham_so_*.json, có {len(tep)}")
    ra, ca_ds, tong = {}, [], 0
    for p in tep:
        ca, r, n = _mot_file(p)
        ra.update(r)
        ca_ds.append(ca)
        tong += n
    moi_nhat = max(p.stat().st_mtime for p in tep)
    ngay = dt.date.fromtimestamp(moi_nhat).isoformat()
    giay = time.mktime(dt.datetime.fromisoformat(ngay).timetuple())
    tuong_doi = [str(p.relative_to(GOC)).replace("\\", "/") for p in tep]
    cu = os.getcwd()
    os.chdir(GOC)
    try:
        mt = chung.mo_ta_chuan(LENH, tuong_doi)
    finally:
        os.chdir(cu)
    mt.update(ngay=ngay, numpy=np.__version__, so_so_thuc=tong,
              ghi_chu="json chuẩn + float() như newcharmorph.tham_so.nap_tham_so; tên xếp theo điểm mã")
    vao = {"tep": tuong_doi, "ca": ca_ds}
    with _gio_co_dinh(giay):
        p = chung.ghi_vang("nguon", "tham_so", vao, ra, mt, truc="py")
    print(f"{p}: {p.stat().st_size / 1e6:.3f} MB, {len(vao) + len(ra)} khoá, {tong} số thực (+9 phien_ban)")
    print(chung.bam_tep(p))


if __name__ == "__main__":
    main()
