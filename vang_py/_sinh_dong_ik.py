"""Mẫu đơn vị: `_dong_xoay.ik_hai_doan` (1000 ca) và `_dong_chan.quy_dao_buoc`, `_dong_chan.noi_muot`.

    ca_ik(rng) / ca_buoc(rng) -> (vao, ra, mo_ta_them, bao)
"""
from __future__ import annotations

import numpy as np

import _sinh_dong_chung as c
import chung
from bo_xuong import _dong_chan as CH
from bo_xuong import _dong_xoay as X

D = chung.doi_truc_diem
LOAI_IK = ("trong_tam", "xa", "gan", "sat_xa", "sat_gan", "trung_goc", "gap_song_song", "gap_khong")


def _ik_dau_vao(rng, n=1000):
    goc = rng.normal(0, 0.5, (n, 3))
    dai1, dai2 = rng.uniform(0.1, 0.5, n), rng.uniform(0.1, 0.5, n)
    e = rng.normal(size=(n, 3))
    e /= np.linalg.norm(e, axis=1, keepdims=True)
    loai = rng.choice(len(LOAI_IK), n, p=[0.5, 0.1, 0.1, 0.08, 0.08, 0.04, 0.05, 0.05])
    tong, hieu = dai1 + dai2, np.abs(dai1 - dai2)
    kc = rng.uniform(hieu, tong)
    kc = np.where(loai == 1, tong * rng.uniform(1.0, 2.0, n), kc)
    kc = np.where(loai == 2, hieu * rng.uniform(0.0, 1.0, n), kc)
    kc = np.where(loai == 3, tong * (1 + rng.choice([-1e-5, -1e-6, -1e-7, 0, 1e-7, 1e-6], n)), kc)
    kc = np.where(loai == 4, hieu + tong * rng.choice([-1e-6, 0, 1e-7, 1e-6, 1e-5], n), kc)
    kc = np.where(loai == 5, 0.0, kc)
    dich = goc + e * kc[:, None]
    hg = rng.normal(size=(n, 3))
    hg = np.where((loai == 6)[:, None], e * rng.uniform(-2, 2, (n, 1)), hg)
    hg = np.where((loai == 7)[:, None], 0.0, hg)
    return goc, dich, dai1, dai2, hg, loai.astype(np.int32)


def ca_ik(rng):
    goc, dich, dai1, dai2, hg, loai = _ik_dau_vao(rng)
    n = len(goc)
    d1, d2, d1g, d2g = (np.zeros((n, 3)) for _ in range(4))
    for i in range(n):
        d1[i], d2[i] = X.ik_hai_doan(goc[i], dich[i], dai1[i], dai2[i], hg[i])
    giua = goc + dai1[:, None] * d1
    mut = giua + dai2[:, None] * d2
    vao = {"goc": D(goc), "dich": D(dich), "dai1": dai1, "dai2": dai2, "huong_gap": D(hg), "du": np.float64(1e-6),
           "loai": loai, "ten_loai": list(LOAI_IK), "py.goc": goc, "py.dich": dich, "py.huong_gap": hg}
    ra = {"d1": D(d1), "d2": D(d2), "giua": D(giua), "mut": D(mut), "cach_dich": np.linalg.norm(mut - dich, axis=1),
          "py.d1": d1, "py.d2": d2}
    # vector hoá (một lời gọi cho cả mảng) phải trùng từng ca
    v1, v2 = X.ik_hai_doan(goc[:50], dich[:50], 0.3, 0.25, hg[:50])
    w1 = np.array([X.ik_hai_doan(goc[i], dich[i], 0.3, 0.25, hg[i])[0] for i in range(50)])
    bao = [f"  ik vector hoá vs từng ca: {np.abs(v1 - w1).max():.3g}"]
    c.lech("ik vector hoá", v1, w1)
    ghi = ("ik_hai_doan(goc, dich, dai1, dai2, huong_gap) du=1e-6 mặc định, gọi từng ca; cach_dich = ‖mut − dich‖ "
           "(suy ra, không phải đầu ra Python); loai = chỉ số vào ten_loai; ca trung_goc dùng nhánh dự phòng −LEN")
    return vao, ra, dict(tam=False, ghi_chu=ghi), bao


BUOC = {   # tham số quy_dao_buoc; r_got lấy từ khung giả (gót − mũi lúc nghỉ, hệ Python)
    "p_di_bo": ("h0_ngon", "left", dict(sai_buoc=0.65, ti_le_cham=0.53, truoc=0.33, phang=0.30, dap_got=0.09)),
    "p_mac_dinh": ("h1_ngon", "right", dict(sai_buoc=0.55)),
    "p_khac": ("h0_thieu", "left", dict(sai_buoc=0.75, ti_le_cham=0.6, truoc=0.25, phang=0.2, dap_got=0.12,
                                        nhac=0.04, goc_nhon=50.0, goc_ngua=20.0, tha_ngon=0.5)),
    "p_ngan": ("h0_khong", "right", dict(sai_buoc=0.4, ti_le_cham=0.5, dap_got=0.05, goc_ngua=10.0)),
}


def ca_buoc(rng):
    vao, ra = {}, {}
    u = np.arange(1000) / 1000.0
    u_ngoai = np.linspace(-1.5, 2.5, 1000)
    vao["u"], vao["u_ngoai"] = u, u_ngoai
    for ten, (kh, ben, ts) in BUOC.items():
        k = c.tao_khung(kh)
        r_got = CH.diem_de(k, ben)["got"][1] - CH.mui_nghi(k, ben)
        p = f"quy_dao_buoc.{ten}."
        vao.update({p + "r_got": D(r_got), p + "py.r_got": r_got, p + "khung": kh, p + "ben": ben})
        vao.update({p + "ts." + kk: np.float64(v) for kk, v in ts.items()})
        for ten_u, uu in (("", u), ("ngoai.", u_ngoai)):
            tien, ho, goc, bam = CH.quy_dao_buoc(uu, ts["sai_buoc"], r_got,
                                                 **{kk: v for kk, v in ts.items() if kk != "sai_buoc"})
            ra.update({p + ten_u + "tien": tien, p + ten_u + "ho": ho, p + ten_u + "goc": goc, p + ten_u + "bam": bam})
        t2 = CH.quy_dao_buoc(u, ts["sai_buoc"], chung.doi_truc_nguoc_diem(D(r_got)),   # khứ hồi đổi trục
                             **{kk: v for kk, v in ts.items() if kk != "sai_buoc"})[0]
        c.lech("quy_dao_buoc tái lập", t2, ra[p + "tien"])
    for j in range(6):                                      # noi_muot: mốc ngẫu nhiên tăng dần, u có ngoài khoảng
        m = int(rng.integers(2, 8))
        ku = np.sort(rng.uniform(-1, 2, m))
        if j == 0:
            ku = np.array([0.0, 0.3, 0.53, 0.65, 1.0])
            m = 5
        kv = rng.normal(size=m)
        uu = np.concatenate([np.linspace(ku[0] - 0.5, ku[-1] + 0.5, 400), ku])
        p = f"noi_muot.ca{j}."
        vao.update({p + "u": uu, p + "khoa_u": ku, p + "khoa_v": kv})
        ra[p + "v"] = CH.noi_muot(uu, ku, kv)
    ghi = ("quy_dao_buoc(u, sai_buoc, r_got, **ts): tien/ho/goc/bam là VÔ HƯỚNG (theo TRUOC/LEN) nên giống nhau ở "
           "hai hệ; r_got đổi trục. noi_muot thuần vô hướng.")
    return vao, ra, dict(tam=False, ghi_chu=ghi), []
