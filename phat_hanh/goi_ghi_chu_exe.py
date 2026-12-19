"""Ghi chú trung thực về từng exe trong gói (XUAT-7.2): giờ sửa thật, sha256, và exe nào CŨ HƠN mã nguồn crate của nó.
Mã nguồn tính cả crate nội bộ mà exe phụ thuộc (path trong Cargo.toml, đệ quy).
Chỉ đọc (stat + băm), không build, không ghi vào dự án. Cảnh báo không chặn gói; chỉ để người nhận biết exe nào chưa phải bản mới."""
import os
import time
import tomllib
from pathlib import Path

import goi_gom

# exe -> crate sinh ra nó (tên thư mục trong crates/)
CRATE = {"xuong.exe": "xuong-cli", "xuong-xem.exe": "xuong-xem", "xuong-kiem.exe": "xuong-kiem",
         "kiem-vrm.exe": "xuong-kiem-vrm", "xuong-app.exe": "xuong-app"}


def _gio(t):
    return time.strftime("%Y-%m-%dT%H:%M:%S", time.localtime(t))


def _ma_nguon_moi_nhat(thu_muc_crate):
    """Giờ sửa mới nhất của Cargo.toml + src/**/*.rs + build.rs của MỘT crate (0 nếu không thấy)."""
    moi = 0.0
    cac = [thu_muc_crate / "Cargo.toml", thu_muc_crate / "build.rs", *(thu_muc_crate / "src").rglob("*.rs")]
    for f in cac:
        if f.is_file():
            moi = max(moi, f.stat().st_mtime)
    return moi


def _doc_toml(f):
    try:
        return tomllib.loads(f.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return {}


def _crate_noi_bo(goc, ten):
    """Tên các crate nội bộ (path) mà crate `ten` phụ thuộc trực tiếp ([dependencies] + [build-dependencies]; dạng
    `{ path = ".." }` hoặc `{ workspace = true }` tra trong [workspace.dependencies] của Cargo.toml gốc). Chỉ đọc file."""
    ws = _doc_toml(goc / "Cargo.toml").get("workspace", {}).get("dependencies", {})
    tm = goc / "crates" / ten
    cai = _doc_toml(tm / "Cargo.toml")
    ra = set()
    for muc in ("dependencies", "build-dependencies"):
        for ten_dep, v in cai.get(muc, {}).items():
            if isinstance(v, dict) and v.get("workspace"):
                g = ws.get(ten_dep)
                v = {**(g if isinstance(g, dict) else {}), **v}
            if isinstance(v, dict) and "path" in v:
                ra.add(Path(os.path.normpath(tm / v["path"])).name)
    return ra


def _bao_dong(goc, ten):
    """Đệ quy qua crate nội bộ. Trả (giờ sửa mới nhất, tên crate có giờ đó). Chu trình/trùng chỉ xét một lần."""
    thay, hang, moi, ai = set(), [ten], 0.0, ten
    while hang:
        c = hang.pop()
        if c in thay:
            continue
        thay.add(c)
        t = _ma_nguon_moi_nhat(goc / "crates" / c)
        if t > moi:
            moi, ai = t, c
        hang += sorted(_crate_noi_bo(goc, c) - thay)
    return moi, ai


def ghi_chu(goc, thu_muc_bin):
    """Trả (danh sách mục theo exe, danh sách cảnh báo). Mỗi mục: ten, crate, gio_exe, byte, sha256, gio_ma_nguon_moi_nhat, cu_hon_ma_nguon."""
    muc, canh_bao = [], []
    for ten, crate in CRATE.items():
        f = thu_muc_bin / ten
        if not f.is_file():
            continue
        t_exe = f.stat().st_mtime
        t_ma, tu_crate = _bao_dong(goc, crate)
        cu = t_ma > t_exe
        muc.append({"ten": ten, "crate": crate, "gio_exe": _gio(t_exe), "byte": f.stat().st_size,
                    "sha256": goi_gom.sha256_tep(f), "gio_ma_nguon_moi_nhat": _gio(t_ma) if t_ma else None,
                    "crate_moi_nhat": tu_crate if t_ma else None, "cu_hon_ma_nguon": cu})
        if cu:
            canh_bao.append(f"{ten} (dựng {_gio(t_exe)}) CŨ HƠN mã nguồn crate {tu_crate} (crate {crate} hoặc phụ thuộc nội bộ; sửa {_gio(t_ma)}): CHƯA phải bản mới, "
                            f"gói chép nguyên bản có sẵn, không dựng lại")
    return muc, canh_bao
