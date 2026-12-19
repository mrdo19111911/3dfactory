"""DA-99.1 (cổng DA-0.2): so golden xuong/vang/da với bản SINH LẠI ở thư mục khác — KHÔNG ghi gì.

    python xuong/vang_py/sinh_da_so_lai.py <thư_mục_vang_sinh_lại> [--bo <tên file nguồn>]...

So mọi file `lbs_*.npz`, `phu_*.npz` (không kể `phu14_*`): tập file, tập khoá, từng mảng trùng bit (dtype, shape,
bytes); `_mo_ta` trùng sau khi bỏ `ngay` và bỏ các mục `tep_nguon` có tên trong `--bo` (mặc định: chính script sinh
`sinh_da_phu.py` — đổi script sinh như thêm cờ `--f32` không đổi dữ liệu; md5 các `_phu_*.py` vẫn phải trùng).
In tóm tắt; dòng cuối OK / LOI; mã thoát 0 / 1.
"""
from __future__ import annotations

import json
import sys
from pathlib import Path

import numpy as np

VANG = Path(__file__).resolve().parents[1] / "vang" / "da"


def _mo_ta(z, bo: set[str]) -> dict:
    m = json.loads(str(z["_mo_ta"]))
    m.pop("ngay", None)
    if isinstance(m.get("tep_nguon"), list):
        m["tep_nguon"] = [t for t in m["tep_nguon"] if Path(str(t.get("duong_dan", ""))).name not in bo]
    return m


def _ds(thu_muc: Path) -> list[str]:
    return sorted(p.name for p in thu_muc.glob("*.npz")
                  if p.name.startswith(("lbs_", "phu_")) and not p.name.startswith("phu14_"))


def so(moi: Path, bo: set[str]) -> list[str]:
    loi = []
    a, b = _ds(VANG), _ds(moi)
    if a != b:
        loi.append(f"tập file khác: chỉ golden {sorted(set(a) - set(b))}, chỉ sinh lại {sorted(set(b) - set(a))}")
    so_mang = 0
    for ten in sorted(set(a) & set(b)):
        with np.load(VANG / ten, allow_pickle=False) as za, np.load(moi / ten, allow_pickle=False) as zb:
            if sorted(za.files) != sorted(zb.files):
                loi.append(f"{ten}: tập khoá khác")
                continue
            if _mo_ta(za, bo) != _mo_ta(zb, bo):
                loi.append(f"{ten}: _mo_ta khác")
            for k in za.files:
                if k == "_mo_ta":
                    continue
                x, y = za[k], zb[k]
                so_mang += 1
                if x.dtype != y.dtype or x.shape != y.shape or x.tobytes() != y.tobytes():
                    loi.append(f"{ten}:{k} KHÁC BIT")
    print(f"{len(a)} file golden, {len(b)} file sinh lại, {so_mang} mảng so, {len(loi)} lỗi; bỏ qua băm nguồn: {sorted(bo)}")
    for x in loi[:40]:
        print("  ", x)
    return loi


def main(argv: list[str]) -> int:
    if not argv:
        print(__doc__)
        return 2
    bo = {"sinh_da_phu.py"}
    for i, x in enumerate(argv):
        if x == "--bo" and i + 1 < len(argv):
            bo.add(argv[i + 1])
    loi = so(Path(argv[0]) / "da" if (Path(argv[0]) / "da").is_dir() else Path(argv[0]), bo)
    print("OK" if not loi else "LOI")
    return 0 if not loi else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
