"""Mẫu đơn vị `bo_xuong/_dong_xoay.py`: hằng TRUOC/TRAI/LEN, don_vi, huong, truc_gap, q_truc, chi_so, dau_nghi,
xoay_the_gioi, delta_cha, dat_delta, dat_tinh_tien_tg. (ik_hai_doan ở `_sinh_dong_ik.py`.)

    ca_xoay(rng) -> (vao, ra, mo_ta_them, bao)
"""
from __future__ import annotations

import numpy as np

import _sinh_dong_chung as c
import chung
from bo_xuong import _dong_xoay as X
from bo_xuong.kieu import chuyen_dong_nghi

D = chung.doi_truc_diem


def _vecto(rng, vao, ra):
    v = rng.normal(size=(300, 3)) * rng.choice([1.0, 1e-3, 1e-10, 0.0], (300, 1), p=[0.85, 0.05, 0.05, 0.05])
    du = rng.normal(size=3)
    vao.update({"don_vi.v": D(v), "don_vi.py.v": v, "don_vi.du_phong": D(du), "don_vi.py.du_phong": du})
    r1, r2 = X.don_vi(v), X.don_vi(v, du)
    lech = max(np.abs(X.don_vi(D(v)) - D(r1)).max(), np.abs(X.don_vi(D(v), D(du)) - D(r2)).max())
    ra.update({"don_vi.khong_du_phong": D(r1), "don_vi.co_du_phong": D(r2), "don_vi.py.khong_du_phong": r1,
               "don_vi.py.co_du_phong": r2})
    a, b = rng.normal(size=(200, 3)), rng.normal(size=(200, 3))
    vao.update({"huong.a": D(a), "huong.b": D(b), "huong.py.a": a, "huong.py.b": b})
    ra.update({"huong.ket_qua": D(X.huong(a, b)), "huong.py.ket_qua": X.huong(a, b)})
    d, toi = rng.normal(size=(200, 3)), rng.normal(size=(200, 3))
    toi[:20] = d[:20] * rng.uniform(-2, 2, (20, 1)) + 1e-9 * rng.normal(size=(20, 3))   # song song → lỗi
    kq, loi = np.full((200, 3), np.nan), np.zeros(200, bool)
    for i in range(200):
        try:
            kq[i] = X.truc_gap(d[i], toi[i])
        except ValueError:
            loi[i] = True
    vao.update({"truc_gap.d": D(d), "truc_gap.toi": D(toi), "truc_gap.py.d": d, "truc_gap.py.toi": toi})
    ra.update({"truc_gap.truc": D(kq), "truc_gap.py.truc": kq, "truc_gap.la_loi": loi})
    truc, goc = rng.normal(size=(200, 3)), rng.uniform(-4, 4, 200)
    goc[:5] = [0.0, 1e-13, -1e-13, np.pi, -np.pi]
    q = np.array([X.q_truc(truc[i], goc[i]) for i in range(200)])
    qm = X.q_truc(truc[0], goc[:50])
    vao.update({"q_truc.truc": D(truc), "q_truc.py.truc": truc, "q_truc.goc": goc})
    ra.update({"q_truc.q": chung.doi_truc_quat(q), "q_truc.py.q": q, "q_truc.mang.q": chung.doi_truc_quat(qm),
               "q_truc.py.mang.q": qm})
    return lech


def _tren_khung(rng, ten_khung, vao, ra, bao):
    """xoay_the_gioi / delta_cha / dat_delta / dat_tinh_tien_tg trên một khung giả, F = 6 khung hình."""
    k, F, p = c.tao_khung(ten_khung), 6, ten_khung + "."
    B = k.so_xuong
    vao.update(c.vao_khung(k, p + "khung", ten_khung))
    ten_vrm = list(k.ten_vrm)
    vao[p + "chi_so.ten_vrm"] = ten_vrm + ["khongCo"]
    ra[p + "chi_so.ket_qua"] = np.array([X.chi_so(k, t) for t in ten_vrm] + [-1], np.int32)
    ra[p + "dau_nghi"] = D(np.array([X.dau_nghi(k, t) for t in ten_vrm]))
    # xoay_the_gioi: mỗi xương một quat thế giới (F,4) ngẫu nhiên, gọi theo chỉ số
    qtg = np.stack([c.q_ngau_nhien(rng, F, 1.2) for _ in range(B)], 1)        # (F,B,4)
    cd = chuyen_dong_nghi(k, F)
    for b in range(B):
        X.xoay_the_gioi(k, cd, None, b, qtg[:, b])
    vao[p + "xoay_the_gioi.q_tg"], vao[p + "xoay_the_gioi.py.q_tg"] = chung.doi_truc_quat(qtg), qtg
    ra.update(c.ra_cd(k, cd, p + "xoay_the_gioi", bao))
    c.kiem_fk(vao, p + "khung", ra, p + "xoay_the_gioi", bao)
    # delta_cha: trên chính cd vừa xoay, cho mọi xương
    Dc = np.stack([X.delta_cha(k, cd, b) for b in range(B)], 1)              # (F,B,3,3)
    ra[p + "delta_cha.D"], ra[p + "delta_cha.py.D"] = c.D_gltf(Dc), Dc
    # dat_delta: đặt lần lượt vài xương (cha trước con) về độ lệch thế giới ngẫu nhiên, cha đang xoay
    ds = sorted(rng.choice(np.arange(1, B), 8, replace=False).tolist())
    Dm = np.stack([X.q_thanh_ma_tran(c.q_ngau_nhien(rng, F, 2.5)) for _ in ds], 1)   # (F,8,3,3)
    vao.update(c.cd_vao(k, cd, p + "dat_delta.cd_truoc"))
    for j, b in enumerate(ds):
        X.dat_delta(k, cd, b, Dm[:, j])
    vao.update({p + "dat_delta.xuong": np.array(ds, np.int32), p + "dat_delta.D": c.D_gltf(Dm),
                p + "dat_delta.py.D": Dm})
    ra.update(c.ra_cd(k, cd, p + "dat_delta", bao))
    c.kiem_fk(vao, p + "khung", ra, p + "dat_delta", bao)
    # dat_tinh_tien_tg: trên khung nghỉ (tổ tiên đứng yên) cho gốc, hips và một xương sâu
    cd = chuyen_dong_nghi(k, F)
    ds = [0, X.chi_so(k, "hips"), X.chi_so(k, "leftLowerLeg")]
    v = rng.normal(0, 0.05, (F, len(ds), 3))
    for j, b in enumerate(ds):
        X.dat_tinh_tien_tg(k, cd, b, v[:, j])
    vao.update({p + "dat_tinh_tien_tg.xuong": np.array(ds, np.int32), p + "dat_tinh_tien_tg.v": D(v),
                p + "dat_tinh_tien_tg.py.v": v})
    ra.update(c.ra_cd(k, cd, p + "dat_tinh_tien_tg", bao))
    c.kiem_fk(vao, p + "khung", ra, p + "dat_tinh_tien_tg", bao)


def ca_xoay(rng):
    vao, ra, bao = {}, {}, []
    lech = _vecto(rng, vao, ra)
    if lech > 1e-12:
        raise RuntimeError(f"don_vi không bất biến đổi trục: {lech}")
    ra.update({"TRUOC": D(X.TRUOC), "TRAI": D(X.TRAI), "LEN": D(X.LEN), "py.TRUOC": X.TRUOC, "py.TRAI": X.TRAI,
               "py.LEN": X.LEN})
    for ten in ("h0_ngon", "h1_ngon", "h0_thieu"):
        _tren_khung(rng, ten, vao, ra, bao)
    return vao, ra, dict(tam=False, ghi_chu="hàm của bo_xuong/_dong_xoay.py; tiền tố <khung>. = khung giả"), bao
