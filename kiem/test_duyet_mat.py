"""Tự kiểm NEO_MAT (vòng 5): 3 ảnh mat_cuoi phải đúng ảnh đã duyệt; bảng sha256 trong [[duyet_them]]/[[duyet_thay]]. Trên BẢN SAO. Chạy (cwd = xuong/):
  python -m pytest -q -p no:cacheprovider kiem/test_duyet_mat.py"""
import re
import shutil
import sys
import tempfile
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import anh_png  # noqa: E402
import chup_anh_chuan as cac  # noqa: E402
import duyet_neo  # noqa: E402
import duyet_them  # noqa: E402
import phu_san_pham  # noqa: E402
from test_duyet_them import MAT, THAT, ban_sao, ban_sao_truoc, bmp, bmp_mat_nhieu, chay, doc, _goc_tam  # noqa: E402,F401
from test_duyet_loi import chuan, goc_moi, sua  # noqa: E402
from test_duyet_thay import thay  # noqa: E402,F401


@pytest.fixture
def that12():
    """Bản sao trạng thái THẬT 12 ảnh (PNG + DUYET.toml + bản sao lưu; không chép _thay_the)."""
    g = Path(tempfile.mkdtemp(dir=_goc_tam()))
    chuan(g).mkdir(parents=True)
    for f in THAT.glob("*"):
        if f.is_file() and (f.suffix == ".png" or f.name.startswith("DUYET.toml")):
            shutil.copyfile(f, chuan(g) / f.name)
    return g


def doi_mat(g, ten, seed):
    png = anh_png.bmp_sang_png(bmp((seed, 99 - seed % 90, 5 * seed % 250)))
    (chuan(g) / ten).write_bytes(png)
    sua(g, lambda s: re.sub(rf'("{ten}" = ")[0-9a-f]+', lambda m: m.group(1) + duyet_them._sha(png), s, count=1))


def test_neo_mat_khop_png_that():
    for m in MAT:
        assert duyet_them._sha((THAT / f"{m}.png").read_bytes()) == duyet_neo.NEO_MAT[f"{m}.png"]


def test_trang_thai_that_12_anh_dat(that12):
    assert len(doc(that12)["anh"]) == 12 and phu_san_pham.duyet_anh_chuan(that12) == []


def test_doi_1_mat_cuoi_bi_bat(that12):
    doi_mat(that12, "mat_cuoi_ben.png", 11)
    assert any("NEO_MAT" in x for x in phu_san_pham.duyet_anh_chuan(that12))


def test_doi_ca_3_mat_cuoi_bi_bat(that12):
    for i, m in enumerate(MAT):
        doi_mat(that12, m + ".png", 20 + i)
    assert any("NEO_MAT" in x for x in phu_san_pham.duyet_anh_chuan(that12))


def test_9_anh_sau_thay_chi_thieu_3(ban_sao):
    g, _ = ban_sao
    kq = phu_san_pham.duyet_anh_chuan(g)
    assert kq and all("mat_cuoi" in x for x in kq) and not any("NEO_MAT" in x or "neo" in x for x in kq), kq


def test_duyet_them_3_bmp_nhieu_tren_bo_neo_bi_tu_choi(ban_sao):
    g, _ = ban_sao
    truoc = (chuan(g) / "DUYET.toml").read_bytes()
    assert chay(g, bmp_mat_nhieu(g / "nhieu")) == 1
    assert (chuan(g) / "DUYET.toml").read_bytes() == truoc and not list(chuan(g).glob("mat_cuoi*")) and len(list(chuan(g).glob("*.tmp"))) == 0


def test_duyet_them_that_ghi_bang_sha(ban_sao):
    g, tu = ban_sao
    assert chay(g, tu) == 0
    t = doc(g)
    assert t["duyet_them"][0]["sha256"] == duyet_neo.NEO_MAT == {k: t["anh"][k] for k in duyet_neo.NEO_MAT}
    assert phu_san_pham.duyet_anh_chuan(g) == []


def test_bang_sha_sai_bi_bat(ban_sao):
    g, tu = ban_sao
    assert chay(g, tu) == 0
    sua(g, lambda s: s.replace('sha256 = { "mat_cuoi_truoc.png" = "9b7b', 'sha256 = { "mat_cuoi_truoc.png" = "0000', 1))
    assert any("bảng" in x or "sha256 của" in x for x in phu_san_pham.duyet_anh_chuan(g))
    sua(g, lambda s: re.sub(r"(?m)^sha256 = \{ .*$", 'sha256 = 5', s, count=1))
    assert any("phải là" in x for x in phu_san_pham.duyet_anh_chuan(g))


def test_duyet_thay_ghi_bang_sha_va_bi_bat_khi_sai(ban_sao_truoc):
    g, tu = ban_sao_truoc
    assert thay(g, tu) == 0
    t = doc(g)
    assert t["duyet_thay"][0]["them_sha256"] == duyet_neo.NEO_THAY
    sua(g, lambda s: s.replace('them_sha256 = { "dung_nghi_truoc.png" = "2fac', 'them_sha256 = { "dung_nghi_truoc.png" = "0fac', 1))
    assert any("duyet_thay #1" in x for x in phu_san_pham.duyet_anh_chuan(g))


def test_bo_duyet_moi_12_bmp_nhieu_van_dat(tmp_path):
    g = goc_moi(tmp_path)
    assert cac.duyet(g, "Tên", "lời", "chat") == 0 and phu_san_pham.duyet_anh_chuan(g) == []
