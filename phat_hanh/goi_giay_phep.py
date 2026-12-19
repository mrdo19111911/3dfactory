"""Gom giấy phép bên thứ ba (XUAT-7.2): tập crate cần = crate thật sự biên dịch vào exe Windows (goi_can.py, cargo tree),
tìm nguồn trong ~/.cargo/registry/src (không cần mạng), chép LICENSE*/COPYING*/NOTICE*, dựng GIAY_PHEP_BEN_THU_BA.md.
Crate không có file trong registry thì lấy từ `ngoai/giay_phep_bo_sung/<tên>-<bản>/` (tải từ kho chính thức, xem NGUON.md).
Thiếu cả file lẫn khai báo = THIẾU (vào GOI.json, không ra zip)."""
import re
import shutil
import sys
import tomllib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import goi_can  # noqa: E402

TEN_GP = re.compile(r"^(LICENSE|LICENCE|COPYING|NOTICE|UNLICENSE)", re.I)


def thu_muc_registry():
    return sorted((Path.home() / ".cargo" / "registry" / "src").glob("*/"))


def _tim(nguon, ten, ban):
    for r in nguon:
        d = r / f"{ten}-{ban}"
        if d.is_dir():
            return d
    return None


def _gp(d):
    """(khai báo `license` hoặc `license-file`, tên license-file hoặc None); không đọc được thì (None, None)."""
    try:
        c = tomllib.loads((d / "Cargo.toml").read_text(encoding="utf-8")).get("package", {})
    except (OSError, tomllib.TOMLDecodeError):
        return None, None
    lf = c.get("license-file")
    return c.get("license") or (f"file: {lf}" if lf else None), (lf if isinstance(lf, str) else None)


def _tep_gp(d, lf):
    """File giấy phép trong thư mục nguồn crate: tên chuẩn (LICENSE*, COPYING*...) + license-file khai báo nếu có."""
    tep = [f for f in sorted(d.iterdir()) if f.is_file() and TEN_GP.match(f.name)]
    if lf and (d / lf).is_file() and (d / lf) not in tep:
        tep.append(d / lf)
    return tep


def _tep_bo_sung(bo_sung, ten, ban):
    """File giấy phép bổ sung của crate trong thư mục `bo_sung` (None = không dùng)."""
    d = bo_sung / f"{ten}-{ban}" if bo_sung else None
    return [f for f in sorted(d.iterdir()) if f.is_file() and TEN_GP.match(f.name)] if d and d.is_dir() else []


def gom(goc, ra, can=None, nguon=None, bo_sung=None):
    """Chép giấy phép của crate CẦN (thật sự biên dịch vào exe Windows, xem goi_can) vào `ra/GIAY_PHEP_BEN_THU_BA/`
    + viết `ra/GIAY_PHEP_BEN_THU_BA.md`. Crate không có file giấy phép thì lấy khai báo `license` ở Cargo.toml (liệt kê riêng);
    không có cả hai (hoặc không thấy mã nguồn) = THIẾU. `can`/`nguon`/`bo_sung` chỉ để tự kiểm
    (`bo_sung` mặc định `goc/ngoai/giay_phep_bo_sung`)."""
    bo_sung = goc / "ngoai" / "giay_phep_bo_sung" if bo_sung is None else bo_sung
    loi_can = []
    if can is None:
        can, loi_can = goi_can.crate_can(goc)
    nguon = thu_muc_registry() if nguon is None else nguon
    dong, thieu, khai_bao, tu_bo_sung = [], list(loi_can), [], []
    dich = ra / "GIAY_PHEP_BEN_THU_BA"
    for ten, ban in sorted(can):
        d = _tim(nguon, ten, ban)
        kieu, lf = _gp(d) if d else (None, None)
        tep = _tep_gp(d, lf) if d else []
        if not tep and (tep := _tep_bo_sung(bo_sung, ten, ban)):
            tu_bo_sung.append(f"{ten}-{ban}")
        if not tep and not kieu:
            thieu.append(f"{ten}-{ban}")
            continue
        for f in tep:
            (dich / f"{ten}-{ban}").mkdir(parents=True, exist_ok=True)
            shutil.copyfile(f, dich / f"{ten}-{ban}" / f.name)
        if not tep:
            khai_bao.append(f"{ten}-{ban}")
        dong.append(f"| {ten} | {ban} | {kieu or 'KHONG_GHI'} | {len(tep)} |")
    md = ["# Giấy phép của phần mềm bên thứ ba", "",
          "Gói này dùng các thư viện Rust mã nguồn mở dưới đây (đúng tập được biên dịch vào các exe trên Windows). "
          "Văn bản giấy phép nằm trong `GIAY_PHEP_BEN_THU_BA/<tên>-<bản>/`.", "",
          "| thư viện | bản | giấy phép (theo Cargo.toml) | số file giấy phép |", "|---|---|---|---|", *dong, ""]
    if tu_bo_sung:
        md += [f"Văn bản giấy phép lấy từ kho chính thức của crate (không có trong mã nguồn đã tải, {len(tu_bo_sung)}): "
               f"{', '.join(tu_bo_sung)}", ""]
    if khai_bao:
        md += [f"Chỉ có khai báo giấy phép ở Cargo.toml, không có file ({len(khai_bao)}): {', '.join(khai_bao)}", ""]
    if thieu:
        md += [f"THIẾU (không có file lẫn khai báo, {len(thieu)}): {', '.join(thieu)}", ""]
    ra.mkdir(parents=True, exist_ok=True)
    (ra / "GIAY_PHEP_BEN_THU_BA.md").write_text("\n".join(md), encoding="utf-8")
    return {"can": len(can), "co_tep": len(dong) - len(khai_bao), "chi_khai_bao": len(khai_bao), "chi_khai_bao_ds": khai_bao, "bo_sung": len(tu_bo_sung), "bo_sung_ds": tu_bo_sung,
            "thieu": thieu, "so_crate": len(dong)}
