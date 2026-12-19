"""Tự kiểm --duyet-thay (KIEM-3.1) trên BẢN SAO: đường đạt, từ chối, hoàn nguyên, chặn chèn lại ca đã thay, duyệt thêm sau thay. Chạy (cwd = xuong/):
  python -m pytest -q -p no:cacheprovider kiem/test_duyet_thay.py
Dùng ban_sao_truoc (9 ảnh nguoi_nghi/gia/di_bo, DUYET.toml kiểu cũ) và ban_sao (sau thay) của test_duyet_them.py."""
import re
import shutil
import struct
import sys
import time
import tomllib
import zlib
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import anh_png  # noqa: E402
import chup_anh_chuan as cac  # noqa: E402
import duyet_neo  # noqa: E402
import duyet_thay  # noqa: E402
import phu_san_pham  # noqa: E402
from test_duyet_them import LOI_THAY, MAT, NGUON_THAY, ban_sao, ban_sao_truoc, bmp, bmp_mat_that, chay, doc, nhap_dung_nghi  # noqa: E402,F401
from test_duyet_loi import chuan, sua, vb  # noqa: E402


def thay(g, tu, ca="nguoi_nghi", loi=LOI_THAY, nguon=NGUON_THAY):
    return duyet_thay.duyet_thay(g, cac.CHUAN, cac.ten_anh_chuan(), loi, nguon, ca, str(tu))


def png_sang_bmp(png):
    """Đảo anh_png.bmp_sang_png (PNG RGB lọc 0 → BMP 24-bit), để dựng BMP có PNG TRÙNG một ảnh có sẵn."""
    w, h = struct.unpack(">II", png[16:24])
    ras = zlib.decompress(png[png.index(b"IDAT") + 4:-16])
    dong = (w * 3 + 3) & ~3
    out = bytearray()
    for y in range(h - 1, -1, -1):
        r = ras[y * (w * 3 + 1) + 1:(y + 1) * (w * 3 + 1)]
        p = bytearray(r)
        p[0::3], p[2::3] = r[2::3], r[0::3]
        out += p + b"\x00" * (dong - w * 3)
    return b"BM" + struct.pack("<IHHI", 54 + len(out), 0, 0, 54) + struct.pack("<IiiHHIIiiII", 40, w, h, 1, 24, 0, len(out), 0, 0, 0, 0) + bytes(out)


def sha_dir(d):
    return {p.name: p.read_bytes() for p in d.glob("*") if p.is_file()}


def test_duong_dat(ban_sao_truoc):
    g, tu = ban_sao_truoc
    cu = doc(g)
    anh_cu = chuan(g) / "nguoi_nghi_ben.png"
    byte_cu = anh_cu.read_bytes()
    assert thay(g, tu) == 0
    t = doc(g)
    assert len(t["anh"]) == 9 and not any(k.startswith("nguoi_nghi") for k in t["anh"])
    assert {k: v for k, v in t["anh"].items() if k.startswith("dung_nghi")} == duyet_neo.NEO_THAY
    assert t["anh_lan_dau"] == list(cu["anh"]) and t["nguoi_duyet"] == cu["nguoi_duyet"] and t["ngay"] == cu["ngay"]  # lần đầu giữ nguyên
    d = t["duyet_thay"][0]
    assert d["loi_duyet"] == LOI_THAY and d["nguon_loi_duyet"] == NGUON_THAY and d["ngay"] == time.strftime("%Y-%m-%d")
    assert {b["anh"]: b["sha256"] for b in d["bo"]} == duyet_neo.DA_THAY and d["them"] == list(duyet_neo.NEO_THAY)
    tt = chuan(g) / "_thay_the" / f"nguoi_nghi_{d['ngay']}"
    assert (tt / "nguoi_nghi_ben.png").read_bytes() == byte_cu and not anh_cu.exists()  # CHUYỂN, không xoá
    assert (tt / "GHI_CHU.md").read_text(encoding="utf-8").count(LOI_THAY) == 1 and "DUYET.toml.cu" in str(sorted(p.name for p in tt.glob("*")))
    assert tomllib.loads((tt / "DUYET.toml.cu").read_text(encoding="utf-8")) == cu
    assert len(list(chuan(g).glob("DUYET.toml.truoc_*"))) == 1
    assert sorted(p.name for p in chuan(g).glob("*.png")) == sorted(t["anh"])
    kq = phu_san_pham.duyet_anh_chuan(g)  # chỉ còn thiếu 3 mat_cuoi
    assert len(kq) == 1 and all(m in kq[0] for m in MAT) or all("mat_cuoi" in x for x in kq), kq
    assert not any("neo" in x or "thay" in x for x in kq)


def test_chay_lan_hai_bi_tu_choi(ban_sao_truoc):
    g, tu = ban_sao_truoc
    assert thay(g, tu) == 0
    truoc, ds = vb(g).read_bytes(), sorted(p.name for p in chuan(g).rglob("*"))
    assert thay(g, tu) == 1 and vb(g).read_bytes() == truoc and sorted(p.name for p in chuan(g).rglob("*")) == ds


def test_tu_choi_ca_cu_khong_ton_tai_hoac_con_chuan(ban_sao_truoc):
    g, tu = ban_sao_truoc
    truoc = vb(g).read_bytes()
    assert thay(g, tu, "khong_co_ca_nay") == 1 and thay(g, tu, "gia") == 1  # gia vẫn là ca chuẩn
    assert vb(g).read_bytes() == truoc and not (chuan(g) / "_thay_the").exists()


def test_tu_choi_thieu_anh_thua_anh_ca_la(ban_sao_truoc):
    g, tu = ban_sao_truoc
    truoc = vb(g).read_bytes()
    (tu / "dung_nghi_sau.bmp").rename(tu / "dung_nghi_sau.bmp.x")
    assert thay(g, tu) == 1
    (tu / "dung_nghi_sau.bmp.x").rename(tu / "dung_nghi_sau.bmp")
    shutil.copyfile(tu / "dung_nghi_sau.bmp", tu / "mat_cuoi_sau.bmp")
    assert thay(g, tu) == 1  # thừa ảnh ca khác
    (tu / "mat_cuoi_sau.bmp").unlink()
    (tu / "gia_sau.bmp").write_bytes(bmp((1, 2, 3)))
    assert thay(g, tu) == 1  # ca mới đã có ở [anh] / lẫn ca
    assert vb(g).read_bytes() == truoc and len(doc(g)["anh"]) == 9
    assert thay(g, tu / "khong_co_thu_muc") == 1 and thay(g, tu, loi="") == 1 and thay(g, tu, nguon=" ") == 1


def test_tu_choi_anh_trung(ban_sao_truoc):
    g, tu = ban_sao_truoc
    truoc = vb(g).read_bytes()
    shutil.copyfile(tu / "dung_nghi_truoc.bmp", tu / "dung_nghi_ben.bmp")  # trùng nhau
    assert thay(g, tu) == 1
    nhap_dung_nghi(g / "n2")
    (g / "n2" / "dung_nghi_sau.bmp").write_bytes(png_sang_bmp((chuan(g) / "gia_ben.png").read_bytes()))  # trùng ảnh có sẵn
    assert anh_png.bmp_sang_png((g / "n2" / "dung_nghi_sau.bmp").read_bytes()) == (chuan(g) / "gia_ben.png").read_bytes()
    assert thay(g, g / "n2") == 1 and vb(g).read_bytes() == truoc and not (chuan(g) / "_thay_the").exists()


def test_bmp_sai_co_bi_tu_choi(ban_sao_truoc):
    g, tu = ban_sao_truoc
    (tu / "dung_nghi_ben.bmp").write_bytes(bmp((9, 9, 9), 256))
    assert thay(g, tu) == 1 and len(doc(g)["anh"]) == 9


@pytest.mark.parametrize("k", [1, 2, 3, 4, 5, 6, 7])
def test_hong_giua_chung_hoan_nguyen(ban_sao_truoc, monkeypatch, k):
    g, tu = ban_sao_truoc
    truoc = sha_dir(chuan(g))
    that, dem = duyet_thay.os.replace, [0]

    def hong(a, b):
        dem[0] += 1
        if dem[0] == k:
            raise OSError("lỗi giả lần %d" % k)
        return that(a, b)
    monkeypatch.setattr(duyet_thay.os, "replace", hong)
    assert thay(g, tu) == 1 and dem[0] >= k  # hoàn nguyên cũng gọi os.replace
    assert sha_dir(chuan(g)) == truoc  # PNG cũ về chỗ cũ, DUYET.toml cũ nguyên, không tệp thừa (tmp/moi/truoc_)
    assert not (chuan(g) / "_thay_the").exists()
    monkeypatch.undo()
    assert thay(g, tu) == 0  # sau hoàn nguyên làm lại được


def test_chen_lai_ca_da_thay_bi_chan(ban_sao_truoc):
    g, tu = ban_sao_truoc
    assert thay(g, tu) == 0
    tt = next((chuan(g) / "_thay_the").glob("nguoi_nghi_*"))
    dong = []
    for p in sorted(tt.glob("*.png")):
        shutil.copyfile(p, chuan(g) / p.name)
        dong.append(f'"{p.name}" = "{duyet_neo.DA_THAY[p.name]}"')
    sua(g, lambda s: s.replace('"di_bo_0_5s_sau.png" = ', "\n".join(dong) + '\n"di_bo_0_5s_sau.png" = ', 1))
    kq = phu_san_pham.duyet_anh_chuan(g)
    assert any("đã bị thay" in x for x in kq)


def test_xoa_bang_duyet_thay_bi_chan(ban_sao_truoc):
    g, tu = ban_sao_truoc
    assert thay(g, tu) == 0
    sua(g, lambda s: s[:s.index("[[duyet_thay]]")])
    kq = phu_san_pham.duyet_anh_chuan(g)
    assert any("không thuộc lần duyệt nào" in x for x in kq) and any("bản sao lưu" in x for x in kq)


def test_xoa_bang_va_sao_luu_van_bi_chan(ban_sao_truoc):
    """Xoá cả [[duyet_thay]] lẫn bản sao lưu: tệp còn 9 ảnh [anh] nhưng khai dung_nghi thì neo/lần duyệt vẫn chặn (dung_nghi không thuộc lần duyệt nào)."""
    g, tu = ban_sao_truoc
    assert thay(g, tu) == 0
    sua(g, lambda s: s[:s.index("[[duyet_thay]]")])
    for f in chuan(g).glob("DUYET.toml.truoc_*"):
        f.rename(f.with_name("luu_" + f.name))
    assert any("không thuộc lần duyệt nào" in x for x in phu_san_pham.duyet_anh_chuan(g))


def test_sua_sha_bo_hoac_bo_ca_la_bi_chan(ban_sao_truoc):
    g, tu = ban_sao_truoc
    assert thay(g, tu) == 0
    sua(g, lambda s: re.sub(r'(nguoi_nghi_ben.png", sha256 = ")[0-9a-f]{4}', r"\g<1>0000", s, count=1))
    assert any("không khớp bộ đã neo" in x for x in phu_san_pham.duyet_anh_chuan(g))


def test_thieu_loi_hoac_nguon_trong_bang(ban_sao_truoc):
    g, tu = ban_sao_truoc
    assert thay(g, tu) == 0
    sua(g, lambda s: s.replace(f'loi_duyet = "{LOI_THAY}"', 'loi_duyet = ""'))
    assert any("duyet_thay #1 thiếu" in x for x in phu_san_pham.duyet_anh_chuan(g))


def test_duyet_them_sau_thay_ra_12_anh(ban_sao_truoc):
    g, tu = ban_sao_truoc
    assert thay(g, tu) == 0
    assert chay(g, bmp_mat_that(g / "nhap_mat")) == 0
    t = doc(g)
    assert len(t["anh"]) == 12 and len(t["duyet_them"]) == 1 and len(t["duyet_thay"]) == 1
    assert phu_san_pham.duyet_anh_chuan(g) == []
    assert len(list(chuan(g).glob("DUYET.toml.truoc_*"))) == 2


def test_dong_lenh_chinh(ban_sao_truoc, monkeypatch):
    g, tu = ban_sao_truoc
    monkeypatch.chdir(g)
    assert cac.main(["--duyet-thay", LOI_THAY, "--nguon-loi", NGUON_THAY, "--bo", "nguoi_nghi", "--tu", str(tu)]) == 0
    assert doc(g)["duyet_thay"][0]["nguon_loi_duyet"] == NGUON_THAY
    assert cac.main(["--duyet-thay", "--nguon-loi", NGUON_THAY, "--bo", "nguoi_nghi", "--tu", str(tu)]) == 1  # thiếu lời
