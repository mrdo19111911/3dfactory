"""Khung xuong BVH (ten VRM) tu 17 khop H36M 3D: do dai trung vi, tu the nghi chu T, xoay the gioi tung xuong.

Tu the nghi (chu T, Y len, nguoi nhin +Z, trai = +X): than thang dung, hai tay ngang (+X / -X, long ban tay
huong xuong), hai chan thang xuong, ban chan huong +Z. He khop luc nghi trung truc the gioi.
Xoay the gioi D cua xuong = B . B0^T, B = [p, s_vuong, p x s_vuong] (p huong xuong, s vec phu dinh xoan).
"""
import numpy as np

CAN = ["hong_giua", "hong_phai", "goi_phai", "co_chan_phai", "hong_trai", "goi_trai", "co_chan_trai",
       "cot_song", "nguc", "mui", "dinh_dau", "vai_trai", "khuyu_trai", "co_tay_trai", "vai_phai",
       "khuyu_phai", "co_tay_phai"]
TI_LE_DAU = 0.45   # khop dau (head) nam o nguc + 0.45*(dinh_dau - nguc)
X, Y, Z = np.eye(3)
SIN_SUY_BIEN = np.sin(np.radians(25.0))  # duoi goc nay vec phu bi tron dan sang vec ke thua


def don_vi(v):
    return v / np.linalg.norm(v, axis=-1, keepdims=True).clip(1e-12)


def diem_dan_xuat(p):
    """p [T,17,3] (thu tu CAN) -> dict ten -> [T,3], them nguc_giua (chest) va dau (head)."""
    d = {t: p[:, i] for i, t in enumerate(CAN)}
    d["giua_nguc"] = (d["cot_song"] + d["nguc"]) / 2
    d["dau"] = d["nguc"] + TI_LE_DAU * (d["dinh_dau"] - d["nguc"])
    return d


def do_dai(d):
    """Do dai trung vi theo khung, doi xung hoa trai/phai (trung binh hai ben)."""
    m = lambda a, b: float(np.median(np.linalg.norm(d[a] - d[b], axis=-1)))
    dd = {"hong": (m("hong_trai", "hong_giua") + m("hong_phai", "hong_giua")) / 2,
          "eo": m("cot_song", "hong_giua"), "nguc": m("nguc", "cot_song"), "dau": m("dinh_dau", "nguc"),
          "vai": (m("vai_trai", "nguc") + m("vai_phai", "nguc")) / 2,
          "canh_tay": (m("vai_trai", "khuyu_trai") + m("vai_phai", "khuyu_phai")) / 2,
          "cang_tay": (m("khuyu_trai", "co_tay_trai") + m("khuyu_phai", "co_tay_phai")) / 2,
          "dui": (m("hong_trai", "goi_trai") + m("hong_phai", "goi_phai")) / 2,
          "ong_chan": (m("goi_trai", "co_chan_trai") + m("goi_phai", "co_chan_phai")) / 2}
    y_cc = np.minimum(d["co_chan_trai"][:, 1], d["co_chan_phai"][:, 1])
    dd["co_chan"] = float(max(0.03, y_cc.min()))
    dd["cao"] = (dd["dui"] + dd["ong_chan"] + dd["eo"] + dd["nguc"] + dd["dau"]) / 0.95
    return dd


def khung_nghi(dd):
    """[(ten, cha, offset, end_site|None)] theo thu tu duyet sau (cha truoc con, spine truoc)."""
    h, n2, H = dd["hong"], dd["nguc"] / 2, dd["cao"]
    ds = [("hips", None, np.array([0, dd["dui"] + dd["ong_chan"] + dd["co_chan"], 0.0]), None),
          ("spine", 0, dd["eo"] * Y, None), ("chest", 1, n2 * Y, None), ("neck", 2, n2 * Y, None),
          ("head", 3, TI_LE_DAU * dd["dau"] * Y, (1 - TI_LE_DAU) * dd["dau"] * Y)]
    for ben, sx in (("left", 1.0), ("right", -1.0)):
        k = len(ds)
        ds += [(ben + "Shoulder", 2, np.zeros(3), None),
               (ben + "UpperArm", k, np.array([sx * dd["vai"], n2, 0.0]), None),
               (ben + "LowerArm", k + 1, sx * dd["canh_tay"] * X, None),
               (ben + "Hand", k + 2, sx * dd["cang_tay"] * X, sx * 0.1 * H * X)]
    for ben, sx in (("left", 1.0), ("right", -1.0)):
        k = len(ds)
        ds += [(ben + "UpperLeg", 0, sx * h * X, None), (ben + "LowerLeg", k, -dd["dui"] * Y, None),
               (ben + "Foot", k + 1, -dd["ong_chan"] * Y, np.array([0, -dd["co_chan"], 0.12 * H]))]
    return ds


def co_so(p, s):
    """[T,3,3] cot = (p, s vuong goc p, p x s)."""
    p = don_vi(p)
    s = don_vi(s - np.sum(s * p, -1, keepdims=True) * p)
    return np.stack([p, s, np.cross(p, s)], axis=-1)


def xoay(p, s, p0, s0, du_phong=None):
    """D [T,3,3] dua (p0, s0) luc nghi -> (p, s). s gan song song p -> tron sang du_phong (ke thua)."""
    p = don_vi(p)
    if du_phong is not None:
        sv = s - np.sum(s * p, -1, keepdims=True) * p
        w = np.clip(np.linalg.norm(sv, axis=-1, keepdims=True) / (SIN_SUY_BIEN * np.linalg.norm(
            s, axis=-1, keepdims=True).clip(1e-12)), 0, 1)
        fv = du_phong - np.sum(du_phong * p, -1, keepdims=True) * p
        s = w * don_vi(sv) + (1 - w) * don_vi(fv)
    b0 = co_so(p0[None], s0[None])[0]
    return co_so(p, s) @ b0.T


def xoay_the_gioi(d, ds):
    """D [T, so_xuong, 3, 3] theo khung_nghi ds."""
    ten = [x[0] for x in ds]
    D = {}
    hong = d["hong_trai"] - d["hong_phai"]
    vai = d["vai_trai"] - d["vai_phai"]
    D["hips"] = xoay(d["cot_song"] - d["hong_giua"], hong, Y, X)
    D["spine"] = xoay(d["giua_nguc"] - d["cot_song"], don_vi(hong) + don_vi(vai), Y, X, D["hips"] @ X)
    D["chest"] = xoay(d["nguc"] - d["giua_nguc"], vai, Y, X, D["spine"] @ X)
    D["neck"] = xoay(d["dau"] - d["nguc"], vai, Y, X, D["chest"] @ X)
    D["head"] = xoay(d["dinh_dau"] - d["dau"], d["mui"] - d["dau"], Y, Z, D["neck"] @ Z)
    for ben, vn, sx in (("left", "trai", 1.0), ("right", "phai", -1.0)):
        off = ds[ten.index(ben + "UpperArm")][2]
        D[ben + "Shoulder"] = xoay(d["vai_" + vn] - d["giua_nguc"], D["chest"] @ Z, don_vi(off), Z)
        D[ben + "UpperArm"] = xoay(d["khuyu_" + vn] - d["vai_" + vn], d["co_tay_" + vn] - d["khuyu_" + vn],
                                   sx * X, Z, D[ben + "Shoulder"] @ Z)
        D[ben + "LowerArm"] = xoay(d["co_tay_" + vn] - d["khuyu_" + vn], D[ben + "UpperArm"] @ Z, sx * X, Z)
        D[ben + "Hand"] = D[ben + "LowerArm"]
        D[ben + "UpperLeg"] = xoay(d["goi_" + vn] - d["hong_" + vn], d["co_chan_" + vn] - d["goi_" + vn],
                                   -Y, -Z, D["hips"] @ -Z)
        D[ben + "LowerLeg"] = xoay(d["co_chan_" + vn] - d["goi_" + vn], D[ben + "UpperLeg"] @ -Z, -Y, -Z)
        f = D["hips"] @ Z  # ban chan: chi theo huong quay (yaw) cua hong, giu bang mat san
        D[ben + "Foot"] = xoay(np.broadcast_to(Y, f.shape), f, Y, Z)
    return np.stack([D[t] for t in ten], axis=1)
