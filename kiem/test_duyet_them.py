"""Tự kiểm --duyet-them (KIEM-3.1) trên BẢN SAO (không đụng thư mục chuẩn thật). Chạy (cwd = xuong/):
  python -m pytest -q -p no:cacheprovider kiem/test_duyet_them.py
Bản sao nằm trong XUONG_TU_KIEM_DIR (mặc định thư mục tạm hệ thống), mỗi test một thư mục mới."""
import os
import shutil
import struct
import sys
import tempfile
import tomllib
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import anh_png  # noqa: E402
import chup_anh_chuan as cac  # noqa: E402
import duyet_them  # noqa: E402
import phu_san_pham  # noqa: E402

THAT = Path(__file__).resolve().parent / "anh_chuan/kiem"
MAT = [f"mat_cuoi_{g}" for g in cac.GOC_ANH]


def bmp(mau, n=512):
    """BMP 24-bit không nén n×n, tô một màu (b, g, r) khác nhau cho từng ảnh."""
    dong = (n * 3 + 3) & ~3
    d = bytes(mau) * n + b"\x00" * (dong - n * 3)
    return b"BM" + struct.pack("<IHHI", 54 + dong * n, 0, 0, 54) + struct.pack("<IiiHHIIiiII", 40, n, n, 1, 24, 0, dong * n, 0, 0, 0, 0) + d * n


DUNG_NGHI = THAT.parent.parent / "anh_moi/cho_duyet_dung_nghi_121103"  # 3 BMP ca dung_nghi (BMP đã duyệt)
MAT_THAT = THAT.parent.parent / "anh_moi/cho_duyet_mat_cuoi_dung_nghi_135122"  # 3 BMP mặt cười B đã duyệt (chỉ đọc)
LOI_THAY, NGUON_THAY = "duyệt 3 ảnh đứng nghỉ, cho đổi cả hai cách chấm", "lời người dùng 2026-12-12 (thử)"
_MAU = {}


def _goc_tam():
    goc = Path(os.environ.get("XUONG_TU_KIEM_DIR") or tempfile.gettempdir()) / "duyet_them"
    goc.mkdir(parents=True, exist_ok=True)
    return goc


def dung_truoc_thay(dich):
    """Dựng TRẠNG THÁI TRƯỚC KHI THAY (9 ảnh nguoi_nghi/gia/di_bo + DUYET.toml kiểu cũ) từ thư mục thật; nếu thật đã thay thì lấy lại từ _thay_the."""
    dich.mkdir(parents=True)
    cu = sorted((THAT / "_thay_the").glob("nguoi_nghi_*")) if (THAT / "_thay_the").is_dir() else []
    for f in THAT.glob("*.png"):
        if not f.name.startswith(("dung_nghi_", "mat_cuoi_")):
            shutil.copyfile(f, dich / f.name)
    if cu:
        for f in cu[0].glob("*.png"):
            shutil.copyfile(f, dich / f.name)
        shutil.copyfile(cu[0] / "DUYET.toml.cu", dich / "DUYET.toml")
    else:
        shutil.copyfile(THAT / "DUYET.toml", dich / "DUYET.toml")


def nhap_dung_nghi(tu):
    tu.mkdir(parents=True)
    for f in DUNG_NGHI.glob("dung_nghi_*.bmp"):
        shutil.copyfile(f, tu / f.name)
    return tu


@pytest.fixture
def ban_sao_truoc():
    """Trước khi thay: (g, tu) với g/kiem/anh_chuan/kiem = 9 ảnh có nguoi_nghi, tu = 3 BMP dung_nghi."""
    g = Path(tempfile.mkdtemp(dir=_goc_tam()))
    dung_truoc_thay(g / cac.CHUAN)
    return g, nhap_dung_nghi(g / "nhap_thay")


def _mau_sau_thay():
    """Mẫu SAU KHI THAY dựng một lần (chạy duyet_thay thật trên bản sao); _thay_the không chép sang các test khác."""
    if "d" not in _MAU:
        import duyet_thay
        g = Path(tempfile.mkdtemp(dir=_goc_tam()))
        dung_truoc_thay(g / cac.CHUAN)
        assert duyet_thay.duyet_thay(g, cac.CHUAN, cac.ten_anh_chuan(), LOI_THAY, NGUON_THAY, "nguoi_nghi", str(nhap_dung_nghi(g / "n"))) == 0
        _MAU["d"] = g / cac.CHUAN
    return _MAU["d"]


@pytest.fixture
def ban_sao():
    """Bộ 9 ảnh SAU KHI THAY (gia, dung_nghi, di_bo; có DUYET.toml.truoc_* của lần thay) + 3 BMP mat_cuoi ĐÃ DUYỆT để duyệt thêm."""
    g = Path(tempfile.mkdtemp(dir=_goc_tam()))
    dich = g / cac.CHUAN
    dich.mkdir(parents=True)
    for f in _mau_sau_thay().glob("*"):
        if f.is_file() and (f.suffix == ".png" or f.name == "DUYET.toml" or f.name.startswith("DUYET.toml.truoc_")):
            shutil.copyfile(f, dich / f.name)  # kể cả bản sao lưu của lần thay, đúng như thư mục thật
    return g, bmp_mat_that(g / "nhap")


def bmp_mat_that(tu):
    """3 BMP mat_cuoi ĐÃ DUYỆT (phương án B, chép từ thư mục chỉ đọc) — đúng ảnh mà neo NEO_MAT chấp nhận."""
    tu.mkdir(parents=True)
    for m in MAT:
        shutil.copyfile(MAT_THAT / f"{m}.bmp", tu / f"{m}.bmp")
    return tu


def bmp_mat_nhieu(tu):
    """3 BMP nhiễu (không phải ảnh đã duyệt): trên bộ neo phải bị cổng từ chối."""
    tu.mkdir(parents=True, exist_ok=True)
    for i, m in enumerate(MAT):
        (tu / f"{m}.bmp").write_bytes(bmp((10 + 40 * i, 200 - 30 * i, 50 + 20 * i)))
    return tu


def chay(g, tu, loi="Duyệt 3 ảnh mặt", nguon="chat"):
    return duyet_them.duyet_them(g, cac.CHUAN, cac.ten_anh_chuan(), loi, nguon, str(tu))


def doc(g):
    return tomllib.loads((g / cac.CHUAN / "DUYET.toml").read_text(encoding="utf-8"))


def test_duong_dat(ban_sao):
    g, tu = ban_sao
    cu = doc(g)["anh"]
    assert chay(g, tu) == 0
    t = doc(g)
    assert len(t["anh"]) == 12 and all(t["anh"][k] == v for k, v in cu.items())
    assert len(t["duyet_them"]) == 1 and t["duyet_them"][0]["loi_duyet"] == "Duyệt 3 ảnh mặt" and len(t["sha256_bmp_nguon"]) == 12
    assert list((g / cac.CHUAN).glob("DUYET.toml.truoc_*"))
    assert phu_san_pham.duyet_anh_chuan(g) == []
    assert chay(g, tu) == 1  # lần hai: không còn gì thiếu


def test_thieu_mot_anh(ban_sao):
    g, tu = ban_sao
    (tu / "mat_cuoi_sau.bmp").rename(tu / "mat_cuoi_sau.bmp.x")
    assert chay(g, tu) == 1 and len(doc(g)["anh"]) == 9


def test_ten_da_co(ban_sao):
    g, tu = ban_sao
    (tu / "gia_ben.bmp").write_bytes(bmp((1, 2, 3)))
    assert chay(g, tu) == 1 and len(doc(g)["anh"]) == 9


def test_trung_noi_dung(ban_sao):
    g, tu = ban_sao
    (tu / "mat_cuoi_ben.bmp").write_bytes((tu / "mat_cuoi_truoc.bmp").read_bytes())
    assert chay(g, tu) == 1 and len(doc(g)["anh"]) == 9


def test_trung_anh_cu(ban_sao):
    g, tu = ban_sao
    d = g / cac.CHUAN
    png = anh_png.bmp_sang_png((tu / "mat_cuoi_truoc.bmp").read_bytes())  # ảnh cũ gia_truoc nay có nội dung = mat_cuoi_truoc
    f = d / "DUYET.toml"
    cu = doc(g)["anh"]["gia_truoc.png"]
    (d / "gia_truoc.png").write_bytes(png)
    f.write_text(f.read_text(encoding="utf-8").replace(cu, __import__("hashlib").sha256(png).hexdigest()), encoding="utf-8")
    assert chay(g, tu) == 1 and len(doc(g)["anh"]) == 9


def test_sua_tay_sha_cu(ban_sao):
    g, tu = ban_sao
    assert chay(g, tu) == 0
    f = g / cac.CHUAN / "DUYET.toml"
    f.write_text(f.read_text(encoding="utf-8").replace('"gia_ben.png" = "bf33', '"gia_ben.png" = "0033', 1), encoding="utf-8")
    assert any("sha256" in x for x in phu_san_pham.duyet_anh_chuan(g))


def test_lan_duyet_thieu_loi(ban_sao):
    g, tu = ban_sao
    assert chay(g, tu) == 0
    f = g / cac.CHUAN / "DUYET.toml"
    f.write_text(f.read_text(encoding="utf-8").replace('loi_duyet = "Duyệt 3 ảnh mặt"', 'loi_duyet = ""'), encoding="utf-8")
    assert any("loi_duyet" in x for x in phu_san_pham.duyet_anh_chuan(g))
