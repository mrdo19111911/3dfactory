"""Kiểm gói zip phát hành (XUAT-7.2). Trả danh sách điều CÒN THIẾU; rỗng = đạt. Chỉ SIẾT, không có đường tắt:
mỗi exe > 100 KB + bắt đầu 'MZ'; bảng sha256 phủ ĐÚNG tập file trong zip và tính lại khớp; khớp GOI.json; giấy phép đủ."""
import hashlib
import json
import re
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import phu_zip_exe  # noqa: E402

BIN_BAT_BUOC = ("xuong.exe", "xuong-xem.exe", "xuong-kiem.exe", "kiem-vrm.exe", "xuong-app.exe")
CO_EXE_TOI_THIEU = 100 * 1024
DUONG_TUYET_DOI = re.compile(r"(?<![A-Za-z0-9])[A-Za-z]:[\\/]|\\\\[A-Za-z0-9_.$-]+\\|(?<![A-Za-z0-9_.])/(?:[a-zA-Z]|mnt/[a-z])/[^\s\"']")
# Đường dẫn máy làm việc cấm trong MỌI tệp văn bản của gói: thư mục người dùng, /home/, gốc dự án tuyệt đối.
# `(?<![A-Za-z0-9])` để `https:/` không khớp nhầm thành ổ đĩa `s:/`.
DUONG_MAY = re.compile(r"(?<![A-Za-z0-9])[A-Za-z]:[\\/]+Users[\\/]|(?<![A-Za-z0-9_.])/home/|(?<![A-Za-z0-9])[A-Za-z]:[\\/]+single-person-v4", re.IGNORECASE)
DUOI_VAN_BAN = (".toml", ".md", ".json", ".txt", ".html", ".htm")
GP_CAN_TOI_THIEU = 100  # số crate bên thứ ba cần giấy phép tối thiểu (bản thật ~ vài trăm)


def _sha(b):
    return hashlib.sha256(b).hexdigest()


def _bang_sha(zf, ten, thieu):
    """Đọc BANG_SHA256.txt; kiểm tập tên == tập file trong zip (trừ bảng và GOI.json) và sha tính lại khớp."""
    bang = {}
    for s in zf.read("BANG_SHA256.txt").decode("utf-8").splitlines():
        m = re.fullmatch(r"([0-9a-f]{64})  (.+)", s)
        if not m:
            thieu.append(f"BANG_SHA256 dòng sai dạng: {s[:70]}")
            continue
        bang[m[2]] = m[1]
    if not bang:
        thieu.append("BANG_SHA256.txt rỗng (không phủ file nào)")
    can = {n for n in ten if n not in ("BANG_SHA256.txt", "GOI.json")}
    if set(bang) != can:
        thieu.append(f"BANG_SHA256 không phủ đúng tập file trong zip: thiếu {sorted(can - set(bang))[:5]}, thừa {sorted(set(bang) - can)[:5]}")
    for n, h in bang.items():
        if n in ten and _sha(zf.read(n)) != h:
            thieu.append(f"BANG_SHA256 sha sai: {n}")
            break
    return bang


def _exe(zf, ten, g, thieu, ten_nguoi=None, ten_may=None):
    cho = {b["ten"]: b for b in g.get("bin", []) if isinstance(b, dict) and "ten" in b}
    for b in BIN_BAT_BUOC:
        if b not in ten:
            thieu.append(f"thiếu {b}")
            continue
        d = zf.read(b)
        if len(d) <= CO_EXE_TOI_THIEU or d[:2] != b"MZ":
            thieu.append(f"{b} không phải exe thật ({len(d)} byte, đầu {d[:2]!r}; cần > 100 KB và 'MZ')")
        if b not in cho or cho[b].get("sha256") != _sha(d) or cho[b].get("co") != len(d):
            thieu.append(f"{b} không khớp mục bin trong GOI.json (sha256/cỡ)")
        kq = {k: v for k, v in phu_zip_exe.dem(d, ten_nguoi, ten_may).items() if v}
        if kq:
            thieu.append(f"{b} nhúng dấu vết máy làm việc (Users\\, tên người dùng/máy, single-person-v4): {kq}")


def _goi_json(zf, ten, g, thieu):
    thieu += [f"GOI.json thiếu: {x}" for x in g.get("thieu", [])]
    thieu += [f"GOI.json chờ miền: {x}" for x in g.get("cho_mien", [])]
    if not g.get("gd_ban_cuoi"):
        thieu.append("chờ miền GD: exe giao diện bản cuối (GD-8.1) chưa được xác nhận trong GOI.json")
    ts = g.get("thu_sach", {})
    if not ts.get("dat"):
        thieu.append("thử thư mục sạch (PATH không Python/cargo, mỗi exe ≤1 s) chưa đạt")
    if ts.get("khong_thu"):
        thieu.append(f"exe chưa thử khởi động: {ts['khong_thu']}")
    if not set(ts.get("exe", {})) >= set(BIN_BAT_BUOC):
        thieu.append("thu_sach chưa phủ đủ 5 exe")
    gp = g.get("giay_phep", {})
    gp_dir = {n.split("/")[1] for n in ten if n.startswith("GIAY_PHEP_BEN_THU_BA/") and n.count("/") >= 2}
    if not isinstance(gp.get("can"), int) or gp["can"] < GP_CAN_TOI_THIEU or gp.get("thieu") != []:
        thieu.append(f"giấy phép bên thứ ba: cần={gp.get('can')}, thiếu={gp.get('thieu')} (phải cần ≥ {GP_CAN_TOI_THIEU} và thiếu rỗng)")
    elif gp.get("co_tep", 0) + gp.get("chi_khai_bao", 0) != gp["can"]:
        thieu.append("giấy phép: co_tep + chi_khai_bao != can")
    elif len(gp_dir) != gp.get("co_tep"):
        thieu.append(f"giấy phép: số thư mục thật trong GIAY_PHEP_BEN_THU_BA/ = {len(gp_dir)} != co_tep = {gp.get('co_tep')}")
    rong = sorted(n for n in ten if n.startswith("GIAY_PHEP_BEN_THU_BA/") and not zf.read(n).strip())
    if rong:
        thieu.append(f"file giấy phép rỗng (0 byte): {rong[:3]}")
    if not any(n.startswith("GIAY_PHEP_BEN_THU_BA/") for n in ten):
        thieu.append("thiếu thư mục GIAY_PHEP_BEN_THU_BA/ (không có file giấy phép nào)")


def _duong_may(zf, ten, thieu):
    """Quét MỌI tệp văn bản (toml, md, json, txt, html) tìm đường dẫn máy làm việc; có = lỗi (liệt kê tối đa 5 tệp)."""
    loi = []
    for n in sorted(ten):
        if n.lower().endswith(DUOI_VAN_BAN):
            m = DUONG_MAY.search(zf.read(n).decode("utf-8", errors="replace"))
            if m:
                loi.append(f"{n} (`{m[0]}`)")
    if loi:
        thieu.append(f"đường dẫn máy làm việc lộ trong {len(loi)} tệp văn bản: {'; '.join(loi[:5])}")


def kiem_zip(z, ten_nguoi=None, ten_may=None):
    thieu = []
    with zipfile.ZipFile(z) as zf:
        if zf.testzip():
            return [f"{z.name}: zip hỏng"]
        ten = {n for n in zf.namelist() if not n.endswith("/")}
        for b in ("GOI.json", "BANG_SHA256.txt", "GIAY_PHEP_BEN_THU_BA.md"):
            if b not in ten:
                thieu.append(f"thiếu {b}")
            elif not zf.read(b).strip():
                thieu.append(f"{b} rỗng")
        if "GOI.json" in ten:
            txt = zf.read("GOI.json").decode("utf-8")
            if DUONG_TUYET_DOI.search(txt):
                thieu.append("GOI.json chứa đường dẫn tuyệt đối (lộ máy làm việc)")
            try:
                g = json.loads(txt)
            except json.JSONDecodeError as e:
                return [f"{z.name}: GOI.json không đọc được: {e}"]
            if not isinstance(g, dict):
                return [f"{z.name}: GOI.json không phải đối tượng"]
            _exe(zf, ten, g, thieu, ten_nguoi, ten_may)
            _goi_json(zf, ten, g, thieu)
        else:
            _exe(zf, ten, {}, thieu, ten_nguoi, ten_may)
        if "BANG_SHA256.txt" in ten:
            _bang_sha(zf, ten, thieu)
        _duong_may(zf, ten, thieu)
    return [f"{z.name}: {x}" for x in thieu]


def goi_phat_hanh(goc, zip_chi_dinh=None):
    """XUAT-7.2: dong_goi.ps1 + zip ≤ 60 MB. Chỉ xét zip được chỉ định, nếu không thì zip MỚI NHẤT (không xét zip cũ)."""
    thieu = []
    if not (goc / "phat_hanh/dong_goi.ps1").is_file():
        thieu.append("thiếu phat_hanh/dong_goi.ps1")
    zips = [Path(zip_chi_dinh)] if zip_chi_dinh else sorted((goc / "phat_hanh").glob("xuong-*-win64.zip"), key=lambda p: p.stat().st_mtime)[-1:]
    if not zips:
        thieu.append("thiếu phat_hanh/xuong-<ver>-win64.zip (chạy dong_goi.py --zip khi đủ exe; thiếu exe thì không ra zip)")
    for z in zips:
        if not z.is_file():
            thieu.append(f"không thấy {z}")
            continue
        if z.stat().st_size > 60e6:
            thieu.append(f"{z.name} > 60 MB")
        thieu += kiem_zip(z)
    return thieu
