"""Chạy bản thử: python chay.py dung|ngoi|dang [congso|chien]. In bảng số, ghi ảnh vào anh/."""
from __future__ import annotations

import json
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from itertools import product
from pathlib import Path

import numpy as np

import do_so
import ve
from doc_glb import Glb
from dung_do import mac
from nguon import BO, CU, GOC, do_hien_tai, doc_bo, doc_cu
from hinh import phap_dinh
from than import Than, khoi_phuc, lbs, xoay
from truong_doi import bi_phu, gan_ket

ANH = Path(__file__).parent / "anh"
GOC_NHIN = (("1truoc", 0), ("2ben", 90), ("3sau", 180))


def do_lot():
    """Đồ lót mặc định của app, đã nằm đúng trên Antonia lúc nghỉ."""
    ra = []
    for t in ("bra", "panties"):
        g = Glb(f"{GOC}xuong/do_lot/{t}.glb")
        for m in g.luoi():
            m["mau"], m["anh"] = g.vat_lieu(m["i_vl"])
            ra.append(m)
    return ra


class Canh:
    """Vẽ một cách mặc đồ: phần da/đồ lót bị che tính MỘT lần ở dáng nghỉ, dùng lại cho mọi dáng (như app sẽ làm)."""

    def __init__(self, th, do, X, lot):
        self.th, self.do, self.lot = th, do, lot
        che = [(x, m["tam"][m["duc"]]) for m, x in zip(do, X)]
        an = bi_phu(th.V, th.N, che + [(m["dinh"], m["tam"]) for m in lot])
        self.ho = ~an
        self.da = th.tam[~an[th.tam].all(1)]
        self.tam_lot = [m["tam"][~bi_phu(m["dinh"], phap_dinh(m["dinh"], m["tam"]), che)[m["tam"]].all(1)] for m in lot]

    def vat(self, V, X, XL):
        ra = [ve.vat(V, self.da, N=phap_dinh(V, self.th.tam))]
        ra += [ve.vat(x, t, m["uv"], m["anh"], m["mau"], N=phap_dinh(x, m["tam"])) for m, x, t in zip(self.lot, XL, self.tam_lot)]
        return ra + [ve.vat(x, m["tam"][np.isfinite(x[m["tam"]]).all((1, 2))], m["uv"], m["anh"], m["mau"]) for m, x in zip(self.do, X)]


def so_sanh(ten, hau, cac, nham, cao, anh_cu=None, kt=(800, 900)):
    """Mỗi góc nhìn một ảnh: [ảnh app] | các cách, cùng máy quay."""
    with ThreadPoolExecutor() as ex:
        tat = list(ex.map(lambda x: ve.chup(x[1], x[0][1], nham, cao, kt), product(GOC_NHIN, cac.values())))
    for i, (g, _) in enumerate(GOC_NHIN):
        h = tat[i * len(cac):(i + 1) * len(cac)]
        if anh_cu:
            h = [ve.anh_app(f"{CU}{anh_cu}_{g}.png", kt)] + h
        chu = " | ".join((["app hiện tại (chụp)"] if anh_cu else []) + list(cac))
        ve.ghep([h], [f"{ten} {hau} {g}: {chu}"]).save(ANH / f"{ten}_{hau}_{g}.png")


def ngoi_tay_buong(th):
    """Dáng ngồi gần giống clip của app: đùi ngang, cẳng chân đứng, tay buông."""
    x, z = (1, 0, 0), (0, 0, 1)
    R = {}
    for b, d in ((".L", 1), (".R", -1)):
        R |= {"thigh" + b: xoay(x, -88), "shin" + b: xoay(x, 88), "shoulder" + b: xoay(z, -8 * d), "upper_arm" + b: xoay(z, -62 * d)}
    M = th.fk(R)
    return M


def mot_bo(ten, viec):
    t0, th = time.time(), Than()
    bo, lot = doc_bo(ten), do_lot()
    kq = mac(th, bo)
    do, cap, so = bo["do"], do_so.cap_lop(bo["do"]), {}
    print(ten, kq["tg"], kq["tt"], "đế giày thấp nhất (mm):", round(1000 * min(x[:, 1].min() for x in kq["X"]), 1), "cả đọc tệp", round(time.time() - t0, 1), "s")
    L = [m["dinh"] for m in lot]
    WL = [gan_ket(th, x, np.zeros((len(x), len(th.ten)))) for x in L]
    cu = do_hien_tai(bo, "lop_v12", "nghi")
    c_cu, c_moi = Canh(th, do, cu, lot), Canh(th, do, kq["X"], lot)
    o = np.cumsum([0] + [len(x) for x in kq["X"]])
    chia = lambda A: [A[a:b] for a, b in zip(o, o[1:])]
    do_bang = lambda X, V, c: do_so.bang(do, cap, X, V, th.tam, phap_dinh(V, th.tam), c.ho)
    if "dung" in viec:
        so["dung_cu"], so["dung_moi"] = do_bang(cu, th.V, c_cu), do_bang(kq["X"], th.V, c_moi)
        so_sanh(ten, "dung", {"cách cũ (vẽ lại)": c_cu.vat(th.V, cu, L), "cách mới": c_moi.vat(th.V, kq["X"], L)}, np.array([0, 0.86, 0]), 1.95, ten)
    if "ngoi" in viec:
        for dang in ("ngoi", "squat", "A", "cui_40_quay_70"):
            V = doc_cu(f"{GOC}xuong/_thu/ao2/lop_v12/than")[0][dang].astype(float)
            M = khoi_phuc(th, V)
            XL = [lbs(x, b @ th.W, M) for x, b in zip(L, WL)]
            X_cu = do_hien_tai(bo, "lop_v12", dang)
            X = [lbs(x, w, M) for x, w in zip(kq["X"], kq["W"])]
            so[dang + "_cu"], so[dang + "_moi"] = do_bang(X_cu, V, c_cu), do_bang(X, V, c_moi)
            so[dang + "_moi_trong_so_goc"] = do_bang([lbs(x, w, M) for x, w in zip(kq["X"], kq["WP"])], V, c_moi)
            giua = 0.5 * (V.min(0) + V.max(0))
            if dang != "A":
                so_sanh(ten, dang, {"cách cũ (vẽ lại)": c_cu.vat(V, X_cu, XL), "cách mới": c_moi.vat(V, X, XL)}, giua, 1.75)
        M = ngoi_tay_buong(th)
        V = lbs(th.V, th.W, M)
        v = {"cách mới": c_moi.vat(V, [lbs(x, w, M) for x, w in zip(kq["X"], kq["W"])], [lbs(x, b @ th.W, M) for x, b in zip(L, WL)])}
        so_sanh(ten, "ngoi_tay_buong", v, 0.5 * (V.min(0) + V.max(0)), 1.75, "ngoi_" + ten)
    if "dang" in viec:
        r, _ = doc_cu(f"{GOC}xuong/_thu/ao2/dang_v12/than")
        for dang in ("mum2", "chan", "eohong2"):
            V = r[dang].astype(float)
            t = time.time()
            X = chia(np.concatenate(kq["X"]) + kq["B"] @ (V - th.V))
            print("  kéo thanh", dang, round(1000 * (time.time() - t), 1), "ms")
            X_cu = do_hien_tai(bo, "dang_v12", dang)
            so[dang + "_cu"], so[dang + "_moi"] = do_bang(X_cu, V, c_cu), do_bang(X, V, c_moi)
            XL = [x + b @ (V - th.V) for x, b in zip(L, WL)]
            so_sanh(ten, dang, {"cách cũ (vẽ lại)": c_cu.vat(V, X_cu, XL), "cách mới": c_moi.vat(V, X, XL)}, 0.5 * (V.min(0) + V.max(0)), 1.12 * np.ptp(V[:, 1]))
    for k, v in so.items():
        print(" ", k, v)
    return so


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    viec = [a for a in sys.argv[1:] if a not in BO] or ["dung"]
    for t in [a for a in sys.argv[1:] if a in BO] or list(BO):
        so = mot_bo(t, viec)
        (ANH / f"so_{t}_{'_'.join(viec)}.json").write_text(json.dumps(so, ensure_ascii=False, indent=1), encoding="utf-8")
