"""Phân tích chuỗi thanh trượt của dòng lệnh và kiểm tên thanh. Chỉ thư viện chuẩn (test không cần dữ liệu).

    phan_tich("Ten A=0.5; Ten B=-1")  -> {"Ten A": 0.5, "Ten B": -1.0}     ("" hoặc "-" -> {})
    goi_y("ten sai", ds_ten, n=5)      -> tối đa n tên gần giống nhất
    kiem_ten(gia_tri, ds_ten)          -> ném LoiTenThanh nếu có tên không tồn tại
"""
from __future__ import annotations

import difflib
import math

KHONG = "-"          # giá trị "không truyền gì" (xưởng coi tham số rỗng là bắt buộc nên dùng dấu gạch)


class LoiThamSo(ValueError):
    """Chuỗi tham số viết sai cú pháp hoặc giá trị không phải số hữu hạn."""


class LoiTenThanh(ValueError):
    """Tên thanh không có trong nhân vật. `ten`: tên sai; `goi_y`: các tên gần giống nhất."""

    def __init__(self, ten: str, goi_y: list[str]):
        super().__init__(f"không có thanh {ten!r}")
        self.ten = ten
        self.goi_y = goi_y


def phan_tich(chuoi: str | None) -> dict[str, float]:
    """Chuỗi "ten=gia_tri;ten2=gia_tri2" -> dict. Tách tên/giá trị ở dấu `=` CUỐI của từng mục (tên được
    phép chứa dấu cách). None, "" và "-" nghĩa là không chỉnh gì. Sai cú pháp, trùng tên, NaN/inf -> LoiThamSo."""
    if chuoi is None or chuoi.strip() in ("", KHONG):
        return {}
    ra: dict[str, float] = {}
    for muc in chuoi.split(";"):
        if not muc.strip():
            continue
        ten, dau, so = muc.rpartition("=")
        ten = ten.strip()
        if not dau or not ten:
            raise LoiThamSo(f"mục {muc.strip()!r} phải có dạng ten=gia_tri")
        try:
            x = float(so.strip().replace(",", "."))
        except ValueError:
            raise LoiThamSo(f"giá trị của {ten!r} không phải số: {so.strip()!r}") from None
        if not math.isfinite(x):
            raise LoiThamSo(f"giá trị của {ten!r} phải hữu hạn, nhận {so.strip()!r}")
        if ten in ra:
            raise LoiThamSo(f"thanh {ten!r} xuất hiện hai lần")
        ra[ten] = x
    return ra


def goi_y(ten: str, ds_ten: list[str], n: int = 5) -> list[str]:
    """Tối đa n tên trong ds_ten giống `ten` nhất (không phân biệt hoa thường): tên chứa chuỗi đã gõ đứng
    trước, rồi tới điểm giống của difflib."""
    thap = ten.lower().strip()
    chua = [t for t in ds_ten if thap and thap in t.lower()]
    chua.sort(key=len)
    bang = {}
    for t in ds_ten:
        bang.setdefault(t.lower(), t)
    gan = [bang[k] for k in difflib.get_close_matches(thap, list(bang), n=n, cutoff=0.0)]
    ra: list[str] = []
    for t in chua + gan:
        if t not in ra:
            ra.append(t)
    return ra[:n]


def kiem_ten(gia_tri: dict[str, float], ds_ten: list[str]) -> None:
    """Tên đầu tiên trong gia_tri không thuộc ds_ten -> LoiTenThanh kèm 5 gợi ý."""
    co = set(ds_ten)
    for ten in gia_tri:
        if ten not in co:
            raise LoiTenThanh(ten, goi_y(ten, ds_ten))
