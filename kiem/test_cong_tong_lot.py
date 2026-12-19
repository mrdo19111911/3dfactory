"""Test cổng tổng: 5 đường lọt K1a (a-e) + tách quá giờ khỏi trượt + bước DỰNG SẴN. Chạy (cwd = xuong/):
  python -m pytest -q -p no:cacheprovider kiem/test_cong_tong_lot.py
Không gọi cargo thật: `cargo` giả là tệp .cmd đặt đầu PATH trong thư mục tạm."""
import json
import os
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import cong_tong  # noqa: E402
import cong_tong_do  # noqa: E402
import cong_tong_dung  # noqa: E402
import cong_tong_tang  # noqa: E402
from thu_cong_tong import SD, ban_sao, cham_dau, chay_khung, exe_gia, ghi_do_lai, ghi_so_do, mini_cay  # noqa: E402,F401

DL = "kiem/so_do_tang/do_lai_2099-12-31.json"
GOC = Path(__file__).resolve().parent.parent


def _loi_goc(g):
    return cong_tong_do.loi_do_goc(cong_tong_tang.doc_tang(g)[0], cong_tong_do.doc_so_do(g)[0], g)


def _cham(g):
    """Bản sao chỉ còn do_lai giả khớp hoàn toàn; trả (tang, tong_hop dict, khoá cổng chậm đầu)."""
    for p in (g / "kiem/so_do_tang").glob("do_lai_*.json"):
        p.unlink()
    tang = ghi_so_do(g)
    assert _loi_goc(g) == []
    return tang, json.loads((g / SD).read_text(encoding="utf-8")), cham_dau(tang)


def _sua_do_lai(g, k, **kv):
    r = json.loads((g / DL).read_text(encoding="utf-8"))
    for x in r:
        if (x["mien"], x["muc"], x["cong"][0]["ten"]) == k:
            x.update(kv)
    (g / DL).write_text(json.dumps(r), encoding="utf-8")


# ---- a: bản ghi đủ trường; cổng chậm chạy < 10 s ở lượt thật ----
def test_a_thieu_truong_bat_buoc_la_loi(ban_sao):
    _, _, k = _cham(ban_sao)
    for truong in ("gio_do", "tran_giay", "cpu_truoc", "cpu_sau", "giay_tuong", "cong"):
        r = json.loads((ban_sao / DL).read_text(encoding="utf-8"))
        for x in r:
            if (x["mien"], x["muc"]) == (k[0], k[1]):
                x.pop(truong)
        (ban_sao / DL).write_text(json.dumps(r), encoding="utf-8")
        assert any(k[1] in e for e in _loi_goc(ban_sao)), truong
        ghi_do_lai(ban_sao, json.loads((ban_sao / SD).read_text(encoding="utf-8")))
    _sua_do_lai(ban_sao, k, gio_do="khong phai gio")
    assert any(k[1] in e for e in _loi_goc(ban_sao))


def test_a_cong_cham_chay_duoi_10s_o_luot_that_la_loi_tang(tmp_path, monkeypatch, capsys):
    mini_cay(tmp_path)
    t = tmp_path / "kiem/cong/xuat.toml"
    t.write_text(t.read_text(encoding="utf-8").replace('id = "XUAT-1.1"', 'id = "XUAT-1.1"\ntang = "cham"'), encoding="utf-8")
    monkeypatch.setenv("XUONG_KIEM_EXE", str(exe_gia(tmp_path, 0)))  # exe giả: mọi cổng đạt sau 1 s
    cong_tong.main(["--goc", str(tmp_path), "--tang", "day-du", "--ra", str(tmp_path / "ra")])
    assert "LỖI TẦNG: cổng tầng chậm XUAT-1.1 (miền xuat): lượt này chạy chỉ 1 s < ngưỡng 10 s" in capsys.readouterr().out
    cong_tong.main(["--tu-json", str(tmp_path / "ra"), "--tang", "day-du", "--goc", str(tmp_path)])  # đọc lại: không có đồng hồ thật, không kết luận
    assert "lượt này chạy chỉ" not in capsys.readouterr().out


# ---- b: tên tệp do_lai sai mẫu ----
def test_b_ten_tep_do_lai_sai_mau_la_loi(ban_sao, capsys):
    _cham(ban_sao)
    (ban_sao / "kiem/so_do_tang/do_lai_zzz.json").write_text("[]", encoding="utf-8")
    (ban_sao / "kiem/so_do_tang/do_lai_2099-12-31.json.bak").write_text("[]", encoding="utf-8")
    assert len(cong_tong_do.doc_do_lai(ban_sao)[1]) == 2
    assert chay_khung(ban_sao) == 1 and "LỖI TẦNG: kiem/so_do_tang/do_lai_zzz.json: tên tệp sai mẫu" in capsys.readouterr().out


# ---- c: sach thắng số tiến trình ----
def test_c_sach_phai_dung_true_va_tien_trinh_le_2():
    r = {"tien_trinh_truoc": 0, "tien_trinh_sau": 0}
    assert cong_tong_do._sach({**r, "sach": True}) and cong_tong_do._sach(r)
    for sai in (1, "true", "True", [1], 0, False, None):
        assert not cong_tong_do._sach({**r, "sach": sai}), sai
    assert not cong_tong_do._sach({**r, "sach": True, "tien_trinh_sau": 4})  # mâu thuẫn = không sạch
    assert not cong_tong_do._sach({**r, "sach": True, "tien_trinh_truoc": "0"})
    assert not cong_tong_do._sach({"tien_trinh_truoc": 0})  # bản cũ không sach: cần đủ cả hai số


# ---- d: đổi trạng thái giữ số giây ----
def test_d_trang_thai_tong_hop_khac_ban_ghi_do_la_loi(ban_sao):
    _, d, k = _cham(ban_sao)
    _sua_do_lai(ban_sao, k, cong=[{"ten": k[2], "giay": 30, "trang_thai": "truot"}])
    for x in d:
        if (x["mien"], x["id"], x["ten"]) == k:
            x["giay"] = 30
    (ban_sao / SD).write_text(json.dumps(d), encoding="utf-8")
    loi = _loi_goc(ban_sao)  # tong_hop ghi dat, bản ghi đo ghi truot, cùng 30 s
    assert len(loi) == 1 and "ghi trạng thái dat" in loi[0] and "xấu nhất là truot" in loi[0]
    for x in d:
        if (x["mien"], x["id"], x["ten"]) == k:
            x["trang_thai"] = "truot"
    (ban_sao / SD).write_text(json.dumps(d), encoding="utf-8")
    assert _loi_goc(ban_sao) == []


def test_d_nhieu_lan_do_lay_trang_thai_xau_nhat(ban_sao):
    _, d, k = _cham(ban_sao)
    r = json.loads((ban_sao / DL).read_text(encoding="utf-8"))
    mot = next(x for x in r if (x["mien"], x["muc"], x["cong"][0]["ten"]) == k)
    r.append({**mot, "lan": 2, "cong": [{"ten": k[2], "giay": mot["cong"][0]["giay"], "trang_thai": "truot"}]})
    (ban_sao / DL).write_text(json.dumps(r), encoding="utf-8")
    assert len(_loi_goc(ban_sao)) == 1  # tong_hop ghi dat nhưng một lần đo trượt
    for x in d:
        if (x["mien"], x["id"], x["ten"]) == k:
            x["trang_thai"] = "truot"
    (ban_sao / SD).write_text(json.dumps(d), encoding="utf-8")
    assert _loi_goc(ban_sao) == []


def test_d_tep_moi_hon_thang_tep_cu(ban_sao):
    _, d, k = _cham(ban_sao)
    r = json.loads((ban_sao / DL).read_text(encoding="utf-8"))
    mot = next(x for x in r if (x["mien"], x["muc"], x["cong"][0]["ten"]) == k)
    mot = {**mot, "cong": [{"ten": k[2], "giay": mot["cong"][0]["giay"], "trang_thai": "truot"}]}
    (ban_sao / "kiem/so_do_tang/do_lai_2099-12-30.json").write_text(json.dumps([mot]), encoding="utf-8")  # cũ hơn: trượt, bị tệp mới (đạt) che
    assert _loi_goc(ban_sao) == []


# ---- e: quá giờ cùng trần + mới nhất ----
def _qua_gio(g, k, d):
    for x in d:
        if (x["mien"], x["id"], x["ten"]) == k:
            x["trang_thai"], x["giay"] = "qua_gio", 601.0
    (g / SD).write_text(json.dumps(d), encoding="utf-8")
    ghi_do_lai(g, d)
    return cong_tong_do.han_muc(cong_tong_do.han_cong(g), k[0], k[1])


def test_e_qua_gio_chi_khop_cung_tran(ban_sao):
    _, d, k = _cham(ban_sao)
    han = _qua_gio(ban_sao, k, d)
    assert _loi_goc(ban_sao) == []
    _sua_do_lai(ban_sao, k, tran_giay=han - 1)  # đo với trần khác hạn hiện tại: hết hiệu lực
    assert len(_loi_goc(ban_sao)) == 1


def test_e_ban_ghi_moi_hon_khong_qua_gio_vo_hieu_ban_qua_gio_cu(ban_sao):
    _, d, k = _cham(ban_sao)
    _qua_gio(ban_sao, k, d)
    mot = json.loads((ban_sao / DL).read_text(encoding="utf-8"))
    mot = next(x for x in mot if (x["mien"], x["muc"], x["cong"][0]["ten"]) == k)
    (ban_sao / "kiem/so_do_tang/do_lai_2100-01-01.json").write_text(json.dumps([{**mot, "cong": [{"ten": k[2], "giay": 40, "trang_thai": "dat"}]}]), encoding="utf-8")
    loi = _loi_goc(ban_sao)  # tong_hop vẫn ghi qua_gio, bản ghi mới nhất đạt 40 s
    assert len(loi) == 1 and "ghi trạng thái qua_gio" in loi[0]


# ---- tách quá giờ khỏi trượt khi in tầng chậm ----
def test_in_tang_cham_tach_qua_gio_khoi_truot(capsys):
    tang = {("m", f"A-{i}", ""): "cham" for i in range(1, 5)}
    so = {("m", "A-1", ""): {"giay": 20, "trang_thai": "dat"}, ("m", "A-2", ""): {"giay": 20, "trang_thai": "truot"},
          ("m", "A-3", ""): {"giay": 900, "trang_thai": "qua_gio"}}
    assert cong_tong_do.in_tang_cham(tang, so, []) == (4, 1) and cong_tong_do.dem_cham_qua_gio(tang, so) == 1
    o = capsys.readouterr().out
    assert "1 đạt, 1 trượt, 1 quá giờ, 1 chưa có số" in o and "KHÔNG phản ánh 1 cổng chậm quá giờ" in o and "KHÔNG phản ánh 1 cổng chậm trượt" in o


def test_khung_in_dong_do_qua_gio_rieng_va_giu_dong_cu(ban_sao, capsys):
    ghi_so_do(ban_sao)
    assert cong_tong.main(["--tu-json", str(ban_sao / "ra"), "--goc", str(ban_sao)]) == 1  # thư mục không có: lỗi gọn
    (ban_sao / "ra").mkdir()
    (ban_sao / "ra/mien_xuat.json").write_text("[]", encoding="utf-8")
    cong_tong.main(["--tu-json", str(ban_sao / "ra"), "--goc", str(ban_sao)])
    o = capsys.readouterr().out
    assert all(f"DO {t}=" in o for t in ("tong_cham_truot_biet", "tong_cham_qua_gio_biet", "tong_khung_loi"))


# ---- DỰNG SẴN ----
def _ld(*lenh):
    return cong_tong_dung.lenh_dung(list(lenh), GOC)


def test_dung_san_suy_lenh():
    assert _ld("cargo", "test", "--offline", "-p", "x", "--test", "t", "--", "loc", "--nocapture") == ([["cargo", "test", "--offline", "-p", "x", "--test", "t", "--no-run"]], None)
    assert _ld("cargo", "run", "-q", "-p", "x", "--release", "--example", "e", "--", "--chay") == ([["cargo", "build", "-q", "-p", "x", "--release", "--example", "e"]], None)
    assert _ld("cargo", "build", "-p", "x")[0] == [["cargo", "build", "-p", "x"]] and _ld("cargo", "metadata", "--no-deps") == ([], None)
    assert _ld("python", "-I", "kiem/do/lay_do.py", "xuong-kiem", "co_file", "ten", "ten") == ([["cargo", "test", "--offline", "--release", "-p", "xuong-kiem", "--test", "co_file", "--no-run"]], None)
    assert _ld("cmd", "/C", "cargo check -p a && cargo test -p b --lib -- x")[0] == [["cargo", "check", "-p", "a"], ["cargo", "test", "-p", "b", "--lib", "--no-run"]]
    assert _ld("findstr", "/r", "x", "y") == ([], None) and _ld("cmd", "/C", "dir /b vang") == ([], None)


def test_dung_san_khong_doan_bua():
    for lenh in (("cargo", "test", "--workspace"), ("cargo", "test", "-p", "x", "--workspace"), ("cargo", "test", "--offline"), ("cmd", "/C", "cargo test -p a | more"),
                 ("cmd", "/C", "cargo test -p a || cargo test -p b")):
        d, ly = _ld(*lenh)
        assert d == [] and ly, lenh


def test_dung_san_gop_test_cung_goc_va_bo_trung(tmp_path):
    (tmp_path / "kiem/cong").mkdir(parents=True)
    ls = [["cargo", "test", "-p", "a", "--test", "t1"], ["cargo", "test", "-p", "a", "--test", "t2", "--", "x"], ["cargo", "test", "-p", "a", "--test", "t1"],
          ["cargo", "test", "-p", "a", "--release", "--test", "t3"], ["cargo", "test", "-p", "a", "--test", "t1", "ten_loc"], ["cargo", "run", "-p", "b", "--", "z"]]
    (tmp_path / "kiem/cong/xuat.toml").write_text("".join(f'[[cong]]\nid = "XUAT-{i}.1"\nlenh = {json.dumps(l)}\n' for i, l in enumerate(ls)), encoding="utf-8")
    cac, khong = cong_tong_dung.ke_hoach(tmp_path, ["xuat"], "day-du")
    assert not khong and cac == [["cargo", "test", "-p", "a", "--no-run", "--test", "t1", "--test", "t2"], ["cargo", "test", "-p", "a", "--release", "--no-run", "--test", "t3"],
                                 ["cargo", "test", "-p", "a", "--test", "t1", "ten_loc", "--no-run"], ["cargo", "build", "-p", "b"]]


def _cargo_gia(tmp, monkeypatch, ma=0, giay=0):
    nhat = tmp / "cargo.log"
    (tmp / "cargo.cmd").write_text(f'@echo off\necho %* >> "{nhat}"\n' + (f"ping -n {giay + 1} 127.0.0.1 >nul\n" if giay else "") + f"exit /b {ma}\n", encoding="ascii")
    monkeypatch.setenv("PATH", str(tmp) + os.pathsep + os.environ["PATH"])
    return nhat


def _cay_dung(tmp):
    mini_cay(tmp, 1)
    (tmp / "kiem/cong/xuat.toml").write_text('[[cong]]\nid = "XUAT-0.1"\nlenh = ["cargo", "test", "-p", "xuong-x", "--test", "t", "--", "loc"]\ndoc = "ma_thoat"\n', encoding="utf-8")


def test_luot_that_dung_san_truoc_khi_chay_va_ghi_tong_json(tmp_path, monkeypatch, capsys):
    _cay_dung(tmp_path)
    nhat = _cargo_gia(tmp_path, monkeypatch)
    monkeypatch.setenv("XUONG_KIEM_EXE", str(exe_gia(tmp_path, 0)))
    cong_tong.main(["--goc", str(tmp_path), "--ra", str(tmp_path / "ra")])
    assert nhat.read_text().split() == ["test", "-p", "xuong-x", "--no-run", "--test", "t"]
    d = json.loads((tmp_path / "ra/tong.json").read_text(encoding="utf-8"))
    assert d["dung_san_giay"] > 0 and d["dung_san_loi"] == [] and d["giay_tuong"] >= d["dung_san_giay"]  # dựng sẵn nằm trong đồng hồ tường
    o = capsys.readouterr().out
    assert "DO tong_dung_san_giay=" in o and "DO tong_dung_san_loi=0" in o and "Dựng sẵn: 1 lệnh dựng" in o


def test_dung_san_loi_in_ra_chay_tiep_ma_thoat_khac_0(tmp_path, monkeypatch, capsys):
    _cay_dung(tmp_path)
    _cargo_gia(tmp_path, monkeypatch, ma=101)
    monkeypatch.setenv("XUONG_KIEM_EXE", str(exe_gia(tmp_path, 0)))
    assert cong_tong.main(["--goc", str(tmp_path), "--ra", str(tmp_path / "ra")]) == 1
    o = capsys.readouterr().out
    assert "LỖI DỰNG SẴN: cargo test -p xuong-x --no-run --test t: mã thoát 101" in o and "DO tong_dung_san_loi=1" in o
    assert json.loads((tmp_path / "ra/mien_xuat.json").read_text(encoding="utf-8"))[0]["id"] == "XUAT-0.1"  # cổng vẫn chạy


def test_dung_san_an_vao_quy_tran_900s(tmp_path, monkeypatch):
    _cay_dung(tmp_path)
    _cargo_gia(tmp_path, monkeypatch, giay=3)
    monkeypatch.setattr(cong_tong, "TRAN_GIAY", 4)
    monkeypatch.setenv("XUONG_KIEM_EXE", str(exe_gia(tmp_path, 3)))  # dựng 3 s + cổng 3 s > trần 4 s
    assert cong_tong.main(["--goc", str(tmp_path), "--ra", str(tmp_path / "ra")]) == 1
    d = json.loads((tmp_path / "ra/tong.json").read_text(encoding="utf-8"))
    assert d["bi_dung_vi_tran"] is True and d["dung_san_giay"] >= 3


def test_dung_san_het_quy_thi_giet_va_bao_loi(tmp_path, monkeypatch):
    _cay_dung(tmp_path)
    _cargo_gia(tmp_path, monkeypatch, giay=5)
    r = cong_tong_dung.dung_san(tmp_path, ["xuat"], "nhanh", 1)
    assert r["giay"] < 4 and "quá giờ" in r["loi"][0]
