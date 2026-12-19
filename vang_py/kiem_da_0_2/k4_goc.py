"""K4: đo lại góc THẬT của 17 tư thế Antonia từ ra.the_gioi (hệ glTF) + đối xứng gương trái/phải của đỉnh."""
from __future__ import annotations

import json

import numpy as np
from scipy.spatial import cKDTree

from _kc import doc, ten_tu_the

BANG_A = ["khuyu_45", "khuyu_70", "khuyu_90", "khuyu_120", "khuyu_140", "goi_120", "hang_90", "vai_90", "vai_150",
          "co_cui_40", "co_ngua_40", "co_xoay_40", "co_nghieng_40", "ngoi_xom", "van_than_45", "van_cang_tay_90",
          "nam_tay"]
KHONG_DOI_XUNG = ("co_xoay_40", "co_nghieng_40", "van_than_45")


def _g(u, w):
    u, w = np.asarray(u) / np.linalg.norm(u), np.asarray(w) / np.linalg.norm(w)
    return float(np.degrees(np.arccos(np.clip(u @ w, -1, 1))))


def _quay(Ra, Rb):
    """Góc + trục (thế giới) của phép quay đưa Rb (nghỉ) thành Ra."""
    R = Ra @ Rb.T
    g = float(np.degrees(np.arccos(np.clip((np.trace(R) - 1) / 2, -1, 1))))
    tr = np.array([R[2, 1] - R[1, 2], R[0, 2] - R[2, 0], R[1, 0] - R[0, 1]])
    return g, (tr / (np.linalg.norm(tr) or 1)).round(3).tolist()


def _do(t, W, N, vi):
    p = lambda W_, x: W_[vi[x], :3, 3]  # noqa: E731
    khop = lambda W_, b, a, c, e: _g(p(W_, b + c) - p(W_, b + a), p(W_, b + e) - p(W_, b + c))  # noqa: E731
    R = lambda W_, x: W_[vi[x], :3, :3]  # noqa: E731
    out, ky = {}, {}
    for b in ("left", "right"):
        if t.startswith("khuyu_") or t == "van_cang_tay_90":
            out[b + "_khuyu"] = khop(W, b, "UpperArm", "LowerArm", "Hand")
            ky[b + "_khuyu"] = float(t.split("_")[1]) if t.startswith("khuyu_") else khop(N, b, "UpperArm",
                                                                                       "LowerArm", "Hand")
        if t in ("goi_120", "ngoi_xom"):
            out[b + "_goi"], ky[b + "_goi"] = khop(W, b, "UpperLeg", "LowerLeg", "Foot"), (140.0 if t == "ngoi_xom" else 120.0)
        if t in ("hang_90", "ngoi_xom"):
            d0, d1 = (p(X, b + "LowerLeg") - p(X, b + "UpperLeg") for X in (N, W))
            out[b + "_hang"], ky[b + "_hang"] = _g(d1, d0), (120.0 if t == "ngoi_xom" else 90.0)
            out[b + "_goi_ra_truoc_z"] = float(d1[2])
        if t == "ngoi_xom":
            out[b + "_co_chan_doi"] = khop(W, b, "LowerLeg", "Foot", "Toes") - khop(N, b, "LowerLeg", "Foot", "Toes")
            ky[b + "_co_chan_doi"] = -30.0
        if t.startswith("vai_"):
            out[b + "_vai"] = _g(p(W, b + "LowerArm") - p(W, b + "UpperArm"), [0, -1, 0])
            ky[b + "_vai"] = float(t.split("_")[1])
            out[b + "_vai_so_than"] = _g(p(W, b + "LowerArm") - p(W, b + "UpperArm"), p(W, "hips") - p(W, "neck"))
        if t == "van_cang_tay_90":
            out[b + "_van_cang_tay"], out[b + "_truc"] = _quay(R(W, b + "LowerArm"), R(N, b + "LowerArm"))
            ky[b + "_van_cang_tay"] = 90.0
            out[b + "_truc_Y_xuong_nghi"] = N[vi[b + "LowerArm"], :3, 1].round(3).tolist()
        if t == "nam_tay":
            for ng, dots in (("Index", (80, 95, 65)), ("Middle", (80, 95, 65)), ("Ring", (80, 95, 65)),
                             ("Little", (80, 95, 65)), ("Thumb", (20, 35, 45))):
                ten = ("Metacarpal", "Proximal", "Distal") if ng == "Thumb" else ("Proximal", "Intermediate", "Distal")
                cha = b + "Hand"
                for d_, g in zip(ten, dots):
                    x = b + ng + d_
                    rel_w, rel_n = R(W, cha).T @ R(W, x), R(N, cha).T @ R(N, x)
                    out[x], ky[x] = _quay(rel_w, rel_n)[0], float(g)
                    cha = x
    if t.startswith("co_"):
        out["head"], out["head_truc"] = _quay(R(W, "head"), R(N, "head"))
        ky["head"] = 40.0
    if t == "van_than_45":
        out["upperChest"], out["upperChest_truc"] = _quay(R(W, "upperChest"), R(N, "upperChest"))
        ky["upperChest"] = 45.0
    lech = max([abs(out[k] - v) for k, v in ky.items()] or [0.0])
    return {"do": out, "lech_max_do": lech}


def _doi_xung(d, ds):
    v = d["vao.dinh"]
    m = v * [-1, 1, 1]
    dist, cap = cKDTree(v).query(m)
    dung = dist < 1e-5  # cặp gương chính xác lúc nghỉ (lưới nguồn có đỉnh vốn lệch)
    r = {"nghi_lech_cap_mm_max": float(dist.max() * 1e3), "nghi_lech_cap_mm_p99": float(np.percentile(dist, 99) * 1e3),
         "so_cap_chinh_xac": int(dung.sum()), "so_dinh": len(v)}
    for t in ds:
        P = d[f"ra.dinh.{t}"]
        e = np.linalg.norm(P - P[cap] * [-1, 1, 1], axis=1) * 1e3
        r[t] = {"max_mm": float(e.max()), "p99_mm": float(np.percentile(e, 99)),
                "max_mm_cap_chinh_xac": float(e[dung].max()), "doi_xung": t not in KHONG_DOI_XUNG}
    return r


def main():
    d = doc("lbs_antonia")
    vi = {str(t): int(i) for t, i in zip(d["vao.khung.vrm_ten"], d["vao.khung.vrm_xuong"])}
    ds = ten_tu_the(d)
    N = d["vao.khung.nghi"]
    goc = {t: _do(t, d[f"ra.the_gioi.{t}"], N, vi) for t in ds}
    out = {"du_17_bang_A": sorted(ds) == sorted(BANG_A), "thieu": sorted(set(BANG_A) - set(ds)),
           "lech_goc_max_do": max(g["lech_max_do"] for g in goc.values()), "goc": goc,
           "doi_xung": _doi_xung(d, ds)}
    print(json.dumps(out, ensure_ascii=False, indent=1))


if __name__ == "__main__":
    main()
