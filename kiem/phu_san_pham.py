"""Kiểm "sản phẩm đóng gói" của XUAT-7.x, KIEM-4.2 và ảnh chuẩn KIEM-3.1 (tách khỏi phu_cong.py cho gọn).
Mỗi hàm trả danh sách điều CÒN THIẾU; rỗng = đạt. Phần phụ thuộc miền khác được ghi "chờ miền <tên>: <cái gì>".
KHÔNG nới: thiếu sản phẩm thật thì cổng trượt, không có đường tắt."""
import hashlib
import os
import re
import struct
import sys
import tomllib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))  # python -I không tự thêm thư mục script
import anh_png  # noqa: E402
import chup_anh_chuan  # noqa: E402
import duyet_them  # noqa: E402
from phu_vai_tro import vai_tro  # noqa: E402,F401  (XUAT-7.1, tách file)
from phu_zip import BIN_BAT_BUOC, goi_phat_hanh  # noqa: E402,F401

MIEN_99 = ("LOI", "DA", "DONG", "MAT", "TOC", "XEM")


def _dong(goc, p):
    f = goc / p
    return f.read_text(encoding="utf-8").splitlines() if f.is_file() else None


def _sha(b):
    return hashlib.sha256(b).hexdigest()


def _muc_viec(d):
    """{N: dòng của mục '## Việc N'} (đến tiêu đề '## ' kế tiếp)."""
    kq, cur = {}, None
    for x in d:
        m = re.match(r"## Việc ([1-5])\b", x)
        if m or x.startswith("## "):
            cur = m[1] if m else None
            if m:
                kq[cur] = []
        elif cur:
            kq[cur].append(x)
    return kq


def huong_dan(goc):
    """XUAT-7.3: HUONG_DAN.md ≤ 200 dòng, đủ 5 việc, mỗi việc ≥ 1 khối lệnh ```powershell và ≥ 3 dòng chữ;
    mỗi chỗ còn '[CHỜ MIỀN ...]' là một điều thiếu."""
    d = _dong(goc, "HUONG_DAN.md")
    if d is None:
        return ["thiếu HUONG_DAN.md"]
    thieu = [f"HUONG_DAN.md {len(d)} dòng > 200"] if len(d) > 200 else []
    viec = _muc_viec(d)
    if sorted(viec) != list("12345"):
        thieu.append(f"HUONG_DAN.md có {len(viec)}/5 mục '## Việc N'")
    for n, dong in sorted(viec.items()):
        trong, khoi, chu, lenh = False, 0, 0, 0
        for x in dong:
            if x.startswith("```"):
                if not trong and not x.startswith("```powershell"):
                    thieu.append(f"Việc {n}: khối lệnh phải mở bằng ```powershell")
                if trong and lenh:
                    khoi += 1  # chỉ tính khối có ≥ 1 dòng lệnh thật
                trong, lenh = not trong, 0
            elif trong:
                lenh += 1 if x.strip() and not x.strip().startswith("#") else 0
            elif x.strip():
                chu += 1
        if trong:
            thieu.append(f"Việc {n}: khối lệnh không đóng")
        if khoi < 1 or chu < 3:
            thieu.append(f"Việc {n}: {khoi} khối lệnh có lệnh thật, {chu} dòng chữ (cần ≥ 1 khối và ≥ 3 dòng chữ)")
    cho = sorted({m for s in d for m in re.findall(r"[\[(]\s*CHỜ MIỀN [^\])]+[\])]", s, re.IGNORECASE)})
    thieu += [f"HUONG_DAN.md còn {m}" for m in cho]
    return thieu


COT_TSV = ["duong_dan", "ly_do", "thay_bang", "co", "dieu_kien"]


def de_xuat_xoa(goc):
    """XUAT-7.4: tsv 5 cột, MỌI dòng ghi 'cần người dùng cho phép'."""
    d = _dong(goc, "kiem/de_xuat_xoa.tsv")
    if d is None:
        return ["thiếu kiem/de_xuat_xoa.tsv"]
    thieu = []
    if d[0].split("\t") != COT_TSV:
        thieu.append(f"dòng tiêu đề phải là {COT_TSV}")
    dl = [(i + 2, s) for i, s in enumerate(d[1:]) if s.strip()]
    if not dl:
        thieu.append("tsv không có dòng dữ liệu")
    for i, s in dl:
        if len(s.split("\t")) != 5:
            thieu.append(f"dòng {i} không đủ 5 cột")
        if "cần người dùng cho phép" not in s:
            thieu.append(f"dòng {i} thiếu 'cần người dùng cho phép'")
        p = Path(os.path.expandvars(s.split("\t")[0].strip()))
        if not (p if p.is_absolute() else goc.resolve().parent / p).exists():
            thieu.append(f"dòng {i}: đường dẫn không tồn tại: {s.split(chr(9))[0][:80]}")
    return thieu


def ids_cong(goc):
    """Tập id cổng đọc bằng TOML thật từ kiem/cong/*.toml (không khớp chuỗi trong chú thích). Tệp hỏng → không có id nào của tệp đó."""
    kq = set()
    for t in sorted((goc / "kiem/cong").glob("*.toml")):
        try:
            kq |= {c["id"] for c in tomllib.loads(t.read_text(encoding="utf-8")).get("cong", []) if "id" in c}
        except (ValueError, OSError, TypeError, AttributeError):  # toml hỏng / sai mã hoá / sai kiểu (cong = 5, id = [..])
            pass
    return kq


def toan_du_an(goc):
    """KIEM-4.2: mọi miền có cổng cuối *-99.1 (thiếu = trượt; cổng tổng chạy bằng kiem/cong_tong.py)."""
    co = ids_cong(goc)
    return [f"chờ miền {m}: cổng cuối {m}-99.1 chưa có trong kiem/cong/*.toml" for m in MIEN_99 if f"{m}-99.1" not in co]


def duyet_anh_chuan(goc):
    """KIEM-3.1: DUYET.toml do NGƯỜI DÙNG duyệt có bảng [anh] với ĐÚNG 12 tên (4 ca × 3 góc), mỗi ảnh là PNG hợp lệ
    (chữ ký + IHDR + IEND, > 1 KB), sha256 khớp, có người duyệt + ngày (lần đầu và mỗi [[duyet_them]])."""
    d = goc / "kiem/anh_chuan/kiem"
    f = d / "DUYET.toml"
    if not f.is_file():
        return ["chờ người dùng: chưa duyệt ảnh chuẩn (thiếu kiem/anh_chuan/kiem/DUYET.toml)"]
    try:
        t = tomllib.loads(f.read_text(encoding="utf-8"))
    except tomllib.TOMLDecodeError as e:
        return [f"DUYET.toml không đọc được: {e}"]
    bang = t.get("anh") or {}
    if not isinstance(bang, dict):
        return ["DUYET.toml [anh] phải là bảng tên = sha256"]
    thieu = duyet_them.kiem_lan_duyet(t, set(bang), d)  # mỗi ảnh thuộc đúng một lần duyệt có ngày + lời
    cho = sorted(chup_anh_chuan.ten_anh_chuan())
    if sorted(bang) != cho:
        thieu.append(f"DUYET.toml [anh] phải có ĐÚNG 12 tên {cho[:2]}…: thiếu {sorted(set(cho) - set(bang))}, thừa {sorted(set(bang) - set(cho))}")
    sha_ten = {}
    for ten, h in bang.items():
        b = (d / ten).read_bytes() if (d / ten).is_file() else None
        if b is None or _sha(b) != h:
            thieu.append(f"ảnh {ten} thiếu hoặc không khớp sha256 đã duyệt")
        elif not anh_png.la_png_hop_le(b):
            thieu.append(f"ảnh {ten} không phải PNG hợp lệ (> 1 KB, chữ ký/IHDR/IEND)")
        else:
            rong, cao = struct.unpack(">II", b[16:24])  # IHDR: rộng, cao
            if rong < 64 or cao < 64:
                thieu.append(f"ảnh {ten} quá nhỏ ({rong}x{cao}; cần rộng, cao ≥ 64)")
            sha_ten.setdefault(_sha(b), []).append(ten)
    thieu += [f"ảnh trùng nội dung (sha256 giống nhau): {v}" for v in sha_ten.values() if len(v) > 1]
    return thieu


def kiem(ma, goc, *them):
    """Điểm vào: trả danh sách điều thiếu của mục `ma`, hoặc None nếu ID không hỗ trợ. `them`: XUAT-7.2 nhận đường dẫn zip chỉ định."""
    ham = {"XUAT-7.1": vai_tro, "XUAT-7.2": goi_phat_hanh, "XUAT-7.3": huong_dan, "XUAT-7.4": de_xuat_xoa, "KIEM-4.2": toan_du_an}
    return ham[ma](goc, *them) if ma in ham else None
