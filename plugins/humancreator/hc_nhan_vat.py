"""Nạp nhân vật của newcharmorph và liệt kê thanh trượt. Không Blender, không numba (dùng máy numpy thuần).

    nap(du_lieu)              -> (NhanVat, mô tả nguồn)     du_lieu: None/"-" = bộ mặc định; "gia" = nhân vật giả
    ds_thanh(nv, loc)         -> [{"ten", "nho_nhat", "lon_nhat", "mac_dinh", "nhom", "nguon"}…]
    sinh(nv, gia_tri)         -> (đỉnh float32 (N,3) mét, Z lên, mặt −Y; {tên: giá trị đã kẹp vào khoảng})

Bộ mặc định: `newcharmorph/du_lieu/antonia_e.npz` — Antonia cấu hình E (bản mới nhất: D + thanh "nét mặt").
"gia" là nhân vật giả 12 đỉnh của `newcharmorph.gia` (dùng cho test, không cần file dữ liệu).
"""
from __future__ import annotations

import os
import sys

KHONG = "-"
GIA = "gia"
TEN_TEP_MAC_DINH = "antonia_e.npz"


def _goi():
    """Import newcharmorph; nếu PYTHONPATH chưa có gốc dự án thì thêm SP4_GOC hoặc thư mục cách file này 3 cấp."""
    try:
        import newcharmorph
    except ImportError:
        goc = os.environ.get("SP4_GOC") or os.path.dirname(os.path.dirname(os.path.dirname(
            os.path.dirname(os.path.abspath(__file__)))))
        sys.path.insert(0, goc)
        import newcharmorph
    return newcharmorph


def tep_mac_dinh() -> str:
    """Đường dẫn bộ dữ liệu mặc định, nằm trong gói newcharmorph."""
    return os.path.join(os.path.dirname(os.path.abspath(_goi().__file__)), "du_lieu", TEN_TEP_MAC_DINH)


def nap(du_lieu: str | None = None):
    """Trả (NhanVat, mô tả nguồn). File không có -> FileNotFoundError; sai định dạng -> ValueError."""
    _goi()
    if du_lieu == GIA:
        from newcharmorph.gia import nhan_vat_gia
        return nhan_vat_gia(co_xuong=False), "gia (nhân vật giả của newcharmorph.gia)"
    tep = tep_mac_dinh() if du_lieu in (None, "", KHONG) else du_lieu
    if not os.path.isfile(tep):
        raise FileNotFoundError(f"không thấy file dữ liệu nhân vật: {tep}")
    from newcharmorph.kho_tep import nap_nhan_vat_npz
    return nap_nhan_vat_npz(tep), os.path.abspath(tep).replace("\\", "/")


def ds_thanh(nv, loc: str | None = None) -> list[dict]:
    """Danh sách thanh theo thứ tự của nhân vật. loc: chỉ giữ thanh có tên chứa chuỗi này (không phân biệt
    hoa thường); None, "" và "-" = lấy hết. Nhóm lấy theo cách chia của bảng điều khiển newcharmorph."""
    from newcharmorph.blender.nhom import ten_nhom
    b = nv.thanh
    can = "" if loc in (None, "", KHONG) else loc.lower()
    ra = []
    for k, ten in enumerate(b.ten):
        if can and can not in ten.lower():
            continue
        ra.append({"ten": ten, "nho_nhat": float(b.nho_nhat[k]), "lon_nhat": float(b.lon_nhat[k]),
                   "mac_dinh": float(b.mac_dinh[k]), "nhom": ten_nhom(ten, b.nguon[k]), "nguon": b.nguon[k]})
    return ra


def sinh(nv, gia_tri: dict[str, float]):
    """Lưới của nhân vật với các thanh đã cho (thanh khác = mặc định; không tư thế, tỉ lệ 1). Giá trị ngoài
    khoảng bị kẹp như trong gói. Tên thanh phải có sẵn (gọi hc_tham_so.kiem_ten trước)."""
    from newcharmorph.kieu import ThamSo
    from newcharmorph.may_numpy import MayNumpy
    b = nv.thanh
    vi_tri = {t: k for k, t in enumerate(b.ten)}
    da_ap = {t: float(min(max(x, b.nho_nhat[vi_tri[t]]), b.lon_nhat[vi_tri[t]])) for t, x in gia_tri.items()}
    may = MayNumpy(nv)
    if gia_tri:
        may.dat_tham_so(ThamSo(gia_tri=dict(gia_tri)))
    return may.luoi(), da_ap
