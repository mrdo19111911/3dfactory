"""K1: so từng mảng golden (xuong/vang/da) với bản chạy lại (KIEM_TAM/da) — phải trùng bit; _mo_ta bỏ 'ngay'.
Đọc lại mỗi file bằng chung.doc_vang. In JSON kết quả, dòng cuối OK/LOI."""
from __future__ import annotations

import json
import sys

import numpy as np

from _kc import TAM, VANG

sys.path.insert(0, str(VANG.parent / "vang_py"))
import chung  # noqa: E402


def _mt(s):
    m = json.loads(str(s))
    m.pop("ngay", None)
    return m


def main():
    a = sorted(p.name for p in (VANG / "da").glob("*.npz") if p.name.startswith(("lbs_", "phu_")))
    b = sorted(p.name for p in (TAM / "da").glob("*.npz") if p.name.startswith(("lbs_", "phu_")))
    loi, so_mang, so_mt_khac = [], 0, 0
    if a != b:
        loi.append(f"tập file khác: chỉ golden {sorted(set(a) - set(b))}, chỉ chạy lại {sorted(set(b) - set(a))}")
    for ten in sorted(set(a) & set(b)):
        with np.load(VANG / "da" / ten) as za, np.load(TAM / "da" / ten) as zb:
            if sorted(za.files) != sorted(zb.files):
                loi.append(f"{ten}: tập khoá khác")
                continue
            for k in za.files:
                if k == "_mo_ta":
                    ma, mb = _mt(za[k]), _mt(zb[k])
                    if ma != mb:
                        so_mt_khac += 1
                        kh = [x for x in set(ma) | set(mb) if ma.get(x) != mb.get(x)]
                        loi.append(f"{ten}: _mo_ta khác ở {kh}")
                    continue
                x, y = za[k], zb[k]
                so_mang += 1
                if x.dtype != y.dtype or x.shape != y.shape or x.tobytes() != y.tobytes():
                    loi.append(f"{ten}:{k} KHÁC BIT")
        chung.doc_vang("da", ten[:-4])  # đọc lại được bằng hàm chuẩn
    print(json.dumps({"so_file": len(a), "so_mang_so": so_mang, "mo_ta_khac": so_mt_khac, "loi": loi},
                     ensure_ascii=False, indent=1))
    print("OK" if not loi else "LOI")


if __name__ == "__main__":
    main()
