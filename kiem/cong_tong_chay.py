"""Phần CHẠY của cổng tổng (KIEM-4.2): chạy TỪNG MIỀN bằng `xuong-kiem cong --mien <m> --json`, lưu `mien_<m>.json` NGAY khi
miền xong (bị ngắt giữa chừng cũng không mất miền đã xong), miền quá giờ/lỗi thì ghi tình trạng rồi CHẠY TIẾP miền sau.
Tệp `mien_<m>.json` là một mảng cổng (miền xong) hoặc một đối tượng {"tinh_trang": "qua_gio"|"loi"|"bi_ngat", ...} (miền hỏng)."""
import json
import os
import subprocess
import sys
import time
from collections import Counter
from pathlib import Path

TT_BIET = ("dat", "truot", "bo_qua", "loi_chay")  # trạng thái cổng được biết trước; lạ = không đạt


def _mtime_src(goc):
    """mtime mới nhất của mã nguồn crate xuong-kiem (để biết bản release có cũ không)."""
    ds = [p.stat().st_mtime for p in (goc / "crates/xuong-kiem/src").rglob("*.rs")]
    return max(ds, default=0.0)


def tim_exe(goc):
    """(đường dẫn exe, mô tả). Ưu tiên XUONG_KIEM_EXE; rồi bản release nếu không cũ hơn mã nguồn; không thì bản debug mới hơn."""
    env = os.environ.get("XUONG_KIEM_EXE")
    if env and Path(env).is_file():
        return Path(env), "XUONG_KIEM_EXE"
    src = _mtime_src(goc)
    ung = [(goc / "target/release/xuong-kiem.exe", "release"), (goc / "target/debug/xuong-kiem.exe", "debug")]
    co = [(p, n) for p, n in ung if p.is_file()]
    if not co:
        sys.exit("LỖI: không thấy xuong-kiem.exe (đặt XUONG_KIEM_EXE hoặc build -p xuong-kiem)")
    moi = [(p, n) for p, n in co if p.stat().st_mtime >= src]
    p, n = (moi or sorted(co, key=lambda x: -x[0].stat().st_mtime))[0]
    cu = "" if moi else " (CŨ hơn mã nguồn crates/xuong-kiem/src!)"
    return p, f"{n}{cu}"


def mo_ta_exe(p, ghi):
    return f"{p} [{ghi}] sửa lúc {time.strftime('%Y-%m-%d %H:%M:%S', time.localtime(p.stat().st_mtime))}"


def _giet_cay(pid):
    subprocess.run(["taskkill", "/T", "/F", "/PID", str(pid)], capture_output=True)


def _luu(ra, mien, noi_dung):
    (ra / f"mien_{mien}.json").write_text(noi_dung if isinstance(noi_dung, str) else json.dumps(noi_dung, ensure_ascii=False), encoding="utf-8")


def _chay_mot(exe, goc, mien, ma, tran, tang):
    """Một lệnh `xuong-kiem cong --mien m --muc ma --json` (tối đa `tran` giây). Trả (mảng cổng | None, mã thoát, stderr cuối, hết giờ?)."""
    lenh = [str(exe), "cong", "--mien", mien, "--muc", ma, "--json"] + (["--tang", "nhanh"] if tang == "nhanh" else [])
    p = subprocess.Popen(lenh, cwd=goc, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, encoding="utf-8", errors="replace")
    try:
        o, e = p.communicate(timeout=max(tran, 0.01))
    except subprocess.TimeoutExpired:
        _giet_cay(p.pid)
        try:
            p.communicate(timeout=10)  # cây đã bị giết; không treo nếu ống còn giữ
        except subprocess.TimeoutExpired:
            pass
        return None, None, "", True
    except KeyboardInterrupt:
        _giet_cay(p.pid)
        raise
    try:
        kq = json.loads(o)
        return (kq if isinstance(kq, list) and kq else None), p.returncode, "\n".join(e.splitlines()[-30:])[-4096:], False
    except ValueError:
        return None, p.returncode, "\n".join(e.splitlines()[-30:])[-4096:], False


def chay_mien(exe, goc, mien, ids, han, ra, tang="day-du"):
    """Chạy một miền TỪNG CỔNG (mỗi mã `ids`), để biết cổng nào đang chạy khi hết giờ. `han` = hạn chót (perf_counter) hoặc None.
    Luôn lưu mien_<m>.json. Trả (tinh_trang, giây) với tinh_trang ∈ xong|qua_gio|loi|bi_ngat; quá giờ thì ghi `cong_dang_chay`."""
    t, kq = time.perf_counter(), []
    try:
        for ma in ids:
            con = None if han is None else han - time.perf_counter()
            if con is not None and con <= 0:
                return _hong(ra, mien, "qua_gio", t, cong_dang_chay=ma, cong_xong_truoc=len(kq))
            r, rc, err, het = _chay_mot(exe, goc, mien, ma, con if con is not None else 10 ** 9, tang)
            if het:
                return _hong(ra, mien, "qua_gio", t, cong_dang_chay=ma, cong_xong_truoc=len(kq))
            if r is None:
                return _hong(ra, mien, "loi", t, cong_dang_chay=ma, ma_thoat=rc, ly_do="JSON không phải mảng cổng, hoặc rỗng", stderr_cuoi=err)
            kq += r
    except KeyboardInterrupt:
        _hong(ra, mien, "bi_ngat", t)
        raise
    _luu(ra, mien, kq)
    return "xong", time.perf_counter() - t


def _hong(ra, mien, tinh_trang, t, **them):
    g = time.perf_counter() - t
    _luu(ra, mien, {"mien": mien, "tinh_trang": tinh_trang, "giay": round(g, 1), **them})
    return tinh_trang, g


def loi_mang_cong(d):
    """Lỗi của một mảng kết quả cổng (None = hợp lệ; mảng rỗng hợp lệ): mỗi phần tử là dict có `trang_thai` và `id` là chuỗi, `mien` (nếu có) là chuỗi."""
    if not isinstance(d, list):
        return f"gốc phải là mảng cổng, gặp {type(d).__name__}"
    for i, x in enumerate(d):
        if not isinstance(x, dict) or not isinstance(x.get("trang_thai"), str) or not isinstance(x.get("id"), str) or not isinstance(x.get("mien", ""), str):
            return f"phần tử [{i}] phải là đối tượng có id + trang_thai (chuỗi), gặp {str(x)[:40]}"
    return None


def doc_thu_muc(ra):
    """Gộp mien_*.json trong `ra` → (danh sách cổng, {miền: (tinh_trang, giây)}). Tệp hỏng/không đọc được/phần tử sai kiểu = "loi".
    Mảng RỖNG = miền xong không cổng nào (miền mà mọi cổng thuộc tầng chậm; thiếu cổng so với toml thì doi_chieu_id báo)."""
    kq, tt = [], {}
    for f in sorted(Path(ra).glob("mien_*.json")):
        m = f.stem[5:]
        try:
            d = json.loads(f.read_text(encoding="utf-8"))
        except (ValueError, OSError):
            tt[m] = ("loi", 0.0)
            continue
        if isinstance(d, list) and loi_mang_cong(d) is None:
            kq += d
            tt[m] = ("xong", sum(giay_cong(x) for x in d))
        else:
            dd = d if isinstance(d, dict) else {}
            tt[m] = (dd.get("tinh_trang") or "loi", float(dd.get("giay") or 0) if isinstance(dd.get("giay"), (int, float)) else 0.0)
    return kq, tt


def doc_tu_json(duong):
    """`--tu-json`: thư mục mien_*.json hoặc MỘT tệp mảng cổng → (kq, tt, lỗi). Hỏng/không đọc được/sai kiểu = lỗi gọn (kq None)."""
    duong = Path(duong)
    if duong.is_dir():
        kq, tt = doc_thu_muc(duong)
        return (kq, tt, None) if tt else (None, {}, f"{duong}: không có tệp mien_*.json nào")
    try:
        kq = json.loads(duong.read_text(encoding="utf-8"))
    except (ValueError, OSError) as e:
        return None, {}, f"{duong}: không đọc được JSON ({str(e)[:60]})"
    e = loi_mang_cong(kq)
    return (None, {}, f"{duong}: {e}") if e else (kq, {}, None)


def tong_that(duong, tang, so_cong):
    """`--tu-json` chỉ được coi là lượt chạy thật khi `duong` là THƯ MỤC có `tong.json` hợp lệ (do ghi_tong sinh): đúng tầng, giây tường > 0,
    `so_cong` khớp số cổng đọc lại. Tệp lẻ / thư mục tự viết không có tong.json = chỉ đọc lại."""
    try:
        d = json.loads((Path(duong) / "tong.json").read_text(encoding="utf-8"))
    except (ValueError, OSError):
        return False
    g = d.get("giay_tuong") if isinstance(d, dict) else None
    return isinstance(g, (int, float)) and not isinstance(g, bool) and g > 0 and d.get("tang") == tang and d.get("so_cong") == so_cong


def ghi_tong(ra, t_bd, t_kt, giay, tang, tran, tt, so_cong, dung=None):
    """Ghi `tong.json` vào thư mục ra: ĐỒNG HỒ TƯỜNG THẬT của cả lượt (do chính tiến trình này đo). Chỉ nguồn này được kết luận 'trong trần'.
    `bi_dung_vi_tran` = có miền quá giờ/chưa chạy khi trần tổng đang áp. `dung_san_giay` = giờ dựng sẵn (đã nằm trong `giay_tuong`, ăn vào quỹ trần)."""
    d = {"bat_dau": t_bd, "ket_thuc": t_kt, "giay_tuong": round(giay, 2), "tang": tang, "tran": tran,
         "bi_dung_vi_tran": bool(tran) and any(v[0] in ("qua_gio", "chua_chay") for v in tt.values()), "so_cong": so_cong,
         "dung_san_giay": dung["giay"] if dung else 0, "dung_san_loi": dung["loi"] if dung else [], "dung_san_khong_duoc": [i for i, _ in dung["khong_duoc"]] if dung else [],
         "dung_san_bi_loai": [d for d, _ in dung["bi_loai"]] if dung else []}
    (ra / "tong.json").write_text(json.dumps(d, ensure_ascii=False, indent=1), encoding="utf-8")
    return d


def giay_cong(k):
    """Số giây của một cổng; `giay` null/thiếu/không phải số = 0 (không văng)."""
    g = k.get("giay") if isinstance(k, dict) else None
    return float(g) if isinstance(g, (int, float)) and not isinstance(g, bool) else 0.0


def doi_chieu_id(cong, kq, ds_mien, tt):
    """So TẬP ID cổng trong JSON với kiem/cong/<miền>.toml cho từng miền (bỏ miền đã bị báo hỏng ở `tt`).
    Thiếu / thừa / trùng thêm đều là lỗi (so theo số lần xuất hiện). Trả danh sách câu lỗi."""
    loi = []
    for m in ds_mien:
        if tt.get(m, ("xong", 0))[0] != "xong":
            continue
        mong = Counter(i for i, _ in cong.get(m, []))  # một mục có thể có nhiều cổng cùng ID: so theo số lần
        co = Counter(k.get("id") for k in kq if isinstance(k, dict) and k.get("mien") == m)
        thieu, thua = mong - co, co - mong  # thừa = ID lạ HOẶC ID trùng thêm lần
        for ten, d in (("thiếu", thieu), ("thừa/trùng", thua)):
            if d:
                loi.append(f"miền {m}: JSON {ten} cổng " + ", ".join(f"{i}x{n}" if n > 1 else str(i) for i, n in sorted(d.items(), key=str)))
    return loi


def chay_cac_mien(goc, ds_mien, tran, ra, tang="day-du", ids_mien=None, tran_tong=None):
    """Chạy lần lượt các miền (TUẦN TỰ: giờ tường ổn định, không tranh khoá cargo giữa các cổng của mình) vào thư mục MỚI `ra`.
    `ids_mien` {miền: [mã cổng]}; `tran` = trần mỗi miền (0 = không); `tran_tong` = trần TỔNG ép ngay lúc chạy (dừng, in cổng đang chạy).
    Trả (danh sách cổng, {miền: (tinh_trang, giây)}, mô tả exe)."""
    exe, ghi = tim_exe(goc)
    mo_ta = mo_ta_exe(exe, ghi)
    print("xuong-kiem dùng:", mo_ta, flush=True)
    ra.mkdir(parents=True)  # --ra đã có: main chặn trước (LỖI gọn)
    tt, t0 = {}, time.perf_counter()
    try:
        for m in ds_mien:
            han = [t0 + tran_tong if tran_tong else None, time.perf_counter() + tran if tran else None]
            han = min((h for h in han if h), default=None)
            if tran_tong and t0 + tran_tong - time.perf_counter() <= 0:
                tt[m] = _hong(ra, m, "chua_chay", time.perf_counter())  # trần tổng đã hết trước khi tới miền này
                print(f"  miền {m}: CHƯA CHẠY (hết trần tổng {tran_tong} s)", flush=True)
                continue
            tt[m] = chay_mien(exe, goc, m, ids_mien[m] if ids_mien else _ids_tu_toml(goc, m), han, ra, tang)
            print(f"  miền {m}: {tt[m][0]} sau {tt[m][1]:.0f} s", flush=True)
            if tt[m][0] == "qua_gio":
                d = json.loads((ra / f"mien_{m}.json").read_text(encoding="utf-8"))
                print(f"    DỪNG VÌ QUÁ GIỜ ở cổng {d.get('cong_dang_chay')} (đã xong {d.get('cong_xong_truoc')} cổng của miền)", flush=True)
    except KeyboardInterrupt:
        print("BỊ NGẮT: các miền đã xong vẫn nằm trong", ra, flush=True)
    kq, tt2 = doc_thu_muc(ra)
    for m, v in tt.items():
        if tt2.get(m, ("", 0))[0] != "xong":
            tt2[m] = v if v[0] != "xong" else tt2.get(m, ("loi", v[1]))
    return kq, tt2, mo_ta


def _ids_tu_toml(goc, mien):
    import tomllib
    return list(dict.fromkeys(c["id"] for c in tomllib.loads((goc / f"kiem/cong/{mien}.toml").read_text(encoding="utf-8")).get("cong", [])))
