"""Hai lệnh qua `chay.main` trên nhân vật giả của newcharmorph (nhanh); một test trên bộ Antonia E thật (skip nếu thiếu)."""
import json
import os

import numpy as np
import pytest

import chay
import hc_nhan_vat


def _thanh_gia():
    nv, _ = hc_nhan_vat.nap("gia")
    b = nv.thanh
    return nv, b.ten[0], float(b.lon_nhat[0])


def test_thanh_ghi_json_va_loc(tmp_path, capsys):
    nv, ten, _ = _thanh_gia()
    ra = tmp_path / "ds.json"
    assert chay.main(["thanh", "--ra", str(ra), "--du_lieu", "gia"]) == 0
    du = json.loads(ra.read_text(encoding="utf-8"))
    assert du["so_thanh"] == len(nv.thanh.ten) == len(du["thanh"])
    assert set(du["thanh"][0]) == {"ten", "nho_nhat", "lon_nhat", "mac_dinh", "nhom", "nguon"}
    assert f"so_thanh: {len(nv.thanh.ten)}" in capsys.readouterr().out
    assert chay.main(["thanh", "--ra", str(ra), "--du_lieu", "gia", "--loc", ten.upper()]) == 0
    loc = json.loads(ra.read_text(encoding="utf-8"))["thanh"]
    assert loc and all(ten.lower() in t["ten"].lower() for t in loc)


def test_sinh_glb_doc_lai_duoc(tmp_path, capsys):
    from nguoi3d.xuat import doc_glb, doc_glb_tho
    nv, ten, lon = _thanh_gia()
    a, b, bc = tmp_path / "a.glb", tmp_path / "b.glb", tmp_path / "bc.json"
    assert chay.main(["sinh", "--ra", str(a), "--du_lieu", "gia", "--tham_so", "-"]) == 0
    assert chay.main(["sinh", "--ra", str(b), "--du_lieu", "gia", "--tham_so", f"{ten}={lon}",
                      "--bao_cao", str(bc)]) == 0
    assert f"so_dinh: {nv.n_dinh}" in capsys.readouterr().out
    gltf, _ = doc_glb_tho(str(a))
    assert set(gltf["meshes"][0]["primitives"][0]["attributes"]) == {"POSITION", "NORMAL"}
    va, ta = doc_glb(str(a))                      # đọc lại về hệ Z lên của gói
    vb, _ = doc_glb(str(b))
    assert va.shape == (nv.n_dinh, 3) and np.array_equal(ta, nv.tam)
    assert np.allclose(va, nv.nen[nv.kieu_mac_dinh], atol=1e-6)      # không chỉnh gì = nền của gói
    assert np.abs(vb - va).max() > 1e-4
    bao = json.loads(bc.read_text(encoding="utf-8"))
    assert bao["so_dinh"] == nv.n_dinh and bao["so_mat"] == len(nv.tam) and bao["thanh_da_ap"] == {ten: lon}


def test_ten_thanh_sai_thoat_ma_2(tmp_path, capsys):
    ra = tmp_path / "x.glb"
    assert chay.main(["sinh", "--ra", str(ra), "--du_lieu", "gia", "--tham_so", "khong co thanh nay=1"]) == 2
    loi = capsys.readouterr().err
    assert "khong co thanh nay" in loi and 1 <= len([d for d in loi.splitlines() if d.startswith("  ")]) <= 5
    assert not ra.exists()
    assert chay.main(["sinh", "--ra", str(ra), "--du_lieu", "gia", "--tham_so", "thieu dau bang"]) == 2
    assert chay.main(["sinh", "--ra", str(ra), "--du_lieu", str(tmp_path / "khong_co.npz")]) == 2


def test_antonia_e_that(tmp_path):
    if not os.path.isfile(hc_nhan_vat.tep_mac_dinh()):
        pytest.skip("thiếu newcharmorph/du_lieu/antonia_e.npz")
    from nguoi3d.xuat import doc_glb
    a, b = tmp_path / "a.glb", tmp_path / "b.glb"
    assert chay.main(["sinh", "--ra", str(a)]) == 0
    assert chay.main(["sinh", "--ra", str(b), "--tham_so", "Breast big=1;Waist narrow=1"]) == 0
    va, ta = doc_glb(str(a))
    vb, _ = doc_glb(str(b))
    assert va.shape == (36030, 3) and len(ta) == 71980
    assert 1.5 < float(np.ptp(va[:, 2])) < 2.0
    assert np.linalg.norm(vb - va, axis=1).max() > 1e-3
