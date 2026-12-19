"""Tự kiểm lỗ hổng cổng KIEM-3.1 + --duyet + ghi an toàn, trên BẢN SAO. Chạy (cwd = xuong/):
  python -m pytest -q -p no:cacheprovider kiem/test_duyet_loi.py
Dùng lại bmp/ban_sao/chay/doc của test_duyet_them.py."""
import re
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import chup_anh_chuan as cac  # noqa: E402
import duyet_them  # noqa: E402
import phu_san_pham  # noqa: E402
from test_duyet_them import ban_sao, bmp, chay, doc  # noqa: E402,F401


def vb(g):
    return g / cac.CHUAN / "DUYET.toml"


def sua(g, ham):
    vb(g).write_text(ham(vb(g).read_text(encoding="utf-8")), encoding="utf-8")


def chuan(g):
    return g / cac.CHUAN


def goc_moi(tmp_path, co=512):
    nhap = tmp_path / cac.NHAP
    nhap.mkdir(parents=True)
    for i, t in enumerate(cac.ten_anh_chuan()):
        (nhap / (t[:-4] + ".bmp")).write_bytes(bmp((i * 20 % 256, 255 - i * 15, i * 7 % 256), co))
    return tmp_path


def test_duyet_duong_dat_va_tu_choi(tmp_path):
    g = goc_moi(tmp_path)
    assert cac.duyet(g, "Tên", "lời nguyên văn", "chat") == 0
    t = doc(g)
    assert t["nguoi_duyet"] == "Tên" and t["loi_duyet"] == "lời nguyên văn" and len(t["anh"]) == 12 and len(t["anh_lan_dau"]) == 12
    assert len(list(chuan(g).glob("*.png"))) == 12 and not list(chuan(g).glob("*.tmp")) and not list(chuan(g).glob("*.moi"))
    assert phu_san_pham.duyet_anh_chuan(g) == []
    assert cac.duyet(g, "Tên", "lời", "chat") == 1  # đã có ảnh: không ghi đè


def test_main_duyet_khong_vang_traceback(tmp_path, monkeypatch):
    g = goc_moi(tmp_path)
    monkeypatch.chdir(g)
    assert cac.main(["--duyet", "Tên", "--loi-duyet", "lời", "--nguon-loi", "chat"]) == 0  # lỗi cũ: nguon bị gán đè -> AttributeError
    assert doc(g)["nguon_loi_duyet"] == "chat"


def test_tham_khong_lay_co_ke_tiep(tmp_path, monkeypatch):
    g = goc_moi(tmp_path)
    monkeypatch.chdir(g)
    assert cac.main(["--duyet", "--loi-duyet", "lời"]) == 1 and not chuan(g).exists()


def test_duyet_bmp_sai_co_khong_ghi_gi(tmp_path):
    g = goc_moi(tmp_path, co=256)
    assert cac.duyet(g, "Tên", "lời") == 1 and not chuan(g).exists()


def test_duyet_ky_tu_dieu_khien(tmp_path):
    g = goc_moi(tmp_path)
    assert cac.duyet(g, "Tên", "lời\x7fxấu") == 1 and not chuan(g).exists()


def test_duyet_hong_giua_chung(tmp_path, monkeypatch):
    g = goc_moi(tmp_path)
    that = duyet_them.os.replace
    def hong(a, b):
        if Path(b).name == "DUYET.toml":
            raise OSError("giả lập hỏng")
        return that(a, b)
    monkeypatch.setattr(duyet_them.os, "replace", hong)
    assert cac.duyet(g, "Tên", "lời") == 1 and not chuan(g).exists()  # thư mục mới tạo cũng được dọn


def test_xoa_bang_duyet_them_giu_anh_lan_dau(ban_sao):
    g, tu = ban_sao
    assert chay(g, tu) == 0
    sua(g, lambda s: s.split("[[duyet_them]]")[0])
    assert any("không thuộc lần duyệt nào" in x for x in phu_san_pham.duyet_anh_chuan(g))


def test_xoa_ca_hai_con_ban_sao_luu(ban_sao):
    g, tu = ban_sao
    assert chay(g, tu) == 0
    sua(g, lambda s: re.sub(r"(?m)^anh_lan_dau = .*\n", "", s.split("[[duyet_them]]")[0]))
    assert any("sao lưu" in x for x in phu_san_pham.duyet_anh_chuan(g))


def test_gioi_han_xoa_het_ca_ban_sao_luu(ban_sao):
    """Xoá [[duyet_them]], anh_lan_dau VÀ mọi DUYET.toml.truoc_* thì tệp trông như kiểu cũ 12 ảnh: nay bị NEO bộ lần đầu 9 ảnh chặn."""
    g, tu = ban_sao
    assert chay(g, tu) == 0
    sua(g, lambda s: re.sub(r"(?m)^anh_lan_dau = .*\n", "", s.split("[[duyet_them]]")[0]))
    for f in chuan(g).glob("DUYET.toml.truoc_*"):
        f.unlink()
    assert any("kiểu cũ" in x for x in phu_san_pham.duyet_anh_chuan(g))


def test_anh_cu_khai_trong_duyet_them(ban_sao):
    g, tu = ban_sao
    assert chay(g, tu) == 0
    sua(g, lambda s: s.replace('anh = ["mat_cuoi_truoc.png"', 'anh = ["gia_ben.png", "mat_cuoi_truoc.png"'))
    assert any("gia_ben.png" in x and "2 lần" in x for x in phu_san_pham.duyet_anh_chuan(g))


def test_duyet_them_khai_hai_tren_ba(ban_sao):
    g, tu = ban_sao
    assert chay(g, tu) == 0
    sua(g, lambda s: s.replace('"mat_cuoi_sau.png"]', "]").replace(', ]', "]"))
    assert any("mat_cuoi_sau.png" in x and "không thuộc lần duyệt nào" in x for x in phu_san_pham.duyet_anh_chuan(g))


def test_them_bmp_sai_co(ban_sao):
    g, tu = ban_sao
    (tu / "mat_cuoi_ben.bmp").write_bytes(bmp((9, 9, 9), 256))
    assert chay(g, tu) == 1 and len(doc(g)["anh"]) == 9 and not list(chuan(g).glob("mat_cuoi*")) and len(list(chuan(g).glob("*.truoc_*"))) == 1  # chỉ còn bản sao lưu của lần thay


def test_them_ky_tu_dieu_khien(ban_sao):
    g, tu = ban_sao
    truoc = vb(g).read_bytes()
    assert chay(g, tu, loi="xấu\x7f") == 1 and vb(g).read_bytes() == truoc and not list(chuan(g).glob("mat_cuoi*"))


def test_them_hong_giua_chung(ban_sao, monkeypatch):
    g, tu = ban_sao
    truoc = vb(g).read_bytes()
    that = duyet_them.os.replace
    def hong(a, b):
        if Path(b).name == "DUYET.toml":
            raise OSError("giả lập hỏng")
        return that(a, b)
    monkeypatch.setattr(duyet_them.os, "replace", hong)
    assert chay(g, tu) == 1
    assert vb(g).read_bytes() == truoc and not list(chuan(g).glob("mat_cuoi*")) and not list(chuan(g).glob("*.tmp"))
    assert not list(chuan(g).glob("*.moi")) and len(list(chuan(g).glob("*.truoc_*"))) == 1  # chỉ còn bản sao lưu của lần thay
