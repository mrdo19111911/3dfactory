"""Kiểm DA-0.3 việc 1: so từng mảng (ra.* và vao.*) giữa golden xuong/vang/da/do_*.npz và bản chạy lại ở thư mục khác;
so md5/sha của file nguồn hiện tại với _mo_ta.tep_nguon. Chạy: python so_bit.py <thư_mục_da_chạy_lại>"""
import hashlib, json, sys  # noqa: E401
from pathlib import Path

import numpy as np

GOLD = Path(__file__).resolve().parents[2] / "vang" / "da"


def bam(p):
    b = Path(p).read_bytes()
    return {"md5": hashlib.md5(b).hexdigest(), "sha256": hashlib.sha256(b).hexdigest()}


def main(moi_dir):
    moi_dir = Path(moi_dir)
    khac_tong, tep_doi = 0, set()
    for g in sorted(GOLD.glob("do_*.npz")):
        m = moi_dir / g.name
        if not m.exists():
            print("THIEU", g.name); khac_tong += 1; continue
        with np.load(g, allow_pickle=False) as a, np.load(m, allow_pickle=False) as b:
            ka = [k for k in a.files if not k.startswith("_")]
            kb = [k for k in b.files if not k.startswith("_")]
            khac = [k for k in ka if k not in kb or a[k].dtype != b[k].dtype or a[k].shape != b[k].shape
                    or a[k].tobytes() != b[k].tobytes()]
            khac += [k for k in kb if k not in ka]
            mt = json.loads(str(a["_mo_ta"]))
        for t in mt.get("tep_nguon", []):
            p = t["duong_dan"]
            if Path(p).exists():
                h = bam(p)
                cu = " ".join(str(v) for k, v in t.items() if k in ("md5", "sha256", "bam"))
                if h["md5"] not in cu and h["sha256"] not in cu:
                    tep_doi.add(Path(p).name)
            else:
                tep_doi.add(Path(p).name + "(mat)")
        print(f"{g.name}: {len(ka)} khoá, khác {len(khac)}", (khac[:5] if khac else ""))
        khac_tong += len(khac)
    print("tep nguon khac bam so voi _mo_ta:", sorted(tep_doi) or "khong")
    print("KET_QUA", "TRUNG_BIT" if khac_tong == 0 else f"KHAC {khac_tong}")


if __name__ == "__main__":
    main(sys.argv[1])
