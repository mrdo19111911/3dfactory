"""Thí nghiệm quyết định: SOI GƯƠNG cả nhân vật (x → −x, đổi tên .L/.R, đảo chiều tam giác). Nếu code xương phụ đối
xứng thì số đo bên R của bản gương phải bằng bên L của bản thật (và ngược lại), tới sai số làm tròn."""
import os, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import nap as N, guong as GG  # noqa: E401,E402
from bo_xuong import phu  # noqa: E402

S = np.diag([-1.0, 1.0, 1.0, 1.0])


def soi_guong(nv):
    kh = nv.khung
    pv = GG.hoan_vi(kh)
    nghi = np.array([S @ kh.nghi[pv[i]] @ S for i in range(kh.so_xuong)])
    cha = np.array([-1 if kh.cha[pv[i]] < 0 else pv[kh.cha[pv[i]]] for i in range(kh.so_xuong)], np.int32)
    k2 = type(kh)(list(kh.ten), cha, nghi, kh.dai[pv].copy(), list(kh.lop), dict(kh.ten_vrm), dict(kh.meta))
    da = type(nv.da)(pv[nv.da.chi_so].astype(np.int32), nv.da.trong_so.copy())
    return type(nv)(nv.dinh * [-1, 1, 1], nv.tam[:, ::-1].copy(), k2, da, {}, dict(nv.meta))


def main():
    G = N.nap()
    nv = G["nv"]
    nm = soi_guong(nv)
    p, pm = G["moi"], phu.them_sua_khop(phu.them_xoan(nm))
    bk = lambda q: {l["duoi"]: round(l["ban_kinh"] * 1000, 4) for l in q.khung.meta["phu"]["sua"]}  # noqa: E731
    print("that ", bk(p))
    print("guong", bk(pm))
    for t in ("upper_arm.L", "thigh.L", "forearm.L"):
        a = [l for l in p.khung.meta["phu"]["sua"] if l["duoi"] == t][0]
        b = [l for l in pm.khung.meta["phu"]["sua"] if l["duoi"] == GG.doi_ten(t)][0]
        print(t, "bang_k that(L) vs guong(R) lech max", float(np.abs(np.array(a["bang_k"]) - np.array(b["bang_k"])).max()))
    # trọng số: múi j của L thật so với múi j của R bản gương, trên cùng đỉnh
    W, Wm = GG.w_day(p), GG.w_day(pm)
    lech = max(float(np.abs(W[:, p.khung.vi_tri(t)] - Wm[:, pm.khung.vi_tri(GG.doi_ten(t))]).max())
               for t in p.khung.ten if "upper_arm.L_khop" in t)
    print("w upper_arm.L_khop* (that) vs upper_arm.R_khop* (guong), lech max:", lech)


if __name__ == "__main__" and "--bd" not in sys.argv:
    main()


def bien_dang_guong():
    """Cùng tư thế đối xứng trên bản thật và bản gương: x_that phải = gương(x_guong) nếu code đối xứng."""
    import tu_the as TT
    from bo_xuong import dong_hoc as dh, dong_tac, kieu
    G = N.nap()
    nv = G["nv"]
    nm = soi_guong(nv)
    p, pm = G["moi"], phu.them_sua_khop(phu.them_xoan(nm))
    for ten in ("vai_90", "vai_150", "khuyu_120", "hang_90", "di_bo_f0"):
        if ten == "di_bo_f0":
            cd = dong_tac.di_bo(nv.khung); cdm = dong_tac.di_bo(nm.khung)
        else:
            cd, cdm = TT.tao(nv.khung, ten, kieu.chuyen_dong_nghi), TT.tao(nm.khung, ten, kieu.chuyen_dong_nghi)
        x = dh.lbs(p, dh.ma_tran_da(p.khung, phu.nuong(nv, p, cd))[0])
        xm = dh.lbs(pm, dh.ma_tran_da(pm.khung, phu.nuong(nm, pm, cdm))[0])
        x0 = dh.lbs(nv, dh.ma_tran_da(nv.khung, cd)[0])
        x0m = dh.lbs(nm, dh.ma_tran_da(nm.khung, cdm)[0])
        print(ten, "lech that vs guong(mm): co phu", round(float(np.abs(x - xm * [-1, 1, 1]).max() * 1000), 6),
              "| LBS thuan", round(float(np.abs(x0 - x0m * [-1, 1, 1]).max() * 1000), 6))


if __name__ == "__main__" and "--bd" in sys.argv:
    bien_dang_guong()
