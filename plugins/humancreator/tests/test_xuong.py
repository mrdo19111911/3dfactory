"""Bảng xương gửi sang BoneDry: chỉ gồm xương BoneDry điều khiển, cha đứng trước con, mã viết ra đúng dạng."""
import numpy as np

import hc_xuong


def test_moi_xuong_deu_duoc_bonedry_dieu_khien():
    # xương nhãn lạ sẽ đứng yên trong không gian khi nhân vật đi → da dãn như cao su
    assert {x[4] for x in hc_xuong.BANG} <= hc_xuong.NHAN_DUOC_DIEU_KHIEN


def test_cha_dung_truoc_con_va_ten_khong_trung():
    da_co = set()
    for ten, cha, *_ in hc_xuong.BANG:
        assert cha is None or cha in da_co
        assert ten not in da_co
        da_co.add(ten)


def test_doi_he_truc():
    # hệ của gói: mặt −y, trái +x → BoneDry: mặt +x, trái +y, z giữ nguyên
    assert np.allclose(hc_xuong.sang_bonedry(np.array([0.0, -1.0, 0.0])), [1, 0, 0])
    assert np.allclose(hc_xuong.sang_bonedry(np.array([1.0, 0.0, 2.0])), [0, 1, 2])


def test_ma_bonedry():
    ds = [("pelvis", None, np.zeros(3), np.array([0, 0, 0.1]), "pelvis"),
          ("spine", "pelvis", np.array([0, 0, 0.1]), np.array([0, 0, 0.2]), "spine")]
    ma = hc_xuong.ma_bonedry(ds, "walk_cycle()")
    assert 'asm = load("-")' in ma and 'bone("spine", parent="pelvis"' in ma
    assert ma.count("bone(") == 2 and ma.rstrip().endswith("| walk_cycle()")
