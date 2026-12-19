"""Cổng XUAT-7.1 (vai trò CLI cũ / khung_rs / luồng đổi / GD xác nhận), tách khỏi phu_san_pham.py. Mỗi hàm trả danh sách điều CÒN THIẾU.
Mã Rust được bỏ chú thích (`//`, `/* */` lồng nhau) và nội dung chuỗi (thường, raw, byte) trước khi so, nên chữ trong chú thích/chuỗi không đánh lừa được."""
import datetime
import re
import tomllib
from pathlib import Path

MOC_NGAY = datetime.date(2026, 12, 1)  # ngày lập bảng vai trò (file ghi trạng thái 2026-12-12; sớm hơn mốc này là vô lý)
_IMPL = re.compile(r"\bimpl\s*(?:<[^>{]*>)?\s*(?:\w+\s*::\s*)*Plugin\s+for\s+KhungRs\b[^{;]*\{")


class _Hong(Exception):
    pass


def _doc(goc, p):
    """Nội dung utf-8 của goc/p; None nếu không có file; _Hong nếu không đọc được utf-8."""
    f = goc / p
    if not f.is_file():
        return None
    try:
        return f.read_text(encoding="utf-8")
    except UnicodeDecodeError:
        raise _Hong(f"{p} không phải utf-8 (không đọc được)") from None


def bo_chu_thich_chuoi(s):
    """Mã Rust không còn chú thích và nội dung chuỗi (giữ xuống dòng để đếm dòng đúng)."""
    o, i, n = [], 0, len(s)
    while i < n:
        c = s[i]
        if s.startswith("//", i):
            j = s.find("\n", i)
            i = n if j < 0 else j
        elif s.startswith("/*", i):
            d, i = 1, i + 2
            while i < n and d:
                if s.startswith("/*", i):
                    d, i = d + 1, i + 2
                elif s.startswith("*/", i):
                    d, i = d - 1, i + 2
                else:
                    o.append("\n" if s[i] == "\n" else "")
                    i += 1
            o.append(" ")
        elif c == '"' or (c == "r" and (i == 0 or not (s[i - 1].isalnum() or s[i - 1] == "_" or s[i - 1] == "b")
                                        or (s[i - 1] == "b" and (i < 2 or not (s[i - 2].isalnum() or s[i - 2] == "_"))))
                          and re.match(r'r#*"', s[i:i + 40])):
            m = re.match(r'r(#*)"', s[i:]) if c == "r" else None
            dong = '"' + (m[1] if m else "")
            i += len(m[0]) if m else 1
            if m:
                j = s.find(dong, i)
            else:
                j = i
                while j < n and s[j] != '"':
                    j += 2 if s[j] == "\\" else 1
            j = n if j < 0 else j
            o.append('""' + "\n" * s.count("\n", i, j))
            i = min(n, j + len(dong))
        elif c == "'" and s[i + 1:i + 2] == "\\" and (j := s.find("'", i + 3)) > 0 and j - i < 12:
            o.append("''")
            i = j + 1
        elif c == "'" and s[i + 2:i + 3] == "'" and s[i + 1:i + 2] != "\n":
            o.append("''")
            i += 3
        else:
            o.append(c)
            i += 1
    return "".join(o)


def _impl_co_than(ma):
    """Có khối `impl [..] Plugin for KhungRs {..}` mà thân chứa ít nhất một `fn` (luật: impl rỗng không tính là plugin thật)."""
    for m in _IMPL.finditer(ma):
        d, j = 1, m.end()
        while j < len(ma) and d:
            d += (ma[j] == "{") - (ma[j] == "}")
            j += 1
        if re.search(r"\bfn\s+\w+", ma[m.end():j]):
            return True
    return False


def _khung_rs(goc):
    """khung_rs.rs: ≥ 30 dòng mã thật, ≥ 1500 ký tự (đã bỏ chú thích/chuỗi), impl Plugin có thân có `fn`; ung_dung.rs đăng ký khung_rs::KhungRs trong mã."""
    t = _doc(goc, "crates/xuong-cli/src/khung_rs.rs")
    if t is None:
        return ["chờ miền GD: plugin khung_rs (crates/xuong-cli/src/khung_rs.rs, GD-9.2)"]
    ma = bo_chu_thich_chuoi(t)
    dong = [s for s in ma.splitlines() if s.strip()]
    thieu = []
    if len(dong) < 30 or sum(len(s) for s in dong) < 1500:
        thieu.append(f"khung_rs.rs chỉ có {len(dong)} dòng mã thật (cần ≥ 30 dòng, ≥ 1500 ký tự, không tính chú thích/chuỗi)")
    if not _impl_co_than(ma):
        thieu.append("khung_rs.rs thiếu `impl Plugin for KhungRs` có thân (khối impl phải chứa ít nhất một `fn`)")
    if not re.search(r"\bkhung_rs\s*::\s*KhungRs\b", bo_chu_thich_chuoi(_doc(goc, "crates/xuong-cli/src/ung_dung.rs") or "")):
        thieu.append("ung_dung.rs không đăng ký khung_rs::KhungRs vào kho plugin")
    return thieu


def _luong_khung(goc):
    """luong/nguoi_khung.toml: đọc TOML thật, phải có [[buoc]] dung = "khung_rs.nguoi" (chú thích không tính)."""
    s = _doc(goc, "luong/nguoi_khung.toml")
    if s is None:
        return ["chờ miền GD: thiếu luong/nguoi_khung.toml (GD-9.2)"]
    try:
        t = tomllib.loads(s)
    except tomllib.TOMLDecodeError as e:
        return [f"luong/nguoi_khung.toml không đọc được: {e}"]
    if not any(isinstance(b, dict) and b.get("dung") == "khung_rs.nguoi" for b in t.get("buoc", [])):
        return ["chờ miền GD: luong/nguoi_khung.toml chưa có [[buoc]] dung = \"khung_rs.nguoi\" (GD-9.2)"]
    return []


def _dong_vai_tro(s):
    """Dòng bảng thật: '| a | b | c |' có ≥ 3 ô, mỗi ô ≥ 3 ký tự chữ/số (loại tiêu đề, '|---|', '| a | b |')."""
    if not s.startswith("| ") or s.startswith("| Phần") or s.startswith("|---"):
        return False
    o = s.strip().strip("|").split("|")
    return len(o) >= 3 and all(len(re.sub(r"\W", "", x)) >= 3 for x in o)


def _xac_nhan(goc, hom_nay=None):
    """Bảng vai trò: ≥ 4 dòng vai trò thật (ngoài khối ```); có dòng 'XAC_NHAN_GD: YYYY-MM-DD <ai>' ngoài khối ```,
    ngày trong [MOC_NGAY, hôm nay], tên người ≥ 3 ký tự chữ/số."""
    s = _doc(goc, "VAI_TRO_CLI_CU.md")
    if s is None:
        return ["thiếu VAI_TRO_CLI_CU.md (bảng vai trò)"]
    hom_nay = hom_nay or datetime.date.today()
    ngoai, trong = [], False
    for x in s.splitlines():
        if x.lstrip().startswith("```"):
            trong = not trong
        elif not trong:
            ngoai.append(x)
    hang = sum(1 for x in ngoai if _dong_vai_tro(x))
    thieu = [] if hang >= 4 else [f"VAI_TRO_CLI_CU.md chỉ có {hang} dòng vai trò thật (cần ≥ 4 dòng '| phần | quyết định | vì sao |', mỗi ô ≥ 3 ký tự chữ/số)"]
    ok = False
    for x in ngoai:
        m = re.match(r"XAC_NHAN_GD: (\d{4}-\d\d-\d\d)\s+(\S.*)$", x)
        try:
            ok = ok or bool(m) and len(re.sub(r"\W", "", m[2])) >= 3 and MOC_NGAY <= datetime.date.fromisoformat(m[1]) <= hom_nay
        except ValueError:
            pass
    if not ok:
        thieu.append(f"chờ miền GD: xác nhận bảng vai trò (dòng 'XAC_NHAN_GD: YYYY-MM-DD <ai>' ngoài khối ```, ngày từ {MOC_NGAY} đến hôm nay, tên ≥ 3 ký tự chữ/số, trong VAI_TRO_CLI_CU.md)")
    return thieu


def vai_tro(goc, hom_nay=None):
    """XUAT-7.1: khung_rs (mã thật) + luồng đổi (GD-9.2) + GD xác nhận bảng vai trò. Gọi qua phu_cong.py san-pham."""
    goc, thieu = Path(goc), []
    for ham, arg in ((_khung_rs, ()), (_luong_khung, ()), (_xac_nhan, (hom_nay,))):
        try:
            thieu += ham(goc, *arg)
        except _Hong as e:
            thieu.append(str(e))
    return thieu
