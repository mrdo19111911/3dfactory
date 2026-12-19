"""Làm cứng KIEM-3.1 (vòng 7): N3b/N3c (9 ảnh giả + 3 mat thật), N4/N4b (thay cả 12 ảnh, giữ bảng duyệt) phải BỊ BẮT; đường đạt vẫn đạt.
Trên BẢN SAO. Chạy (cwd = xuong/): python -m pytest -q -p no:cacheprovider kiem/test_duyet_cung.py"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import chup_anh_chuan as cac  # noqa: E402
import duyet_moi  # noqa: E402
import phu_san_pham  # noqa: E402
from test_duyet_loi import chuan, goc_moi, sua  # noqa: E402
from test_duyet_mat import doi_mat, that12  # noqa: E402,F401
from test_duyet_them import MAT, ban_sao, doc  # noqa: E402,F401

KHAC = [f"{c}_{g}.png" for c in ("gia", "dung_nghi", "di_bo_0_5s") for g in ("truoc", "ben", "sau")]


def bo_sao_luu(g):
    for f in chuan(g).glob("DUYET.toml.truoc_*"):
        f.rename(f.with_name("an_" + f.name))  # không xoá, đổi tên sang tiền tố để glob DUYET.toml.truoc_* không còn khớp


def doi(g, ten, seed0):
    for i, t in enumerate(ten):
        doi_mat(g, t, seed0 + i)


def test_that_12_anh_dat(that12):
    assert phu_san_pham.duyet_anh_chuan(that12) == []


def test_n3b_9_anh_gia_3_mat_that_bi_bat(that12):
    doi(that12, KHAC, 30)
    assert any("đủ cả" in x for x in phu_san_pham.duyet_anh_chuan(that12))


def test_n3c_nhu_n3b_bo_sao_luu_bi_bat(that12):
    doi(that12, KHAC, 30)
    bo_sao_luu(that12)
    assert any("đủ cả" in x for x in phu_san_pham.duyet_anh_chuan(that12))


def test_n4_thay_ca_12_giu_bang_bi_bat(that12):
    doi(that12, KHAC + [m + ".png" for m in MAT], 40)
    assert any("dấu vết" in x for x in phu_san_pham.duyet_anh_chuan(that12))


def test_n4b_nhu_n4_bo_sao_luu_bi_bat(that12):
    doi(that12, KHAC + [m + ".png" for m in MAT], 40)
    bo_sao_luu(that12)
    assert any("dấu vết" in x for x in phu_san_pham.duyet_anh_chuan(that12))


def test_n4c_bo_bang_giu_loi_dau_bi_bat(that12):
    """Thay 12 ảnh, cắt hết [[duyet_*]], đặt anh_lan_dau = 12 tên: lời duyệt đầu "Duyệt cả 13" vẫn là dấu vết."""
    doi(that12, KHAC + [m + ".png" for m in MAT], 40)
    bo_sao_luu(that12)
    ten = ", ".join(f'"{t}"' for t in cac.ten_anh_chuan())
    sua(that12, lambda s: s[:s.index("[[duyet_thay]]")].replace("anh_lan_dau = [", f"anh_lan_dau = [{ten}] #", 1))
    assert any("dấu vết" in x for x in phu_san_pham.duyet_anh_chuan(that12))


def test_dau_vet_bo_sach_la_rong():
    assert duyet_moi.dau_vet_du_an({"nguoi_duyet": "Tên", "loi_duyet": "lời mới", "anh_lan_dau": ["gia_truoc.png"]}) == []


def test_duyet_moi_12_bmp_nhieu_dat(tmp_path):
    g = goc_moi(tmp_path)
    assert cac.duyet(g, "Tên", "lời mới", "chat") == 0 and phu_san_pham.duyet_anh_chuan(g) == []


def test_9_anh_sau_thay_chi_thieu_3(ban_sao):
    kq = phu_san_pham.duyet_anh_chuan(ban_sao[0])
    assert kq and all("mat_cuoi" in x for x in kq) and not any("dấu vết" in x or "đủ cả" in x for x in kq), kq
