"""Thử gói trong thư mục sạch (XUAT-7.2): PATH chỉ còn System32 (không Python/cargo), mỗi exe khởi động ≤ 1 s,
kiem-vrm đọc được file .vrm mẫu với 0 lỗi. Thứ cần máy thật/cửa sổ thì ghi vào `khong_thu`, không giả vờ đạt."""
import os
import re
import shutil
import subprocess
import tempfile
import time
from pathlib import Path

NGUONG_GIAY = 1.0
# exe -> đối số khởi động an toàn (không mở cửa sổ). xuong-xem: `--help` (khoi_chay.rs) in trợ giúp rồi thoát, không cửa sổ;
# chỉ thử khi exe có đúng chuỗi trợ giúp (bản cũ không có `--help` sẽ MỞ cửa sổ, không được chạy).
THU = {"xuong.exe": ["--help"], "xuong-xem.exe": ["--help"], "xuong-kiem.exe": ["--help"], "kiem-vrm.exe": ["--help"], "xuong-app.exe": ["--help"]}
KHONG_THU = ()
CO_TRO_GIUP = {"xuong-xem.exe": "dùng: xuong-xem".encode("utf-8")}


def moi_truong_sach():
    sr = os.environ.get("SystemRoot", r"C:\Windows")
    return {"SystemRoot": sr, "PATH": str(Path(sr) / "System32"), "TEMP": os.environ.get("TEMP", sr), "TMP": os.environ.get("TEMP", sr)}


def _chay(lenh, env, cwd, han=30):
    t = time.perf_counter()
    try:
        kq = subprocess.run(lenh, env=env, cwd=cwd, capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=han)
        return kq.returncode, time.perf_counter() - t, (kq.stdout + kq.stderr).strip()
    except subprocess.TimeoutExpired:
        return None, time.perf_counter() - t, "hết giờ"


def thu_xuat(ra, env):
    """CHẠY THẬT `xuong.exe xuat --dang glb gia <tệp tạm>` (môi trường sạch, thư mục tạm mới): đòi mã 0 và tệp ra > 0 byte.
    Exe cũ chưa có `xuat` thì thoát ≠ 0 → không đạt (mục chờ miền GD còn)."""
    exe = ra / "xuong.exe"
    if not exe.is_file():
        return {"dat": False, "ghi_chu": "không có xuong.exe"}
    with tempfile.TemporaryDirectory(prefix="goi_xuat_") as t:
        out = Path(t) / "thu.glb"
        ma, giay, dau_ra = _chay([str(exe), "xuat", "--dang", "glb", "gia", str(out)], env, t)
        byte = out.stat().st_size if out.is_file() else 0
    return {"dat": ma == 0 and byte > 0, "ma": ma, "byte": byte, "giay": round(giay, 3),
            "dau_ra": re.sub(r"[A-Za-z]:[\\/][^\s:]*[\\/]([^\\/\s:]+)", r"\1", dau_ra)[-200:]}


def thu_sach(ra, goc):
    """Trả dict {dat, nguong_giay, exe:{ten:{ma,giay,dat}}, kiem_vrm_mau, khong_thu, path_co_python}."""
    env = moi_truong_sach()
    co_py = [t for t in ("python", "python3", "cargo", "rustc") if shutil.which(t, path=env["PATH"])]
    kq, khong_thu = {}, list(KHONG_THU)
    for ten, dso in THU.items():
        if not (ra / ten).is_file():
            khong_thu.append(ten)
            continue
        if ten in CO_TRO_GIUP and CO_TRO_GIUP[ten] not in (ra / ten).read_bytes():
            khong_thu.append(f"{ten} (chờ miền XEM: cờ thử nhanh không cửa sổ; exe này chưa có `--help`)")
            continue
        ma, giay, _ = _chay([str(ra / ten), *dso], env, ra)
        kq[ten] = {"ma": ma, "giay": round(giay, 3), "dat": ma == 0 and giay <= NGUONG_GIAY}
    mau = goc / "kiem/thu_vrm/ra/nguoi_k8.vrm"
    vrm = {"dat": False, "ghi_chu": "thiếu kiem-vrm.exe hoặc file mẫu"}
    if (ra / "kiem-vrm.exe").is_file() and mau.is_file():
        ma, giay, dau_ra = _chay([str(ra / "kiem-vrm.exe"), str(mau)], env, ra)
        vrm = {"dat": ma == 0, "ma": ma, "giay": round(giay, 3), "dau_ra": re.sub(r"[A-Za-z]:[\\/][^\s:]*[\\/]([^\\/\s:]+)", r"\1", dau_ra).replace("nguoi_k8", "mau_vrm")[-200:]}  # bỏ đường dẫn tuyệt đối và tên mẫu người thật khỏi GOI.json
    xuat = thu_xuat(ra, env)
    dat = bool(kq) and all(x["dat"] for x in kq.values()) and vrm["dat"] and not co_py
    return {"dat": dat, "nguong_giay": NGUONG_GIAY, "exe": kq, "kiem_vrm_mau": vrm, "xuat_glb": xuat, "khong_thu": khong_thu, "path_co_python_cargo": co_py}
