"""Test bổ sung lượt sửa gom 2026-12-14b: tran_giay theo mục, khoá tệp do_lai lịch sử, trung vị, mã thoát khi dựng lỗi, đồng hồ tường gồm dựng sẵn,
bảng script cargo, lệnh bị loại (CHO_PHEP), tên --ra. Chạy (cwd = xuong/): python -m pytest -q -p no:cacheprovider kiem/test_cong_tong_sua.py"""
import json
import os
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import cong_tong  # noqa: E402
import cong_tong_do  # noqa: E402
import cong_tong_dung  # noqa: E402
import do_cong  # noqa: E402
from test_cong_tong_lot import _cargo_gia, _cay_dung  # noqa: E402
from thu_cong_tong import exe_gia  # noqa: E402

GOC = Path(__file__).resolve().parent.parent
K = ("xuat", "XUAT-1.1", "")


def _cay(tmp, hans=(("a", 100), ("b", 200))):
    (tmp / "kiem/cong").mkdir(parents=True)
    (tmp / "kiem/so_do_tang").mkdir(parents=True)
    (tmp / "kiem/cong/xuat.toml").write_text("".join(f'[[cong]]\nid = "XUAT-1.1"\nten = "{t}"\nlenh = ["x"]\nqua_gio_giay = {h}\ntang = "cham"\n' for t, h in hans), encoding="utf-8")


def _rec(giay=30, tt="dat", tran=600, **them):
    r = {"mien": "xuat", "muc": "XUAT-1.1", "gio_do": "2099-12-31T00:00:00", "tran_giay": tran, "giay_tuong": giay, "cpu_truoc": 3, "cpu_sau": 3,
         "tien_trinh_truoc": 0, "tien_trinh_sau": 0, "sach": True, "cong": [{"ten": "", "giay": giay, "trang_thai": tt, "ma_thoat": 0}]}
    r.update(them)
    return r


def _ghi(g, recs, ten="do_lai_2099-12-31.json"):
    (g / "kiem/so_do_tang" / ten).write_text(json.dumps(recs), encoding="utf-8")


def _loi(g, so_do):
    return cong_tong_do.loi_do_goc({k: "cham" for k in so_do}, so_do, g)


# ---- 1: tran_giay = tổng hạn các cổng của mục ----
def test_qua_gio_muc_nhieu_cong_khop_tran_tong(tmp_path):
    _cay(tmp_path)
    so = {("xuat", "XUAT-1.1", t): {"giay": 301, "trang_thai": "qua_gio"} for t in ("a", "b")}
    _ghi(tmp_path, [{**_rec(301, tran=300), "qua_gio": True, "cong": []}])
    assert _loi(tmp_path, so) == []  # 100 + 200 = 300
    _ghi(tmp_path, [{**_rec(301, tran=100), "qua_gio": True, "cong": []}])
    assert len(_loi(tmp_path, so)) == 2  # trần khác tổng: hết hiệu lực


# ---- 2: khoá tệp lịch sử, định dạng mới đủ trường, ngày thật ----
def _ban(g):
    return cong_tong_do.doc_do_lai(g)


def test_tep_lui_ngay_dinh_dang_cu_khong_duoc_nhan(tmp_path):
    _cay(tmp_path)
    cu = {"mien": "xuat", "muc": "XUAT-1.1", "giay_tuong": 30, "cpu_truoc": 3, "cpu_sau": 3, "sach": True, "cong": [{"ten": "", "giay": 30, "trang_thai": "dat"}]}
    _ghi(tmp_path, [cu], "do_lai_2020-01-01.json")
    assert [b["sach"] for b in _ban(tmp_path)[0][K]] == [False]


def test_tep_lich_su_dung_ten_va_sha256_van_nhan_neu_sua_thi_loi(tmp_path):
    _cay(tmp_path)
    ten = "do_lai_2026-12-14.json"
    goc = (GOC / "kiem/so_do_tang" / ten).read_bytes()
    (tmp_path / "kiem/so_do_tang" / ten).write_bytes(goc)
    ban, loi = _ban(tmp_path)
    assert not loi and any(b["sach"] for v in ban.values() for b in v)
    (tmp_path / "kiem/so_do_tang" / ten).write_bytes(goc.replace(b"[", b"[ ", 1))
    ban, loi = _ban(tmp_path)
    assert any("đã bị sửa" in x for x in loi) and not any(b["sach"] for v in ban.values() for b in v)


def test_dinh_dang_moi_thieu_sach_hoac_tien_trinh_am_khong_sach(tmp_path):
    _cay(tmp_path)
    thieu = _rec()
    del thieu["sach"]
    thieu_tp = _rec()
    del thieu_tp["tien_trinh_sau"]
    for r in (thieu, thieu_tp, _rec(tien_trinh_truoc=-1)):
        _ghi(tmp_path, [r])
        assert [b["sach"] for b in _ban(tmp_path)[0][K]] == [False]
    _ghi(tmp_path, [_rec()])
    assert [b["sach"] for b in _ban(tmp_path)[0][K]] == [True]


def test_ten_tep_ngay_vo_ly_la_loi(tmp_path):
    _cay(tmp_path)
    _ghi(tmp_path, [_rec()], "do_lai_2099-13-45.json")
    ban, loi = _ban(tmp_path)
    assert not ban and len(loi) == 1 and "ngày không có thật" in loi[0]
    assert cong_tong_do.ten_do_lai_hop_le("do_lai_2099-12-31b.json") and not cong_tong_do.ten_do_lai_hop_le("do_lai_2026-02-30.json")


# ---- 3: trung vị các lần đo sạch ----
def test_mot_lan_do_duoi_10s_khong_du_cuu_cong_cham(tmp_path):
    _cay(tmp_path, (("", 600),))
    so = {K: {"giay": 30, "trang_thai": "dat"}}
    _ghi(tmp_path, [_rec(30), _rec(30, lan=2), _rec(5, lan=3)])
    assert _loi(tmp_path, so) == []  # trung vị 30
    _ghi(tmp_path, [_rec(30), _rec(5, lan=2), _rec(5, lan=3)])
    assert len(_loi(tmp_path, so)) == 1  # trung vị 5 s < 10 s


# ---- 4: mã thoát khi dựng lỗi; đồng hồ tường gồm dựng sẵn; trượt trần ----
def _sach(tmp, monkeypatch, ma=0, giay_dung=0, giay_cong=0):
    if not (tmp / "kiem").exists():
        _cay_dung(tmp)
    nhat = _cargo_gia(tmp, monkeypatch, ma=ma, giay=giay_dung)
    monkeypatch.setenv("XUONG_KIEM_EXE", str(exe_gia(tmp, giay_cong)))
    monkeypatch.setattr(cong_tong.phu_san_pham, "toan_du_an", lambda g: [])  # trung hoà mọi thứ khác để mã thoát chỉ phụ thuộc phần đang thử
    monkeypatch.setattr(cong_tong, "loi_khung", lambda *a: [])
    monkeypatch.setattr(cong_tong, "_loi_tang", lambda g: ({}, [], {}, []))
    return nhat


def _chay(tmp, tran=None, monkeypatch=None):
    if tran:
        monkeypatch.setattr(cong_tong, "TRAN_GIAY", tran)
    return cong_tong.main(["--goc", str(tmp), "--ra", str(tmp / "ra")])


def test_dung_loi_thi_ma_cuoi_khac_0_du_moi_cong_dat(tmp_path, monkeypatch):
    _sach(tmp_path, monkeypatch)
    assert _chay(tmp_path) == 0  # đối chứng: dựng ổn, mọi cổng đạt
    (tmp_path / "ra").rename(tmp_path / "ra0")
    _cargo_gia(tmp_path, monkeypatch, ma=101)
    assert _chay(tmp_path) == 1


def test_gio_tuong_gom_dung_san_va_dung_cham_thi_truot_tran(tmp_path, monkeypatch, capsys):
    _sach(tmp_path, monkeypatch, giay_dung=2, giay_cong=1)
    assert _chay(tmp_path) == 0
    d = json.loads((tmp_path / "ra/tong.json").read_text(encoding="utf-8"))
    assert d["dung_san_giay"] >= 2 and d["giay_tuong"] >= d["dung_san_giay"] + 0.9  # tường = dựng + cổng, không chỉ lớn hơn dựng
    (tmp_path / "ra").rename(tmp_path / "ra0")
    _sach(tmp_path, monkeypatch, giay_dung=3, giay_cong=3)
    capsys.readouterr()
    assert _chay(tmp_path, 4, monkeypatch) == 1  # dựng 3 s + cổng 3 s > trần 4 s
    assert "TRƯỢT TRẦN" in capsys.readouterr().out


def test_moi_cong_dat_nhung_tuong_vuot_tran_thi_ma_khac_0(tmp_path, monkeypatch, capsys):
    """Bắt đột biến `trong_tran = True`: cổng đều đạt trong quỹ, nhưng đồng hồ tường của lượt (dựng sẵn ngủ 2,5 s, tự báo 0 s) > trần 2 s."""
    _sach(tmp_path, monkeypatch)
    import time
    monkeypatch.setattr(cong_tong.cong_tong_dung, "dung_san", lambda *a: time.sleep(2.5) or {"giay": 0, "so_lenh": 0, "loi": [], "khong_duoc": [], "bi_loai": []})
    assert _chay(tmp_path, 60, monkeypatch) == 0  # đối chứng: trần rộng thì đạt
    (tmp_path / "ra").rename(tmp_path / "ra0")
    capsys.readouterr()
    assert _chay(tmp_path, 2, monkeypatch) == 1
    o = capsys.readouterr().out
    assert "TRƯỢT TRẦN" in o and "DO tong_cong_khong_dat=0" in o


# ---- 5: bảng script cargo, cargo doc, utf-8, ----
def test_script_python_khong_goi_cargo_khong_bi_bao_nham():
    ld = cong_tong_dung.lenh_dung
    for sub in (["huong-dan"], ["san-pham", "XUAT-7.1"], ["golden-xuat"]):
        assert ld(["python", "-I", "kiem/phu_cong.py", *sub], GOC) == ([], None), sub
    assert ld(["python", "-I", "kiem/cong_tong.py", "--khung"], GOC) == ([], None)
    assert ld(["python", "-I", "kiem/phu_cong.py", "quan-ao"], GOC) == ([["cargo", "test", "--offline", "-p", "xuong-glb", "--test", "doc_quan_ao", "--no-run"]], None)
    assert ld(["python", "-I", "kiem/doc_dac_py.py"], GOC)[1]  # script khác có chữ cargo: vẫn không dựng sẵn được


def test_cargo_doc_duoc_liet_ke_khong_dung_san_duoc():
    d, ly = cong_tong_dung.lenh_dung(["cmd", "/C", "cargo doc -p x --no-deps"], GOC)
    assert d == [] and "cargo doc" in ly
    assert "cargo doc" in cong_tong_dung.lenh_dung(["cmd", "/C", "cargo test -p x --doc && cargo doc -p x"], GOC)[1]


def test_in_ke_hoach_chuyen_huong_khong_loi_unicode():
    env = {**os.environ, "PYTHONIOENCODING": "cp1252", "PYTHONUTF8": "0"}
    r = subprocess.run([sys.executable, "-I", str(GOC / "kiem/cong_tong_dung.py"), "nhanh", "kiem"], cwd=GOC, env=env, capture_output=True)
    assert r.returncode == 0 and "UnicodeEncodeError" not in r.stderr.decode("utf-8", "replace")


# ---- 7: CHO_PHEP: lệnh -p xuong-vrm bị loại, không bao giờ chạy ----
def _toml_vrm(tmp, lenh):
    mini = tmp / "kiem/cong"
    mini.mkdir(parents=True, exist_ok=True)
    (mini / "xuat.toml").write_text(f'[[cong]]\nid = "XUAT-0.1"\nlenh = {json.dumps(lenh)}\ndoc = "ma_thoat"\n', encoding="utf-8")


def test_lenh_xuong_vrm_bi_loai_khong_goi_cargo(tmp_path, monkeypatch, capsys):
    _cay_dung(tmp_path)
    _toml_vrm(tmp_path, ["cargo", "test", "-p", "a", "-p", "xuong-vrm", "--test", "t"])  # gộp nhiều -p dính xuong-vrm: loại cả lệnh
    nhat = _cargo_gia(tmp_path, monkeypatch)
    r = cong_tong_dung.dung_san(tmp_path, ["xuat"], "nhanh", None)
    assert not nhat.exists() and r["so_lenh"] == 0 and r["bi_loai"] == [("cargo test -p a -p xuong-vrm --no-run --test t", "chờ phép người dùng")]
    cong_tong_dung.in_dung_san(r)
    assert "BỊ LOẠI (không chạy): cargo test -p a -p xuong-vrm" in capsys.readouterr().out
    _toml_vrm(tmp_path, ["python", "-I", "kiem/do/lay_do.py", "xuong-vrm", "bo_vrm", "t", "t"])
    assert len(cong_tong_dung.dung_san(tmp_path, ["xuat"], "nhanh", None)["bi_loai"]) == 1 and not nhat.exists()


def test_luot_that_in_do_bi_loai_va_ghi_tong_json(tmp_path, monkeypatch, capsys):
    _cay_dung(tmp_path)
    _toml_vrm(tmp_path, ["cargo", "test", "-p", "xuong-vrm", "--lib"])
    nhat = _cargo_gia(tmp_path, monkeypatch)
    monkeypatch.setenv("XUONG_KIEM_EXE", str(exe_gia(tmp_path, 0)))
    cong_tong.main(["--goc", str(tmp_path), "--ra", str(tmp_path / "ra")])
    assert not nhat.exists() and "DO tong_dung_san_bi_loai=1" in capsys.readouterr().out
    assert json.loads((tmp_path / "ra/tong.json").read_text(encoding="utf-8"))["dung_san_bi_loai"] == ["cargo test -p xuong-vrm --no-run --lib"]


def test_moi_dang_viet_xuong_vrm_deu_bi_loai_xuong_kiem_vrm_khong():
    c = ["cargo", "test", "-p", "xuong-glb"]
    lot = [["-p=xuong-vrm"], ["--package=xuong-vrm"], ["-pxuong-vrm"], ["-p", "xuong-vrm@0.1.0"], ["-p", "xuong-vrm:0.1.0"], ["-p", "xuong-v*"],
           ["-p", "path+file:///D:/x/crates/xuong-vrm#0.1.0"], ["--manifest-path", "crates/xuong-vrm/Cargo.toml"], ["--manifest-path=crates\\xuong-vrm\\Cargo.toml"], ["-p", "xuong_vrm"]]
    chay, loai = cong_tong_dung.chia_loai([c + x for x in lot] + [c + ["-p", "xuong-kiem-vrm"], c + ["--test", "bo_vrm"]])
    assert len(loai) == len(lot) and chay == [c + ["-p", "xuong-kiem-vrm"], c + ["--test", "bo_vrm"]]


# ---- 6: tên --ra ----
def test_do_cong_ten_ra_sai_thi_bao_loi_khong_do(tmp_path, monkeypatch, capsys):
    (tmp_path / "kiem/cong").mkdir(parents=True)
    goi = []
    monkeypatch.setattr(do_cong, "do_mot", lambda *a: goi.append(a))
    for ten in ("do_lai_zzz.json", "do_lai_2099-13-45.json", "ket_qua.json"):
        assert do_cong.main(["--goc", str(tmp_path), "--ra", str(tmp_path / ten), "--cho", "0", "xuat:XUAT-1.1"]) == 1
        assert not (tmp_path / ten).exists()
    assert goi == [] and "LOI --ra" in capsys.readouterr().out
