"""DA-0.3 — dựng bảng số dạng so_do.json của SOI_DA và so từng ô với bản gốc `xuong/vang/da/do_soi_da_goc.json`.

Bản gốc chép từ số thô của SOI_DA (S\\khuyu\\so_do.json = mục 1; S\\sau\\so_do.json = mục 2 lần 2; S\\so_do.json =
mục 2 lần 1) bằng `python xuong/vang_py/sinh_da_do.py --chep_goc <S>` — giữ lại vì scratchpad có thể bị dọn.
Ngưỡng một ô: số đếm phải TRÙNG; số thực lệch ≤ max(0,001; nửa đơn vị chữ số cuối mà SOI_DA đã làm tròn).
"""
from __future__ import annotations

import json
from pathlib import Path

import _sinh_da_do_dung as dg

BO_QUA = {"anh", "lech_K4_mm", "lech_phu_mm", "phu", "luat_sua", "luat_xoan"}


def bang_khuyu(so, goc):
    """Mục 1: {"goc", "<ben>_<bien>": {...}, "lech_trai_phai_mm_<bien>"} như khuyu/so_do.json (không làm tròn)."""
    ra = {"goc": dict(goc), "lech_bat_tat_mm": so["lech_bat_tat_mm"]}
    for bien in ("tat", "bat"):
        (kq, lech), vung = so[bien]
        ra[f"lech_trai_phai_mm_{bien}"] = lech
        for b in dg.BEN:
            g, d = dg.NHOM_BEN[b], kq[dg.NHOM_BEN[b]]
            ra[f"{b}_{bien}"] = {"V": vung["V"][g][0], "r_cang": vung["r"][g + "_cang"], "r_canh": vung["r"][g + "_canh"],
                                 "lat": d["lat"], "bep": d["bep_duoi_0.5"], "gian": d["gian_tren_2"],
                                 "canh_max": d["canh_max"], "canh_min": d["canh_min"], "xuyen": d["xuyen"],
                                 "nep_gat_moi": d["nep_gat_moi"], "nhi_dien_max": d["nhi_dien_max"],
                                 **{k: d[k] for k in ("kc_tam_max", "kc_tam_min", "loi_xa_nhat_mm", "lom_nhat_mm")}}
    return ra


def bang_khop(so, nhom):
    """Mục 2: {"so_tam_cat", "vung", "gian_K4", "gian_khong_phu", "xuyen_K4", "xuyen_khong_phu", …} như soi/so_do.json."""
    ra = {"so_tam_cat": int(len(nhom["khop"]["tam"])), "vung": {}}
    for bien, ten in (("tat", "khong_phu"), ("bat", "K4")):
        (kq, lech), vung = so[bien]
        d = kq["khop"]
        ra[f"gian_{ten}"] = {k: d[k] for k in ("lat", "dt_min", "dt_p1", "dt_p99", "dt_max", "bep_duoi_0.5",
                                              "gian_tren_2", "canh_min", "canh_max")}
        ra[f"xuyen_{ten}"] = {k: d[k] for k in ("cap_nghi", "cap_moi", "tam_dinh_liu")}
        ra[f"them_{ten}"] = {k: d[k] for k in ("xuyen", "nep_gat_moi", "nhi_dien_max", "kc_tam_max", "kc_tam_min",
                                              "loi_xa_nhat_mm", "lom_nhat_mm")}
        ra[f"lech_trai_phai_mm_{bien}"] = lech
        for nhan, (V, so_tam) in vung["V"].items():
            ra["vung"].setdefault(nhan, {})["khong_phu" if bien == "tat" else "phu_K4"] = {
                "V": V, "r": vung["r"][nhan], "so_tam": so_tam}
    return ra


def chep_goc(thu_muc_S, dich: Path):
    """Chép số thô của SOI_DA (bỏ đường dẫn ảnh) vào `dich` kèm md5 file nguồn."""
    import hashlib
    S, goc = Path(thu_muc_S), {"nguon": {}}
    for khoa, tep in (("khuyu", S / "khuyu" / "so_do.json"), ("khop_lan2", S / "sau" / "so_do.json"),
                      ("khop_lan1", S / "so_do.json")):
        b = tep.read_bytes()
        d = json.loads(b.decode("utf-8"))
        goc["nguon"][khoa] = {"tep": str(tep), "md5": hashlib.md5(b).hexdigest(),
                              **{k: v for k, v in d.items() if k not in ("tu_the",)}}
        goc[khoa] = {t: {k: v for k, v in m.items() if k != "anh"} for t, m in d["tu_the"].items()}
    dich.write_text(json.dumps(goc, ensure_ascii=False, indent=1), encoding="utf-8")
    return dich


# Ngưỡng theo tên ô = max(0,001; nửa đơn vị chữ số cuối mà khuyu.py đã làm tròn). V, r luôn 0,001.
_NGUONG = {"canh_max": 0.005, "canh_min": 0.005, "kc_tam_max": 0.005, "kc_tam_min": 0.005, "loi_xa_nhat_mm": 0.05,
           "lom_nhat_mm": 0.05, "nhi_dien_max": 0.5, "left": 0.05, "right": 0.05,
           "lech_trai_phai_mm_tat": 0.005, "lech_trai_phai_mm_bat": 0.005}


def _nguong(khoa):
    return _NGUONG.get(khoa, 1e-3) + 1e-9


def _nhom(duong):
    """Nhóm của ô: "dong_tac_doi" = khung đi bộ (bo_xuong/_dong_di.py đã đổi sau lúc SOI_DA chạy: góc khuỷu tuyệt đối
    8–24° quanh trục bản lề), "co_phu" = phụ thuộc xương phụ (tạm, chốt sau), còn lại "khong_phu" (phải ổn định)."""
    p = "/".join(duong)
    if "dibo" in p:
        return "dong_tac_doi"
    if any(t in p for t in ("bat", "K4", "so_tam_cat")):
        return "co_phu"
    return "khong_phu"


def so_sanh(goc: dict, tinh: dict, duong=()):
    """[(tư thế/đường, nhóm, gốc, tính lại, đạt)] cho mọi lá số của `goc`; thiếu trong `tinh` → đạt = None."""
    ds = []
    for k, v in goc.items():
        if k in BO_QUA:
            continue
        d2 = duong + (k,)
        t = tinh.get(k) if isinstance(tinh, dict) else None
        if isinstance(v, dict):
            ds += so_sanh(v, t if isinstance(t, dict) else {}, d2)
        elif isinstance(v, (int, float)) and not isinstance(v, bool):
            if t is None:
                ds.append(("/".join(d2), _nhom(d2), v, None, None))
            elif isinstance(v, int) and isinstance(t, int):
                ds.append(("/".join(d2), _nhom(d2), v, t, v == t))
            else:
                ds.append(("/".join(d2), _nhom(d2), v, t, abs(float(t) - float(v)) <= _nguong(k)))
    return ds


def in_bang(ds):
    """In bảng "ô | SOI_DA | tính lại | đạt?"; trả {nhóm: (đạt, tổng, thiếu)}."""
    print(f"{'ô':<58} {'nhóm':<9} {'SOI_DA':>10} {'tính lại':>12} đạt?")
    tong = {}
    for o, nhom, g, t, dat in ds:
        ts = "thiếu" if t is None else (f"{t}" if isinstance(t, int) else f"{t:.4f}")
        print(f"{o:<58} {nhom:<9} {g:>10} {ts:>12} {'—' if dat is None else ('đạt' if dat else 'LỆCH')}")
        a = tong.setdefault(nhom, [0, 0, 0, 0.0])
        a[0] += bool(dat)
        a[1] += dat is not None
        a[2] += dat is None
        if dat and o.endswith("/V"):                   # lệch V lớn nhất trong các ô V đạt
            a[3] = max(a[3], abs(float(t) - float(g)))
    return tong
