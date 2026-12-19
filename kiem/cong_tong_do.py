"""Số đo từng cổng của cổng tổng (KIEM-4.2): đọc `kiem/so_do_tang/tong_hop_*.json` (tệp MỚI NHẤT theo tên; mỗi phần tử
{mien, id, ten, giay, trang_thai, nguon}), kiểm chiều NGƯỢC của luật xếp tầng, và in tình trạng tầng chậm cho lượt tầng nhanh."""
import hashlib
import json
import math
import re
from datetime import datetime

import cong_tong_tang
from cong_tong_tang import NGUONG_CHAM_GIAY


MAU_TEP = re.compile(r"tong_hop_\d{4}-\d{2}-\d{2}[a-z]?\.json")
SAI_BANG = 0.1  # giây trong TANG_CONG.md phải khớp số đo thật trong tong_hop (lệch > 0,1 s = LỖI TẦNG)


def tep_so_do(goc):
    """Tệp số đo đang dùng: tên SẮP THEO CHỮ lớn nhất trong kiem/so_do_tang/ khớp MẪU `tong_hop_YYYY-MM-DD[chữ].json`
    (vd tong_hop_2026-12-13.json < tong_hop_2026-12-13b.json). Tên sai mẫu (tong_hop_zzz.json) KHÔNG được dùng. None = chưa có."""
    fs = sorted((p for p in (goc / "kiem/so_do_tang").glob("tong_hop_*.json") if MAU_TEP.fullmatch(p.name)), key=lambda p: p.name)
    return fs[-1] if fs else None


def _loi_phan_tu(x):
    """Lỗi của một phần tử tong_hop (None = hợp lệ): mien/id/ten là chuỗi, giay là số hữu hạn >= 0."""
    if not isinstance(x, dict) or not isinstance(x.get("mien"), str) or not isinstance(x.get("id"), str):
        return f"phần tử phải là đối tượng có mien + id là chuỗi, gặp {str(x)[:40]}"
    if x.get("ten") is not None and not isinstance(x["ten"], str):
        return f"{x['mien']}/{x['id']}: ten phải là chuỗi, gặp {x['ten']!r}"
    g = x.get("giay")
    if not isinstance(g, (int, float)) or isinstance(g, bool) or not math.isfinite(g) or g < 0:
        return f"{x['mien']}/{x['id']}: giay phải là số hữu hạn >= 0, gặp {g!r}"
    return None


def doc_so_do(goc):
    """({(miền, id, ten): {giay, trang_thai, nguon}}, [lỗi đọc]). Chưa có tệp = {} (mọi cổng 'chưa có số đo').
    Tên tệp sai mẫu = lỗi (bỏ qua tệp); gốc không phải mảng, phần tử sai kiểu/giây NaN/Infinity/âm, trùng khoá = LỖI (không lọc im lặng)."""
    d_ = goc / "kiem/so_do_tang"
    loi = [f"kiem/so_do_tang/{p.name}: tên tệp sai mẫu tong_hop_YYYY-MM-DD[a-z]?.json (bỏ qua)" for p in sorted(d_.glob("tong_hop_*.json")) if not MAU_TEP.fullmatch(p.name)]
    f = tep_so_do(goc)
    if f is None:
        return {}, loi
    tg = f"kiem/so_do_tang/{f.name}"
    try:
        d = json.loads(f.read_text(encoding="utf-8"))
    except (ValueError, OSError) as e:
        return {}, loi + [f"{tg}: {str(e)[:60]}"]
    if not isinstance(d, list):
        return {}, loi + [f"{tg}: gốc phải là mảng cổng, gặp {type(d).__name__}"]
    kq = {}
    for i, x in enumerate(d):
        e = _loi_phan_tu(x)
        k = None if e else (x["mien"], x["id"], x.get("ten") or "")
        if e:
            loi.append(f"{tg}[{i}]: {e}")
        elif k in kq:
            loi.append(f"{tg}[{i}] ({k[0]}/{k[1]}): khoá trùng")
        else:
            kq[k] = x
    return kq, loi[:20]


def loi_nguoc(tang, so_do, bang):
    """(lỗi, thiếu số đo). Cổng tầng nhanh đo >= ngưỡng = lỗi. Cổng tầng chậm PHẢI có số đo THẬT trong tong_hop >= ngưỡng (hoặc trạng thái
    qua_gio), không thì lỗi (không có ngoại lệ ghi chú); giây trong TANG_CONG.md (`bang`) phải khớp tong_hop (lệch > 0,1 s = lỗi)."""
    loi, thieu = [], []
    for k, t in sorted(tang.items()):
        d = so_do.get(k)
        if d is None:
            thieu.append(f"{k[1]} (miền {k[0]})")
        elif t == "nhanh" and d["giay"] >= NGUONG_CHAM_GIAY:
            loi.append(f"cổng tầng nhanh {k[1]} (miền {k[0]}): đo {d['giay']:g} s >= ngưỡng {NGUONG_CHAM_GIAY} s ({d.get('nguon', '?')}) → phải là tang = \"cham\"")
        elif t == "cham":
            if d["giay"] < NGUONG_CHAM_GIAY and d.get("trang_thai") != "qua_gio":
                loi.append(f"cổng tầng chậm {k[1]} (miền {k[0]}): số đo thật {d['giay']:g} s < {NGUONG_CHAM_GIAY} s ({d.get('nguon', '?')}) → phải về tầng nhanh (ghi chú 'lý do' không đủ)")
            if k in bang and abs(bang[k] - d["giay"]) > SAI_BANG:
                loi.append(f"cổng tầng chậm {k[1]} (miền {k[0]}): TANG_CONG.md ghi {bang[k]:g} s nhưng tong_hop đo {d['giay']:g} s")
    return loi, thieu


MAU_DO_LAI = re.compile(r"do_lai_\d{4}-\d{2}-\d{2}[a-z]?\.json")
UT = {"dat": 0, "truot": 1, "loi_chay": 2, "qua_gio": 3}  # độ xấu: tong_hop lấy trạng thái XẤU NHẤT của các lần đo cùng đợt (gop5.py)
LICH_SU = {  # 4 tệp do_lai LỊCH SỬ (định dạng cũ, không có gio_do/tran_giay) khoá theo tên + sha256 nội dung; MỌI tệp khác phải theo định dạng mới đủ trường
    "do_lai_2026-12-12b.json": "82a0400b58e8e08d07c882d0284c95e389867fb44dc2d211324155fe1370fac4",
    "do_lai_2026-12-13.json": "285d1eb961fa8fc464e716504728fb58a6dcafc0882ed9556c60fcab07e7b746",
    "do_lai_2026-12-13b.json": "5b317d9a10490fdf5a7bc8d08e4ea8b19963a1d004f7357e2ee5c3de8dfb3163",
    "do_lai_2026-12-14.json": "e192055756cec15d5880765934274cb95bcfa3a357c32209365be7c4772f12af",
}
QUA_GIO_MAC_DINH = 600  # như crates/xuong-kiem doc_toml.rs QUA_GIO_MAC_DINH


def ten_do_lai_hop_le(ten):
    """Tên đúng mẫu do_lai_YYYY-MM-DD[a-z]?.json VÀ ngày có thật (2099-13-45 = sai)."""
    if not MAU_DO_LAI.fullmatch(ten):
        return False
    try:
        datetime.strptime(ten[7:17], "%Y-%m-%d")
    except ValueError:
        return False
    return True


def han_muc(han, mien, muc):
    """Trần của lệnh đo một mục = TỔNG hạn `qua_gio_giay` các cổng của mục (lệnh đo chạy cả mục); bản ghi quá giờ mang đúng số này."""
    hs = [h for (m, i, _), h in han.items() if (m, i) == (mien, muc)]
    return sum(hs) if hs else QUA_GIO_MAC_DINH


def _so(x):
    return isinstance(x, (int, float)) and not isinstance(x, bool) and math.isfinite(x)


def _sach(r, moi=False):
    """Bản ghi đo sạch: nếu có số tiến trình trước/sau thì cả hai phải là số nguyên trong 0..2 (âm = không hợp lệ); `moi` (định dạng mới) bắt buộc có `sach`; nếu có `sach` thì phải đúng `True` (kiểu bool,
    KHÔNG nhận 1/"true"). Mâu thuẫn (sach = true mà tiến trình > 2) = không sạch. Bản cũ không có `sach`: cần đủ cả hai số tiến trình."""
    tp = [r[f] for f in ("tien_trinh_truoc", "tien_trinh_sau") if f in r]
    ok = all(isinstance(x, int) and not isinstance(x, bool) and 0 <= x <= 2 for x in tp)
    if moi and ("sach" not in r or len(tp) != 2):  # định dạng mới (do_cong.py luôn ghi đủ): thiếu `sach` hoặc thiếu số tiến trình = không sạch (sửa 2026-12-14 người kiểm)
        return False
    return ok and (r["sach"] is True if "sach" in r else len(tp) == 2)


def _du_truong(r, cu):
    """Bản ghi đo gốc đủ trường bắt buộc: mien/muc (chuỗi), giay_tuong (số), có khoá cpu_truoc/cpu_sau (giá trị có thể null), cong là mảng. Mọi tệp
    NGOÀI 4 tệp LICH_SU (định dạng trình đo do_cong.py) cần thêm gio_do (chuỗi ISO) và tran_giay (số > 0). `cu` = tệp lịch sử đúng tên + sha256 (đóng băng, không có
    hai trường đó): chỉ cần bộ trường cũ, và vì thiếu trần nên không khớp được cổng quá giờ. Thiếu = KHÔNG dùng làm bằng chứng."""
    ok = (isinstance(r.get("mien"), str) and isinstance(r.get("muc"), str) and _so(r.get("giay_tuong")) and "cpu_truoc" in r and "cpu_sau" in r
          and isinstance(r.get("cong"), list))
    if cu:
        return ok
    try:
        gio = isinstance(r.get("gio_do"), str) and bool(datetime.fromisoformat(r["gio_do"]))
    except ValueError:
        gio = False
    return ok and gio and _so(r.get("tran_giay")) and r["tran_giay"] > 0


def doc_do_lai(goc):
    """({(miền, mục, ten hoặc None): [bản ghi cổng]}, [lỗi đọc]) từ MỌI tệp kiem/so_do_tang/do_lai_YYYY-MM-DD[a-z]?.json (mảng bản ghi
    {mien, muc, gio_do, tran_giay, giay_tuong, cpu_truoc/sau, tien_trinh_truoc/sau, cong: [{ten, giay, trang_thai}], qua_gio?, sach?}). Tệp `do_lai_*` sai
    mẫu = lỗi (bỏ qua). Khoá ten=None: bản ghi cả mục quá giờ. Mỗi bản ghi cổng: {giay, tt, tep, tran, sach} với sach = sạch VÀ đủ trường."""
    kq, loi, d_ = {}, [], goc / "kiem/so_do_tang"
    for f in sorted(p for p in d_.glob("do_lai_*") if p.is_file()):
        if not ten_do_lai_hop_le(f.name):
            loi.append(f"kiem/so_do_tang/{f.name}: tên tệp sai mẫu do_lai_YYYY-MM-DD[a-z]?.json hoặc ngày không có thật (bỏ qua)")
            continue
        try:
            tho = f.read_bytes()
            d = json.loads(tho.decode("utf-8"))
        except (ValueError, OSError) as e:
            loi.append(f"kiem/so_do_tang/{f.name}: {str(e)[:60]}")
            continue
        cu = LICH_SU.get(f.name) == hashlib.sha256(tho).hexdigest()
        if f.name in LICH_SU and not cu:
            loi.append(f"kiem/so_do_tang/{f.name}: tệp lịch sử đã bị sửa (sai sha256), xét theo định dạng mới")
        if not isinstance(d, list):
            loi.append(f"kiem/so_do_tang/{f.name}: gốc phải là mảng bản ghi đo")
            continue
        for r in (r for r in d if isinstance(r, dict)):
            ok, tran = _sach(r, not cu) and _du_truong(r, cu), r.get("tran_giay")
            if r.get("qua_gio") is True:
                kq.setdefault((r.get("mien"), r.get("muc"), None), []).append({"giay": None, "tt": "qua_gio", "tep": f.name, "tran": tran, "sach": ok})
            for c in (c for c in r.get("cong") or [] if isinstance(c, dict)):
                g = c.get("giay")
                kq.setdefault((r.get("mien"), r.get("muc"), c.get("ten") or ""), []).append(
                    {"giay": float(g) if _so(g) else None, "tt": c.get("trang_thai"), "tep": f.name, "tran": tran, "sach": ok})
    return kq, loi[:20]


def han_cong(goc):
    """{(miền, id, ten): qua_gio_giay} từ kiem/cong/*.toml (không ghi = mặc định 600 như xuong-kiem)."""
    kq = {}
    for f in sorted((goc / "kiem/cong").glob("*.toml")):
        try:
            kq.update({(f.stem, c["id"], c.get("ten", "")): c.get("qua_gio_giay", QUA_GIO_MAC_DINH) for c in cong_tong_tang.doc_toml_cong(f)})
        except (ValueError, OSError):
            pass  # lỗi đọc toml đã báo ở nơi khác
    return kq


def loi_do_goc(tang, so_do, goc):
    """Cổng tầng chậm PHẢI khớp bản ghi đo gốc SẠCH và ĐỦ TRƯỜNG trong do_lai_*.json (cùng miền + mục + ten). Chỉ xét bản ghi của TỆP MỚI NHẤT
    có bản ghi hợp lệ cho cổng đó: (1) trạng thái trong tong_hop phải bằng trạng thái XẤU NHẤT của các lần đo trong tệp ấy; (2) TRUNG VỊ giây các lần đo sạch >= ngưỡng và lệch
    <= SAI_BANG so với tong_hop, hoặc trạng thái quá giờ thì CÙNG TRẦN (tran_giay = TỔNG qua_gio_giay các cổng của mục trong toml). Bản ghi cũ hơn không cứu được số đã bị
    đo lại. Giới hạn: tự viết cả do_lai giả đủ trường vẫn lọt (không có chữ ký); tang="cham" + do_lai giả cũng chỉ chặn được bằng lượt chạy thật."""
    ban, loi = doc_do_lai(goc)
    han = han_cong(goc)
    for k, t in sorted(tang.items()):
        d = so_do.get(k)
        if t != "cham" or d is None:
            continue
        hk = han_muc(han, k[0], k[1])  # quá giờ chỉ có giá trị khi đo với ĐÚNG trần hiện tại của mục = tổng hạn các cổng của mục (bản ghi trần khác = lệnh/hạn cũ, hết hiệu lực)
        ung = [b for b in ban.get(k, []) + ban.get((k[0], k[1], None), []) if b["sach"] and (b["tt"] != "qua_gio" or b["tran"] == hk)]
        nay = max((b["tep"] for b in ung), default=None)
        ung = [b for b in ung if b["tep"] == nay]
        xau = max((b["tt"] for b in ung), key=lambda x: UT.get(x, 2), default=None)
        qg = d.get("trang_thai") == "qua_gio"
        gs = sorted(b["giay"] for b in ung if b["giay"] is not None)
        tv = gs[len(gs) // 2] if gs else None  # trung vị các lần đo sạch của tệp mới nhất (quy ước gop5.py: phần tử giữa, chẵn lấy phần tử trên)
        dung = (qg and any(b["tt"] == "qua_gio" for b in ung)) or (not qg and tv is not None and tv >= NGUONG_CHAM_GIAY and abs(tv - d["giay"]) <= SAI_BANG)
        if ung and xau != d.get("trang_thai"):
            loi.append(f"cổng tầng chậm {k[1]} (miền {k[0]}): tong_hop ghi trạng thái {d.get('trang_thai')} nhưng bản ghi đo gốc mới nhất ({nay}) xấu nhất là {xau}")
        elif not dung:
            loi.append(f"cổng tầng chậm {k[1]} (miền {k[0]}): không có bản ghi đo gốc SẠCH khớp (đủ trường, mới nhất) trong kiem/so_do_tang/do_lai_*.json "
                       f"(cần trung vị các lần đo sạch lệch <= {SAI_BANG} s so với tong_hop {d['giay']:g} s và >= {NGUONG_CHAM_GIAY} s, hoặc quá giờ cùng trần {hk} s; "
                       f"sach = true, tiến trình <= 2, đủ trường; tệp ngoài 4 tệp lịch sử có gio_do + tran_giay + sach)")
    return loi


def loi_cham_chay(kq, tang):
    """Cổng tầng CHẬM mà CHÍNH lượt chạy thật này chạy < ngưỡng (trừ quá giờ) = lỗi tầng: phải về tầng nhanh (chống gắn nhầm tang = "cham")."""
    return [f"cổng tầng chậm {k.get('id')} (miền {k.get('mien', '?')}): lượt này chạy chỉ {cong_tong_tang.cong_giay(k):g} s < ngưỡng {NGUONG_CHAM_GIAY} s → phải về tầng nhanh"
            for k in kq if isinstance(k, dict) and tang.get(cong_tong_tang.khoa(k)) == "cham" and k.get("trang_thai") != "qua_gio" and cong_tong_tang.cong_giay(k) < NGUONG_CHAM_GIAY]


def loi_nhanh_chay(kq, tang):
    """Cổng tầng nhanh mà CHÍNH lượt này chạy >= ngưỡng = lỗi tầng (thiếu trong bảng tầng = nhanh)."""
    return [f"cổng tầng nhanh {k.get('id')} (miền {k.get('mien', '?')}): lượt này chạy {cong_tong_tang.cong_giay(k):g} s >= ngưỡng {NGUONG_CHAM_GIAY} s → phải là tang = \"cham\""
            for k in kq if isinstance(k, dict) and tang.get(cong_tong_tang.khoa(k), "nhanh") == "nhanh" and cong_tong_tang.cong_giay(k) >= NGUONG_CHAM_GIAY]


def _biet_cham(tang, so_do, kq_cham):
    """(danh sách khoá cổng chậm, {khoá: số đo đã biết}); `kq_cham` (kết quả thật của lượt này) đè số đo cũ."""
    gan = dict(so_do)
    for k in kq_cham:
        gan[(k.get("mien", "?"), k.get("id"), k.get("ten") or "")] = {"giay": cong_tong_tang.cong_giay(k), "trang_thai": k.get("trang_thai"), "nguon": "JSON lượt này"}
    cham = sorted(k for k, t in tang.items() if t == "cham")
    return cham, {k: gan[k] for k in cham if k in gan}


def dem_cham_qua_gio(tang, so_do, kq_cham=()):
    """Số cổng chậm có trạng thái gần nhất đã biết là QUÁ GIỜ (tách khỏi 'trượt')."""
    return sum(d.get("trang_thai") == "qua_gio" for d in _biet_cham(tang, so_do, kq_cham)[1].values())


def in_tang_cham(tang, so_do, xong, kq_cham=()):
    """Lượt tầng nhanh KHÔNG được ẩn cổng chậm: in số cổng chưa chạy + trạng thái đã biết. `kq_cham` = kết quả cổng chậm CÓ TRONG JSON
    lượt này (ưu tiên hơn tong_hop). Trả (chưa chạy, số TRƯỢT biết); quá giờ đếm riêng (dem_cham_qua_gio), không lẫn vào trượt."""
    cham, biet = _biet_cham(tang, so_do, kq_cham)
    xau = [k for k, d in biet.items() if d.get("trang_thai") != "dat"]
    qg = [k for k in xau if biet[k].get("trang_thai") == "qua_gio"]
    truot = [k for k in xau if k not in qg]
    dat = len(biet) - len(xau)
    print(f"\n== Tầng chậm: {len(cham)} cổng chưa chạy ở lượt này (trạng thái gần nhất đã biết: {dat} đạt, {len(truot)} trượt, {len(qg)} quá giờ, {len(cham) - len(biet)} chưa có số) ==")
    for k in xau:
        d = biet[k]
        print(f"  {k[1]} (miền {k[0]}): {d.get('trang_thai')} lần đo gần nhất ({d['giay']:g} s, {d.get('nguon', '?')})")
    mx = sorted({k[1] for k in xau if k[1] in set(xong)})
    if mx:
        print("  mục 'xong' có cổng chậm trượt/quá giờ lần đo gần nhất:", ", ".join(mx))
    if truot:
        print(f"  CHÚ Ý: mã thoát tầng nhanh KHÔNG phản ánh {len(truot)} cổng chậm trượt đã biết (chạy --tang day-du trước khi phát hành)")
    if qg:
        print(f"  CHÚ Ý: mã thoát tầng nhanh KHÔNG phản ánh {len(qg)} cổng chậm quá giờ đã biết (chạy --tang day-du trước khi phát hành)")
    return len(cham), len(truot)
