"""Bổ sung ảnh chuẩn đã được duyệt SAU (KIEM-3.1): thêm các tên còn thiếu vào DUYET.toml mà KHÔNG đổi gì ở lần duyệt đầu.
Dùng qua chup_anh_chuan.py --duyet-them; phần kiểm `kiem_lan_duyet` được cổng (phu_san_pham.duyet_anh_chuan) gọi."""
import hashlib
import json
import os
import re
import shutil
import time
import tomllib
from pathlib import Path

import anh_png
from duyet_kiem import _kiem_sao_luu, kiem_lan_duyet  # noqa: F401  (giữ tên cũ cho nơi đã import)

DAU_MUC = re.compile(r"^\[.*\]\s*$")


def _sha(b):
    return hashlib.sha256(b).hexdigest()


def _chen_dau(dong, moi):
    """Chèn các dòng khoá cấp trên cùng `moi` trước tiêu đề mục đầu tiên (và trước các dòng trống kề nó)."""
    i = next((k for k, s in enumerate(dong) if DAU_MUC.match(s)), len(dong))
    while i > 0 and not dong[i - 1].strip():
        i -= 1
    return dong[:i] + moi + dong[i:]


def _chen_cuoi_muc(dong, ten_muc, moi):
    """Chèn các dòng `moi` vào cuối mục `[ten_muc]` (trước dòng tiêu đề kế tiếp, sau dòng có nội dung cuối); chưa có mục thì thêm ở cuối tệp."""
    i = next((k for k, s in enumerate(dong) if s.strip() == f"[{ten_muc}]"), None)
    if i is None:
        return dong + ["", f"[{ten_muc}]"] + moi
    j = next((k for k in range(i + 1, len(dong)) if DAU_MUC.match(dong[k])), len(dong))
    while j > i + 1 and not dong[j - 1].strip():
        j -= 1
    return dong[:j] + moi + dong[j:]


def ghi_bo(dich, png, van, sao_luu=False):
    """Ghi an toàn: PNG vào tên tạm rồi đổi tên, DUYET.toml.moi rồi thay DUYET.toml. `png` = [(tên, bytes)].
    Lỗi giữa chừng thì dọn đúng các tệp do CHÍNH lần chạy này tạo (tệp tạm, PNG mới, bản sao lưu, thư mục đích nếu mới tạo), rồi ném lại lỗi."""
    f = dich / "DUYET.toml"
    tao, co_san = [], dich.exists()
    try:
        dich.mkdir(parents=True, exist_ok=True)
        tam = dich / "DUYET.toml.moi"
        tao.append(tam)
        tam.write_text(van, encoding="utf-8")
        for t, d in png:
            tao.append(dich / (t + ".tmp"))
            tao[-1].write_bytes(d)
        if sao_luu:
            tao.append(_sao_luu(f))
        for t, _ in png:
            tao.append(dich / t)
            os.replace(dich / (t + ".tmp"), dich / t)
        os.replace(tam, f)
    except BaseException:
        for p in tao:
            p.unlink(missing_ok=True)
        if not co_san:
            try:
                dich.rmdir()
            except OSError:
                pass
        raise


def _sao_luu(f):
    """Sao DUYET.toml sang DUYET.toml.truoc_<giờ>; tên đã có thì thêm hậu tố _2, _3… (mở 'xb' nên không bao giờ ghi đè). Trả đường dẫn bản sao."""
    goc = f.with_name(f.name + ".truoc_" + time.strftime("%Y%m%d_%H%M%S"))
    for k in range(1, 10000):
        p = goc if k == 1 else goc.with_name(f"{goc.name}_{k}")
        try:
            dich = open(p, "xb")
        except FileExistsError:
            continue
        with dich, open(f, "rb") as nguon:
            shutil.copyfileobj(nguon, dich)
        return p
    raise OSError("không tìm được tên sao lưu trống")


def _doc_nguon(tu, thieu):
    """Thư mục nháp phải có ĐÚNG các BMP của tên còn thiếu (không thừa, không thiếu). Trả (danh sách BMP bytes, lỗi)."""
    bmp = {p.name for p in Path(tu).glob("*.bmp")} if Path(tu).is_dir() else set()
    can = {t[:-4] + ".bmp" for t in thieu}
    if bmp != can:
        return None, f"{tu} phải có ĐÚNG {sorted(can)}: thiếu {sorted(can - bmp)}, thừa {sorted(bmp - can)}"
    return [(Path(tu) / (t[:-4] + ".bmp")).read_bytes() for t in thieu], None


def _lap_van(goc_text, cu, thieu, sha_moi, bmp, loi, nguon, anh_cu):
    """Dựng văn bản DUYET.toml mới: thêm anh_lan_dau (nếu chưa có), dòng [anh], [sha256_bmp_nguon], bảng [[duyet_them]]."""
    dong = goc_text.splitlines()
    if "anh_lan_dau" not in cu:  # tệp cũ chưa khai: lần đầu = đúng các tên có trong [anh] lúc này
        dong = _chen_dau(dong, ["anh_lan_dau = [" + ", ".join(f'"{t}"' for t in anh_cu) + "]"])
    dong = _chen_cuoi_muc(dong, "anh", [f'"{t}" = "{h}"' for t, h in zip(thieu, sha_moi)])
    dong = _chen_cuoi_muc(dong, "sha256_bmp_nguon", [f'"{t[:-4]}.bmp" = "{_sha(b)}"' for t, b in zip(thieu, bmp)])
    dong += ["", "[[duyet_them]]", f'ngay = "{time.strftime("%Y-%m-%d")}"', f"loi_duyet = {json.dumps(loi, ensure_ascii=False)}",
             f"nguon_loi_duyet = {json.dumps(nguon, ensure_ascii=False)}", "anh = [" + ", ".join(f'"{t}"' for t in thieu) + "]",
             "sha256 = { " + ", ".join(f'"{t}" = "{h}"' for t, h in zip(thieu, sha_moi)) + " }"]
    return "\n".join(dong) + "\n"


def _doc_bmp(tu, thieu):
    """Đọc BMP nguồn, kiểm đủ/đúng tên và đúng 512×512 TRƯỚC khi ghi gì. Trả (bmp, png, lỗi)."""
    bmp, loi = _doc_nguon(tu, thieu)
    if loi:
        return None, None, loi
    try:
        for b in bmp:
            anh_png.kiem_co_512(b)
        png = [anh_png.bmp_sang_png(b) for b in bmp]
        anh_png.kiem_png_cong(png)
        return bmp, png, None
    except ValueError as e:
        return None, None, f"BMP nguồn không hợp lệ: {e}"


def duyet_them(goc, chuan, ten_chuan, loi, nguon, tu):
    """Thêm ảnh còn thiếu so với `ten_chuan` vào DUYET.toml. Trả 0 nếu xong, 1 nếu từ chối (in lý do). Không ghi đè ảnh/sha cũ."""
    dich = goc / chuan
    f = dich / "DUYET.toml"
    if not f.is_file() or not (loi or "").strip() or not (nguon or "").strip():
        print("LỖI: cần DUYET.toml đã có, --duyet-them \"<lời>\" và --nguon-loi \"<nguồn>\" không rỗng")
        return 1
    goc_text = f.read_text(encoding="utf-8")
    try:
        cu = tomllib.loads(goc_text)
    except tomllib.TOMLDecodeError as e:
        print("LỖI: DUYET.toml hiện có không đọc được:", e)
        return 1
    anh_cu = dict(cu.get("anh") or {})
    van_de = kiem_lan_duyet(cu, set(anh_cu), dich)
    if van_de:
        print("LỖI: DUYET.toml hiện có chưa nhất quán về các lần duyệt; sửa trước:", van_de)
        return 1
    thieu = [t for t in ten_chuan if t not in anh_cu]
    if not thieu:
        print(f"LỖI: {chuan} đã đủ {len(ten_chuan)} ảnh; không còn gì để bổ sung")
        return 1
    da_co = [t for t in thieu if (dich / t).exists()]
    if da_co:
        print(f"LỖI: {chuan} đã có tệp {da_co}; không ghi đè")
        return 1
    bmp, png, loi_nguon = _doc_bmp(tu, thieu)
    if loi_nguon:
        print("LỖI:", loi_nguon)
        return 1
    sha_moi = [_sha(d) for d in png]
    sha_co = {_sha((dich / t).read_bytes()) for t in anh_cu if (dich / t).is_file()} | set(anh_cu.values())
    if len(set(sha_moi)) != len(sha_moi) or set(sha_moi) & sha_co:
        print("LỖI: ảnh mới trùng nội dung với ảnh đã có hoặc trùng nhau; không nhận")
        return 1
    van = _lap_van(goc_text, cu, thieu, sha_moi, bmp, loi, nguon, anh_cu)
    try:
        moi = tomllib.loads(van)  # văn bản mới phải đọc được (lời có ký tự điều khiển sẽ bị chặn ở đây)
    except tomllib.TOMLDecodeError as e:
        print("LỖI: lời duyệt/nguồn có ký tự không hợp lệ trong TOML, không ghi gì:", e)
        return 1
    if any((moi.get("anh") or {}).get(t) != h for t, h in anh_cu.items()) or kiem_lan_duyet(moi, set(moi.get("anh") or {}), dich):
        print("LỖI: sha cũ bị đổi hoặc các lần duyệt không nhất quán trong bản ghi mới; huỷ, không ghi gì")
        return 1
    try:
        ghi_bo(dich, list(zip(thieu, png)), van, sao_luu=True)
    except OSError as e:
        print("LỖI ghi tệp (đã dọn tệp mới của lần chạy này, DUYET.toml giữ nguyên):", e)
        return 1
    sau = tomllib.loads(f.read_text(encoding="utf-8"))
    ok = all(sau["anh"][t] == h for t, h in anh_cu.items()) and len(sau["anh"]) == len(anh_cu) + len(thieu)
    print(f"đã thêm {thieu} vào {chuan} (sha cũ {'giữ nguyên' if ok else 'BỊ ĐỔI'})")
    return 0 if ok else 1
