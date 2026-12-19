"""Test trình đo do_cong.py bằng exe giả (không cargo, không đo thật). Chạy (cwd = xuong/): python -m pytest -q -p no:cacheprovider kiem/test_do_cong.py"""
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import cong_tong_do  # noqa: E402
import do_cong  # noqa: E402


def _cay(tmp, monkeypatch, giay_ngu=0, ma=0, trang_thai="dat", han=600):
    (tmp / "kiem/cong").mkdir(parents=True)
    (tmp / "kiem/so_do_tang").mkdir(parents=True)
    (tmp / "kiem/cong/xuat.toml").write_text(f'[[cong]]\nid = "XUAT-1.1"\nlenh = ["x"]\nqua_gio_giay = {han}\n', encoding="utf-8")
    exe = tmp / "xk.bat"
    exe.write_text(f'@echo off\nping -n {giay_ngu + 1} 127.0.0.1 >nul\necho LOI_STDERR 1>&2\n'
                   f'echo [{{"id":"%~5","mien":"%~3","ten":"","trang_thai":"{trang_thai}","giay":12.5,"ma_thoat":{ma}}}]\nexit /b {ma}\n', encoding="ascii")
    for ten, v in (("dem", 0), ("cpu", 5), ("ds_cargo", [])):
        monkeypatch.setattr(do_cong, ten, lambda v=v: v)
    return exe


def test_ban_ghi_dung_dang_va_doc_duoc_la_sach(tmp_path, monkeypatch):
    exe = _cay(tmp_path, monkeypatch)
    ra = tmp_path / "kiem/so_do_tang/do_lai_2099-12-31.json"
    assert do_cong.main(["--goc", str(tmp_path), "--exe", str(exe), "--ra", str(ra), "--lan", "2", "--cho", "0", "xuat:XUAT-1.1"]) == 0
    d = json.loads(ra.read_text(encoding="utf-8"))
    assert [r["lan"] for r in d] == [1, 2] and d[0]["tran_giay"] == 600 and d[0]["cong"][0]["giay"] == 12.5 and d[0]["sach"] is True and "tep_dau_ra" not in d[0]
    for f in ("gio_do", "giay_tuong", "rc", "cargo_truoc", "tien_trinh_truoc", "tien_trinh_sau", "cpu_truoc", "cpu_sau"):
        assert f in d[0]
    ban, loi = cong_tong_do.doc_do_lai(tmp_path)
    assert not loi and [b["sach"] for b in ban[("xuat", "XUAT-1.1", "")]] == [True, True]  # đủ trường theo doc_do_lai
    do_cong.main(["--goc", str(tmp_path), "--exe", str(exe), "--ra", str(ra), "--lan", "2", "--cho", "0", "xuat:XUAT-1.1"])  # chạy lại: bỏ qua lần đã có
    assert len(json.loads(ra.read_text(encoding="utf-8"))) == 2


def test_lan_truot_luu_toan_bo_dau_ra(tmp_path, monkeypatch):
    exe = _cay(tmp_path, monkeypatch, ma=1, trang_thai="truot")
    ra = tmp_path / "do_lai_2099-12-31.json"
    do_cong.main(["--goc", str(tmp_path), "--exe", str(exe), "--ra", str(ra), "--cho", "0", "xuat:XUAT-1.1"])
    r = json.loads(ra.read_text(encoding="utf-8"))[0]
    t = Path(r["tep_dau_ra"]).read_text(encoding="utf-8")
    assert r["rc"] == 1 and r["cong"][0]["trang_thai"] == "truot" and "LOI_STDERR" in t and "===== STDOUT =====" in t and "XUAT-1.1" in t


def test_qua_gio_ghi_qua_gio_khong_phai_truot_dung_han_toml(tmp_path, monkeypatch):
    exe = _cay(tmp_path, monkeypatch, giay_ngu=5, han=2)
    ra = tmp_path / "do_lai_2099-12-31.json"
    do_cong.main(["--goc", str(tmp_path), "--exe", str(exe), "--ra", str(ra), "--cho", "0", "xuat:XUAT-1.1"])
    r = json.loads(ra.read_text(encoding="utf-8"))[0]
    assert r["qua_gio"] is True and r["cong"] == [] and r["tran_giay"] == 2 and 2 <= r["giay_tuong"] < 5 and Path(r["tep_dau_ra"]).is_file()
