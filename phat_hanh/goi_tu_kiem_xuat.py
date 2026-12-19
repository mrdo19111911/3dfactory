"""Tự kiểm phần 'chạy thật lệnh xuat' của đường đóng gói (dùng hàm giả thay xuong.exe, không cần exe thật)."""
from pathlib import Path

import dong_goi
import goi_thu


def _gia_chay(ma, byte):
    """Hàm `_chay` giả: ghi tệp `byte` byte ở đối số cuối (nếu > 0) rồi trả mã thoát `ma`."""
    def f(lenh, env, cwd, han=30):
        if byte:
            Path(lenh[-1]).write_bytes(b"x" * byte)
        return ma, 0.01, "gia"
    return f


def chay(t, goc, bin_):
    """Trả {ten ca: đạt?}. Đặt lại hàm gốc sau khi thử."""
    ra = t / "ra_xuat"
    ra.mkdir()
    (ra / "xuong.exe").write_bytes(b"MZ")
    goc_chay, goc_ts, kq = goi_thu._chay, goi_thu.thu_sach, {}
    try:
        for ten, ma, byte, mong in (("xuat_ma0_tep_co_byte", 0, 9, True), ("xuat_exe_cu_ma2", 2, 0, False),
                                    ("xuat_ma0_tep_rong", 0, 0, False)):
            goi_thu._chay = _gia_chay(ma, byte)
            kq[ten] = goi_thu.thu_xuat(ra, {})["dat"] is mong
        for ten, dat in (("cho_mien_het_khi_xuat_dat", True), ("cho_mien_con_khi_xuat_hong", False)):
            goi_thu.thu_sach = lambda ra_, goc_, d=dat: {"dat": True, "khong_thu": [], "xuat_glb": {"dat": d}}
            g = dong_goi.chay(goc, bin_, t / f"ra_{ten}", "0.0.0", True, False, True, set(), [])
            kq[ten] = (g["cho_mien"] == []) is dat
        goi_thu.thu_sach = lambda ra_, goc_: {"dat": True, "khong_thu": [], "xuat_glb": {"dat": True}}
        kq["khong_thu_sach_thi_cho"] = len(dong_goi.chay(goc, bin_, t / "ra_k", "0.0.0", False, False, True, set(), [])["cho_mien"]) == 1
    finally:
        goi_thu._chay, goi_thu.thu_sach = goc_chay, goc_ts
    return kq
