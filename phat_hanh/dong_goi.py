"""Đóng gói bản phát hành Windows (XUAT-7.2). Chỉ GOM cái đã có, thiếu thì báo thiếu (không build, không xoá, không ghi đè).
Dùng (bất kỳ thư mục nào):
  python dong_goi.py [--ra <thư mục mới>] [--ver 0.1.0] [--thu-muc-exe <thư mục exe>] [--thu-sach] [--zip] [--kem-mau] [--gd-ban-cuoi]
  python dong_goi.py --tu-kiem        # thử đường zip trên cây giả trong thư mục tạm (không đụng dự án)
Mặc định ra `phat_hanh/ra/xuong-<ver>-win64/` (phải CHƯA có; có rồi thì đặt tên khác). Chỉ ra file zip khi không còn thiếu/chờ.
Mã thoát: 0 = gói đủ; 1 = còn thiếu/chờ miền khác (thư mục ra vẫn có để xem); 2 = dùng sai."""
import argparse
import json
import sys
import time
import zipfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import goi_dau_vet  # noqa: E402
import goi_ghi_chu_exe  # noqa: E402
import goi_giay_phep  # noqa: E402
import goi_gom  # noqa: E402
import goi_thu  # noqa: E402

CHO_MIEN_CO_DINH = ["GD: lệnh `xuong xuat` + luồng người → GLB trong gói (GD-9.1/9.2): `xuong.exe xuat --dang glb gia` chưa chạy được trong thư mục sạch (cần --thu-sach và exe có lệnh `xuat`; bản release cũ thì build lại xuong-cli)"]


def chay(goc, thu_muc_bin, ra, ver, thu, kem_mau, gd_ban_cuoi, gp_can=None, gp_nguon=None):
    """Dựng thư mục gói `ra`; trả dict GOI (cũng đã ghi GOI.json + BANG_SHA256.txt vào `ra`)."""
    ra.mkdir(parents=True)
    co_bin, thieu = goi_gom.gom_bin(thu_muc_bin, ra)
    tep, t2 = goi_gom.gom_tai_nguyen(goc, ra, kem_mau)
    thieu += t2
    gp = goi_giay_phep.gom(goc, ra, gp_can, gp_nguon)
    if gp["can"] == 0:
        thieu.append("không xác định được crate bên thứ ba nào cần giấy phép (cargo tree rỗng/lỗi)")
    if gp["thieu"]:
        thieu.append(f"giấy phép bên thứ ba: thiếu {len(gp['thieu'])}/{gp['can']} crate (không có file lẫn khai báo): {', '.join(gp['thieu'][:20])}")
    exe_ct, canh_bao = goi_ghi_chu_exe.ghi_chu(goc, thu_muc_bin)
    ts = goi_thu.thu_sach(ra, goc) if thu else {"dat": False, "khong_thu": ["chưa chạy --thu-sach"]}
    # lệnh `xuat` chỉ tính là có khi CHẠY THẬT trong bước thử thư mục sạch ra mã 0 và tệp > 0 byte (không soi chuỗi trong exe)
    cho = [] if ts.get("xuat_glb", {}).get("dat") else list(CHO_MIEN_CO_DINH)
    if not gd_ban_cuoi:
        cho.append("GD: exe giao diện bản cuối (GD-8.1); thêm --gd-ban-cuoi khi miền GD xác nhận")
    goi = {"ver": ver, "ngay": time.strftime("%Y-%m-%d"), "bin": co_bin, "tai_lieu_va_mau": tep, "giay_phep": gp,
           "thieu": thieu, "cho_mien": cho, "gd_ban_cuoi": gd_ban_cuoi,
           "thu_sach": ts, "exe_chi_tiet": exe_ct, "canh_bao_exe": canh_bao, **goi_dau_vet.thong_tin(goc, thu_muc_bin)}
    (ra / "GOI.json").write_text(json.dumps(goi, ensure_ascii=False, indent=1), encoding="utf-8")
    goi["so_tep_sha"] = goi_gom.ghi_bang_sha(ra)
    return goi


def tao_zip(ra, dich):
    """Nén thư mục `ra` thành `dich` (chưa có). Trả cỡ byte."""
    if dich.exists():
        raise FileExistsError(f"{dich} đã có; không ghi đè (đặt --ver khác)")
    with zipfile.ZipFile(dich, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
        for f in sorted(p for p in ra.rglob("*") if p.is_file()):
            z.write(f, f.relative_to(ra).as_posix())
    return dich.stat().st_size


def in_ket_qua(goi, ra):
    print(f"GÓI {goi['ver']}: {len(goi['bin'])}/{len(goi_gom.BIN)} exe, {len(goi['tai_lieu_va_mau'])} tài liệu/mẫu, "
          f"giấy phép cần {goi['giay_phep']['can']} / có file {goi['giay_phep']['co_tep']} (trong đó bổ sung {goi['giay_phep']['bo_sung']}) / chỉ khai báo {goi['giay_phep']['chi_khai_bao']} / thiếu {len(goi['giay_phep']['thieu'])}, {goi['so_tep_sha']} dòng sha256 → {ra}")
    for x in goi["thieu"]:
        print("THIẾU:", x)
    for x in goi["cho_mien"]:
        print("CHỜ MIỀN:", x)
    for x in goi.get("canh_bao_exe", []):
        print("CẢNH BÁO EXE:", x)
    print(f"dấu vết máy trong exe: tổng {goi.get('tong_dau_vet')} (thư mục exe: {goi.get('thu_muc_exe')})")
    ts = goi["thu_sach"]
    print(f"thử thư mục sạch: dat={ts['dat']}; chưa thử: {ts.get('khong_thu')}")


def main(a):
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    goc0 = Path(__file__).resolve().parent.parent
    ap.add_argument("--goc", type=Path, default=goc0)
    ap.add_argument("--thu-muc-exe", "--bin", dest="bin", type=Path, help="thư mục chứa 5 exe (mặc định target/release)")
    ap.add_argument("--ra", type=Path)
    ap.add_argument("--ver", default="0.1.0")
    for c in ("thu-sach", "zip", "kem-mau", "gd-ban-cuoi", "tu-kiem"):
        ap.add_argument("--" + c, action="store_true")
    o = ap.parse_args(a)
    if o.tu_kiem:
        import goi_tu_kiem
        return goi_tu_kiem.chay()
    ra = o.ra or o.goc / "phat_hanh" / "ra" / f"xuong-{o.ver}-win64"
    if ra.exists():
        print(f"LỖI: {ra} đã có; không ghi đè/xoá, hãy đặt --ra hoặc --ver khác", file=sys.stderr)
        return 2
    goi = chay(o.goc, o.bin or o.goc / "target" / "release", ra, o.ver, o.thu_sach, o.kem_mau, o.gd_ban_cuoi)
    in_ket_qua(goi, ra)
    con = goi["thieu"] or goi["cho_mien"]
    if o.zip and not con:
        dich = o.goc / "phat_hanh" / f"xuong-{o.ver}-win64.zip"
        n = tao_zip(ra, dich)
        print(f"ZIP {dich} {n / 1e6:.1f} MB" + ("  > 60 MB: TRƯỢT" if n > 60e6 else ""))
        return 1 if n > 60e6 else 0
    if o.zip:
        print("KHÔNG ra zip: còn thiếu/chờ miền khác (xem trên)")
    return 1 if con else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
