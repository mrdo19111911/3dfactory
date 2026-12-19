"""Tự kiểm bộ kiểm zip (kiem/phu_zip.py) và giấy phép bên thứ ba: dựng zip GIẢ sạch phải ĐẠT, mỗi đường phá phải TRƯỢT."""
import hashlib
import io
import json
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "kiem"))
import phu_zip  # noqa: E402

BIN = phu_zip.BIN_BAT_BUOC


def _sha(b):
    return hashlib.sha256(b).hexdigest()


def dung_zip(dich, exe_rong=False, bang="dung", sua_goi=None, bo=(), gp_rong=False, so_thu_muc=99, them=None, exe_them=b""):
    """Ghi zip giả vào `dich`. Mặc định là zip SẠCH (đạt); các tham số bẻ từng chỗ."""
    f = {b: (b"" if exe_rong else b"MZ" + bytes(110_000)) for b in BIN}
    f[BIN[0]] += exe_them  # nội dung thêm vào exe đầu (thử bộ quét dấu vết máy trong exe)
    f["GIAY_PHEP_BEN_THU_BA.md"] = b"# giay phep"
    f.update(them or {})  # tệp văn bản thêm (thử bộ quét đường dẫn máy)
    for i in range(so_thu_muc):
        f[f"GIAY_PHEP_BEN_THU_BA/c{i}-1.0/LICENSE"] = b"" if (gp_rong and i == 0) else b"MIT"
    goi = {"bin": [{"ten": b, "co": len(f[b]), "sha256": _sha(f[b])} for b in BIN], "thieu": [], "cho_mien": [], "gd_ban_cuoi": True,
           "thu_sach": {"dat": True, "khong_thu": [], "exe": {b: {"dat": True} for b in BIN}},
           "giay_phep": {"can": 100, "co_tep": 99, "chi_khai_bao": 1, "thieu": []}}
    if sua_goi:
        sua_goi(goi)
    ten = [n for n in f if n not in bo]
    dong = {"dung": [f"{_sha(f[n])}  {n}" for n in ten], "rong": [], "mot": [f"{_sha(f[ten[0]])}  {ten[0]}"],
            "sai_sha": [f"{'0' * 64}  {n}" for n in ten]}[bang]
    f["BANG_SHA256.txt"] = ("\n".join(dong) + "\n").encode()
    f["GOI.json"] = json.dumps(goi).encode()
    with zipfile.ZipFile(dich, "w", zipfile.ZIP_DEFLATED) as z:
        for n in ten + ["BANG_SHA256.txt", "GOI.json"]:
            z.writestr(n, f[n])


def _doi(k, v):
    return lambda g: g.__setitem__(k, v)


def chay(t):
    """Trả {tên ca: đạt?}; ca 'sach' đạt khi bộ kiểm trả rỗng, các ca phá đạt khi bộ kiểm BẮT được (trả không rỗng)."""
    ca = {"sach": {}, "zip_exe_rong": {"exe_rong": True}, "bang_sha_rong": {"bang": "rong"}, "bang_sha_thieu_file": {"bang": "mot"},
          "bang_sha_sai": {"bang": "sai_sha"}, "thieu_giay_phep": {"sua_goi": lambda g: g["giay_phep"].update(thieu=["x-1.0.0"])},
          "giay_phep_file_0_byte": {"gp_rong": True}, "giay_phep_can_lech": {"sua_goi": lambda g: g["giay_phep"].update(can=101)},
          "giay_phep_thu_muc_lech": {"so_thu_muc": 98}, "giay_phep_can_99": {"sua_goi": lambda g: g["giay_phep"].update(can=99, chi_khai_bao=0)},
          "duong_tuyet_doi_bash": {"sua_goi": lambda g: g.update(nguon="/c/Users/x/xuong/a.exe")},
          "giay_phep_can_0": {"sua_goi": lambda g: g["giay_phep"].update(can=0, co_tep=0, chi_khai_bao=0)},
          "sha_goi_json_sai": {"sua_goi": lambda g: g["bin"][0].update(sha256="0" * 64)},
          "duong_tuyet_doi": {"sua_goi": lambda g: g.update(nguon="D:/single-person-v4/xuong/target/release/a.exe")},
          "khong_thu_xem": {"sua_goi": lambda g: g["thu_sach"].update(khong_thu=["xuong-xem.exe"])},
          "duong_may_toml": {"them": {"plugins/a/plugin.toml": b'cp = "${env:XUONG_SRC|C:/Users/Ryzen/src}/a.exe"'}},
          "duong_may_md_goc": {"them": {"HUONG_DAN.md": "D:\\single-person-v4\\x".encode()}},
          "duong_may_home": {"them": {"a.txt": b"cd /home/u/x"}},
          "duong_may_json_chu_thuong": {"them": {"b.json": b'{"p": "c:\\\\users\\\\x"}'}},
          "sach_url_https": {"them": {"a.md": b"xem https://x.y/z va http://a/b, https:/ loi go, ../home/ tuong doi"}},
          "bang_thua_file": {"bo": ("xuong.exe",), "bang": "dung"},
          "sach_exe_da_remap": {"exe_them": b"/xuong/crates/a.rs /cargo/registry/src/x /rustup/toolchains/s/lib.rs"},
          "exe_users_ascii": {"exe_them": b"C:\\Users\\Ten\\.cargo\\registry"},
          "exe_users_gach_xuoi": {"exe_them": b"C:/Users/Ten/.cargo"},
          "exe_users_utf16": {"exe_them": "C:\\Users\\x".encode("utf-16-le")},
          "exe_ten_nguoi": {"exe_them": b"..nguoi_thu_x.."},
          "exe_ten_may_utf16": {"exe_them": "MAY-THU-1".encode("utf-16-le")},
          "exe_single_person": {"exe_them": b"D:/single-person-v4/xuong"}}
    kq = {}
    for ten, kw in ca.items():
        z = t / f"{ten}.zip"
        dung_zip(z, **kw)
        loi = phu_zip.kiem_zip(z, ten_nguoi="nguoi_thu_x", ten_may="MAY-THU-1")
        sach = ten.startswith("sach")
        kq[f"zip_{ten}_" + ("dat" if sach else "bi_bat")] = (not loi) if sach else bool(loi)
    return kq
