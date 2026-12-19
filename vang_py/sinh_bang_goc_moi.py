"""Sinh BẢNG GỐC MỚI cho so_da_goc.py từ xuong/vang/da/do_tong.json hiện tại (DA-0.3b, quyết định 2026-12-11).

Chạy từ D:\\single-person-v4 (env như sinh_da_do.py):  python xuong/vang_py/sinh_bang_goc_moi.py
Ghi xuong/vang/da/do_da_goc_2026-12-11.json = {"nguon": {ngày, sha256 do_tong + các file nguồn}, "khuyu", "khop_lan2"}.
Bảng cũ (SOI_DA) giữ nguyên ở do_soi_da_goc_cu_2026-12-11.json. Khi sha256 nguồn đổi mà bảng lệch thì sinh lại có chủ ý.
"""
from __future__ import annotations

import hashlib, json, sys, datetime  # noqa: E401
from pathlib import Path

VP = Path(__file__).resolve().parent
sys.path.insert(0, str(VP))
import so_da_goc as sdg  # noqa: E402
import sinh_da_do as sd  # noqa: E402

DICH = sdg.BANG_MOI


def sha(p: Path) -> str:
    return hashlib.sha256(p.read_bytes()).hexdigest()


def main():
    tep_tong = sdg.VANG_DA / "do_tong.json"
    tu_the = json.loads(tep_tong.read_text(encoding="utf-8"))["tu_the"]
    m1, m2 = sdg.tach_muc(tu_the)
    nguon = {"ngay": datetime.date.today().isoformat(), "tu": "xuong/vang/da/do_tong.json",
             "sha256_do_tong": sha(tep_tong),
             "sha256_nguon": {str(p.relative_to(sd.GOC)).replace("\\", "/"): sha(p) for p in sd.tep_nguon() if p.exists()}}
    DICH.write_text(json.dumps({"nguon": nguon, "khuyu": m1, "khop_lan2": m2}, ensure_ascii=False, indent=1),
                    encoding="utf-8")
    print(f"đã ghi {DICH}: khuyu {len(m1)} tư thế, khop_lan2 {len(m2)}, {len(nguon['sha256_nguon'])} file nguồn")


if __name__ == "__main__":
    main()
