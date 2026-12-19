"""Thử các tệp .vrm bằng three-vrm 3.6.1 trong Edge/Chrome headless.

Cách dùng (từ bất kỳ đâu):  python xuong/kiem/thu_vrm/chay.py [tep.vrm ...]
Mặc định: mọi *.vrm trong kiem/thu_vrm/ra/. Kết quả: ra/<ten>.json + ra/<ten>.png.
In dòng:  DO thu_vrm_so_loi=<số>   (số tệp trượt/lỗi/quá giờ; "XONG dat" và "XONG dat_thieu_bieu_cam" đều không phải lỗi).
          DO thu_vrm_khong_bieu_cam=<số tệp>   (tệp không có biểu cảm: thiếu dữ liệu, chờ miền Mặt — không tính vào so_loi).
Trình duyệt quá giờ (TimeoutExpired) = 1 lỗi của tệp đó. Thoát 0 nếu so_loi = 0, ngược lại 1.
Không tải gì từ mạng. Máy chủ tĩnh cổng 8031 (chỉ tắt nếu do script này mở).
"""
import html, json, os, re, socket, subprocess, sys, time
from pathlib import Path

CONG = 8031
GOC = Path(__file__).resolve().parents[2]  # D:\single-person-v4\xuong
RA = Path(__file__).resolve().parent / "ra"
HO_SO = Path(os.environ.get("TEMP", ".")) / "thu_vrm_ho_so_trinh_duyet"
TRINH_DUYET = [
    r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
    r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
    r"C:\Program Files\Google\Chrome\Application\chrome.exe",
]
CO_WEBGL = ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist", "--enable-webgl"]


def cong_mo(cong):
    with socket.socket() as s:
        s.settimeout(0.5)
        return s.connect_ex(("127.0.0.1", cong)) == 0


def mo_may_chu():
    """Trả về tiến trình nếu do ta mở, None nếu cổng đã mở sẵn."""
    if cong_mo(CONG):
        print(f"[chay] cổng {CONG} đã mở sẵn, dùng lại (sẽ không tắt)")
        return None
    p = subprocess.Popen([sys.executable, "-m", "http.server", str(CONG), "--bind", "127.0.0.1", "--directory", str(GOC)],
                         stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    for _ in range(40):
        if cong_mo(CONG):
            return p
        time.sleep(0.1)
    raise RuntimeError("không mở được máy chủ tĩnh")


def tim_trinh_duyet():
    for t in TRINH_DUYET:
        if Path(t).exists():
            return t
    raise RuntimeError("không thấy Edge/Chrome")


def chay_trinh_duyet(exe, url, them):
    cmd = [exe, "--headless=new", "--no-first-run", f"--user-data-dir={HO_SO}", "--window-size=1200,800",
           "--virtual-time-budget=90000", *CO_WEBGL, *them, url]
    r = subprocess.run(cmd, capture_output=True, text=True, timeout=240, encoding="utf-8", errors="replace")
    return r.stdout


def doc_dom(dom):
    ket = re.search(r'<pre id="ket_qua">(.*?)</pre>', dom, re.S)
    tieu = re.search(r"<title>(.*?)</title>", dom, re.S)
    tieu_de = html.unescape(tieu.group(1)).strip() if tieu else ""
    try:
        return tieu_de, json.loads(html.unescape(ket.group(1)))
    except Exception:
        return tieu_de, None


def thu_mot(exe, tep):
    ten = tep.stem
    url_tep = "/" + tep.resolve().relative_to(GOC).as_posix()
    url = f"http://127.0.0.1:{CONG}/kiem/thu_vrm/index.html?tep={url_tep}"
    RA.mkdir(exist_ok=True)
    try:
        dom = chay_trinh_duyet(exe, url, ["--dump-dom"])
    except subprocess.TimeoutExpired:
        kq = {"tep": url_tep, "loi_ngoai_le": "trình duyệt quá giờ (TimeoutExpired)"}
        kq["tieu_de"] = "LOI"
        (RA / f"{ten}.json").write_text(json.dumps(kq, ensure_ascii=False, indent=1), encoding="utf-8")
        print(f"[chay] {ten}: LOI (quá giờ)")
        return False, False
    tieu_de, kq = doc_dom(dom)
    if kq is None:
        kq = {"tep": url_tep, "loi_ngoai_le": "không đọc được JSON từ DOM", "dom_dau": dom[:600]}
        tieu_de = tieu_de or "LOI"
    kq["tieu_de"] = tieu_de
    (RA / f"{ten}.json").write_text(json.dumps(kq, ensure_ascii=False, indent=1), encoding="utf-8")
    try:
        chay_trinh_duyet(exe, url, [f"--screenshot={RA / (ten + '.png')}"])
    except subprocess.TimeoutExpired:
        print(f"[chay] {ten}: chụp ảnh quá giờ (bỏ qua ảnh)")
    tom = kq.get("tom_tat", {})
    print(f"[chay] {ten}: {tieu_de}  {tom}")
    return tieu_de in ("XONG dat", "XONG dat_thieu_bieu_cam"), tieu_de == "XONG dat_thieu_bieu_cam"


def main():
    # Khi stdout/stderr là ống, Windows mặc định mã hoá cp1252 → in tiếng Việt văng UnicodeEncodeError.
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    sys.stderr.reconfigure(encoding="utf-8", errors="replace")
    teps = [Path(a) for a in sys.argv[1:]] or sorted(RA.glob("*.vrm"))
    if not teps:
        print("không có tệp .vrm nào"); print("DO thu_vrm_so_loi=-1"); return 1
    exe = tim_trinh_duyet()
    may_chu = mo_may_chu()
    so_loi = so_khong_bc = 0
    try:
        for t in teps:
            ok, khong_bc = thu_mot(exe, t)
            so_loi += 0 if ok else 1
            so_khong_bc += 1 if khong_bc else 0
    finally:
        if may_chu is not None:
            may_chu.terminate()
    print(f"DO thu_vrm_khong_bieu_cam={so_khong_bc}")
    print(f"DO thu_vrm_so_loi={so_loi}")
    return 0 if so_loi == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
