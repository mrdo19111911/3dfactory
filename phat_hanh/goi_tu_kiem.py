"""Tự kiểm đường zip của dong_goi.py trên cây GIẢ trong thư mục tạm (không đụng dự án, không cần exe thật)."""
import json
import tempfile
import zipfile
from pathlib import Path

import sys

import dong_goi
import goi_gom
import goi_tu_kiem_xuat
import goi_tu_kiem_zip

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "kiem"))
import phu_zip  # noqa: E402


def chay():
    with tempfile.TemporaryDirectory(prefix="goi_tu_kiem_") as t:
        t = Path(t)
        goc, bin_, ra = t / "xuong", t / "bin", t / "ra"
        for d in ("luong", "plugins/p", "vang/xuat", "phat_hanh"):
            (goc / d).mkdir(parents=True)
        for ten in goi_gom.TAI_LIEU:
            (goc / ten).write_text("x", encoding="utf-8")
        (goc / "luong/a.toml").write_text("x", encoding="utf-8")
        (goc / "phat_hanh/HUONG_DAN_GOI.md").write_text("x", encoding="utf-8")
        (goc / "HUONG_DAN.md").write_text("vi du vang\\xuat\\nguoi_k8.glb va D:\\single-person-v4\\x", encoding="utf-8")
        (goc / "plugins/README.md").write_text('chuong_trinh = "${env:XUONG_SRC|C:/Users/Ten/src}/s.exe"', encoding="utf-8")
        nguon_toml = 'cp = "${env:SP4_GOC|D:/single-person-v4}/p.exe"\nk = "${env:XUONG_SRC|C:\\Users\\Ten\\src}/q"'
        (goc / "plugins/p/plugin.toml").write_text(nguon_toml, encoding="utf-8")
        (goc / "vang/xuat/gia.glb").write_bytes(b"glb")
        (goc / "Cargo.lock").write_text("version = 4\n", encoding="utf-8")
        bin_.mkdir()
        for ten in goi_gom.BIN[:3]:
            (bin_ / ten).write_bytes(b"MZ" + ten.encode())
        reg = t / "registry" / "idx"
        for ten, tep in (("co_tep-1.0.0", {"LICENSE": "MIT", "Cargo.toml": '[package]\nlicense = "MIT"'}),
                         ("chi_khai_bao-1.0.0", {"Cargo.toml": '[package]\nlicense = "Apache-2.0"'}), ("khong_gi-1.0.0", {"Cargo.toml": "[package]\n"}),
                         ("bo_sung-1.0.0", {"Cargo.toml": "[package]\n"})):
            (reg / ten).mkdir(parents=True)
            for n, v in tep.items():
                (reg / ten / n).write_text(v, encoding="utf-8")
        (goc / "ngoai/giay_phep_bo_sung/bo_sung-1.0.0").mkdir(parents=True)
        (goc / "ngoai/giay_phep_bo_sung/bo_sung-1.0.0/LICENSE").write_text("MIT", encoding="utf-8")
        can = {("co_tep", "1.0.0"), ("chi_khai_bao", "1.0.0"), ("khong_gi", "1.0.0"), ("vang_mat", "1.0.0"), ("bo_sung", "1.0.0")}
        goi = dong_goi.chay(goc, bin_, ra, "0.0.0", False, False, False, can, [reg])
        n = dong_goi.tao_zip(ra, t / "thu.zip")
        sau = (ra / "plugins/p/plugin.toml").read_text(encoding="utf-8")
        huong = (ra / "HUONG_DAN_NGUON.md").read_text(encoding="utf-8")
        with zipfile.ZipFile(t / "thu.zip") as z:
            ten = set(z.namelist())
            g = json.loads(z.read("GOI.json"))
        ok = {"zip_co_GOI_va_bang_sha": {"GOI.json", "BANG_SHA256.txt"} <= ten, "so_exe_chep_3": len(goi["bin"]) == 3,
              "thieu_2_exe": sum("thiếu" in x and x.endswith("script không tự build)") for x in g["thieu"]) == 2,
              "cho_mien_ghi_ro": len(g["cho_mien"]) == 2, "khong_ghi_de": _loi_ghi_de(ra, t),
              "gp_dem_dung": (g["giay_phep"]["can"], g["giay_phep"]["co_tep"], g["giay_phep"]["chi_khai_bao"], g["giay_phep"]["bo_sung"]) == (5, 2, 1, 1),
              "gp_thieu_bi_bat": g["giay_phep"]["thieu"] == ["khong_gi-1.0.0", "vang_mat-1.0.0"] and any("giấy phép" in x for x in g["thieu"]),
              "duong_may_bi_thay_trong_ban_sao": not phu_zip.DUONG_MAY.search(sau) and "<thư mục mã nguồn plugin>" in sau and "<thư mục gốc dự án>" in sau,
              "nguon_plugin_giu_nguyen": (goc / "plugins/p/plugin.toml").read_text(encoding="utf-8") == nguon_toml,
              "huong_dan_nguon_doi_ten_va_sach": huong.startswith("> Tài liệu này dành cho người CÓ MÃ NGUỒN") and "nguoi_k8" not in huong
              and not phu_zip.DUONG_MAY.search(huong) and (ra / "HUONG_DAN_GOI.md").is_file() and not (ra / "HUONG_DAN.md").exists(),
              "goi_ghi_dau_vet_may_trong_exe": g.get("tong_dau_vet") == 0 and len(g.get("dau_vet_trong_exe", {})) == 3 and "thu_muc_exe" in g,
              "zip_giả_sạch_đường_dẫn_máy": not [x for x in phu_zip.kiem_zip(t / "thu.zip") if "đường dẫn máy" in x],
              **goi_tu_kiem_zip.chay(t), **goi_tu_kiem_xuat.chay(t, goc, bin_)}
        for k, v in ok.items():
            print(("ĐẠT  " if v else "TRƯỢT"), k)
        print(f"DO goi_tu_kiem_loi={sum(not v for v in ok.values())}  (zip giả {n} byte)")
        return 0 if all(ok.values()) else 1


def _loi_ghi_de(ra, t):
    try:
        dong_goi.tao_zip(ra, t / "thu.zip")
    except FileExistsError:
        return True
    return False
