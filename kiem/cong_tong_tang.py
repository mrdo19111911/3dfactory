"""Tầng cổng của cổng tổng (KIEM-4.2 tách hai tầng): đọc `tang` trong kiem/cong/*.toml, lọc kết quả theo tầng,
kiểm bảng `kiem/TANG_CONG.md` (mọi cổng tầng chậm phải có dòng, giây đo >= NGUONG_CHAM_GIAY)."""
import re
import tomllib

NGUONG_CHAM_GIAY = 10  # cổng chỉ được vào tầng chậm khi thời gian đo được >= ngưỡng này (số liệu: kiem/TANG_CONG.md)
TANG_HOP_LE = ("nhanh", "day-du")  # `nhanh`: chỉ cổng nhanh, trần 900 s; `day-du`: mọi cổng, không trần giờ


def doc_toml_cong(f):
    """Danh sách bảng [[cong]] của một tệp toml. Sai cấu trúc (cong không phải mảng, phần tử không phải bảng, id/ten không phải chuỗi) hoặc
    sai mã hoá = ValueError/OSError (người gọi báo lỗi gọn)."""
    cs = tomllib.loads(f.read_text(encoding="utf-8")).get("cong", [])
    if not isinstance(cs, list):
        raise ValueError("`cong` phải là mảng bảng [[cong]]")
    for c in cs:
        if not isinstance(c, dict) or not isinstance(c.get("id"), str) or not isinstance(c.get("ten", ""), str):
            raise ValueError(f"phần tử cong phải là bảng có id (chuỗi) và ten (chuỗi): {str(c)[:40]}")
    return cs


def doc_tang(goc):
    """({(miền, id, ten): "nhanh"|"cham"}, [lỗi]). Không ghi `tang` = nhanh."""
    kq, loi = {}, []
    for f in sorted((goc / "kiem/cong").glob("*.toml")):
        try:
            for c in doc_toml_cong(f):
                t = c.get("tang", "nhanh")
                if t not in ("nhanh", "cham"):
                    loi.append(f"{f.name}: cổng {c.get('id')}: tang = {t!r}")
                kq[(f.stem, c["id"], c.get("ten", ""))] = t
        except (ValueError, OSError) as e:
            loi.append(f"kiem/cong/{f.name}: {str(e)[:80]}")
    return kq, loi


def khoa(k):
    return (k.get("mien", "?"), k.get("id"), k.get("ten") or "")


def loc_nhanh(kq, tang):
    """Bỏ kết quả của cổng tầng chậm (dùng khi chỉ xét tầng nhanh); thiếu trong bảng tầng = nhanh."""
    return [k for k in kq if tang.get(khoa(k), "nhanh") == "nhanh"]


def doc_bang(goc):
    """({(miền, id, ten): giây}, [lỗi trùng khoá]) từ các hàng `| ID | ten | miền | giây | ...` của kiem/TANG_CONG.md."""
    f = goc / "kiem/TANG_CONG.md"
    kq, loi = {}, []
    for s in f.read_text(encoding="utf-8", errors="replace").splitlines() if f.is_file() else []:
        c = [x.strip() for x in s.strip().strip("|").split("|")]
        if len(c) >= 4 and re.fullmatch(r"[A-Z]+-\d+(?:\.\d+)?[a-z]?", c[0]) and re.fullmatch(r"\d+(?:\.\d+)?", c[3]):
            k = (c[2], c[0], c[1])
            if k in kq:
                loi.append(f"kiem/TANG_CONG.md: dòng trùng khoá cổng {c[0]} (miền {c[2]})")
            kq[k] = float(c[3])
    return kq, loi


def loi_bang(goc, tang):
    """Lỗi KHUNG tầng: cổng tầng chậm thiếu dòng trong bảng hoặc giây bảng < ngưỡng; dòng bảng không khớp cổng tầng chậm nào; dòng trùng khoá.
    (Đối chiếu bảng với số đo thật: cong_tong_do.loi_nguoc.)"""
    bang, loi = doc_bang(goc)
    cham = {k for k, t in tang.items() if t == "cham"}
    loi += [f"cổng tầng chậm {k[1]} (miền {k[0]}) không có dòng trong kiem/TANG_CONG.md" for k in sorted(cham - bang.keys())]
    loi += [f"cổng tầng chậm {k[1]} (miền {k[0]}): giây trong bảng {bang[k]:g} < ngưỡng {NGUONG_CHAM_GIAY}" for k in sorted(cham & bang.keys()) if bang[k] < NGUONG_CHAM_GIAY]
    loi += [f"dòng bảng tầng {k[1]} (miền {k[0]}) không phải cổng tầng chậm trong kiem/cong" for k in sorted(bang.keys() - cham)]
    return loi, bang


def dem_tang(tang):
    return sum(t == "nhanh" for t in tang.values()), sum(t == "cham" for t in tang.values())


def ap_dung_tang(kq, tt, tang):
    """Chỉ giữ cổng tầng nhanh trong kq và tính lại giây từng miền xong (dùng cho --tu-json ở tầng nhanh)."""
    kq = loc_nhanh(kq, tang)
    tt = {m: (("xong", sum(g for k in kq if k.get("mien") == m for g in [cong_giay(k)])) if v[0] == "xong" else v) for m, v in tt.items()}
    return kq, tt


def cong_giay(k):
    g = k.get("giay")
    return float(g) if isinstance(g, (int, float)) and not isinstance(g, bool) else 0.0
