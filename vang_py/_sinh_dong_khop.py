"""Mẫu đơn vị `bo_xuong/_dong_khop.py` (CHỐT SAU, API vòng 2): goc_gap, phan_ra, q_gap, q_xoan_ve trên chuỗi ba
xương tổng hợp (chỉ ĐẦU ba xương ảnh hưởng kết quả); thêm goc_dang_nghi (`_dong_thu`) và phan_ra/q_gap trên khung giả.

Ca: LƯỚI gập sẵn {0, 2, 5, 20}° × phía gập sẵn {trước (về `toi`), chéo 45°, NGANG (về f), ngược} × toi {TRUOC, −TRUOC}
× 3 hướng đoạn trên; cộng ca ngẫu nhiên (gập 0–150°, phía bất kỳ, toi ±TRUOC hoặc bất kỳ) và chi thẳng tuyệt đối.
    ca_khop(rng) -> (vao, ra, mo_ta_them, bao)
"""
from __future__ import annotations

import numpy as np

import _sinh_dong_chung as c
import chung
from bo_xuong import _dong_khop as K
from bo_xuong import _dong_thu as TH
from bo_xuong._dong_xoay import TRUOC
from bo_xuong.dong_hoc import khung_xuong_tu_dau_duoi
from bo_xuong.kieu import BoKhung

D, DQ = chung.doi_truc_diem, chung.doi_truc_quat
BA = ("leftUpperArm", "leftLowerArm", "leftHand")
GOC_DICH = np.radians([0.0, 1.0, 10.0, 30.0, 60.0, 90.0, 120.0, 140.0, 150.0, 175.0])
LECH = np.array([1.0, 0.5, 0.0])
LOAI = ("luoi", "ngau_nhien_truoc", "ngau_nhien_toi", "thang")
LUOI_GAP, LUOI_PHIA = np.array([0.0, 2.0, 5.0, 20.0]), np.array([0.0, 45.0, 90.0, 180.0])   # độ
TOL = 1e-9          # cờ sat_bien: đối số arccos sát ±1 → kết quả nhạy √eps ≈ 2e-8


def _chuoi(rng, a, b, c3):
    """BoKhung 3 xương a→b→c3 (đuôi xương cuối kéo dài), roll ngẫu nhiên."""
    duoi = [b, c3, c3 + 0.1 * (c3 - b) / max(np.linalg.norm(c3 - b), 1e-9)]
    nghi = np.stack([khung_xuong_tu_dau_duoi(h, t, rng.normal(size=3)) for h, t in zip((a, b, c3), duoi)])
    dai = np.array([np.linalg.norm(t - h) for h, t in zip((a, b, c3), duoi)])
    return BoKhung(["a", "b", "c"], [-1, 0, 1], nghi, dai, ten_vrm=dict(zip(BA, "abc")))


def _mot_hinh(rng, u, t, g, phia):
    """Đoạn dưới w = cos g·u + sin g·(cos phia·t⊥ + sin phia·f), f = u×t⊥ (= trục gập lý tưởng của phan_ra)."""
    tv = t - (t @ u) * u
    tv /= np.linalg.norm(tv)
    w = np.cos(g) * u + np.sin(g) * (np.cos(phia) * tv + np.sin(phia) * np.cross(u, tv))
    a = rng.normal(0, 0.3, 3)
    b = a + rng.uniform(0.2, 0.4) * u
    return np.stack([a, b, b + rng.uniform(0.2, 0.4) * w])


def _u(rng):
    u = np.array([0, 0, -1.0]) + rng.normal(0, 0.4, 3)
    return u / np.linalg.norm(u)


def _hinh(rng, n_ngau):
    """→ dau (n,3,3), toi (n,3), gap (n,) rad, phia (n,) rad, loai (n,)."""
    ds = []
    for g in LUOI_GAP:
        for ph in LUOI_PHIA:
            for s in (1.0, -1.0):
                for _ in range(3):
                    ds.append((s * TRUOC, np.radians(g), np.radians(ph), 0))
    for _ in range(n_ngau):
        L = int(rng.choice([1, 2, 3], p=[0.6, 0.3, 0.1]))
        t = rng.normal(size=3) if L == 2 else TRUOC * rng.choice([1.0, -1.0])
        g = 0.0 if L == 3 else rng.uniform(0, np.radians(150))
        ds.append((t / np.linalg.norm(t), g, rng.uniform(0, 2 * np.pi), L))
    dau = np.stack([_mot_hinh(rng, _u(rng), t, g, ph) for t, g, ph, _ in ds])
    return (dau, np.array([d[0] for d in ds]), np.array([d[1] for d in ds]), np.array([d[2] for d in ds]),
            np.array([d[3] for d in ds], np.int32))


def _mot(rng, dau, toi, q_tren):
    """Chạy các hàm cho một ca; lỗi (truc_gap song song) → NaN + cờ."""
    k = _chuoi(rng, *dau)
    nG = len(GOC_DICH)
    o = dict(goc_gap=np.nan, f=np.full(3, np.nan), v=np.full(3, np.nan), lam0=np.nan, phi0=np.nan, g0=np.nan,
             q_gap=np.full((len(LECH), nG, 4), np.nan), q_xoan=np.full(4, np.nan), loi=False,
             sat_g0=False, sat_gap=np.zeros((len(LECH), nG), bool))
    o["goc_gap"] = K.goc_gap(k, *BA)
    try:
        o["f"], o["v"], o["lam0"], o["phi0"], o["g0"] = K.phan_ra(k, *BA, toi)
        o["q_gap"] = np.stack([K.q_gap(k, *BA, toi, GOC_DICH, lech=l) for l in LECH])
        o["q_xoan"] = K.q_xoan_ve(k, BA[0], BA[1], o["f"], q_tren, toi)
    except ValueError:
        o["loi"] = True
        return o
    u, w = K._hai_doan(k, *BA)                           # công thức chép lại CHỈ để gắn cờ ô nhạy
    o["sat_g0"] = abs(u @ w) >= 1.0 - TOL
    lam = LECH[:, None] * o["lam0"] * np.minimum(1.0, GOC_DICH[None] / max(o["g0"], 1e-12))
    o["sat_gap"] = np.abs(np.cos(GOC_DICH)[None] / np.cos(lam)) >= 1.0 - TOL
    return o


def _so_bat_bien(st, sg, bao):
    """Chạy thẳng trên glTF phải = đổi trục kết quả Python; ô sát biên so ngưỡng 1e-7, ô khác 1e-9."""
    ok, nhay = ~st["loi"], st["sat_gap"] | st["sat_g0"][:, None, None]
    e_thuong = e_nhay = 0.0
    for f, doi in (("f", D), ("v", D), ("lam0", None), ("phi0", None), ("g0", None), ("q_gap", DQ), ("q_xoan", DQ)):
        e = np.abs((doi(st[f]) if doi else st[f]) - sg[f])[ok]
        if f == "q_gap":
            e = e.max(-1)
            e_nhay = max(e_nhay, float(e.max()))
            e = np.where(nhay[ok], 0.0, e)
        elif f == "g0":
            e_nhay = max(e_nhay, float(e.max()))
            e = np.where(st["sat_g0"][ok], 0.0, e)
        e_thuong = max(e_thuong, float(e.max()))
    bao.append(f"  khop: glTF vs đổi trục: ô thường {e_thuong:.3g}, mọi ô {e_nhay:.3g}; {int(st['loi'].sum())} ca lỗi; "
               f"{int(st['sat_g0'].sum())} ca g0 sát biên, {int(st['sat_gap'].sum())} ô q_gap sát biên")
    c.lech("khop bất biến đổi trục (ô thường)", e_thuong, 0.0, nguong=1e-9)
    c.lech("khop bất biến đổi trục (mọi ô)", e_nhay, 0.0, nguong=1e-7)


def _tren_khung(ra):
    for ten in ("h0_ngon", "h1_ngon", "h0_thieu"):
        kh = c.tao_khung(ten)
        ra[f"goc_dang_nghi.{ten}"] = np.array([TH.goc_dang_nghi(kh, b) for b in ("left", "right")])
        for nhom, ba, t in (("khuyu", ("UpperArm", "LowerArm", "Hand"), TRUOC),
                            ("goi", ("UpperLeg", "LowerLeg", "Foot"), -TRUOC)):
            for b in ("left", "right"):
                ten3, p = [b + x for x in ba], f"khung.{ten}.{nhom}.{b}."
                f, v, lam0, phi0, g0 = K.phan_ra(kh, *ten3, t)
                ra.update({p + "f": D(f), p + "v": D(v), p + "lam0": np.float64(lam0), p + "phi0": np.float64(phi0),
                           p + "g0": np.float64(g0), p + "goc_gap": np.float64(K.goc_gap(kh, *ten3)),
                           p + "q_gap": DQ(np.stack([K.q_gap(kh, *ten3, t, GOC_DICH, lech=l) for l in LECH]))})


def ca_khop(rng, n_ngau=500):
    dau, toi, g, phia, loai = _hinh(rng, n_ngau)
    n = len(dau)
    q_tren = c.q_ngau_nhien(rng, n, np.radians(120))
    q_tren[: n // 4] = [0, 0, 0, 1.0]
    kq = [_mot(rng, dau[i], toi[i], q_tren[i]) for i in range(n)]
    kg = [_mot(rng, D(dau[i]), D(toi[i]), DQ(q_tren[i])) for i in range(n)]      # chạy thẳng trên hệ glTF
    st = {f: np.array([o[f] for o in kq]) for f in kq[0]}
    sg = {f: np.array([o[f] for o in kg]) for f in kg[0]}
    bao = []
    _so_bat_bien(st, sg, bao)
    vao = {"dau_tren": D(dau[:, 0]), "dau_giua": D(dau[:, 1]), "dau_duoi": D(dau[:, 2]), "toi": D(toi),
           "q_tren": DQ(q_tren), "goc_tuyet_doi": GOC_DICH, "lech": LECH, "gap_san_dung": g, "phia_dung": phia,
           "loai": loai, "ten_loai": list(LOAI), "luoi.gap_do": LUOI_GAP, "luoi.phia_do": LUOI_PHIA,
           "py.dau_tren": dau[:, 0], "py.dau_giua": dau[:, 1], "py.dau_duoi": dau[:, 2], "py.toi": toi,
           "py.q_tren": q_tren}
    ra = {"goc_gap": st["goc_gap"], "phan_ra.f": D(st["f"]), "phan_ra.v": D(st["v"]), "phan_ra.lam0": st["lam0"],
          "phan_ra.phi0": st["phi0"], "phan_ra.g0": st["g0"], "phan_ra.sat_bien": st["sat_g0"],
          "q_gap.q": DQ(st["q_gap"]), "q_gap.sat_bien": st["sat_gap"], "q_xoan_ve.q": DQ(st["q_xoan"]),
          "la_loi": st["loi"], "py.phan_ra.f": st["f"], "py.phan_ra.v": st["v"], "py.q_gap.q": st["q_gap"],
          "py.q_xoan_ve.q": st["q_xoan"]}
    _tren_khung(ra)
    ghi = ("chuỗi tổng hợp: chỉ dau_tren/dau_giua/dau_duoi quyết định. 96 ca đầu = LƯỚI: thứ tự gap_do × phia_do × "
           "toi (+TRUOC, −TRUOC) × 3 hướng đoạn trên (phia 0 = về toi, 90 = NGANG về f, 180 = ngược). "
           "q_gap.q (n, lech[1, 0.5, 0], goc_tuyet_doi, 4) = quat THẾ GIỚI cho đoạn giữa; q_xoan_ve(khung, tren, giua, "
           "truc=phan_ra.f, q_tren, toi). sat_bien: đối số arccos |·| ≥ 1−1e-9 (phan_ra.g0 khi chi gần thẳng; "
           "q_gap khi cos a/cos λ ≈ 1) → so ngưỡng 1e-7, ô khác 1e-9. la_loi = Python ném ValueError → NaN. "
           "khung.<k>.<khuyu|goi>.<ben>.* = trên khung giả (toi khuỷu TRUOC, gối −TRUOC); goc_dang_nghi (độ) [left, right]")
    return vao, ra, dict(tam=True, ghi_chu=ghi), bao
