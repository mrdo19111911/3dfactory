"""Sinh golden miền CHUYỂN ĐỘNG — mục DONG-0.1: xuong/vang/dong/*.npz + KHOA.md (file này chỉ điều phối).

Chạy từ D:\\single-person-v4 (env: OPENBLAS_NUM_THREADS=1 PYTHONIOENCODING=utf-8 PYTHONPATH=D:/single-person-v4):
    python xuong/vang_py/sinh_dong.py                    # chạy pytest động tác (phải xanh) rồi sinh mọi ca
    python xuong/vang_py/sinh_dong.py --chi khop,thu     # chỉ nhóm đó (chot_sau = mọi ca TẠM: khop, vai, thu, di, di_buoc)
    python xuong/vang_py/sinh_dong.py --kiem             # chỉ so băm nguồn hiện tại với npz: in CU/MOI, không ghi gì
Nhóm: khung, xoay, ik, buoc, chan, tay, khop, vai, di, di_buoc, tho, thu. Đáp án: bo_xuong (chỉ đọc), khung GIẢ.
"""
from __future__ import annotations

import argparse
import re
import sys
import time
import zlib
from pathlib import Path

import os  # noqa: E402

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.path.insert(1, str(Path(os.environ.get("SP4_GOC") or Path(__file__).resolve().parents[2])))
import _sinh_dong_chung as c  # noqa: E402
import chung  # noqa: E402
import _sinh_dong_chan as CHAN  # noqa: E402
import _sinh_dong_clip as CLIP  # noqa: E402
import _sinh_dong_ik as IK  # noqa: E402
import _sinh_dong_khoa as KHOA  # noqa: E402
import _sinh_dong_khop as KHOP  # noqa: E402
import _sinh_dong_khung as KHUNG  # noqa: E402
import _sinh_dong_kiem as KIEM  # noqa: E402
import _sinh_dong_tay as TAY  # noqa: E402
import _sinh_dong_vai as VAI  # noqa: E402
import _sinh_dong_xoay as XOAY  # noqa: E402

MIEN = "dong"
# ca (tên npz) → (nhóm, hàm sinh(rng) -> (vao, ra, them, bao))
CA = {"khung_gia": ("khung", KHUNG.ca_khung), "xoay": ("xoay", XOAY.ca_xoay), "ik_hai_doan": ("ik", IK.ca_ik),
      "buoc": ("buoc", IK.ca_buoc), "chan": ("chan", CHAN.ca_chan), "tay": ("tay", TAY.ca_tay),
      "khop_chot_sau": ("khop", KHOP.ca_khop), "vai_chot_sau": ("vai", VAI.ca_vai),
      "di_bo_tung_buoc_chot_sau": ("di_buoc", KHUNG.ca_di_buoc)}
_NHOM_CLIP = {"di_bo": "di", "tho": "tho", "thu_bien_do": "thu"}
for _ca, (_dt, _k, _ts, _tam) in CLIP.CLIP.items():
    CA[_ca] = (_NHOM_CLIP[_dt], (lambda ca: lambda rng: CLIP.sinh_clip(ca))(_ca))
NHOM_TAM = {"khop", "vai", "thu", "di", "di_buoc"}


def _chon(chi: str | None) -> list:
    if not chi:
        return list(CA)
    nhom = set()
    for x in chi.split(","):
        nhom |= NHOM_TAM if x.strip() == "chot_sau" else {x.strip()}
    la = nhom - {n for n, _ in CA.values()}
    if la:
        sys.exit(f"nhóm lạ: {sorted(la)}; có: {sorted({n for n, _ in CA.values()})} hoặc chot_sau")
    return [ca for ca, (n, _) in CA.items() if n in nhom]


def sinh(ca: str):
    nhom, ham = CA[ca]
    seed = zlib.crc32(ca.encode()) & 0x7FFFFFFF
    import numpy as np
    vao, ra, them, bao = ham(np.random.default_rng(seed))
    mt = c.mo_ta(ca, them.pop("tam"), them.pop("ghi_chu"), seed=seed, nhom=nhom, phu_thuoc=c.PHU_THUOC[nhom], **them)
    return chung.ghi_vang(MIEN, ca, vao, ra, mt, truc="gltf"), bao


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--kiem", action="store_true", help="chỉ so băm, không ghi")
    ap.add_argument("--chi", help="danh sách nhóm, ngăn bởi dấu phẩy (chot_sau = các ca tạm)")
    ap.add_argument("--chi_tiet", action="store_true", help="in mọi dòng tự kiểm")
    a = ap.parse_args()
    thu_muc = chung.thu_muc_goc() / MIEN
    if a.kiem:
        sys.exit(1 if KIEM.kiem_bam(thu_muc) else 0)
    ds = _chon(a.chi)
    ok, dong, toan = KIEM.chay_pytest()
    print(f"pytest: {dong}")
    if not ok:
        print(toan[-4000:])
        sys.exit("DỪNG: pytest động tác đỏ — không sinh golden (không sửa bo_xuong)")
    t0 = time.perf_counter()
    for ca in ds:
        t = time.perf_counter()
        p, bao = sinh(ca)
        lech = [float(x) for d in bao for x in re.findall(r"lệch[^0-9]*?([0-9][0-9.e+-]*)", d)]
        print(f"{ca}: {p.stat().st_size / 1e6:.3f} MB, {time.perf_counter() - t:.1f} s, {len(bao)} dòng tự kiểm"
              + (f" (lệch max {max(lech):.3g})" if lech else ""))
        if a.chi_tiet:
            [print(d) for d in bao]
    print(f"KHOA.md: {KHOA.viet(thu_muc)} dòng")
    tong = list(thu_muc.glob("*.npz"))
    print(f"Tổng {len(tong)} npz trong {thu_muc}: {sum(p.stat().st_size for p in tong) / 1e6:.2f} MB; "
          f"{time.perf_counter() - t0:.1f} s")
    print("OK")


if __name__ == "__main__":
    main()
