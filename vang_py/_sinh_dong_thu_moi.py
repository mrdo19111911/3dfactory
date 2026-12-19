"""Golden THỬ BIÊN ĐỘ theo Python HIỆN TẠI (DONG-3.3), ghi FILE MỚI, không đè golden TẠM `thu_bien_do_*_chot_sau`:
    xuong/vang/dong/thu_bien_do_h0_ngon_moi.npz, thu_bien_do_h0_thieu_moi.npz
Golden này KHÔNG chính thức: pytest bo_xuong đang đỏ (test_dong_khuyu) nên sinh_dong.py chặn; test Rust dùng nó để
`#[ignore = "chờ Python chốt"]`. md5 nguồn ghi trong _mo_ta.tep_nguon (+ ghi_chu: _dong_thu.py, _dong_khop.py).

Chạy từ D:\\single-person-v4 (env: OPENBLAS_NUM_THREADS=1 PYTHONIOENCODING=utf-8 PYTHONPATH=D:/single-person-v4):
    python xuong/vang_py/_sinh_dong_thu_moi.py
"""
from __future__ import annotations

import hashlib
import os
import sys
import zlib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
GOC = Path(os.environ.get("SP4_GOC") or Path(__file__).resolve().parents[2])
sys.path.insert(1, str(GOC))
import numpy as np  # noqa: E402

import _sinh_dong_chung as c  # noqa: E402
import _sinh_dong_clip as CLIP  # noqa: E402
import chung  # noqa: E402

CA = {"thu_bien_do_h0_ngon_moi": ("thu_bien_do", "h0_ngon", {}, True),
      "thu_bien_do_h0_thieu_moi": ("thu_bien_do", "h0_thieu", {}, True)}


def md5(ten: str) -> str:
    return hashlib.md5((GOC / "bo_xuong" / ten).read_bytes()).hexdigest()


def main():
    thu_muc = chung.thu_muc_goc() / "dong"
    for ca, gt in CA.items():
        if (thu_muc / f"{ca}.npz").exists():
            sys.exit(f"DỪNG: {ca}.npz đã có — không ghi đè (đổi tên ca nếu cần sinh lại)")
        CLIP.CLIP[ca] = gt
        vao, ra, them, bao = CLIP.sinh_clip(ca)
        seed = zlib.crc32(ca.encode()) & 0x7FFFFFFF
        ghi = (them["ghi_chu"] + f"; KHÔNG CHÍNH THỨC (pytest bo_xuong đỏ); _dong_thu.py md5 {md5('_dong_thu.py')}, "
               f"_dong_khop.py md5 {md5('_dong_khop.py')}, dong_tac.py md5 {md5('dong_tac.py')}")
        mt = c.mo_ta(ca, True, ghi, seed=seed, nhom="thu", phu_thuoc=c.PHU_THUOC["thu"])
        p = chung.ghi_vang("dong", ca, vao, ra, mt, truc="gltf")
        print(f"{ca}: {p.stat().st_size / 1e6:.3f} MB, F={int(np.asarray(ra['so_khung']))}; " + "; ".join(bao))
    print("OK")


if __name__ == "__main__":
    main()
