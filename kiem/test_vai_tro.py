"""Tự kiểm cổng XUAT-7.1 (phu_san_pham.vai_tro) trên BẢN SAO: đường đạt thật + ca phá (rỗng, cắt cụt, chỉ chú thích, ngày tương lai...).
Chạy (cwd = xuong/):  python -m pytest -q -p no:cacheprovider kiem/test_vai_tro.py"""
import datetime
import shutil
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import phu_san_pham  # noqa: E402

GOC = Path(__file__).resolve().parent.parent
FILES = ["crates/xuong-cli/src/khung_rs.rs", "crates/xuong-cli/src/ung_dung.rs", "luong/nguoi_khung.toml", "VAI_TRO_CLI_CU.md"]


@pytest.fixture
def g(tmp_path):
    for f in FILES:
        (tmp_path / f).parent.mkdir(parents=True, exist_ok=True)
        shutil.copy(GOC / f, tmp_path / f)
    return tmp_path


def sua(g, f, ham):
    p = g / f
    p.write_text(ham(p.read_text(encoding="utf-8")), encoding="utf-8")


def test_duong_dat_that(g):
    assert phu_san_pham.vai_tro(g) == []


def test_khung_rs_rong(g):
    (g / FILES[0]).write_bytes(b"")
    assert any("dòng mã thật" in s for s in phu_san_pham.vai_tro(g))


def test_khung_rs_chi_chu_thich(g):
    (g / FILES[0]).write_text("// impl Plugin for KhungRs\n" * 80 + "// khung_rs.nguoi\n", encoding="utf-8")
    t = phu_san_pham.vai_tro(g)
    assert any("dòng mã thật" in s for s in t) and any("impl Plugin" in s for s in t)


def test_khung_rs_cat_cut(g):
    sua(g, FILES[0], lambda s: s[:600])
    assert phu_san_pham.vai_tro(g)


def test_khung_rs_thieu_impl(g):
    sua(g, FILES[0], lambda s: s.replace("impl Plugin for KhungRs", "impl Xxx for KhungRs"))
    assert any("impl Plugin" in s for s in phu_san_pham.vai_tro(g))


def test_khong_dang_ky(g):
    sua(g, FILES[1], lambda s: s.replace("khung_rs::KhungRs", "khac::Khac"))
    assert any("không đăng ký" in s for s in phu_san_pham.vai_tro(g))


def test_ung_dung_rong(g):
    (g / FILES[1]).write_bytes(b"")
    assert any("không đăng ký" in s for s in phu_san_pham.vai_tro(g))


def test_luong_chi_chu_thich(g):
    (g / FILES[2]).write_text('# dung = "khung_rs.nguoi"\nten = "x"\n', encoding="utf-8")
    assert any("[[buoc]]" in s for s in phu_san_pham.vai_tro(g))


def test_luong_rong_va_hong(g):
    (g / FILES[2]).write_bytes(b"")
    assert any("[[buoc]]" in s for s in phu_san_pham.vai_tro(g))
    (g / FILES[2]).write_text("[[buoc\n", encoding="utf-8")
    assert any("không đọc được" in s for s in phu_san_pham.vai_tro(g))


def test_luong_dung_khung_cu(g):
    sua(g, FILES[2], lambda s: s.replace('dung = "khung_rs.nguoi"', 'dung = "khung.nguoi"'))
    assert any("[[buoc]]" in s for s in phu_san_pham.vai_tro(g))


@pytest.mark.parametrize("dong", [
    "XAC_NHAN_GD: 2099-01-01 miền GD",
    "XAC_NHAN_GD: 2026-13-45 miền GD",
    "XAC_NHAN_GD: 2026-12-12",
    "XAC_NHAN_GD: 2026-12-12 ab",
    "XAC_NHAN_GD: chưa",
])
def test_xac_nhan_gia(g, dong):
    sua(g, FILES[3], lambda s: "\n".join(dong if x.startswith("XAC_NHAN_GD") else x for x in s.splitlines()))
    assert any("xác nhận bảng vai trò" in s for s in phu_san_pham.vai_tro(g))


def test_xac_nhan_ngay_tuong_lai_theo_hom_nay(g):
    assert phu_san_pham.vai_tro(g, datetime.date(2026, 12, 11)) != []
    assert phu_san_pham.vai_tro(g, datetime.date(2026, 12, 12)) == []


def test_vai_tro_rong_hoac_thieu_bang(g):
    (g / FILES[3]).write_text("XAC_NHAN_GD: 2026-12-12 miền GD\n", encoding="utf-8")
    assert any("dòng vai trò" in s for s in phu_san_pham.vai_tro(g))
    (g / FILES[3]).write_bytes(b"")
    assert phu_san_pham.vai_tro(g)


JUNK = "".join(f"    let bien_rac_{i} = {i} + 1000000;\n" for i in range(40))


def viet(g, i, t):
    (g / FILES[i]).write_text(t, encoding="utf-8")


def test_impl_trong_chu_thich_khoi(g):
    viet(g, 0, "fn rac() {\n" + JUNK + "}\n/*\nimpl Plugin for KhungRs { fn a() {} }\n*/\n")
    assert any("impl Plugin" in s for s in phu_san_pham.vai_tro(g))


def test_impl_trong_chuoi_thuong_va_raw(g):
    viet(g, 0, 'fn rac() {\n' + JUNK + '}\nconst S: &str = "impl Plugin for KhungRs { fn a() {} }";\n')
    assert any("impl Plugin" in s for s in phu_san_pham.vai_tro(g))
    viet(g, 0, 'const S: &str = r#"\nimpl Plugin for KhungRs { fn a() {} }\n"#;\nfn rac() {\n' + JUNK + "}\n")
    assert any("impl Plugin" in s for s in phu_san_pham.vai_tro(g))


def test_chu_thich_long_nhau(g):
    viet(g, 0, "fn rac() {\n" + JUNK + "}\n/* a /* b */ impl Plugin for KhungRs { fn a() {} } */\n")
    assert any("impl Plugin" in s for s in phu_san_pham.vai_tro(g))


def test_impl_rong_mot_dong(g):
    viet(g, 0, "fn rac() {\n" + JUNK + "}\nimpl Plugin for KhungRs {}\n")
    assert any("có thân" in s for s in phu_san_pham.vai_tro(g))


@pytest.mark.parametrize("cu", ["impl super::Plugin for KhungRs", "impl crate::plugin::Plugin for KhungRs", "impl<'a> Plugin for KhungRs"])
def test_impl_duong_dan_dai_dat(g, cu):
    sua(g, FILES[0], lambda s: s.replace("impl Plugin for KhungRs", cu))
    assert phu_san_pham.vai_tro(g) == []


@pytest.mark.parametrize("dong", [
    "/* kho.dang_ky(Box::new(khung_rs::KhungRs))?; */",
    'let _s = "khung_rs::KhungRs";',
    "mod khung_rs; // khung_rs::KhungRs",
])
def test_dang_ky_gia(g, dong):
    viet(g, 1, dong + "\n")
    assert any("không đăng ký" in s for s in phu_san_pham.vai_tro(g))


@pytest.mark.parametrize("dong", [
    "XAC_NHAN_GD: 2026-12-12 x  ",
    "XAC_NHAN_GD: 2026-12-12 ...",
    "XAC_NHAN_GD: 1999-01-01 miền GD",
    "XAC_NHAN_GD: 0001-01-01 miền GD",
    "XAC_NHAN_GD: 2026-11-30 miền GD",
])
def test_xac_nhan_ten_hoac_ngay_vo_ly(g, dong):
    sua(g, FILES[3], lambda s: "\n".join(dong if x.startswith("XAC_NHAN_GD") else x for x in s.splitlines()))
    assert any("xác nhận bảng vai trò" in s for s in phu_san_pham.vai_tro(g))


def test_xac_nhan_trong_khoi_rao(g):
    def f(s):
        d = [x for x in s.splitlines() if not x.startswith("XAC_NHAN_GD")]
        return "\n".join(d) + "\n```\nXAC_NHAN_GD: 2026-12-12 miền GD\n```\n"
    sua(g, FILES[3], f)
    assert any("xác nhận bảng vai trò" in s for s in phu_san_pham.vai_tro(g))


def test_bang_gia_4_dong(g):
    viet(g, 3, "XAC_NHAN_GD: 2026-12-12 miền GD\n" + "| a | b |\n" * 4)
    assert any("dòng vai trò" in s for s in phu_san_pham.vai_tro(g))


@pytest.mark.parametrize("i", [0, 1, 2, 3])
def test_file_khong_phai_utf8(g, i):
    (g / FILES[i]).write_bytes(b"\xff\xfe\xfa" + (g / FILES[i]).read_bytes())
    kq = phu_san_pham.vai_tro(g)
    assert any("utf-8" in s for s in kq)


def test_thieu_file(g):
    (g / FILES[3]).unlink()
    assert any("thiếu VAI_TRO" in s for s in phu_san_pham.vai_tro(g))
