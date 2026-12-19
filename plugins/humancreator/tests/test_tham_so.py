"""Phân tích chuỗi tham số và gợi ý tên thanh (không cần dữ liệu)."""
import pytest

import hc_tham_so as ts


def test_phan_tich_nhieu_muc():
    assert ts.phan_tich("Breast big=1; MR dai than tren = -1.5 ;Waist narrow=0,25;") == {
        "Breast big": 1.0, "MR dai than tren": -1.5, "Waist narrow": 0.25}


@pytest.mark.parametrize("chuoi", [None, "", "  ", "-", " - "])
def test_khong_truyen_gi(chuoi):
    assert ts.phan_tich(chuoi) == {}


def test_ten_co_dau_bang_va_gach_cheo():
    assert ts.phan_tich("MR ngang than duoi 1/5=2;a=b=3") == {"MR ngang than duoi 1/5": 2.0, "a=b": 3.0}


@pytest.mark.parametrize("chuoi", ["Breast big", "=1", "a=x", "a=nan", "a=inf", "a=1;a=2"])
def test_sai_cu_phap(chuoi):
    with pytest.raises(ts.LoiThamSo):
        ts.phan_tich(chuoi)


def test_goi_y_va_kiem_ten():
    ds = ["Breast big", "Breast big left", "Breast small", "Waist narrow", "Eyes big", "Nose long", "Chin wide"]
    assert ts.goi_y("Brest big", ds)[0] == "Breast big"
    assert len(ts.goi_y("Brest big", ds)) == 5
    assert ts.goi_y("waist", ds)[0] == "Waist narrow"
    ts.kiem_ten({"Breast big": 1.0}, ds)
    with pytest.raises(ts.LoiTenThanh) as e:
        ts.kiem_ten({"Breast big": 1.0, "Wast narow": 1.0}, ds)
    assert e.value.ten == "Wast narow" and e.value.goi_y[0] == "Waist narrow"
