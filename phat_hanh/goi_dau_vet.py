"""Thông tin dựng + dấu vết máy trong exe cho GOI.json (XUAT-7.2). Chỉ đọc. `THONG_TIN_DUNG.json` nằm cạnh exe (do người dựng ghi:
cờ dựng đã bỏ tên máy, giờ mã nguồn xuong-mat*). Không ghi đường dẫn tuyệt đối vào GOI.json (cổng zip sẽ chặn)."""
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "kiem"))
import phu_zip_exe  # noqa: E402

import goi_gom  # noqa: E402


def _tuong_doi(goc, thu_muc):
    try:
        return Path(thu_muc).resolve().relative_to(Path(goc).resolve()).as_posix()
    except ValueError:
        return "(ngoài cây xuong)"


def thong_tin(goc, thu_muc_bin):
    """Trả dict: thu_muc_exe, thong_tin_dung (đọc từ THONG_TIN_DUNG.json hoặc None), dau_vet_trong_exe {exe: {nhãn: số lần}}, tong_dau_vet."""
    tt = None
    f = Path(thu_muc_bin) / "THONG_TIN_DUNG.json"
    if f.is_file():
        tt = json.loads(f.read_text(encoding="utf-8"))
    dau = {}
    for ten in goi_gom.BIN:
        p = Path(thu_muc_bin) / ten
        if p.is_file():
            dau[ten] = phu_zip_exe.dem(p.read_bytes())
    return {"thu_muc_exe": _tuong_doi(goc, thu_muc_bin), "thong_tin_dung": tt, "dau_vet_trong_exe": dau,
            "tong_dau_vet": sum(phu_zip_exe.tong(v) for v in dau.values())}
