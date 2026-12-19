"""Test cổng tổng, phần dữ liệu HỎNG / lỗi đọc (tong_hop, --tu-json, toml, --ra, TANG_CONG.md). Chạy (cwd = xuong/):
  python -m pytest -q -p no:cacheprovider kiem/test_cong_tong_loi.py"""
import json
import re
import sys
import time
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import cong_tong  # noqa: E402
import cong_tong_chay  # noqa: E402
import cong_tong_do  # noqa: E402
import cong_tong_tang  # noqa: E402
from thu_cong_tong import SD, ban_sao, cham_dau, chay_khung, exe_gia, ghi_do_lai, ghi_so_do, mini_cay  # noqa: E402,F401


@pytest.mark.parametrize("nd", ["{}", "[1, 2]", '[{"mien": "m"}]', '[{"mien": "m", "id": "A-1", "giay": "15"}]',
                               '[{"mien": "m", "id": ["A"], "giay": 1}]', '[{"mien": ["m"], "id": "A", "giay": 1}]', '[{"mien": "m", "id": "A", "giay": NaN}]',
                               '[{"mien": "m", "id": "A", "giay": Infinity}]', '[{"mien": "m", "id": "A", "giay": -1}]',
                               '[{"mien": "m", "id": "A", "giay": 1}, {"mien": "m", "id": "A", "giay": 2}]'])
def test_so_do_hong_la_loi_tang_ma_1(ban_sao, capsys, nd):
    (ban_sao / SD).write_text(nd, encoding="utf-8")
    so, loi = cong_tong_do.doc_so_do(ban_sao)
    assert loi and len(so) < 2  # không văng TypeError, không lọc im lặng
    assert chay_khung(ban_sao) == 1 and f"LỖI TẦNG: {SD}" in capsys.readouterr().out


def test_tep_so_do_theo_mau_ten_va_ten_sai_mau_bi_bo_qua(ban_sao, capsys):
    d = ban_sao / "kiem/so_do_tang"
    for p in d.glob("tong_hop_*.json"):
        p.unlink()
    for n in ("tong_hop_2026-12-13.json", "tong_hop_2026-12-12b.json", "tong_hop_zzz.json", "tong_hop_2026-12-9.json"):
        (d / n).write_text("[]", encoding="utf-8")
    assert cong_tong_do.tep_so_do(ban_sao).name == "tong_hop_2026-12-13.json"
    chay_khung(ban_sao)
    o = capsys.readouterr().out
    assert "SỐ ĐO TẦNG: dùng tong_hop_2026-12-13.json" in o and "LỖI TẦNG: kiem/so_do_tang/tong_hop_zzz.json: tên tệp sai mẫu" in o


@pytest.mark.parametrize("nd", ["{không phải json", "[1]", '[{"id": "A-1", "mien": "m"}]', '{"a": 1}', '[{"id": ["x"], "trang_thai": "dat"}]'])
def test_l1_tu_json_hong_la_loi_gon_ma_1(ban_sao, capsys, nd):
    (ban_sao / "r.json").write_text(nd, encoding="utf-8")
    assert cong_tong.main(["--tu-json", str(ban_sao / "r.json"), "--goc", str(ban_sao)]) == 1
    assert "LỖI --tu-json:" in capsys.readouterr().out
    assert cong_tong.main(["--tu-json", str(ban_sao / "khong_co.json"), "--goc", str(ban_sao)]) == 1


@pytest.mark.parametrize("nd", ["cong = [1]\n", "cong = 5\n", '[[cong]]\nid = ["a"]\n'])
def test_l2_toml_sai_kieu_la_loi_doc_gon(ban_sao, capsys, nd):
    (ban_sao / "kiem/cong/xuat.toml").write_text(nd, encoding="utf-8")
    assert chay_khung(ban_sao) == 1 and "LỖI ĐỌC: kiem/cong/xuat.toml" in capsys.readouterr().out


def test_l2_toml_loi_ma_hoa_la_loi_doc_gon(ban_sao, capsys):
    (ban_sao / "kiem/cong/xuat.toml").write_bytes(b'[[cong]]\nid = "\xff\xfe"\n')
    assert chay_khung(ban_sao) == 1 and "LỖI ĐỌC: kiem/cong/xuat.toml" in capsys.readouterr().out


def test_l3_ra_da_co_la_loi_gon_khong_chay(tmp_path, capsys):
    mini_cay(tmp_path)
    (tmp_path / "ra").mkdir()
    assert cong_tong.main(["--goc", str(tmp_path), "--ra", str(tmp_path / "ra")]) == 1  # không cần exe: chặn trước khi chạy
    assert "LỖI --ra:" in capsys.readouterr().out


def test_l4_dong_trung_khoa_trong_bang_la_loi_tang(ban_sao, capsys):
    ghi_so_do(ban_sao)
    t = ban_sao / "kiem/TANG_CONG.md"
    dong = next(s for s in t.read_text(encoding="utf-8").splitlines() if re.match(r"^\| [A-Z]+-[\d.]+ \|.*\| \d", s))
    t.write_text(t.read_text(encoding="utf-8") + dong + "\n", encoding="utf-8")
    assert chay_khung(ban_sao) == 1 and "LỖI TẦNG: kiem/TANG_CONG.md: dòng trùng khoá" in capsys.readouterr().out


def test_chua_co_so_do_la_loi_khung(ban_sao, capsys):
    for p in (ban_sao / "kiem/so_do_tang").glob("tong_hop_*.json"):
        p.unlink()
    assert chay_khung(ban_sao) == 1
    o = capsys.readouterr().out
    assert "LỖI TẦNG:" in o and "chưa đo" in o
    # có tệp nhưng thiếu cổng → cũng lỗi
    ghi_so_do(ban_sao)
    d = json.loads((ban_sao / SD).read_text(encoding="utf-8"))
    (ban_sao / SD).write_text(json.dumps(d[1:]), encoding="utf-8")
    assert chay_khung(ban_sao) == 1
    assert "chưa phủ" in capsys.readouterr().out


def test_chay_mot_tran_nho_khong_vuot_1_5s_va_khong_treo(tmp_path, monkeypatch):
    monkeypatch.setenv("XUONG_KIEM_EXE", str(exe_gia(tmp_path, 5)))
    t = time.perf_counter()
    r = cong_tong_chay._chay_mot(tmp_path / "xk.bat", tmp_path, "a", "A-1", 0.2, "nhanh")
    assert r[3] is True and time.perf_counter() - t < 0.8


# ---- K1a: cổng tầng chậm phải khớp bản ghi đo gốc SẠCH trong do_lai_*.json ----
DL = "kiem/so_do_tang/do_lai_2099-12-31.json"


def _goc_sach(g):
    """Bản sao chỉ còn do_lai giả (xoá do_lai thật để không khớp nhầm); trả (tang, so_do dict tên SD)."""
    for p in (g / "kiem/so_do_tang").glob("do_lai_*.json"):
        p.unlink()
    tang = ghi_so_do(g)
    return tang, json.loads((g / SD).read_text(encoding="utf-8"))


def _loi_goc(g):
    return cong_tong_do.loi_do_goc(cong_tong_tang.doc_tang(g)[0], cong_tong_do.doc_so_do(g)[0], g)


def test_k1a_khop_thi_qua(ban_sao, capsys):
    _goc_sach(ban_sao)
    assert _loi_goc(ban_sao) == [] and chay_khung(ban_sao) == 0


def test_k1a_thieu_ban_ghi_la_loi_tang_ma_1(ban_sao, capsys):
    tang, _ = _goc_sach(ban_sao)
    (ban_sao / DL).unlink()
    assert len(_loi_goc(ban_sao)) == sum(t == "cham" for t in tang.values())
    assert chay_khung(ban_sao) == 1 and "không có bản ghi đo gốc SẠCH khớp" in capsys.readouterr().out


def test_k1a_ban_ghi_khong_sach_la_loi(ban_sao, capsys):
    tang, d = _goc_sach(ban_sao)
    ghi_do_lai(ban_sao, d, sach=False)
    assert len(_loi_goc(ban_sao)) == sum(t == "cham" for t in tang.values()) and chay_khung(ban_sao) == 1
    ghi_do_lai(ban_sao, d, sach=True, tien_trinh_truoc=9)  # sach = true KHÔNG thắng số tiến trình > 2 (đường lọt c, sửa 2026-12-14)
    assert len(_loi_goc(ban_sao)) == sum(t == "cham" for t in tang.values())
    ghi_do_lai(ban_sao, d, sach=True, tien_trinh_truoc=2, tien_trinh_sau=2)
    assert _loi_goc(ban_sao) == []
    # bản cũ không có `sach`: suy từ số tiến trình
    ghi_do_lai(ban_sao, d, tien_trinh_truoc=9)
    (ban_sao / DL).write_text(json.dumps([{k: v for k, v in r.items() if k != "sach"} for r in json.loads((ban_sao / DL).read_text(encoding="utf-8"))]), encoding="utf-8")
    assert len(_loi_goc(ban_sao)) == sum(t == "cham" for t in tang.values())  # tien_trinh_truoc = 9 > 2


def test_k1a_lech_giay_qua_0_1_la_loi_dung_mot_cong(ban_sao, capsys):
    tang, d = _goc_sach(ban_sao)
    k = cham_dau(tang)
    r = json.loads((ban_sao / DL).read_text(encoding="utf-8"))
    for x in r:
        if (x["mien"], x["muc"], x["cong"][0]["ten"]) == k:
            x["cong"][0]["giay"] += 0.05  # trong sai số: qua
    (ban_sao / DL).write_text(json.dumps(r), encoding="utf-8")
    assert _loi_goc(ban_sao) == []
    for x in r:
        if (x["mien"], x["muc"], x["cong"][0]["ten"]) == k:
            x["cong"][0]["giay"] += 0.5  # lệch 0,55 s: lỗi
    (ban_sao / DL).write_text(json.dumps(r), encoding="utf-8")
    loi = _loi_goc(ban_sao)
    assert len(loi) == 1 and k[1] in loi[0]


def test_k1a_qua_gio_chi_khop_ban_ghi_qua_gio(ban_sao):
    tang, d = _goc_sach(ban_sao)
    k = cham_dau(tang)
    for x in d:
        if (x["mien"], x["id"], x["ten"]) == k:
            x["trang_thai"], x["giay"] = "qua_gio", 601.0
    (ban_sao / SD).write_text(json.dumps(d), encoding="utf-8")
    assert len(_loi_goc(ban_sao)) == 1  # do_lai ghi 'dat' 30 s, tong_hop ghi qua_gio: không khớp
    ghi_do_lai(ban_sao, d)  # cổng trạng thái qua_gio cùng giây
    assert _loi_goc(ban_sao) == []
