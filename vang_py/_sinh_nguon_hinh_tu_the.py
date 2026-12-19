"""Ca tu_the (NGUON-3.3): khớp (bước 4) + FK quanh khớp đầu (bước 5) + LBS nguồn (bước 6) của
newcharmorph._may_numpy_hinh.TuTheNumpy, hệ Python. Đối chiếu chéo gia.sinh_tham_chieu (P2M numpy thuần).

antonia: lưới nghỉ = MayNumpy(kep=True).dat_tham_so(tham_so_makima_chu_T.json) (dùng gia_tri; meta rỗng, kiểu mặc
định); 6 tư thế: 5 ngẫu nhiên ≤ 40°/xương (cả xương gốc) + chữ T (tu_the của json). gia: lưới nghỉ = 1 bộ ngẫu nhiên,
5 tư thế ngẫu nhiên ≤ 40°.
"""
from __future__ import annotations

import numpy as np

import _sinh_nguon_hinh_chung as c

SO_TU_THE = 5


def _mot_nv(ten, nv, may, rng, goc_them=None):
    """→ (vao, ra, dòng báo cáo) cho một nhân vật đã đặt lưới nghỉ trong `may`."""
    from newcharmorph.gia import sinh_tham_chieu
    tt = may._tu_the
    x = may.luoi_nghi()
    khop = tt.khop(x)
    goc = [c.goc_ngau_nhien(rng, tt.B) for _ in range(SO_TU_THE)] + ([goc_them] if goc_them is not None else [])
    goc = np.array(goc)
    G = np.array([tt.fk(khop, g) for g in goc])
    Y = np.array([tt.lbs(Gi, x) for Gi in G])
    lech = max(c.kiem(f"{ten} dat {i}", Y[i], tt.dat(x, goc[i]), 0.0) for i in range(len(goc)))
    P = may.tham_so()                         # cùng v/meta/kiểu; thay tu_the, ti_le = 1, tinh_tien = 0
    P.ti_le, P.tinh_tien = 1.0, (0.0, 0.0, 0.0)
    lech_tc = 0.0
    for i in ([0, len(goc) - 1] if ten == "antonia" else range(len(goc))):    # tham chiếu chậm (lặp đỉnh)
        P.tu_the = {t: tuple(g) for t, g in zip(nv.xuong.ten, goc[i])}
        lech_tc = max(lech_tc, c.kiem(f"{ten} tham chiếu {i}", Y[i], sinh_tham_chieu(nv, P, may.kep), 1e-9))
    ra = {f"{ten}.luoi_nghi": x, f"{ten}.khop": khop, f"{ten}.G": G, f"{ten}.dinh": Y,
          f"{ten}.do_dich_max": np.abs(Y - x).max(axis=(1, 2))}
    vao = {f"{ten}.goc": goc}
    dong = (f"  {ten}: B={tt.B} J={tt.J} N={tt.N}, {len(goc)} tư thế, dịch max "
            f"{ra[f'{ten}.do_dich_max'].max():.3f} m; dat() lệch {lech:.3g}, sinh_tham_chieu lệch {lech_tc:.3g}")
    return vao, ra, dong


def ca_tu_the(rng):
    from newcharmorph.may_numpy import MayNumpy
    from newcharmorph.tham_so import nap_tham_so
    vao, ra, bao = {"tep": c.TEN_TEP_ANTONIA, "tep_chu_T": c.TEN_TEP_CHU_T}, {}, []
    # --- gia ---
    gia = c.nhan_vat_gia()
    V, ME, KI = c.bo_ngau_nhien(gia, rng, n=1)
    may = MayNumpy(gia, kep=True)
    may.dat_tham_so(c.tham_so(gia, V[0], ME[0], KI[0]))
    v1, r1, d1 = _mot_nv("gia", gia, may, rng)
    vao = c.gop(vao, c.dong_goi_nv(gia, "gia"), v1, {"gia.bo.v": V[0], "gia.bo.meta": ME[0],
                                                       "gia.bo.kieu": int(KI[0]), "gia.bo.kep": True})
    ra |= r1
    bao.append(d1)
    # --- antonia + chữ T ---
    ant = c.nap_antonia()
    PT = nap_tham_so(str(c.TEP_CHU_T))
    may = MayNumpy(ant, kep=True)
    may.dat_tham_so(PT)
    goc_T = may.goc.copy()
    luoi_T = may.luoi()                            # bước 4–7 trọn gói (f32): tư thế chữ T + ti_le + tinh_tien
    v2, r2, d2 = _mot_nv("antonia", ant, may, rng, goc_them=goc_T)
    vao = c.gop(vao, v2, {"antonia.bo.v": may.v.copy(), "antonia.bo.kep": True, "antonia.ti_le": float(PT.ti_le),
                          "antonia.tinh_tien": np.array(PT.tinh_tien, np.float64)})
    ra |= r2 | {"antonia.luoi_chu_T_f32": luoi_T}
    c.kiem("antonia chữ T bước 7", luoi_T, r2["antonia.dinh"][-1] * PT.ti_le + np.array(PT.tinh_tien), 2e-6)
    bao.append(d2)
    ghi = ("khop = TuTheNumpy.khop(luoi_nghi), G = fk(khop, goc) (B,3,4), dinh = lbs(G, luoi_nghi); hệ Python; "
           "antonia: lưới nghỉ từ tham_so_makima_chu_T.json, tư thế 0–4 ngẫu nhiên ≤ 40°, tư thế 5 = chữ T của json")
    return vao, ra, ghi, bao
