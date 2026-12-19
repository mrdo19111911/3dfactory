"""Sinh golden miền NGUỒN phần hình — mục NGUON-6.1: xuong/vang/nguon/{npz_tom_tat, trong_so, luoi_nghi, tu_the}.npz
+ KHOA_HINH.md.

Chạy từ D:\\single-person-v4 (env: OPENBLAS_NUM_THREADS=1 PYTHONIOENCODING=utf-8 PYTHONPATH=D:/single-person-v4):
    python xuong/vang_py/sinh_nguon_hinh.py                  # cả 4 ca + KHOA_HINH.md
    python xuong/vang_py/sinh_nguon_hinh.py --ca trong_so    # một ca (npz_tom_tat | trong_so | luoi_nghi | tu_the)
Mỗi ca chạy trong một tiến trình con RIÊNG (`--mot <ca>`): `_mo_ta.tep_nguon` = sha256/md5 của mọi module
newcharmorph / vang_py đã nạp ở đúng ca đó + file dữ liệu dùng tới. `_mo_ta.ngay` chỉ có NGÀY → cùng ngày, cùng mã
nguồn, cùng numpy thì file trùng byte. Đáp án: newcharmorph.may_numpy / _may_numpy_hinh (chỉ đọc); nhân vật thật
CHỈ antonia_d.npz. Không import bo_xuong. Seed cố định theo ca.
"""
from __future__ import annotations

import argparse, datetime, os, subprocess, sys, time  # noqa: E401
from pathlib import Path

import numpy as np

VP = Path(__file__).resolve().parent
GOC = Path(os.environ.get("SP4_GOC") or VP.parents[1])
sys.path[:0] = [str(VP), str(GOC)]

import chung  # noqa: E402
import _sinh_nguon_hinh_chung as hc  # noqa: E402

CA = ("npz_tom_tat", "trong_so", "luoi_nghi", "tu_the")
SEED = {"npz_tom_tat": 601, "trong_so": 602, "luoi_nghi": 603, "tu_the": 604}
LENH = "python xuong/vang_py/sinh_nguon_hinh.py"
TRAN_MB = 8.0


def module_da_nap() -> list[Path]:
    """File .py của mọi module newcharmorph / vang_py trong sys.modules (+ script này), sắp xếp."""
    goc_ok = [(GOC / "newcharmorph").resolve(), VP]
    ds = {Path(__file__).resolve()}
    for m in list(sys.modules.values()):
        f = getattr(m, "__file__", None)
        if f and f.endswith(".py") and any(Path(f).resolve().is_relative_to(g) for g in goc_ok):
            ds.add(Path(f).resolve())
    return sorted(ds, key=lambda p: str(p).lower())


def sinh(ca):
    rng = np.random.default_rng(SEED[ca])
    if ca == "npz_tom_tat":
        import _sinh_nguon_hinh_tom_tat as m
        vao, ra, ghi, bao = m.ca_npz_tom_tat(rng)
    elif ca in ("trong_so", "luoi_nghi"):
        import _sinh_nguon_hinh_trong_so as m
        vao, ra, ghi, bao = (m.ca_trong_so if ca == "trong_so" else m.ca_luoi_nghi)(rng)
    else:
        import _sinh_nguon_hinh_tu_the as m
        vao, ra, ghi, bao = m.ca_tu_the(rng)
    if any(n.startswith("bo_xuong") for n in sys.modules):
        raise RuntimeError("bo_xuong bị nạp — không được phép")
    them = [hc.TEP_ANTONIA] + ([hc.TEP_CHU_T] if ca == "tu_the" else [])
    mt = chung.mo_ta_chuan(f"{LENH} --ca {ca}", module_da_nap() + them)
    mt.update(ngay=datetime.date.today().isoformat(), seed=SEED[ca], numpy=np.__version__, ghi_chu=ghi,
              tai_lieu="xuong/vang/nguon/KHOA_HINH.md")
    p = chung.ghi_vang("nguon", ca, vao, ra, mt, truc="py")
    return p, bao, len(mt["tep_nguon"])


def kiem_mo(p):
    """Mở lại bằng allow_pickle=False, đọc mọi khoá; trả số khoá."""
    with np.load(p, allow_pickle=False) as z:
        return len([z[k].shape for k in z.files])


def mot_ca(ca):
    t = time.perf_counter()
    p, bao, so_tep = sinh(ca)
    print(f"{ca}: {p.stat().st_size / 1e6:.3f} MB, {kiem_mo(p)} khoá, {so_tep} file nguồn, "
          f"{time.perf_counter() - t:.1f} s")
    [print(d) for d in bao]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--ca", choices=CA, action="append")
    ap.add_argument("--mot", choices=CA, help=argparse.SUPPRESS)
    a = ap.parse_args()
    if a.mot:
        return mot_ca(a.mot)
    t0 = time.perf_counter()
    for ca in a.ca or CA:
        r = subprocess.run([sys.executable, str(Path(__file__).resolve()), "--mot", ca])
        if r.returncode:
            sys.exit(f"LỖI: ca {ca} hỏng (mã {r.returncode})")
    thu_muc, loi = chung.thu_muc_goc() / "nguon", []
    for ca in CA:
        p = thu_muc / f"{ca}.npz"
        if p.exists():
            kiem_mo(p)
            if p.stat().st_size > TRAN_MB * 1e6:
                loi.append(f"{ca}.npz {p.stat().st_size / 1e6:.2f} MB > {TRAN_MB} MB")
    if all((thu_muc / f"{ca}.npz").exists() for ca in CA):
        import _sinh_nguon_hinh_khoa as khoa
        print(f"KHOA_HINH.md: {khoa.viet(thu_muc)} dòng")
    print(f"Thời gian: {time.perf_counter() - t0:.1f} s")
    if loi:
        sys.exit("LỖI: " + "; ".join(loi))
    print("OK")


if __name__ == "__main__":
    main()
