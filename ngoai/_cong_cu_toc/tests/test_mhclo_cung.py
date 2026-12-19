"""Test G-7 (mhclo_cung) bang du lieu gia. Chay: python -m pytest -q -p no:cacheprovider (trong ngoai/_cong_cu_toc)."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import mhclo  # noqa: E402
import mhclo_cung as mc  # noqa: E402

TS_1 = {"x": (3, 4, 1.0), "y": (3, 4, 1.0), "z": (3, 4, 1.0)}  # base[3], base[4] cach 1 theo moi truc -> D = 1


def thân(dich=0.0):
    b = [[0, 0, 0], [1, 0, 0], [0, 1, 0], [0, 0, 0], [1, 1, 1]] + [[i * .1, i * .2, i * .3] for i in range(5)]
    b[0][0] += dich
    b[1][1] += dich
    b[2][2] += dich
    return [tuple(float(c) for c in v) for v in b]


def tao_refs(n, rng, cung=True):
    """n dong 9 so, cung bo ba (0,1,2), trong so ngoai suy (tong 1, |w| lon)."""
    refs = []
    for _ in range(n):
        w = rng.uniform(-3, 4, 2)
        w = [w[0], w[1], 1 - w.sum()]
        o = rng.uniform(-.2, .2, 3)
        refs.append([0, 1, 2] + w + list(o))
    return refs


def dung_tac_gia(refs, A, ti=1.0):
    return [tuple(np.array(r[3:6]) @ np.array(A) + np.array(r[6:9]) * ti) for r in refs]


def test_nhom_mem_trung_tung_bit():
    rng = np.random.default_rng(1)
    refs = tao_refs(50, rng)  # nho hon N_NHOM_MIN -> mem
    base = thân(0.05)
    pos = [(0.0, 0.0, 0.0)] * 50
    vt, tin = mc.dung_vi_tri_cung(base, TS_1, refs, pos)
    assert vt == mhclo.dung_vi_tri(base, TS_1, refs) and tin == []


def test_nhom_noi_suy_lon_van_mem():
    rng = np.random.default_rng(2)
    refs = [[0, 1, 2, .2, .3, .5, 0, 0, 0] for _ in range(800)]  # L1 = 1: khong ngoai suy
    pos = [(0.0, 0.0, 0.0)] * 800
    vt, tin = mc.dung_vi_tri_cung(thân(0.05), TS_1, refs, pos)
    assert tin == [] and vt == mhclo.dung_vi_tri(thân(0.05), TS_1, refs)


def test_cung_than_bang_than_tac_gia_ra_dung_P():
    rng = np.random.default_rng(3)
    refs = tao_refs(800, rng)
    base = thân()
    P = dung_tac_gia(refs, base[:3])
    vt, tin = mc.dung_vi_tri_cung(base, TS_1, refs, P)
    assert np.abs(np.array(vt) - np.array(P)).max() < 1e-9 and "giu nguyen" in tin[0]


def test_cung_neo_xe_dich_hinh_ra_la_D_nhan_hinh_tac_gia():
    rng = np.random.default_rng(4)
    refs = tao_refs(800, rng)
    tg, base = thân(), thân(0.08)   # 3 neo tren base bi xe dich cuc bo so voi than tac gia
    P = np.array(dung_tac_gia(refs, tg[:3]))
    ts = {"x": (3, 4, 1 / 1.1), "y": (3, 4, 1 / 1.2), "z": (3, 4, 1 / 1.3)}  # D = (1.1, 1.2, 1.3)
    vt, tin = mc.dung_vi_tri_cung(base, ts, refs, [tuple(p) for p in P])
    Q, D = np.array(vt), np.array([1.1, 1.2, 1.3])
    assert "CUNG" in tin[0]
    Bc, Ac = np.mean(base[:3], 0), np.mean(tg[:3], 0)
    assert np.abs(Q - (Bc + (P - Ac) * D)).max() < 1e-9
    assert np.abs((Q - Q.mean(0)) - (P - P.mean(0)) * D).max() < 1e-9   # hinh = D.hinh tac gia
    cu = np.array(mhclo.dung_vi_tri(base, ts, refs))                    # cong thuc cu: meo theo ngoai suy
    assert np.abs((cu - cu.mean(0)) - (P - P.mean(0)) * D).max() > 0.05


def test_obj_khong_khop_di_duong_cu_va_canh_bao():
    rng = np.random.default_rng(5)
    refs = tao_refs(800, rng)
    base = thân(0.08)
    P = np.array(dung_tac_gia(refs, thân()[:3])) + rng.normal(0, .05, (800, 3))
    vt, tin = mc.dung_vi_tri_cung(base, TS_1, refs, [tuple(p) for p in P])
    assert vt == mhclo.dung_vi_tri(base, TS_1, refs) and "CANH BAO" in tin[0]
