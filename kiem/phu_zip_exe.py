"""Quét exe tìm dấu vết máy làm việc (XUAT-7.2): `Users\\`, `Users/`, `single-person-v4`, tên người dùng máy, tên máy.
Đếm cả dạng ASCII lẫn UTF-16LE, không phân biệt hoa/thường. Mục tiêu 0 ở MỌI exe; còn là lỗi (không nới).
Tên người dùng/tên máy lấy từ máy đang chạy bộ kiểm (hoặc truyền vào khi tự kiểm); chỉ đếm khi dài >= 3 ký tự."""
import getpass
import os
import re
import socket

NHAN_CO_DINH = ("Users\\", "Users/", "single-person-v4")
NHAN = NHAN_CO_DINH + ("ten_nguoi", "ten_may")


def ten_nguoi_may():
    try:
        nguoi = os.environ.get("USERNAME") or getpass.getuser()
    except Exception:
        nguoi = ""
    return nguoi, socket.gethostname()


def dem(data, ten_nguoi=None, ten_may=None):
    """Trả {nhãn: số lần} cho một exe (bytes). Nhãn `ten_nguoi`/`ten_may` KHÔNG ghi tên thật (để GOI.json không lộ tên)."""
    mac_dinh = ten_nguoi_may()
    nguoi = mac_dinh[0] if ten_nguoi is None else ten_nguoi
    may = mac_dinh[1] if ten_may is None else ten_may
    mau = dict(zip(NHAN, (*NHAN_CO_DINH, nguoi, may)))
    kq = {}
    for nhan, chuoi in mau.items():
        if len(chuoi) < 3:
            kq[nhan] = 0
            continue
        n = 0
        for ma in (chuoi.encode("utf-8"), chuoi.encode("utf-16-le")):
            n += len(re.findall(re.escape(ma), data, re.IGNORECASE))
        kq[nhan] = n
    return kq


def tong(kq):
    return sum(kq.values())
