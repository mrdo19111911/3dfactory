"""DA-0.3 bước (b): so bảng số tính lại (do_tong.json["tu_the"]) với bảng SOI_DA cũ (do_soi_da_goc.json).

Chạy từ D:\\single-person-v4 (env như sinh_da_do.py):
    python xuong/vang_py/so_da_goc.py [--tong <do_tong.json>] [--bang <bảng gốc>] [--day_du]
Mặc định so do_tong.json với BẢNG MỚI do_da_goc_2026-12-11.json (sinh_bang_goc_moi.py), trong xuong/vang/da/ (KHÔNG theo
XUONG_VANG). Bảng SOI_DA cũ giữ ở do_soi_da_goc_cu_2026-12-11.json: --bang <file đó> cho mã 12 (khong_dat có chủ ý). --goc = bí danh --bang. --day_du in mọi ô (bảng "ô | SOI_DA | tính lại").
Mục 1 (khuỷu) so với goc["khuyu"], mục 2 (khớp) với goc["khop_lan2"]. Loại bảng xác định theo NỘI DUNG (bảng khớp có
"so_tam_cat"), không theo tiền tố tên — tư thế khớp "khuyu_120" trước đây bị xếp nhầm sang mục 1 nên bị bỏ qua lặng lẽ.
Tư thế có trong bảng gốc mà không có trong kết quả (hoặc ngược lại) được báo THIEU_TU_THE / THUA_TU_THE và tính là lệch.
Mã thoát = tổng bit (0 = khớp hết): 2 nhóm khong_phu lệch/thiếu ô; 4 co_phu; 8 dong_tac_doi; 16 thiếu/thừa tư thế.
(Mã 1 để dành cho lỗi chạy Python.) Nhóm co_phu, dong_tac_doi lệch so bảng cũ là ĐÃ BIẾT nhưng vẫn tính là lệch.
"""
from __future__ import annotations

import argparse, contextlib, io, json, sys  # noqa: E401
from pathlib import Path

VP = Path(__file__).resolve().parent
sys.path.insert(0, str(VP))

import _sinh_da_do_so as so  # noqa: E402

VANG_DA = VP.parent / "vang" / "da"
BANG_MOI = VANG_DA / "do_da_goc_2026-12-11.json"
BANG_CU = VANG_DA / "do_soi_da_goc_cu_2026-12-11.json"
BIT = {"khong_phu": 2, "co_phu": 4, "dong_tac_doi": 8}
BIT_TU_THE = 16
DA_BIET = {"co_phu": "đã biết so bảng cũ: bản xương phụ mới 174 xương thay 110, ô 'bật' đổi",
           "dong_tac_doi": "đã biết so bảng cũ: động tác đi bộ đổi sau lúc SOI_DA chạy (khuỷu 8–24° thay 37–49°)"}


def tach_muc(tu_the: dict):
    """(mục 1 {tên SOI_DA: bảng}, mục 2 {tên: bảng}). Bảng khớp có "so_tam_cat"; bảng khuỷu bỏ tiền tố "khuyu_"."""
    m1, m2 = {}, {}
    for t, v in tu_the.items():
        if "so_tam_cat" in v:
            m2[t] = v
        else:
            m1[t[len("khuyu_"):] if t.startswith("khuyu_") else t] = v
    return m1, m2


def lech_tu_the(goc: dict, m1: dict, m2: dict, chi=None):
    """[(chiều, "khuyu/<t>"|"khop/<t>")] tư thế thiếu ("THIEU": có trong gốc, không có trong kết quả) hoặc thừa
    ("THUA"). `chi` (tập tên được yêu cầu, None = mọi tư thế) giới hạn chiều THIEU vào tư thế đã yêu cầu."""
    ra = []
    for muc, g, t, tien_to in (("khuyu", goc["khuyu"], m1, "khuyu_"), ("khop", goc["khop_lan2"], m2, "")):
        for ten in sorted(set(g) - set(t)):
            if chi is None or ten in chi or tien_to + ten in chi:
                ra.append(("THIEU", f"{muc}/{ten}"))
        ra += [("THUA", f"{muc}/{ten}") for ten in sorted(set(t) - set(g))]
    return ra


def so_sanh_bang(tu_the: dict, goc: dict, chi=None, in_het=True):
    """So mọi ô; trả (ds ô, {nhóm: [đạt, tổng, thiếu ô, lệch V]}, ds tư thế thiếu/thừa). In báo tư thế thiếu/thừa."""
    m1, m2 = tach_muc(tu_the)
    g1 = {t: v for t, v in goc["khuyu"].items() if t in m1}
    g2 = {t: v for t, v in goc["khop_lan2"].items() if t in m2}
    ds = [("khuyu/" + o, *r) for o, *r in so.so_sanh(g1, m1)] + [("khop/" + o, *r) for o, *r in so.so_sanh(g2, m2)]
    buf = io.StringIO()
    with contextlib.redirect_stdout(sys.stdout if in_het else buf):
        nhom = so.in_bang(ds)
    tt = lech_tu_the(goc, m1, m2, chi)
    for chieu, ten in tt:
        noi = "có trong bảng SOI_DA cũ, KHÔNG có trong kết quả" if chieu == "THIEU" else \
            "có trong kết quả, KHÔNG có trong bảng SOI_DA cũ"
        print(f"{chieu}_TU_THE {ten}: {noi} → tính là lệch")
    return ds, nhom, tt


def ma_thoat(ds, nhom, tt):
    """Tổng bit theo nhóm có ô LỆCH hoặc ô thiếu, + BIT_TU_THE nếu thiếu/thừa tư thế."""
    ma = sum(BIT.get(n, 0) for n, v in nhom.items() if v[0] < v[1] or v[2])
    ma |= BIT["khong_phu"] if not any(n == "khong_phu" for _, n, *_ in ds) else 0  # khong_phu trống = lệch
    return ma | (BIT_TU_THE if tt else 0)


def in_tom_tat(nhom, tt, ma):
    for k in ("khong_phu", "co_phu", "dong_tac_doi"):
        d, n, th, lv = nhom.get(k, (0, 0, 0, 0.0))
        kq = "ĐẠT" if not ma & BIT[k] else "LỆCH"
        ghi = " (phải ổn định)" if k == "khong_phu" else (f" ({DA_BIET[k]})" if kq == "LỆCH" else "")
        print(f"nhóm {k}: {d}/{n} ô đạt, {th} ô không tính lại được, lệch V lớn nhất (ô đạt) {lv:.2e} — {kq}{ghi}")
    print(f"tư thế thiếu/thừa so bảng cũ: {len(tt)}")
    ten = [k for k, b in BIT.items() if ma & b] + (["tu_the"] if ma & BIT_TU_THE else [])
    print(f"KET_QUA_SO_GOC {'KHOP' if ma == 0 else 'LECH'} nhom_lech={','.join(ten) or '-'} ma={ma}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--tong", default=str(VANG_DA / "do_tong.json"))
    ap.add_argument("--bang", "--goc", dest="goc", default=str(BANG_MOI))
    ap.add_argument("--day_du", action="store_true")
    a = ap.parse_args()
    tong = json.loads(Path(a.tong).read_text(encoding="utf-8"))
    goc = json.loads(Path(a.goc).read_text(encoding="utf-8"))
    print(f"so {a.tong}\n  với {a.goc}")
    ds, nhom, tt = so_sanh_bang(tong["tu_the"], goc, in_het=a.day_du)
    ma = ma_thoat(ds, nhom, tt)
    in_tom_tat(nhom, tt, ma)
    return ma


if __name__ == "__main__":
    sys.exit(main())
