"""Phần KIỂM các lần duyệt của DUYET.toml (KIEM-3.1): kiểu dữ liệu, mỗi ảnh thuộc đúng một lần duyệt, neo bộ lần đầu, bản sao lưu.
Cổng (phu_san_pham.duyet_anh_chuan) và duyet_them.py gọi `kiem_lan_duyet`. GIỚI HẠN: ai sửa tay giả luôn [[duyet_them]] có lời + ngày
(và bỏ bản sao lưu) thì không cổng nào chặn được; ở đây chỉ chặn sửa tay vụng."""
import tomllib
from pathlib import Path

import duyet_moi
import duyet_neo


def _ds_chuoi(v):
    return isinstance(v, list) and all(isinstance(a, str) for a in v)


def _kiem_kieu(t):
    """Sai kiểu dữ liệu (vd anh_lan_dau = 5) -> báo gọn, không để cổng văng TypeError."""
    anh, dau, them, thay = t.get("anh"), t.get("anh_lan_dau"), t.get("duyet_them"), t.get("duyet_thay")
    thieu = []
    if anh is not None and not (isinstance(anh, dict) and all(isinstance(h, str) for h in anh.values())):
        thieu.append("[anh] phải là bảng tên = sha256 (chuỗi)")
    if dau is not None and not _ds_chuoi(dau):
        thieu.append("anh_lan_dau phải là danh sách tên ảnh (chuỗi)")
    if them is not None and not (isinstance(them, list) and all(isinstance(d, dict) and _ds_chuoi(d.get("anh", [])) and _sha_dung_kieu(d.get("sha256")) for d in them)):
        thieu.append("duyet_them phải là các bảng [[duyet_them]] có anh = danh sách tên (chuỗi)")
    if thay is not None and not (isinstance(thay, list) and all(_thay_dung_kieu(d) for d in thay)):
        thieu.append("duyet_thay phải là các bảng [[duyet_thay]] có bo = [{anh, sha256}], them = danh sách tên (chuỗi)")
    return thieu


def _thay_dung_kieu(d):
    if not isinstance(d, dict) or not _ds_chuoi(d.get("them")) or not isinstance(d.get("bo"), list):
        return False
    return _sha_dung_kieu(d.get("them_sha256")) and all(isinstance(b, dict) and isinstance(b.get("anh"), str) and isinstance(b.get("sha256"), str) for b in d["bo"])


def _sha_dung_kieu(v):
    """Bảng sha256 tuỳ chọn trong [[duyet_them]]/[[duyet_thay]]: vắng (tệp cũ) hoặc bảng tên = sha256 (chuỗi)."""
    return v is None or (isinstance(v, dict) and all(isinstance(h, str) for h in v.values()))


def _kiem_neo(t, anh, dau, bo):
    """Neo bộ lần đầu 2026-12-12 (duyet_neo): tệp kiểu cũ chỉ nhận khi [anh] TRÙNG ĐÚNG bộ neo; ảnh ngoài neo không được khai là lần đầu.
    `bo` = tên ảnh đã THAY (từ [[duyet_thay]]). Có thay thì bộ neo là NEO_HIEN (6 cặp cũ còn lại + 3 cặp đợt 2) và ảnh đã thay (DA_THAY) cấm xuất hiện lại."""
    thay = bool(bo)
    neo = duyet_neo.NEO_HIEN if thay else duyet_neo.NEO
    thieu = []
    khop = sum(1 for a, h in neo.items() if anh.get(a) == h)
    if dau is None:
        if anh != duyet_neo.NEO:
            thieu.append("DUYET.toml không có anh_lan_dau (kiểu cũ) chỉ được nhận khi [anh] đúng bằng 9 ảnh duyệt lần đầu 2026-12-12 (tên + sha256)")
        return thieu
    if thay:
        lai = [a for a in duyet_neo.DA_THAY if a in anh]
        thieu += [f"ảnh {lai} đã bị thay (duyet_thay) nhưng xuất hiện lại ở [anh]"] if lai else []
        dau = [a for a in dau if a not in bo]
        if any(duyet_neo.NEO.get(b) not in (None, h) for b, h in bo.items()):
            thieu.append("duyet_thay ghi sha256 ảnh bị thay không khớp bộ đã neo")
    if set(dau) == set(neo) and khop != len(neo):
        thieu.append("anh_lan_dau đúng bằng 9 tên duyệt lần đầu nhưng sha256 không khớp bộ đã neo")
    if 0 < khop < len(neo):
        thieu.append(f"dùng lại một phần bộ neo ({khop}/{len(neo)} cặp tên+sha256 khớp; tên trùng neo mà sha khác, hoặc thiếu ảnh neo): hoặc đủ cả 9 ảnh neo, hoặc bộ mới hoàn toàn")
    ngoai = [a for a in dau if a not in duyet_neo.NEO]
    if khop == len(neo) and ngoai:
        thieu.append(f"ảnh {ngoai} ngoài bộ 9 ảnh lần đầu đã neo nhưng khai ở anh_lan_dau; chúng phải nằm trong một [[duyet_them]]")
    mat = {a: h for a, h in anh.items() if a.startswith("mat_cuoi_")}
    co_mat = any(duyet_neo.NEO_MAT.get(a) == h for a, h in mat.items())
    if khop > 0 or co_mat:  # bộ neo của dự án: mat_cuoi_* phải đúng 3 ảnh đã duyệt, và có mat đã duyệt thì phải đủ cặp neo hiện hành
        sai = sorted(a for a, h in mat.items() if duyet_neo.NEO_MAT.get(a) != h)
        thieu += [f"ảnh {sai} (mat_cuoi) không khớp 3 ảnh mặt đã duyệt 2026-12-12 (duyet_neo.NEO_MAT) trong bộ neo của dự án"] if sai else []
        thieu += [f"có ảnh mat_cuoi đã duyệt nhưng chỉ khớp {khop}/{len(neo)} cặp neo hiện hành: phải đủ cả {len(neo)} cặp (duyet_neo.NEO_HIEN)"] if co_mat and khop < len(neo) else []
    else:  # 0 cặp neo, không mat đã duyệt: bộ mới hoàn toàn, phải sạch dấu vết bộ dự án (duyet_moi)
        thieu += [f"bộ ảnh không khớp neo nào (bộ mới hoàn toàn) nhưng DUYET.toml còn dấu vết bộ dự án: {v}" for v in duyet_moi.dau_vet_du_an(t)]
    return thieu


def _dem_lan_duyet(t, dau, them, thay, bo, ten_anh):
    """Đếm mỗi ảnh thuộc mấy lần duyệt; ảnh trong `bo` (đã thay) phải từng được duyệt, không còn ở [anh], rồi bị bỏ khỏi đếm."""
    thieu, thuoc = [], {}
    for a in dau:
        thuoc[a] = thuoc.get(a, 0) + 1
    for k, d in enumerate(them, 1):
        if not str(d.get("ngay", "")).strip() or not str(d.get("loi_duyet", "")).strip():
            thieu.append(f"duyet_them #{k} thiếu ngay hoặc loi_duyet")
        if not d.get("anh"):
            thieu.append(f"duyet_them #{k} không liệt kê ảnh nào")
        for a in d.get("anh") or []:
            thuoc[a] = thuoc.get(a, 0) + 1
    for a in bo:  # phải từng thuộc một lần duyệt TRƯỚC các [[duyet_thay]]; sau đó bỏ khỏi đếm
        thieu += [f"duyet_thay bỏ ảnh {a} nhưng ảnh này chưa từng được duyệt"] if a not in thuoc else []
        thieu += [f"ảnh {a} đã bị thay (duyet_thay) nhưng vẫn còn ở [anh]"] if a in ten_anh else []
        thuoc.pop(a, None)
    for k, d in enumerate(thay, 1):
        if not str(d.get("ngay", "")).strip() or not str(d.get("loi_duyet", "")).strip() or not str(d.get("nguon_loi_duyet", "")).strip():
            thieu.append(f"duyet_thay #{k} thiếu ngay, loi_duyet hoặc nguon_loi_duyet")
        if not d.get("bo") or not d.get("them"):
            thieu.append(f"duyet_thay #{k} phải liệt kê cả ảnh bỏ lẫn ảnh thêm")
        for a in d.get("them") or []:
            thuoc[a] = thuoc.get(a, 0) + 1
    return thieu, thuoc


def _kiem_sha_bang(t):
    """Nếu [[duyet_them]] (`sha256`) / [[duyet_thay]] (`them_sha256`) có ghi sha PNG thì phải đủ đúng các tên của bảng và trùng sha ở [anh]."""
    anh, thieu = t.get("anh") or {}, []
    for loai, tr, kh in (("duyet_them", "anh", "sha256"), ("duyet_thay", "them", "them_sha256")):
        for k, d in enumerate(t.get(loai) or [], 1):
            sh = d.get(kh)
            if sh is None:
                continue
            if set(sh) != set(d.get(tr) or []):
                thieu.append(f"{loai} #{k}: bảng {kh} không đúng bằng danh sách ảnh {tr}")
            thieu += [f"{loai} #{k}: sha256 của {a} trong bảng khác [anh]" for a, h in sh.items() if a in anh and anh[a] != h]
    return thieu


def kiem_lan_duyet(t, ten_anh, thu_muc=None):
    """Mỗi ảnh trong [anh] thuộc ĐÚNG một lần duyệt: lần đầu (`anh_lan_dau`), một [[duyet_them]] hoặc `them` của một [[duyet_thay]]; mỗi lần có ngày + lời.
    Ảnh trong `bo` của [[duyet_thay]] (đã thay) vẫn nằm ở anh_lan_dau/duyet_them như lịch sử nhưng KHÔNG được còn ở [anh].
    Tệp không có anh_lan_dau (tệp cũ) chỉ hợp lệ khi [anh] = đúng bộ neo (duyet_neo); có [[duyet_them]]/[[duyet_thay]] thì BẮT BUỘC có anh_lan_dau.
    Nếu `thu_muc` có bản sao lưu DUYET.toml.truoc_* thì phải có [[duyet_them]] hoặc [[duyet_thay]] và anh_lan_dau khớp [anh] của bản sao lưu đầu. Trả danh sách điều thiếu."""
    thieu = _kiem_kieu(t)
    if thieu:
        return thieu
    if not (str(t.get("loi_duyet", "")).strip() or str(t.get("nguoi_duyet", "")).strip()) or not str(t.get("ngay", "")).strip():
        thieu.append("DUYET.toml thiếu nguoi_duyet/loi_duyet hoặc ngay (lần duyệt đầu)")
    them, thay = t.get("duyet_them") or [], t.get("duyet_thay") or []
    dau = t.get("anh_lan_dau")
    if dau is None and (them or thay):
        thieu.append("có [[duyet_them]]/[[duyet_thay]] nhưng thiếu anh_lan_dau (không biết ảnh nào thuộc lần duyệt đầu)")
    bo = {b["anh"]: b["sha256"] for d in thay for b in d["bo"]}
    thieu += _kiem_neo(t, t.get("anh") or {}, dau, bo)
    dau = list(ten_anh) if dau is None else list(dau)
    loi, thuoc = _dem_lan_duyet(t, dau, them, thay, bo, ten_anh)
    thieu += loi
    thieu += _kiem_sha_bang(t)
    thieu += [f"ảnh {a} khai trong lần duyệt nhưng không có ở [anh], hoặc thuộc {n} lần duyệt" for a, n in thuoc.items() if a not in ten_anh or n > 1]
    thieu += [f"ảnh {a} ở [anh] không thuộc lần duyệt nào (anh_lan_dau/duyet_them/duyet_thay)" for a in ten_anh if a not in thuoc]
    if thu_muc is not None:
        thieu += _kiem_sao_luu(t, Path(thu_muc), bool(them or thay))
    return thieu


def _kiem_sao_luu(t, thu_muc, co_them):
    """Bản sao lưu DUYET.toml.truoc_* chứng tỏ đã có lần bổ sung/thay: không được vắng [[duyet_them]]/[[duyet_thay]]; anh_lan_dau phải khớp [anh] của bản sao lưu đầu."""
    sl = sorted(thu_muc.glob("DUYET.toml.truoc_*")) if thu_muc.is_dir() else []
    if not sl:
        return []
    if not co_them:
        return ["có bản sao lưu DUYET.toml.truoc_* (đã từng bổ sung/thay) nhưng DUYET.toml không còn [[duyet_them]]/[[duyet_thay]]"]
    try:
        cu = set((tomllib.loads(sl[0].read_text(encoding="utf-8")).get("anh") or {}))
    except (tomllib.TOMLDecodeError, OSError):
        return [f"không đọc được bản sao lưu {sl[0].name}"]
    return [] if cu == set(t.get("anh_lan_dau") or []) else [f"anh_lan_dau không khớp [anh] của bản sao lưu đầu {sl[0].name}"]
