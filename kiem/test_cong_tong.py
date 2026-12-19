"""Test cổng tổng (KIEM-4.2 xếp tầng): chiều ngược --khung, trần 900 s ép lúc chạy, tầng chậm không bị ẩn, đồng hồ tường thật. Chạy (cwd = xuong/):
  python -m pytest -q -p no:cacheprovider kiem/test_cong_tong.py
Không cần cargo: exe giả là tệp .bat trong thư mục tạm. Không phụ thuộc tệp tong_hop thật nào (bản sao + tệp tên ngày 2099)."""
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
from thu_cong_tong import SD, ban_sao, cham_dau, chay_khung, chen_cham, exe_gia, ghi_so_do, kq_het, mini_cay, sd, tu_json  # noqa: E402,F401


def test_loi_nguoc_nhanh_ge_10_la_loi():
    tang = {("m", "A-1", ""): "nhanh", ("m", "A-2", ""): "nhanh"}
    loi, thieu = cong_tong_do.loi_nguoc(tang, {("m", "A-1", ""): sd(10), ("m", "A-2", ""): sd(9.9)}, {})
    assert len(loi) == 1 and "A-1" in loi[0] and not thieu


def test_loi_nguoc_cham_phai_co_so_do_that_ge_10_hoac_qua_gio():
    k = [("m", f"A-{i}", "") for i in range(1, 5)]
    so = {k[0]: sd(4), k[1]: sd(4, "qua_gio"), k[2]: sd(30)}  # k[3] không có số đo
    loi, thieu = cong_tong_do.loi_nguoc({x: "cham" for x in k}, so, {})
    assert len(loi) == 1 and "A-1" in loi[0] and "'lý do' không đủ" in loi[0] and thieu == ["A-4 (miền m)"]


def test_loi_nguoc_bang_lech_so_do_la_loi():
    k = ("m", "A-1", "")
    assert not cong_tong_do.loi_nguoc({k: "cham"}, {k: sd(30)}, {k: 30.05})[0]
    loi, _ = cong_tong_do.loi_nguoc({k: "cham"}, {k: sd(30)}, {k: 31})
    assert len(loi) == 1 and "TANG_CONG.md ghi 31" in loi[0]


def test_loi_nguoc_khong_co_so_do_thi_bao():
    loi, thieu = cong_tong_do.loi_nguoc({("m", "A-1", ""): "nhanh"}, {}, {})
    assert not loi and thieu == ["A-1 (miền m)"]


def test_loi_nhanh_chay_ge_10():
    k = [{"mien": "m", "id": f"A-{i}", "trang_thai": "dat", "giay": g} for i, g in ((1, 10), (2, 9), (3, 50))]
    loi = cong_tong_do.loi_nhanh_chay(k, {("m", "A-3", ""): "cham"})
    assert len(loi) == 1 and "A-1" in loi[0]


def test_in_tang_cham_khong_an_cong_truot(capsys):
    tang = {("m", "A-1", ""): "cham", ("m", "A-2", ""): "cham", ("m", "A-3", ""): "nhanh"}
    so = {("m", "A-1", ""): sd(20, "truot"), ("m", "A-2", ""): sd(20)}
    assert cong_tong_do.in_tang_cham(tang, so, ["A-1"]) == (2, 1)
    o = capsys.readouterr().out
    assert "2 cổng chưa chạy" in o and "1 trượt" in o and "A-1" in o and "mục 'xong'" in o


def test_tran_tong_ep_ngay_va_bao_cong_dang_chay(tmp_path, monkeypatch, capsys):
    monkeypatch.setenv("XUONG_KIEM_EXE", str(exe_gia(tmp_path, 2)))
    t = time.perf_counter()
    kq, tt, _ = cong_tong_chay.chay_cac_mien(tmp_path, ["a", "b"], 0, tmp_path / "ra", "nhanh", {"a": ["A-1", "A-2", "A-3"], "b": ["B-1"]}, 3)
    assert time.perf_counter() - t < 7  # không chạy hết 4 cổng x 2 s
    assert tt["a"][0] == "qua_gio" and tt["b"][0] == "chua_chay"
    d = json.loads((tmp_path / "ra/mien_a.json").read_text(encoding="utf-8"))
    assert d["cong_dang_chay"] in ("A-2", "A-3") and "DỪNG VÌ QUÁ GIỜ ở cổng" in capsys.readouterr().out


def test_khong_tran_thi_chay_het_va_gop_cong(tmp_path, monkeypatch):
    monkeypatch.setenv("XUONG_KIEM_EXE", str(exe_gia(tmp_path, 0)))
    kq, tt, _ = cong_tong_chay.chay_cac_mien(tmp_path, ["a"], 0, tmp_path / "ra", "nhanh", {"a": ["A-1", "A-2"]}, None)
    assert tt["a"][0] == "xong" and [k["id"] for k in kq] == ["A-1", "A-2"]


def test_mien_toan_cham_ghi_mang_rong_va_khong_bi_coi_la_loi(tmp_path, monkeypatch):  # T3
    monkeypatch.setenv("XUONG_KIEM_EXE", str(exe_gia(tmp_path, 0)))
    kq, tt, _ = cong_tong_chay.chay_cac_mien(tmp_path, ["a", "b"], 0, tmp_path / "ra", "nhanh", {"a": [], "b": ["B-1"]}, None)
    assert (tmp_path / "ra/mien_a.json").read_text(encoding="utf-8") == "[]"
    assert tt["a"][0] == "xong" and tt["b"][0] == "xong" and [k["id"] for k in kq] == ["B-1"]
    assert cong_tong_chay.doi_chieu_id({"a": [], "b": [("B-1", "")]}, kq, ["a", "b"], tt) == []
    assert cong_tong_chay.doc_thu_muc(tmp_path / "ra")[1]["a"][0] == "xong"


def test_khung_qua_khi_so_do_hop_le(ban_sao, capsys):
    ghi_so_do(ban_sao)
    assert chay_khung(ban_sao) == 0
    assert "DO tong_cong_chua_co_so_do=0" in capsys.readouterr().out


def test_khung_bat_cong_nhanh_do_ge_10(ban_sao, capsys):
    tang = ghi_so_do(ban_sao)
    k = next(k for k, t in tang.items() if t == "nhanh")
    ghi_so_do(ban_sao, {k: 15})
    assert chay_khung(ban_sao) == 1
    assert f"LỖI TẦNG: cổng tầng nhanh {k[1]}" in capsys.readouterr().out


def test_c1_cham_do_duoi_10_la_loi_ke_ca_khi_co_ly_do_va_bang_ghi_15(ban_sao, capsys):
    k = cham_dau(ghi_so_do(ban_sao))
    ghi_so_do(ban_sao, {k: 4})  # số đo thật 4 s
    t = ban_sao / "kiem/TANG_CONG.md"
    t.write_text(re.sub(rf"^\| {re.escape(k[1])} \|.*$", f"| {k[1]} | {k[2]} | {k[0]} | 15 | đạt | lý do: giấu tay |", t.read_text(encoding="utf-8"), flags=re.M), encoding="utf-8")
    assert chay_khung(ban_sao) == 1
    o = capsys.readouterr().out
    assert f"LỖI TẦNG: cổng tầng chậm {k[1]} (miền {k[0]}): số đo thật 4 s" in o and "TANG_CONG.md ghi 15 s nhưng tong_hop đo 4 s" in o


def test_c1_cong_cham_tu_gan_khong_co_so_do_la_loi(ban_sao, capsys):
    ghi_so_do(ban_sao)
    f = ban_sao / "kiem/cong/xuat.toml"
    f.write_text(chen_cham(f.read_text(encoding="utf-8"), 1), encoding="utf-8")  # cổng mới thành chậm: bảng không có dòng
    d = json.loads((ban_sao / SD).read_text(encoding="utf-8"))
    (ban_sao / SD).write_text(json.dumps([x for x in d if x["id"] != cong_tong_tang.doc_tang(ban_sao)[0] and x["mien"] != "xuat"]), encoding="utf-8")
    assert chay_khung(ban_sao) == 1
    o = capsys.readouterr().out
    assert "không có dòng trong kiem/TANG_CONG.md" in o and "chưa có số đo" in o


def test_c1_bang_lech_so_do_la_loi(ban_sao, capsys):
    k = cham_dau(ghi_so_do(ban_sao))
    ghi_so_do(ban_sao, {k: 999})
    assert chay_khung(ban_sao) == 1
    assert "tong_hop đo 999 s" in capsys.readouterr().out


def test_tang_nhanh_cung_kiem_bang_tang(ban_sao, capsys):
    ghi_so_do(ban_sao)
    assert tu_json(ban_sao, kq_het(ban_sao), "--tang", "day-du") == 1  # K2b: tệp lẻ = chỉ đọc lại, không bao giờ mã 0
    assert "KẾT QUẢ ĐỌC LẠI, KHÔNG PHẢI LƯỢT CHẠY" in capsys.readouterr().out
    ra = ban_sao / "ra_that"
    ra.mkdir()
    kq = kq_het(ban_sao)
    for m in {k["mien"] for k in kq}:
        (ra / f"mien_{m}.json").write_text(json.dumps([k for k in kq if k["mien"] == m]), encoding="utf-8")
    assert cong_tong.main(["--tu-json", str(ra), "--tang", "day-du", "--goc", str(ban_sao)]) == 1  # thư mục tự viết, chưa có tong.json
    (ra / "tong.json").write_text(json.dumps({"giay_tuong": 5.0, "tang": "nhanh", "so_cong": len(kq)}), encoding="utf-8")
    assert cong_tong.main(["--tu-json", str(ra), "--tang", "day-du", "--goc", str(ban_sao)]) == 1  # tong.json sai tầng
    (ra / "tong.json").write_text(json.dumps({"giay_tuong": 5.0, "tang": "day-du", "so_cong": len(kq)}), encoding="utf-8")
    capsys.readouterr()
    assert cong_tong.main(["--tu-json", str(ra), "--tang", "day-du", "--goc", str(ban_sao)]) == 0  # có tong.json hợp lệ của lượt chạy thật
    assert "KHÔNG PHẢI LƯỢT CHẠY" not in capsys.readouterr().out
    f = ban_sao / "kiem/cong/xuat.toml"
    f.write_text(chen_cham(f.read_text(encoding="utf-8"), 1), encoding="utf-8")  # cổng chậm không có dòng trong TANG_CONG.md
    ghi_so_do(ban_sao)
    assert tu_json(ban_sao, kq_het(ban_sao), "--tang", "day-du") == 1
    assert "không có dòng trong kiem/TANG_CONG.md" in capsys.readouterr().out


def test_tu_json_nhanh_khong_ket_luan_tran_ma_khac_0(ban_sao, capsys):  # C2
    ghi_so_do(ban_sao)
    tang = cong_tong_tang.doc_tang(ban_sao)[0]
    kq = [k for k in kq_het(ban_sao) if tang[cong_tong_tang.khoa(k)] == "nhanh"]
    assert tu_json(ban_sao, kq, "--tang", "nhanh") == 1
    o = capsys.readouterr().out
    assert "KHÔNG kết luận trần" in o and "DO tong_tran_chua_do=1" in o and "DO tong_giay_tuong" not in o


def test_tu_json_thu_muc_cung_khong_ket_luan_tran(ban_sao, capsys):
    ghi_so_do(ban_sao)
    (ban_sao / "ra").mkdir()
    (ban_sao / "ra/mien_xuat.json").write_text("[]", encoding="utf-8")
    assert cong_tong.main(["--tu-json", str(ban_sao / "ra"), "--goc", str(ban_sao)]) == 1
    assert "DO tong_tran_chua_do=1" in capsys.readouterr().out


def test_c2_luot_chay_that_ghi_tong_json_voi_dong_ho_tuong(tmp_path, monkeypatch, capsys):
    mini_cay(tmp_path)
    monkeypatch.setenv("XUONG_KIEM_EXE", str(exe_gia(tmp_path, 0)))
    cong_tong.main(["--goc", str(tmp_path), "--ra", str(tmp_path / "ra")])
    d = json.loads((tmp_path / "ra/tong.json").read_text(encoding="utf-8"))
    assert d["tang"] == "nhanh" and d["tran"] == 900 and d["so_cong"] == 2 and d["bi_dung_vi_tran"] is False and d["giay_tuong"] > 0 and d["bat_dau"] <= d["ket_thuc"]
    o = capsys.readouterr().out
    assert "DO tong_tran_chua_do=0" in o and "DO tong_giay_tuong=" in o


def test_c2_tran_that_ep_dung_va_ghi_bi_dung(tmp_path, monkeypatch, capsys):
    mini_cay(tmp_path)
    monkeypatch.setattr(cong_tong, "TRAN_GIAY", 2)
    monkeypatch.setenv("XUONG_KIEM_EXE", str(exe_gia(tmp_path, 4)))
    t = time.perf_counter()
    assert cong_tong.main(["--goc", str(tmp_path), "--ra", str(tmp_path / "ra")]) == 1
    assert time.perf_counter() - t < 4 * 2  # không chạy hết 2 cổng x 4 s
    assert json.loads((tmp_path / "ra/tong.json").read_text(encoding="utf-8"))["bi_dung_vi_tran"] is True


def test_t2_cong_nhanh_chay_ge_10_la_loi_tang(ban_sao, capsys):
    ghi_so_do(ban_sao)
    k = next(k for k, t in cong_tong_tang.doc_tang(ban_sao)[0].items() if t == "nhanh")
    assert tu_json(ban_sao, kq_het(ban_sao, ghi_de={k: 12}), "--tang", "day-du") == 1
    assert f"LỖI TẦNG: cổng tầng nhanh {k[1]} (miền {k[0]}): lượt này chạy 12 s" in capsys.readouterr().out


def test_tu_json_nhanh_van_in_cong_cham_truot_kem_chu_y(ban_sao, capsys):
    k = cham_dau(ghi_so_do(ban_sao))
    kq = [{"mien": k[0], "id": k[1], "ten": k[2], "trang_thai": "truot", "giay": 20}]
    assert tu_json(ban_sao, kq, "--tang", "nhanh") == 1
    o = capsys.readouterr().out
    assert f"{k[1]} (miền {k[0]}): truot" in o and "JSON lượt này" in o and "KHÔNG phản ánh 1 cổng chậm trượt" in o


def test_so_mien_99_dong_va_mien_toan_cham_khong_bao_oan(ban_sao, capsys):
    ghi_so_do(ban_sao)
    f = ban_sao / "kiem/cong/xuat.toml"
    f.write_text(chen_cham(f.read_text(encoding="utf-8"), None), encoding="utf-8")
    chay_khung(ban_sao)
    o = capsys.readouterr().out
    assert "miền xuat: không có cổng nào" not in o
    assert f"đủ cả {len(cong_tong.phu_san_pham.MIEN_99)} miền" in o
