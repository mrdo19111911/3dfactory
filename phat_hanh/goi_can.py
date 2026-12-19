"""Tập crate bên thứ ba THỰC SỰ biên dịch vào các exe phát hành trên Windows (XUAT-7.2, giấy phép).
Lấy bằng `cargo tree --offline --prefix none -e normal --target x86_64-pc-windows-msvc -p <crate exe>` (chỉ đọc, không build).
Không lấy theo toàn bộ Cargo.lock vì dư crate của nền tảng khác; cũng không im lặng bỏ sót."""
import re
import subprocess

DICH = "x86_64-pc-windows-msvc"
# exe phát hành -> crate sinh ra nó
CRATE_EXE = {"xuong.exe": "xuong-cli", "xuong-xem.exe": "xuong-xem", "xuong-kiem.exe": "xuong-kiem",
             "kiem-vrm.exe": "xuong-kiem-vrm", "xuong-app.exe": "xuong-app"}
DONG = re.compile(r"^(\S+) v(\S+)(.*)$")


def doc_cay(van_ban):
    """Đọc đầu ra `cargo tree --prefix none` -> {(tên, bản)} của crate registry (bỏ crate trong workspace/đường dẫn/git)."""
    kq = set()
    for s in van_ban.splitlines():
        m = DONG.match(s.strip())
        if not m:
            continue
        con = m[3].replace("(*)", "").replace("(proc-macro)", "").strip()
        if con:  # còn ngoặc = crate nằm theo đường dẫn hoặc git, không phải registry
            continue
        kq.add((m[1], m[2]))
    return kq


def crate_can(goc, crate_exe=None):
    """(tập {(tên, bản)}, [lỗi]). Lỗi khi cargo tree hỏng hoặc trả rỗng: người gọi coi là THIẾU, không im lặng."""
    tap, loi = set(), []
    for exe, crate in (crate_exe or CRATE_EXE).items():
        lenh = ["cargo", "tree", "--offline", "--prefix", "none", "-e", "normal", "--target", DICH, "-p", crate]
        try:
            kq = subprocess.run(lenh, cwd=goc, capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=300)
        except (OSError, subprocess.TimeoutExpired) as e:
            loi.append(f"không chạy được cargo tree cho {crate} ({exe}): {e}")
            continue
        con = doc_cay(kq.stdout)
        if kq.returncode != 0 or not con:
            loi.append(f"cargo tree -p {crate} ({exe}) lỗi mã {kq.returncode}: {kq.stderr.strip()[-150:]}")
        tap |= con
    return tap, loi
