"""Đọc dữ liệu KHUNG của cổng tổng (KIEM-4.2): kiem/cong/*.toml, kiem/bien_ban/*.toml, ke_hoach/CHECKLIST.md + kiểm cấu trúc khung.
Lỗi đọc (toml hỏng, sai kiểu, sai mã hoá) trả về dạng danh sách câu lỗi gọn, không văng."""
import re
import tomllib

import cong_tong_tang

MIEN_DU = ("da", "dong", "gd", "kiem", "loi", "mat", "nguon", "toc", "vai", "xem", "xuat")  # 11 miền, mỗi miền một kiem/cong/<miền>.toml
TOI_THIEU = {"cong": 300, "bien_ban": 300, "checklist": 300}  # khung rỗng/teo không được qua (số đo thật 2026-12-12: cổng 377 / biên bản 334 / checklist 342; ngưỡng cố ý thấp hơn)


def doc_cong(goc):
    """({tệp miền: [(id, ten)]}, [lỗi đọc])."""
    kq, loi = {}, []
    for f in sorted((goc / "kiem/cong").glob("*.toml")):
        try:
            kq[f.stem] = [(c["id"], c.get("ten", "")) for c in cong_tong_tang.doc_toml_cong(f)]
        except (ValueError, OSError) as e:
            loi.append(f"kiem/cong/{f.name}: {str(e)[:80]}")
    return kq, loi


def doc_bien_ban(goc):
    """({id: ket_luan}, [lỗi đọc])."""
    kq, loi = {}, []
    for f in sorted((goc / "kiem/bien_ban").glob("*.toml")):
        if f.name.startswith("_"):
            continue
        try:
            t = tomllib.loads(f.read_text(encoding="utf-8"))
            i = t.get("id", f.stem)
            if not isinstance(i, str):
                raise ValueError("id phải là chuỗi")
            kq[i] = t.get("ket_luan", "?")
        except (ValueError, OSError) as e:
            loi.append(f"kiem/bien_ban/{f.name}: {str(e)[:60]}")
    return kq, loi


def doc_checklist(goc):
    f = goc / "ke_hoach/CHECKLIST.md"
    return f.read_text(encoding="utf-8", errors="replace").splitlines() if f.is_file() else []


def so_muc_checklist(goc):
    """Số mục (dòng bảng có ID) đọc được từ CHECKLIST.md."""
    return sum(1 for s in doc_checklist(goc) if re.match(r"^\| [A-Z]+-\d+(?:\.\d+)? \|", s))


def loi_khung(goc, cong, bb):
    """Lỗi cấu trúc KHUNG: đủ 11 miền mỗi miền ≥ 1 cổng, tổng cổng/biên bản/checklist ≥ 300. Cây rỗng = lỗi."""
    loi = [f"miền {m}: không có cổng nào (kiem/cong/{m}.toml thiếu/rỗng)" for m in MIEN_DU if not cong.get(m)]
    dem = {"cong": sum(map(len, cong.values())), "bien_ban": len(bb), "checklist": so_muc_checklist(goc)}
    loi += [f"số {k} = {dem[k]} < {n}" for k, n in TOI_THIEU.items() if dem[k] < n]
    return loi


def muc_xong(goc):
    """ID mục checklist ở trạng thái 'xong' (CHECKLIST.md, chỉ đọc)."""
    d = doc_checklist(goc)
    return [m[1] for s in d if (m := re.match(r"^\| ([A-Z]+-\d+(?:\.\d+)?) \|.*\| xong[^|]*\|\s*$", s))]
