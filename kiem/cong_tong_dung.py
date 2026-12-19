"""Bước DỰNG SẴN của cổng tổng (KIEM-4.2): biên dịch trước các cổng của lượt để ranh 10 s/cổng chỉ đo thời gian CHẠY, không đo biên dịch.
Suy lệnh dựng từ `lenh` của từng cổng trong kiem/cong/*.toml (KHÔNG đoán): cargo test/bench → thêm --no-run, cắt phần sau `--`;
cargo run → cargo build cùng cờ; cargo build/check/clippy giữ nguyên; `cmd /C "a && b"` tách theo && rồi suy từng đoạn; `python kiem/do/lay_do.py <crate> <test> ..` → cargo test --offline --release -p <crate> --test <test> --no-run
(đúng lệnh lay_do.py tự chạy). Gộp lệnh trùng. Không --workspace, không lệnh cargo thiếu -p (sẽ dựng cả cây), không cargo clean.
Script .py: `phu_cong.py`/`cong_tong.py` chỉ chạy cargo ở subcommand trong bảng PY_CARGO (nay chỉ `phu_cong.py quan-ao`), còn lại không cần dựng; script khác có chữ `cargo` trong lệnh/mã = KHÔNG DỰNG SẴN ĐƯỢC (in danh sách, không đoán). Còn lại (cmd, findstr, python thuần) không cần dựng.
CHO_PHEP: lệnh dựng có `-p <crate>` trong bảng này bị LOẠI khỏi danh sách chạy (in kèm lý do, không chạy bằng đường nào khác).
Xem kế hoạch (không chạy): python kiem/cong_tong_dung.py [nhanh|day-du] [miền ...]"""
import fnmatch
import re
import shutil
import subprocess
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import cong_tong_tang  # noqa: E402


CHO_PHEP = {"xuong-vrm": "chờ phép người dùng"}
SACH_PY = {"phu_cong.py", "cong_tong.py"}  # script không tự gọi cargo, trừ các (script, subcommand) trong PY_CARGO
PY_CARGO = {("phu_cong.py", "quan-ao"): ["cargo", "test", "--offline", "-p", "xuong-glb", "--test", "doc_quan_ao", "--no-run"]}  # lệnh cargo test của phu_cong.quan_ao (có thêm -- --ignored)


def _cargo(lenh):
    """(lệnh dựng | None, lý do | None) cho MỘT lệnh cargo."""
    if lenh[1] == "doc":
        return None, "cargo doc: không có --no-run, biên dịch lúc chạy, không dựng sẵn được"
    if lenh[1] not in ("test", "bench", "run", "build", "check", "clippy"):
        return None, None  # metadata, fmt, ...: không biên dịch
    dau = lenh[: lenh.index("--")] if "--" in lenh else list(lenh)
    if "--workspace" in dau or "--all" in dau or not ({"-p", "--package"} & set(dau)):
        return None, "cargo không có -p (hoặc --workspace): sẽ dựng cả cây"
    if "--doc" in dau:  # cargo từ chối `--doc --no-run`; doctest luôn biên dịch lúc chạy (sửa 2026-12-14 người kiểm)
        return None, "cargo test --doc: doctest biên dịch lúc chạy, không dựng sẵn được"
    if lenh[1] in ("test", "bench"):
        return dau + ([] if "--no-run" in dau else ["--no-run"]), None
    if lenh[1] == "run":
        return ["cargo", "build"] + dau[2:], None
    return list(lenh), None  # build/check/clippy: chạy y nguyên


def lenh_dung(lenh, goc):
    """([lệnh dựng], lý do không dựng được | None). ([], None) = không cần dựng. Chuỗi `cmd /C "a && b"` tách theo `&&` rồi suy từng đoạn."""
    if lenh[0].lower() == "cmd" and len(lenh) == 3 and lenh[1].upper() == "/C":
        nd = lenh[2]
        if "cargo" in nd and any(c in nd.replace("&&", "") for c in "|;<>()%^&"):
            return [], "chuỗi cmd có toán tử phức tạp (| ; < > ( ) & ||), không suy được"
        kq, ly = [], None
        for dd in nd.split("&&"):
            d, l = lenh_dung(dd.split(), goc) if dd.split() else ([], None)
            kq, ly = kq + d, "; ".join(x for x in (ly, l) if x) or None
        return kq, ly
    if lenh[0] == "cargo" and len(lenh) > 1:
        d, ly = _cargo(lenh)
        return ([d] if d else []), ly
    py = next((a for a in lenh[1:] if a.endswith(".py")), None) if Path(lenh[0]).stem.lower() in ("python", "py", "python3") else None
    if py and Path(py).name == "lay_do.py" and len(lenh) > lenh.index(py) + 2:  # lay_do.py <crate> <tệp test> ...
        i = lenh.index(py)
        return [["cargo", "test", "--offline", "--release", "-p", lenh[i + 1], "--test", lenh[i + 2], "--no-run"]], None
    if py and Path(py).name in SACH_PY:
        sub = lenh[lenh.index(py) + 1] if len(lenh) > lenh.index(py) + 1 else None
        d = PY_CARGO.get((Path(py).name, sub))
        return ([d] if d else []), None
    nd = " ".join(lenh)
    if py and (goc / py).is_file():
        nd += (goc / py).read_text(encoding="utf-8", errors="replace")
    return ([], "lệnh/script tự gọi cargo, không suy được lệnh dựng") if "cargo" in nd else ([], None)


def _gop(cac):
    """Gộp các `cargo test ... --no-run` chỉ khác nhau ở danh sách `--test`/`--lib` thành MỘT lệnh (hợp các đích: cùng sản phẩm dựng, ít lần khởi động
    cargo). Lệnh có đối số lạ (vị trí, cờ có giá trị không biết) hoặc không phải cargo test giữ nguyên."""
    nhom = {}
    for d in cac:
        rest, dich, i = [], [], 0
        while i < len(d):
            if d[i] == "--test" and i + 1 < len(d):
                dich.append((d[i], d[i + 1]))
                i += 2
            else:
                (dich if d[i] == "--lib" else rest).append((d[i],) if d[i] == "--lib" else d[i])
                i += 1
        la = not dich or d[1] != "test" or any(not a.startswith("-") and rest[j - 1] not in ("-p", "--package", "--features") for j, a in enumerate(rest) if j >= 2)
        nhom.setdefault(("giu", *d) if la else tuple(rest), (d, []))[1].extend(dich)  # not dich: không --test/--lib = MỌI đích, không gộp (sửa 2026-12-14)
    return [d if k[0] == "giu" else list(k) + [x for t in dict.fromkeys(dd) for x in t] for k, (d, dd) in nhom.items()]


def ke_hoach(goc, ds_mien, tang_chay):
    """([lệnh dựng không trùng, theo thứ tự], [(id, lý do) không dựng sẵn được]) cho các cổng của lượt (nhanh: bỏ tang = "cham")."""
    cac, khong, thay = [], [], set()
    for m in ds_mien:
        f = goc / f"kiem/cong/{m}.toml"
        for c in cong_tong_tang.doc_toml_cong(f) if f.is_file() else []:
            if tang_chay == "nhanh" and c.get("tang", "nhanh") != "nhanh":
                continue
            ds, ly = lenh_dung(c["lenh"], goc)
            if ly:
                khong.append((f"{c['id']} (miền {m})", ly))
            for d in ds:
                if tuple(d) not in thay:
                    thay.add(tuple(d))
                    cac.append(d)
    return _gop(cac), khong


def _dac_ta(d):
    """Giá trị đặc tả gói của một lệnh: -p/--package/--manifest-path, cả dạng `-p=x`, `--package=x`, `-px`, `--manifest-path=x` (sửa 2026-12-14 người kiểm)."""
    for i, a in enumerate(d):
        if a in ("-p", "--package", "--manifest-path"):
            yield d[i + 1] if i + 1 < len(d) else ""
        elif a.startswith(("--package=", "--manifest-path=")):
            yield a.split("=", 1)[1]
        elif a.startswith("-p") and len(a) > 2:
            yield a[2:].lstrip("=")


def _ly_loai(d):
    """Lý do loại nếu một đoạn (tách theo / \\ # @ :) của đặc tả gói khớp tên trong CHO_PHEP (cả glob `xuong-v*`, `ten@ver`, `url#ten`, đường crates/<ten>/Cargo.toml)."""
    return next((ly for v in _dac_ta(d) for s in re.split(r"[/\\#@:]", v.lower().replace("_", "-")) for k, ly in CHO_PHEP.items() if s and fnmatch.fnmatchcase(k, s)), None)


def chia_loai(cac):
    """([lệnh được chạy], [(lệnh, lý do)]): lệnh có đặc tả gói thuộc CHO_PHEP (kể cả gộp nhiều -p) bị loại."""
    chay, loai = [], []
    for d in cac:
        ly = _ly_loai(d)
        (loai.append((" ".join(d), ly)) if ly else chay.append(d))
    return chay, loai


def dung_san(goc, ds_mien, tang_chay, han_giay=None):
    """Chạy lần lượt (MỖI LÚC MỘT lệnh) các lệnh dựng; `han_giay` = quỹ giây còn lại (None = không hạn), hết quỹ thì giết và dừng.
    Trả {giay, so_lenh, loi: [mô tả], khong_duoc: [(id, lý do)], bi_loai: [(lệnh, lý do)]}. Mã thoát ≠ 0/hết quỹ/không chạy được = lỗi (lượt vẫn chạy tiếp)."""
    cac, khong = ke_hoach(goc, ds_mien, tang_chay)
    cac, loai = chia_loai(cac)
    t0, loi = time.perf_counter(), []
    for i, d in enumerate(cac):
        con = None if han_giay is None else han_giay - (time.perf_counter() - t0)
        if con is not None and con <= 0:
            loi += [f"hết quỹ {han_giay:g} s: bỏ {len(cac) - i} lệnh dựng còn lại"]
            break
        try:
            p = subprocess.Popen([shutil.which(d[0]) or d[0], *d[1:]], cwd=goc, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding="utf-8", errors="replace")
            ra, _ = p.communicate(timeout=con)
            if p.returncode != 0:
                loi.append(f"{' '.join(d)}: mã thoát {p.returncode}; " + " | ".join(ra.strip().splitlines()[-2:])[:200])
        except subprocess.TimeoutExpired:
            subprocess.run(["taskkill", "/T", "/F", "/PID", str(p.pid)], capture_output=True)
            try:
                p.communicate(timeout=30)
            except subprocess.TimeoutExpired:
                pass
            loi.append(f"{' '.join(d)}: quá giờ (hết quỹ {han_giay:g} s), đã giết")
        except OSError as e:
            loi.append(f"{' '.join(d)}: không chạy được ({str(e)[:80]})")
    return {"giay": round(time.perf_counter() - t0, 2), "so_lenh": len(cac), "loi": loi, "khong_duoc": khong, "bi_loai": loai}


def in_loai(loai):
    for d, ly in loai:
        print(f"  BỊ LOẠI (không chạy): {d}: {ly}")


def in_dung_san(r):
    print(f"\n== Dựng sẵn: {r['so_lenh']} lệnh dựng, {r['giay']:.1f} s (tính vào trần), {len(r['loi'])} lỗi, {len(r['khong_duoc'])} cổng không dựng sẵn được, {len(r['bi_loai'])} lệnh bị loại ==")
    for x in r["loi"]:
        print("LỖI DỰNG SẴN:", x)
    for i, ly in r["khong_duoc"]:
        print(f"  không dựng sẵn được: {i}: {ly}")
    in_loai(r["bi_loai"])


if __name__ == "__main__":
    from cong_tong_doc import MIEN_DU
    a = sys.argv[1:]
    tang = a.pop(0) if a and a[0] in cong_tong_tang.TANG_HOP_LE else "nhanh"
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    cac, khong = ke_hoach(Path("."), a or MIEN_DU, tang)
    cac, loai = chia_loai(cac)
    print(f"{len(cac)} lệnh dựng (tầng {tang}):")
    print("\n".join("  " + " ".join(d) for d in cac))
    print(f"{len(loai)} lệnh bị loại (không chạy):")
    in_loai(loai)
    print(f"DO tong_dung_san_bi_loai={len(loai)}")
    print(f"{len(khong)} cổng không dựng sẵn được:", *(f"{i}: {ly}" for i, ly in khong), sep="\n  ")
