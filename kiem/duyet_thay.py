"""THAY một ca ảnh chuẩn đã duyệt bằng ca khác (KIEM-3.1), theo lời người dùng; không sửa tay. Dùng qua chup_anh_chuan.py:
  python kiem/chup_anh_chuan.py --duyet-thay "<lời>" --nguon-loi "<nguồn>" --bo <ca cũ> --tu <thư mục chỉ có 3 BMP ca mới>
Ca cũ = tên ca (vd nguoi_nghi); ca mới suy từ tên 3 BMP <ca>_{truoc,ben,sau}.bmp và phải nằm trong danh sách 12 tên chuẩn.
Việc làm: sao lưu DUYET.toml (.truoc_<giờ>), CHUYỂN (không xoá) 3 PNG cũ sang _thay_the/<ca cũ>_<ngày>/ cùng GHI_CHU.md và DUYET.toml.cu,
ghi 3 PNG mới, ghi DUYET.toml mới (bỏ 3 tên cũ, thêm 3 tên mới, bảng [[duyet_thay]]; anh_lan_dau giữ nguyên làm lịch sử).
Hỏng giữa chừng thì hoàn nguyên: PNG cũ về chỗ cũ, DUYET.toml cũ nguyên, tệp mới của lần chạy bị dọn."""
import hashlib
import json
import os
import time
import tomllib
from pathlib import Path

import anh_png
import duyet_them
from duyet_kiem import kiem_lan_duyet

GOC = ["truoc", "ben", "sau"]


def _sha(b):
    return hashlib.sha256(b).hexdigest()


def _doc_nguon(tu, ca_moi):
    bmp = {p.name for p in Path(tu).glob("*.bmp")} if Path(tu).is_dir() else set()
    can = {f"{ca_moi}_{g}.bmp" for g in GOC}
    if bmp != can:
        return None, f"{tu} phải có ĐÚNG {sorted(can)}: thiếu {sorted(can - bmp)}, thừa {sorted(bmp - can)}"
    return [(Path(tu) / f"{ca_moi}_{g}.bmp").read_bytes() for g in GOC], None


def _ca_moi(tu):
    """Ca mới = tiền tố chung của các BMP trong `tu` (<ca>_<góc>.bmp). Trả (tên ca, lỗi)."""
    ten = sorted(p.name for p in Path(tu).glob("*.bmp")) if Path(tu).is_dir() else []
    ca = {n[:-4].rsplit("_", 1)[0] for n in ten if n[:-4].rsplit("_", 1)[-1] in GOC}
    return (ca.pop(), None) if len(ca) == 1 and len(ten) == 3 else (None, f"{tu} phải chỉ có 3 BMP <ca>_truoc/ben/sau.bmp của MỘT ca (đang {ten})")


def _van_moi(goc_text, cu, bo, them, sha_bmp, sha_png, loi, nguon, ngay, thay_the):
    """Dựng DUYET.toml mới: bỏ 3 dòng [anh] và [sha256_bmp_nguon] của ca cũ, thêm của ca mới, thêm [[duyet_thay]]. anh_lan_dau để nguyên."""
    bo_set = set(bo) | {t[:-4] + ".bmp" for t in bo}
    dong = [s for s in goc_text.splitlines() if s.split(" = ")[0].strip('"') not in bo_set]
    if "anh_lan_dau" not in cu:  # tệp kiểu cũ: lần đầu = đúng các tên có trong [anh] lúc này (kể cả 3 ảnh sắp thay: lịch sử)
        dong = duyet_them._chen_dau(dong, ["anh_lan_dau = [" + ", ".join(f'"{t}"' for t in cu["anh"]) + "]"])
    dong = duyet_them._chen_cuoi_muc(dong, "anh", [f'"{t}" = "{h}"' for t, h in zip(them, sha_png)])
    dong = duyet_them._chen_cuoi_muc(dong, "sha256_bmp_nguon", [f'"{t[:-4]}.bmp" = "{h}"' for t, h in zip(them, sha_bmp)])
    dong += ["", "[[duyet_thay]]", f'ngay = "{ngay}"', f"loi_duyet = {json.dumps(loi, ensure_ascii=False)}",
             f"nguon_loi_duyet = {json.dumps(nguon, ensure_ascii=False)}", f"chuyen_sang = {json.dumps(thay_the, ensure_ascii=False)}",
             "bo = [" + ", ".join(f'{{ anh = "{t}", sha256 = "{cu["anh"][t]}" }}' for t in bo) + "]",
             "them = [" + ", ".join(f'"{t}"' for t in them) + "]",
             "them_sha256 = { " + ", ".join(f'"{t}" = "{h}"' for t, h in zip(them, sha_png)) + " }"]
    return "\n".join(dong) + "\n"


def _ghi_chu(ca_cu, ca_moi, loi, nguon, ngay, bo, cu, them, sha_bmp, sha_png):
    d = [f"# Ca `{ca_cu}` đã được THAY bằng ca `{ca_moi}` ngày {ngay}", "",
         f"Lời duyệt (nguyên văn): {loi}", f"Nguồn lời duyệt: {nguon}", "",
         f"Vì sao: người dùng duyệt ca `{ca_moi}` để thay `{ca_cu}` trong bộ 12 ảnh chuẩn KIEM-3.1 (xem DUYET.toml, bảng [[duyet_thay]]).",
         "DUYET.toml.cu = DUYET.toml ngay trước khi thay. Ảnh cũ được CHUYỂN vào đây (không xoá).", "", "## Ảnh cũ (PNG, sha256)"]
    d += [f"- {t}: {cu['anh'][t]}" for t in bo] + ["", "## Ảnh mới (PNG sha256 / BMP nguồn sha256)"]
    d += [f"- {t}: {h} / {b}" for t, h, b in zip(them, sha_png, sha_bmp)]
    return "\n".join(d) + "\n"


def _lam(dich, f, goc_text, van, bo, them, png, ghi_chu, thay_dir):
    """Giao dịch có hoàn nguyên. Trả danh sách việc đã làm (để hoàn nguyên) qua ngoại lệ: mọi lỗi → undo rồi ném lại."""
    tao, da_chuyen, da_ghi_toml, co_cha = [], [], False, thay_dir.parent.exists()
    try:
        tao.append(duyet_them._sao_luu(f))
        thay_dir.mkdir(parents=True)
        tao.append(thay_dir)
        for ten, noi in (("DUYET.toml.cu", goc_text), ("GHI_CHU.md", ghi_chu)):
            tao.insert(0, thay_dir / ten)
            (thay_dir / ten).write_text(noi, encoding="utf-8")
        for t in bo:
            os.replace(dich / t, thay_dir / t)
            da_chuyen.append(t)
        for t, d in zip(them, png):
            tao.append(dich / (t + ".tmp"))
            tao[-1].write_bytes(d)
            tao.append(dich / t)
            os.replace(dich / (t + ".tmp"), dich / t)
        tam = dich / "DUYET.toml.moi"
        tao.append(tam)
        tam.write_text(van, encoding="utf-8")
        da_ghi_toml = True
        os.replace(tam, f)
    except BaseException:
        for t in reversed(da_chuyen):
            if (thay_dir / t).exists() and not (dich / t).exists():
                os.replace(thay_dir / t, dich / t)
        if da_ghi_toml:
            f.write_text(goc_text, encoding="utf-8")
        for p in tao:
            if p.is_dir():
                try:
                    p.rmdir()
                except OSError:
                    pass
            else:
                p.unlink(missing_ok=True)
        if not co_cha:
            try:
                thay_dir.parent.rmdir()
            except OSError:
                pass
        raise


def duyet_thay(goc, chuan, ten_chuan, loi, nguon, ca_cu, tu):
    """Thay ca `ca_cu` bằng ca trong `tu`. Trả 0 nếu xong, 1 nếu từ chối (in lý do, không ghi gì)."""
    dich = goc / chuan
    f = dich / "DUYET.toml"
    if not f.is_file() or not all((x or "").strip() for x in (loi, nguon, ca_cu, tu)):
        print('LỖI: cần DUYET.toml đã có, --duyet-thay "<lời>", --nguon-loi, --bo <ca cũ>, --tu <thư mục 3 BMP> không rỗng')
        return 1
    goc_text = f.read_text(encoding="utf-8")
    try:
        cu = tomllib.loads(goc_text)
    except tomllib.TOMLDecodeError as e:
        print("LỖI: DUYET.toml hiện có không đọc được:", e)
        return 1
    anh = dict(cu.get("anh") or {})
    if (van_de := kiem_lan_duyet(cu, set(anh), dich)):
        print("LỖI: DUYET.toml hiện có chưa nhất quán về các lần duyệt; sửa trước:", van_de)
        return 1
    bo = [f"{ca_cu}_{g}.png" for g in GOC]
    ca_moi, loi_ca = _ca_moi(tu)
    them = [f"{ca_moi}_{g}.png" for g in GOC] if ca_moi else []
    ly_do = (loi_ca or (f"ca cũ {ca_cu} không có đủ 3 ảnh trong [anh] (đã thay rồi hoặc không tồn tại)" if any(t not in anh for t in bo) else None)
             or (f"ca cũ {ca_cu} vẫn nằm trong 12 tên chuẩn; chỉ thay ca đã khỏi danh sách chuẩn" if any(t in ten_chuan for t in bo) else None)
             or (f"ca mới {ca_moi} phải là 3 tên trong danh sách chuẩn và chưa có ở [anh]" if any(t not in ten_chuan or t in anh for t in them) else None))
    thay_dir = dich / "_thay_the" / f"{ca_cu}_{time.strftime('%Y-%m-%d')}"
    ly_do = ly_do or (f"{thay_dir} đã có; không ghi đè" if thay_dir.exists() else None)
    if not ly_do:
        for t in bo + them:
            ly_do = ly_do or (f"{dich / t} đã có tệp" if (t in them and (dich / t).exists()) else None) or (
                f"ảnh cũ {t} thiếu hoặc sai sha256" if t in bo and (not (dich / t).is_file() or _sha((dich / t).read_bytes()) != anh[t]) else None)
    bmp, loi_bmp = (None, None) if ly_do else _doc_nguon(tu, ca_moi)
    png = []
    try:
        if bmp:
            [anh_png.kiem_co_512(b) for b in bmp]
            png = [anh_png.bmp_sang_png(b) for b in bmp]
            anh_png.kiem_png_cong(png)
    except ValueError as e:
        loi_bmp = f"BMP nguồn không hợp lệ: {e}"
    ly_do = ly_do or loi_bmp
    sha_png = [_sha(d) for d in png]
    if not ly_do and set(sha_png) & (set(anh.values()) | {_sha((dich / t).read_bytes()) for t in anh if (dich / t).is_file()}):
        ly_do = "ảnh mới trùng nội dung với ảnh đã có; không nhận"
    if ly_do:
        print("LỖI:", ly_do)
        return 1
    ngay = time.strftime("%Y-%m-%d")
    sha_bmp = [_sha(b) for b in bmp]
    rel = f"_thay_the/{thay_dir.name}"
    van = _van_moi(goc_text, cu, bo, them, sha_bmp, sha_png, loi, nguon, ngay, rel)
    try:
        moi = tomllib.loads(van)
    except tomllib.TOMLDecodeError as e:
        print("LỖI: lời duyệt/nguồn có ký tự không hợp lệ trong TOML, không ghi gì:", e)
        return 1
    van_de = kiem_lan_duyet(moi, set(moi.get("anh") or {}), dich)
    if van_de or any(moi["anh"].get(t) != h for t, h in anh.items() if t not in bo):
        print("LỖI: bản ghi mới không nhất quán (neo/lần duyệt), huỷ, không ghi gì:", van_de)
        return 1
    try:
        _lam(dich, f, goc_text, van, bo, them, png, _ghi_chu(ca_cu, ca_moi, loi, nguon, ngay, bo, cu, them, sha_bmp, sha_png), thay_dir)
    except OSError as e:
        print("LỖI ghi tệp (đã hoàn nguyên: PNG cũ về chỗ cũ, DUYET.toml giữ nguyên):", e)
        return 1
    print(f"đã thay ca {ca_cu} bằng {ca_moi}: 3 PNG cũ chuyển sang {dich / '_thay_the' / thay_dir.name}; {len(moi['anh'])} ảnh trong [anh]")
    return 0
