"""Kiểm cặp tệp đã xuất rồi vẽ ảnh CHỈ từ cặp tệp: python kiem_xuat.py [--ra THƯ_MỤC_DO_MAC] [--anh THƯ_MỤC_ẢNH]."""
from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

import numpy as np
from scipy.ndimage import binary_erosion

import chay
import do_so
import ve
from doc_gan import doc_cap, dung_do
from doc_glb import Glb
from dung_do import mac
from hinh import phap_dinh
from nguon import BO, GOC, do_duc, do_hien_tai, doc_bo, doc_cu
from than import Than, khoi_phuc, lbs
from truong_doi import gan_ket

NGUOI = {"mum2": "mập", "chan": "chân dài", "eohong2": "eo–hông"}
TU_THE = ("ngoi", "squat", "A", "cui_40_quay_70")
LOAI = ("ôm", "rộng", "cứng")


def bon_xuong(W) -> np.ndarray:
    """Giữ 4 xương lớn nhất mỗi đỉnh rồi chia lại, như app."""
    i = np.argpartition(-W, 3, 1)[:, :4]
    R = np.zeros_like(W)
    np.put_along_axis(R, i, np.take_along_axis(W, i, 1), 1)
    return R / R.sum(1, keepdims=True)


def kiem_tep(ten, thu_muc, cap, kq, th):
    """Đúng giao diện, tổng hàng = 1, dựng lại trùng bản thử ở thân mặc định và ba thân khác."""
    g = Glb(str(thu_muc / f"{ten}.glb"))
    assert "skins" not in g.j and "extensionsUsed" not in g.j and all("uri" not in i for i in g.j["images"])
    assert all(v["byteOffset"] % 4 == 0 for v in g.j["bufferViews"])
    assert all(a["TEXCOORD_0"] >= 0 for m in g.j["meshes"] for a in [m["primitives"][0]["attributes"]])
    assert all(max(g.anh(i, 1 << 20).shape) <= 2048 for i in range(len(g.j["images"])))
    tong = np.asarray(cap["B"].sum(1)).ravel()
    assert (cap["tong"] == 65535).all() and abs(tong - 1).max() < 1e-12
    assert all(m["tam"].max() < len(m["dinh"]) for m in cap["manh"])
    X, goc = np.concatenate(dung_do(cap, np.zeros_like(th.V))), np.concatenate([m["dinh"] for m in cap["manh"]])
    sai = {"mặc định": abs(X - goc).max(), "GLB so với bản thử": abs(goc - np.concatenate(kq["X"])).max()}
    r = doc_cu(f"{GOC}xuong/_thu/ao2/dang_v12/than")[0]
    for k, t in NGUOI.items():
        d = r[k].astype(float) - th.V
        sai[t] = np.linalg.norm(np.concatenate(dung_do(cap, d)) - np.concatenate(kq["X"]) - kq["B"] @ d, axis=1).max()
    print("  sai số lớn nhất (mm):", {k: round(1000 * float(v), 5) for k, v in sai.items()})
    assert sai["mặc định"] == 0 and max(sai.values()) < 1e-4


def do_ho(canh, an, th, V, X, XL):
    """Ẩn da có làm hở không, nhìn từ 8 hướng: điểm ảnh mà da bị ẩn lẽ ra nằm trước nhất.
    chọc = sau nó là vải trong vòng 2 cm (ẩn đi là đúng); hở = sau nó là nền hoặc vật xa hơn 2 cm; hở_rộng = phần hở dày trên 5 điểm ảnh (~7 mm)."""
    N, tong = phap_dinh(V, th.tam), np.zeros(3, int)
    da_an = [ve.vat(V, th.tam[an[th.tam].all(1)], N=N)]
    giua, cao = 0.5 * (V.min(0) + V.max(0)), 1.1 * np.ptp(V[:, 1])
    for goc in range(0, 360, 45):
        z, z0 = ve.do_sau(da_an, goc, giua, cao), ve.do_sau(canh.vat(V, X, XL), goc, giua, cao)
        truoc = np.isfinite(z) & (z < z0 - 3e-4)
        ho = truoc & (z0 - np.where(np.isfinite(z), z, 0) > 0.02)
        tong += [int((truoc & ~ho).sum()), int(ho.sum()), int(binary_erosion(ho, np.ones((5, 5))).sum())]
    return dict(zip(("chọc", "hở", "hở_rộng"), tong.tolist()))


def mot_bo(ten, thu_muc, th, lot):
    bo, ten_tep = doc_bo(ten), BO[ten]["cu"]
    kq, cap = mac(th, bo), doc_cap(thu_muc, ten_tep)
    print(ten_tep, "đế giày", round(1000 * cap["de_giay"], 1), "mm; da ẩn", int(cap["da_an"].sum()))
    kiem_tep(ten_tep, thu_muc, cap, kq, th)
    app = {m["ten"].split("|")[0]: m["loai"] for m in doc_cu(f"{GOC}xuong/_thu/ao2/lop_v12/{ten_tep}")[1]["manh"]}
    for m, l in zip(cap["manh"], cap["loai"]):
        print(f"  {m['ten']} {m['vl']}: {LOAI[l]} (app đang gán {app[m['ten']]})")
    do = cap["manh"]
    for m in do:
        m["duc"] = do_duc(m)
    nghi, W = [m["dinh"] for m in do], cap["B"] @ th.W
    cap_lop, c = do_so.cap_lop(bo["do"]), chay.Canh(th, do, nghi, lot)
    c.da = th.tam[~cap["da_an"][th.tam].all(1)]  # ẩn da đúng như app sẽ làm theo tệp
    chia = lambda A: [A[a:b] for a, b in zip(cap["o"], cap["o"][1:])]
    hien = ~cap["da_an"]

    def bang(X, V):
        N = phap_dinh(V, th.tam)  # lun_thay: thước của bảng cũ; lun_thay_tep: theo đúng mặt nạ trong tệp
        return do_so.bang(bo["do"], cap_lop, X, V, th.tam, N, c.ho) | dict(lun_thay_tep=do_so.do_lun(V, th.tam, N, X, hien)[3])

    L = [m["dinh"] for m in lot]
    BL = [gan_ket(th, x) for x in L]
    so = {"dung": bang(nghi, th.V) | do_ho(c, cap["da_an"], th, th.V, nghi, L)}
    canh = {"dung": (th.V, nghi, L)}
    r = doc_cu(f"{GOC}xuong/_thu/ao2/lop_v12/than")[0]
    for d in TU_THE:
        V = r[d].astype(float)
        M = khoi_phuc(th, V)
        X, X4 = (chia(lbs(np.concatenate(nghi), w, M)) for w in (W, bon_xuong(W)))
        canh[d] = (V, X4, [lbs(x, b @ th.W, M) for x, b in zip(L, BL)])
        so[d], so[d + "_4xuong"] = bang(X, V), bang(X4, V) | do_ho(c, cap["da_an"], th, *canh[d])
    r = doc_cu(f"{GOC}xuong/_thu/ao2/dang_v12/than")[0]
    for d in NGUOI:
        V = r[d].astype(float)
        X = dung_do(cap, V - th.V)
        so[d] = bang(X, V) | do_ho(c, cap["da_an"], th, V, X, [x + b @ (V - th.V) for x, b in zip(L, BL)])
    for k, v in so.items():
        print(" ", k, v, flush=True)
    (chay.ANH / f"so_{ten_tep}.json").write_text(json.dumps(so, ensure_ascii=False, indent=1), encoding="utf-8")
    for d, cao in (("dung", 1.95), ("ngoi", 1.75)):
        cu = do_hien_tai(bo, "lop_v12", "nghi" if d == "dung" else d)
        V, X, XL = canh[d]
        c_cu = chay.Canh(th, bo["do"], do_hien_tai(bo, "lop_v12", "nghi"), lot)
        chay.so_sanh(ten_tep, d, {"cách cũ (vẽ lại)": c_cu.vat(V, cu, XL), "từ cặp tệp đã xuất": c.vat(V, X, XL)}, 0.5 * (V.min(0) + V.max(0)), cao)


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    p = argparse.ArgumentParser()
    p.add_argument("--ra", type=Path, default=Path(GOC) / "xuong/do_mac")
    p.add_argument("--anh", type=Path, default=Path(__file__).parent / "anh_xuat")
    a = p.parse_args()
    chay.ANH = a.anh
    a.anh.mkdir(parents=True, exist_ok=True)
    than, do_lot = Than(), chay.do_lot()
    for t in BO:
        mot_bo(t, a.ra, than, do_lot)
