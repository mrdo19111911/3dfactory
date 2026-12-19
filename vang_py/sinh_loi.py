"""Sinh golden miền LÕI — mục LOI-3.3: xuong/vang/loi/{toan, da_cat, gia_fk, antonia_fk}.npz + KHOA.md.

Chạy từ D:\\single-person-v4 (env: OPENBLAS_NUM_THREADS=1 PYTHONIOENCODING=utf-8 PYTHONPATH=D:/single-person-v4):
    python xuong/vang_py/sinh_loi.py                 # cả 4 ca + KHOA.md
    python xuong/vang_py/sinh_loi.py --ca toan       # một ca (toan | da_cat | gia_fk | antonia_fk)
Mỗi ca chạy trong một tiến trình Python RIÊNG (`--mot <ca>`), nên danh sách file nguồn trong `_mo_ta` lấy tự động
từ sys.modules của đúng ca đó (mọi module bo_xuong / newcharmorph / vang_py đã nạp) — không sót, không thừa.
`_mo_ta.ngay` = NGÀY chạy (không giờ phút) → cùng ngày + cùng mã nguồn + cùng numpy thì 4 file trùng byte.
Đáp án: bo_xuong.dong_hoc, bo_xuong.tu_ncm, bo_xuong.gia (chỉ đọc). Nhân vật thật: CHỈ nguồn mặc định của
bo_xuong.ghep.nap_nguon (newcharmorph/du_lieu/antonia_e.npz) — nạp lại đúng cách đó, không import ghep (nó kéo
theo bo_xuong.phu đang được sửa; ghep.py chỉ được băm vì nó định nghĩa đường dẫn mặc định). Seed cố định theo ca.
"""
from __future__ import annotations

import argparse, datetime, os, subprocess, sys, time  # noqa: E401
from pathlib import Path

import numpy as np

VP = Path(__file__).resolve().parent
GOC = Path(os.environ.get("SP4_GOC") or VP.parents[1])
sys.path[:0] = [str(VP), str(GOC)]

import chung  # noqa: E402

CA = ("toan", "da_cat", "gia_fk", "antonia_fk")
SEED = {"toan": 101, "da_cat": 102, "gia_fk": 103, "antonia_fk": 104}
LENH = "python xuong/vang_py/sinh_loi.py"


def tep_nguon_mac_dinh() -> Path:
    """Đúng đường dẫn mặc định của bo_xuong.ghep.nap_nguon (du_lieu=None)."""
    import newcharmorph
    return Path(newcharmorph.__file__).resolve().parent / "du_lieu" / "antonia_e.npz"


def module_da_nap() -> list[Path]:
    """File .py của mọi module bo_xuong / newcharmorph / vang_py đang nằm trong sys.modules (+ script này), sắp xếp."""
    goc_ok = [(GOC / "bo_xuong").resolve(), (GOC / "newcharmorph").resolve(), VP]
    ds = {Path(__file__).resolve()}
    for m in list(sys.modules.values()):
        f = getattr(m, "__file__", None)
        if f and f.endswith(".py") and any(Path(f).resolve().is_relative_to(g) for g in goc_ok):
            ds.add(Path(f).resolve())
    return sorted(ds, key=lambda p: str(p).lower())


def _mo_ta(ca, them_tep=(), **them):
    tep = module_da_nap() + list(them_tep)
    mt = chung.mo_ta_chuan(f"{LENH} --ca {ca}", tep)
    mt.update(ngay=datetime.date.today().isoformat(), seed=SEED[ca], numpy=np.__version__, **them)
    return mt


def sinh(ca):
    rng = np.random.default_rng(SEED[ca])
    bao = []
    if ca in ("toan", "da_cat"):
        import _sinh_loi_toan as toan
        vao, ra, ghi = (toan.ca_toan if ca == "toan" else toan.ca_da_cat)(rng)
        mt = _mo_ta(ca, ghi_chu=ghi)
    elif ca == "gia_fk":
        import _sinh_loi_fk as fk
        vao, ra, bao = fk.ca_gia()
        mt = _mo_ta(ca, ghi_chu="bo_xuong.gia.nhan_vat_gia() mặc định + chuyen_dong_gia(nv, 16); đã đổi trục glTF")
    else:
        import _sinh_loi_fk as fk
        from newcharmorph.kho_tep import nap_nhan_vat_npz
        tep = tep_nguon_mac_dinh()
        vao, ra, bao, meta = fk.ca_antonia(rng, nap_nhan_vat_npz(str(tep)))
        mt = _mo_ta(ca, [GOC / "bo_xuong" / "ghep.py", tep],
                    ghi_chu="tu_newcharmorph(nguon mặc định, None, ha_tay_do=0, so_xuong_moi_dinh=0); "
                    "5 tư thế ngẫu nhiên ≤ 40°/xương, gốc tịnh tiến N(0, 5 cm); đã đổi trục glTF",
                    nguon=meta.get("nguon"), so_xuong_moi_dinh_nguon=meta.get("so_xuong_moi_dinh_nguon"))
    if any(t["duong_dan"].endswith(("/phu.py",)) or "/_phu_" in t["duong_dan"] for t in mt["tep_nguon"]):
        raise RuntimeError("bo_xuong.phu bị nạp — không được phép")
    p = chung.ghi_vang("loi", ca, vao, ra, mt, truc="gltf")
    return p, bao, len(mt["tep_nguon"])


def kiem_mo(p):
    """Mở lại bằng allow_pickle=False, đọc mọi khoá."""
    with np.load(p, allow_pickle=False) as z:
        return len([z[k].shape for k in z.files])


def mot_ca(ca):
    """Chạy trong tiến trình con: sinh một ca, in báo cáo."""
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
    t0, tong = time.perf_counter(), 0
    for ca in a.ca or CA:
        r = subprocess.run([sys.executable, str(Path(__file__).resolve()), "--mot", ca])
        if r.returncode:
            sys.exit(f"LỖI: ca {ca} hỏng (mã {r.returncode})")
    thu_muc = chung.thu_muc_goc() / "loi"
    for ca in CA:
        p = thu_muc / f"{ca}.npz"
        if p.exists():
            tong += p.stat().st_size
            kiem_mo(p)
    print(f"Tổng {len(CA)} file trong {thu_muc}: {tong / 1e6:.3f} MB (trần 15 MB)")
    if all((thu_muc / f"{ca}.npz").exists() for ca in CA):
        import _sinh_loi_khoa as khoa
        print(f"KHOA.md: {khoa.viet(thu_muc)} dòng")
    print(f"Thời gian: {time.perf_counter() - t0:.1f} s")
    if tong > 15e6:
        sys.exit("LỖI: tổng > 15 MB")
    print("OK")


if __name__ == "__main__":
    main()
