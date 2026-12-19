"""Tự kiểm vòng 2: neo bộ lần đầu (ca f, f2), sai kiểu, PNG nhỏ, offset BMP, sao lưu trùng giây. Trên BẢN SAO. Chạy (cwd = xuong/):
  python -m pytest -q -p no:cacheprovider kiem/test_duyet_neo.py"""
import re
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import anh_png  # noqa: E402
import chup_anh_chuan as cac  # noqa: E402
import duyet_neo  # noqa: E402
import duyet_them  # noqa: E402
import phu_san_pham  # noqa: E402
import pytest  # noqa: E402
from test_duyet_them import ban_sao, ban_sao_truoc, bmp, chay, doc, MAT  # noqa: E402,F401
from test_duyet_loi import chuan, sua, vb  # noqa: E402


def dat_dau(g, ten):
    """Đặt anh_lan_dau = danh sách `ten` (thay dòng có sẵn, hoặc thêm ở đầu nếu tệp kiểu cũ chưa có)."""
    dong = "anh_lan_dau = [" + ", ".join(f'"{t}"' for t in ten) + "]"
    sua(g, lambda s: re.sub(r"(?m)^anh_lan_dau = .*$", lambda _: dong, s, count=1) if "anh_lan_dau" in s else dong + "\n" + s)


def chen_tay(g, kem_dau=False):
    """Giả kẻ sửa tay: chép 3 PNG mat_cuoi hợp lệ vào thư mục, chèn 3 dòng sha vào [anh] (và, nếu kem_dau, khai cả 12 tên chuẩn ở anh_lan_dau)."""
    dong = []
    for i, m in enumerate(MAT):
        png = anh_png.bmp_sang_png(bmp((10 + 40 * i, 200 - 30 * i, 50 + 20 * i)))
        (chuan(g) / f"{m}.png").write_bytes(png)
        dong.append(f'"{m}.png" = "{duyet_them._sha(png)}"')
    sua(g, lambda s: s.replace('"di_bo_0_5s_sau.png" = ', "\n".join(dong) + '\n"di_bo_0_5s_sau.png" = ', 1))  # chèn vào ĐÚNG bảng [anh]
    if kem_dau:
        dat_dau(g, cac.ten_anh_chuan())


def test_that_dung_bo_neo_van_hop_le(ban_sao):
    g, _ = ban_sao
    assert not any("neo" in x or "kiểu cũ" in x for x in phu_san_pham.duyet_anh_chuan(g))


def test_ca_f_chen_tay_tep_cu(ban_sao_truoc):
    """Trước khi thay (tệp kiểu cũ)."""
    g, _ = ban_sao_truoc
    chen_tay(g)
    assert any("kiểu cũ" in x for x in phu_san_pham.duyet_anh_chuan(g))


def test_ca_f2_chen_tay_kem_anh_lan_dau(ban_sao_truoc):
    g, _ = ban_sao_truoc
    chen_tay(g, kem_dau=True)
    assert any("ngoài bộ 9 ảnh" in x for x in phu_san_pham.duyet_anh_chuan(g))


def test_ca_f2_sau_thay(ban_sao):
    """Sau khi thay: chèn tay 3 mat_cuoi + khai cả 12 tên ở anh_lan_dau vẫn bị chặn (bộ neo mới đủ 9/9 + ảnh ngoài)."""
    g, _ = ban_sao
    chen_tay(g, kem_dau=True)
    assert any("ngoài bộ 9 ảnh" in x for x in phu_san_pham.duyet_anh_chuan(g))


def test_ca_f_sau_thay_chen_tay_khong_khai(ban_sao):
    g, _ = ban_sao
    chen_tay(g)
    assert any("không thuộc lần duyệt nào" in x for x in phu_san_pham.duyet_anh_chuan(g))


def test_anh_lan_dau_9_ten_nhung_sai_sha(ban_sao_truoc):
    g, _ = ban_sao_truoc
    ten = ", ".join(f'"{t}"' for t in list(doc(g)["anh"]))
    sua(g, lambda s: f"anh_lan_dau = [{ten}]\n" + s.replace('"gia_ben.png" = "bf33', '"gia_ben.png" = "0033', 1))
    assert any("sha256 không khớp bộ đã neo" in x for x in phu_san_pham.duyet_anh_chuan(g))


def test_duyet_them_hop_le_van_qua_va_bo_khac_van_qua(ban_sao, tmp_path):
    g, tu = ban_sao
    assert chay(g, tu) == 0 and phu_san_pham.duyet_anh_chuan(g) == []
    from test_duyet_loi import goc_moi
    g2 = goc_moi(tmp_path)  # bộ ảnh khác hẳn (12 BMP) qua --duyet: không bị neo chặn
    assert cac.duyet(g2, "Tên", "lời", "chat") == 0 and phu_san_pham.duyet_anh_chuan(g2) == []


@pytest.mark.parametrize("gt", ["anh_lan_dau = 5", 'anh_lan_dau = [1, 2]', 'anh_lan_dau = "x"', "duyet_them = 7", "duyet_them = [1]"])
def test_sai_kieu_khong_van_traceback(ban_sao, gt):
    g, _ = ban_sao
    sua(g, lambda s: re.sub(r"(?m)^anh_lan_dau = .*$", "", s, count=1) if gt.startswith("anh_lan_dau") else s)
    sua(g, lambda s: gt + "\n" + s)
    kq = phu_san_pham.duyet_anh_chuan(g)
    assert kq and any("phải là" in x for x in kq)


def test_sai_kieu_bang_anh(ban_sao):
    g, _ = ban_sao
    sua(g, lambda s: re.sub(r"(?s)\[anh\].*?\n\n", "anh = 3\n\n", s, count=1))
    assert phu_san_pham.duyet_anh_chuan(g)


def test_them_png_nho_bi_tu_choi(ban_sao):
    g, tu = ban_sao
    truoc = vb(g).read_bytes()
    (tu / "mat_cuoi_truoc.bmp").write_bytes(bmp((0, 0, 0)))  # đen đặc: PNG < 1 KB
    assert len(anh_png.bmp_sang_png((tu / "mat_cuoi_truoc.bmp").read_bytes())) <= 1024
    assert chay(g, tu) == 1 and vb(g).read_bytes() == truoc and not list(chuan(g).glob("mat_cuoi*"))


def test_duyet_png_nho_bi_tu_choi(tmp_path):
    from test_duyet_loi import goc_moi
    g = goc_moi(tmp_path)
    (g / cac.NHAP / "gia_ben.bmp").write_bytes(bmp((0, 0, 0)))
    assert cac.duyet(g, "Tên", "lời") == 1 and not chuan(g).exists()


def test_bmp_offset_gia(ban_sao):
    g, tu = ban_sao
    b = bytearray(bmp((9, 9, 9)))
    b[10:14] = struct.pack("<I", 10)
    for ham in (anh_png.kiem_co_512, anh_png.bmp_sang_png):
        with pytest.raises(ValueError, match="offset"):
            ham(bytes(b))
    (tu / "mat_cuoi_ben.bmp").write_bytes(bytes(b))
    assert chay(g, tu) == 1 and len(doc(g)["anh"]) == 9


def test_sao_luu_trung_giay_khong_ghi_de(ban_sao, monkeypatch):
    g, _ = ban_sao
    d = chuan(g)
    that = duyet_them.time.strftime
    monkeypatch.setattr(duyet_them.time, "strftime", lambda f, *a: "20261212_000000" if "%H" in f else that(f, *a))
    van1 = vb(g).read_text(encoding="utf-8")
    duyet_them.ghi_bo(d, [], van1, sao_luu=True)
    van2 = van1 + "# lần hai\n"
    duyet_them.ghi_bo(d, [], van2, sao_luu=True)
    duyet_them.ghi_bo(d, [], van2 + "# ba\n", sao_luu=True)
    sl = sorted(p.name for p in d.glob("DUYET.toml.truoc_20261212_0000*"))  # bản sao lưu của lần thay (giờ thật) nằm ngoài bộ này
    assert sl == ["DUYET.toml.truoc_20261212_000000", "DUYET.toml.truoc_20261212_000000_2", "DUYET.toml.truoc_20261212_000000_3"]
    assert (d / sl[0]).read_text(encoding="utf-8") == van1 and (d / sl[1]).read_text(encoding="utf-8") == van1
    assert (d / sl[2]).read_text(encoding="utf-8") == van2


def test_gia_ca_duyet_them_3_mat_nhieu_bi_chan_boi_neo_mat(ban_sao):
    """Trước đây là GIỚI HẠN (giả cả [[duyet_them]] cho 3 ảnh chèn tay thì lọt); nay NEO_MAT chặn: 3 ảnh mat_cuoi nhiễu không khớp ảnh đã duyệt."""
    g, tu = ban_sao
    chen_tay(g)
    them = '\n[[duyet_them]]\nngay = "2026-12-12"\nloi_duyet = "giả"\nanh = ["mat_cuoi_truoc.png", "mat_cuoi_ben.png", "mat_cuoi_sau.png"]\n'
    sua(g, lambda s: s + them)
    assert any("NEO_MAT" in x for x in phu_san_pham.duyet_anh_chuan(g))


def test_ca_b2_doi_sha_mot_neo_chen_tay_3_mat(ban_sao):
    """Vòng 3: đổi sha 1 ảnh neo + thay PNG + chèn tay 3 mat_cuoi + anh_lan_dau 12 tên (khớp 8/9) phải bị chặn."""
    g, tu = ban_sao
    png = anh_png.bmp_sang_png(bmp((77, 7, 7)))
    (chuan(g) / "gia_sau.png").write_bytes(png)
    sua(g, lambda s: re.sub(r'"gia_sau.png" = "[0-9a-f]+"', f'"gia_sau.png" = "{duyet_them._sha(png)}"', s, count=1))
    chen_tay(g, kem_dau=True)
    assert any("một phần bộ neo" in x for x in phu_san_pham.duyet_anh_chuan(g))


def test_khop_0_cung_ten_sha_khac_van_hop_le(tmp_path):
    from test_duyet_loi import goc_moi
    g = goc_moi(tmp_path)  # 12 BMP nhiễu, cùng 12 tên chuẩn, sha khác hết neo
    assert cac.duyet(g, "Tên", "lời", "chat") == 0
    assert not any("neo" in x for x in phu_san_pham.duyet_anh_chuan(g))
