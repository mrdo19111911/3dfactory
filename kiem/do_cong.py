"""Trình đo CHÍNH THỨC số giây từng cổng (nguồn của kiem/so_do_tang/do_lai_*.json). Dùng (cwd = xuong/):
  python kiem/do_cong.py --ra kiem/so_do_tang/do_lai_2026-12-15.json [--lan N] [--cho K] [--exe <xuong-kiem.exe>] <miền:ID> [<miền:ID> ...]
Chạy đúng lệnh cổng `xuong-kiem cong --mien <m> --muc <ID> --json` (mặc định target/debug/xuong-kiem.exe), MỖI LẦN MỘT LỆNH, N lần mỗi mục. Trần của trình đo = cong_tong_do.han_muc =
tổng hạn `qua_gio_giay` của các cổng mục đó trong toml (không đặt thấp hơn). Trước mỗi lần chờ tối đa K x 5 phút cho tới khi <= 2 tiến trình cargo/rustc (K = 0: không chờ).
Ghi SAU MỖI lệnh vào <ra> một bản ghi {mien, muc, lan, gio_do, tran_giay, giay_tuong, rc, cong: [{ten, giay, trang_thai, ma_thoat}], cargo_truoc, tien_trinh_truoc/sau,
cpu_truoc/sau, sach (= cả hai số tiến trình <= 2), qua_gio?}; chạy lại cùng lệnh thì bỏ qua các lần đã có. "Quá giờ" = `qua_gio: true` (không phải trượt).
Lần trượt / lỗi / quá giờ lưu TOÀN BỘ stdout + stderr (kèm dòng lệnh cargo/rustc đang chạy) vào <ra không đuôi>_dau_ra/<ID>_lan<N>.txt."""
import argparse
import csv
import io
import json
import subprocess
import sys
import time
from datetime import datetime
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import cong_tong_do  # noqa: E402


def _ps(lenh):
    return subprocess.run(["powershell", "-NoProfile", "-Command", lenh], capture_output=True, text=True, encoding="utf-8", errors="replace").stdout


def cpu():
    """% CPU tức thời (None nếu không đọc được)."""
    o = _ps("(Get-CimInstance Win32_Processor).LoadPercentage").split()
    return int(o[-1]) if o and o[-1].isdigit() else None


def ds_cargo():
    """Dòng lệnh các tiến trình cargo/rustc đang chạy."""
    o = _ps("Get-CimInstance Win32_Process -Filter \"Name='cargo.exe' or Name='rustc.exe'\" | ForEach-Object { [string]$_.ProcessId + ' ' + $_.CommandLine }")
    return [x.strip()[:300] for x in o.splitlines() if x.strip()]


def dem():
    """Số tiến trình cargo/rustc đang chạy."""
    o = subprocess.run(["tasklist", "/FO", "CSV", "/NH"], capture_output=True, text=True).stdout
    return sum(1 for r in csv.reader(io.StringIO(o)) if r and r[0].lower() in ("cargo.exe", "rustc.exe"))


def _luu_dau_ra(ra, muc, lan, gio, lc0, out, err):
    d = ra.with_name(ra.stem + "_dau_ra")
    d.mkdir(exist_ok=True)
    f = d / f"{muc}_lan{lan}.txt"
    f.write_text(f"muc {muc} lan {lan} gio {gio}\ncargo/rustc truoc ({len(lc0)}):\n" + "\n".join(lc0) + "\ncargo/rustc sau:\n" + "\n".join(ds_cargo())
                 + "\n===== STDOUT =====\n" + (out or "") + "\n===== STDERR =====\n" + (err or ""), encoding="utf-8")
    return str(f)


def do_mot(goc, exe, mien, muc, lan, tran, ra):
    """Đo MỘT lần; trả bản ghi (đã gồm tải trước/sau)."""
    tp, c0, gio, lc0 = dem(), cpu(), datetime.now().isoformat(timespec="seconds"), ds_cargo()
    t = time.perf_counter()
    p = subprocess.Popen([str(exe), "cong", "--mien", mien, "--muc", muc, "--json"], cwd=goc, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, encoding="utf-8", errors="replace")
    rec = {"mien": mien, "muc": muc, "lan": lan, "gio_do": gio, "tran_giay": tran}
    try:
        out, err = p.communicate(timeout=tran)
        rec.update(giay_tuong=round(time.perf_counter() - t, 1), rc=p.returncode)
        try:
            rec["cong"] = [{"ten": c.get("ten", ""), "giay": c.get("giay"), "trang_thai": c.get("trang_thai"), "ma_thoat": c.get("ma_thoat")} for c in json.loads(out)]
        except (ValueError, AttributeError):
            rec["cong"] = []
        if p.returncode != 0 or not rec["cong"] or any(c["trang_thai"] != "dat" for c in rec["cong"]):
            rec["dau_ra_cuoi"] = out[-700:] + " || " + err[-500:]
            rec["tep_dau_ra"] = _luu_dau_ra(ra, muc, lan, gio, lc0, out, err)
    except subprocess.TimeoutExpired:
        subprocess.run(["taskkill", "/T", "/F", "/PID", str(p.pid)], capture_output=True)
        try:
            out, err = p.communicate(timeout=30)
        except subprocess.TimeoutExpired:
            out, err = "", "(không đọc được đầu ra sau taskkill)"
        rec.update(giay_tuong=round(time.perf_counter() - t, 1), cong=[], qua_gio=True, tep_dau_ra=_luu_dau_ra(ra, muc, lan, gio, lc0, out, err))
    ts = dem()
    rec.update(cargo_truoc=lc0, tien_trinh_truoc=tp, cpu_truoc=c0, cpu_sau=cpu(), tien_trinh_sau=ts, sach=tp <= 2 and ts <= 2)
    return rec


def main(a):
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    ap = argparse.ArgumentParser()
    ap.add_argument("--goc", type=Path, default=Path("."))
    ap.add_argument("--exe", type=Path)
    ap.add_argument("--ra", type=Path, required=True)
    ap.add_argument("--lan", type=int, default=1)
    ap.add_argument("--cho", type=int, default=6)
    ap.add_argument("muc", nargs="+", help="<miền>:<ID>")
    o = ap.parse_args(a)
    if not cong_tong_do.ten_do_lai_hop_le(o.ra.name):
        print(f"LOI --ra: tên tệp {o.ra.name!r} phải đúng mẫu do_lai_YYYY-MM-DD[a-z]?.json với ngày có thật (không đo)")
        return 1
    exe = o.exe or o.goc / "target/debug/xuong-kiem.exe"
    han = cong_tong_do.han_cong(o.goc)
    kq = json.loads(o.ra.read_text(encoding="utf-8")) if o.ra.exists() else []
    da = {}
    for k in kq:
        da[(k["mien"], k["muc"])] = da.get((k["mien"], k["muc"]), 0) + 1
    for lan in range(1, o.lan + 1):
        for mm in o.muc:
            mien, muc = mm.split(":", 1)
            if lan <= da.get((mien, muc), 0):
                continue
            for _ in range(o.cho):
                if dem() <= 2:
                    break
                print("CHO 5 phut: cargo/rustc =", dem(), flush=True)
                time.sleep(300)
            r = do_mot(o.goc, exe, mien, muc, da.get((mien, muc), 0) + 1, cong_tong_do.han_muc(han, mien, muc), o.ra)
            da[(mien, muc)] = r["lan"]
            kq.append(r)
            o.ra.write_text(json.dumps(kq, ensure_ascii=False, indent=0), encoding="utf-8")
            print(mien, muc, r["lan"], r["giay_tuong"], r.get("rc"), [(c["ten"], c["giay"], c["trang_thai"]) for c in r["cong"]], "QUA_GIO" if r.get("qua_gio") else "", "sach" if r["sach"] else "BAN", flush=True)
    print("XONG")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
