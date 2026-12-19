"""Trợ thủ cho bài đo KIEM-3.2: chạy một test `--release --nocapture`, lấy dòng `DO <ten>=<số ms>` rồi in `DO ms=<số>`
(xuong-kiem do đọc quy ước `DO ms=`; có <ten_in_ra> thì in `DO <ten_in_ra>=<số>` cho cổng `doc = "DO ..."`,
vì cổng chỉ nhận dòng `DO ten=<số>` sạch, không có chữ theo sau như dòng gốc của test). Dùng (cwd = xuong/):
    python kiem/do/lay_do.py <crate> <ten_file_test> <loc_test> <ten_DO> [<ten_in_ra>]
Mã thoát 0 khi thấy số; 1 khi test đỏ / không thấy dòng DO (kể cả test in `=CHO_...`)."""
import re
import subprocess
import sys


def main(a):
    sys.stdout.reconfigure(encoding="utf-8")
    crate, tep, loc, ten = a[:4]
    ten_ra = a[4] if len(a) > 4 else "ms"
    lenh = ["cargo", "test", "--offline", "--release", "-p", crate, "--test", tep, "--", loc, "--nocapture"]
    kq = subprocess.run(lenh, capture_output=True, text=True, encoding="utf-8", errors="replace")
    ra = kq.stdout + kq.stderr
    if kq.returncode != 0:
        print(ra[-1500:])
        return 1
    so = re.findall(r"^DO " + re.escape(ten) + r"=([0-9.eE+-]+)", ra, re.M)
    if not so:
        print(f"không thấy dòng 'DO {ten}=<số>'")
        return 1
    print(f"DO {ten_ra}={so[-1]}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
