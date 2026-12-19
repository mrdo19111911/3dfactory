"""Doc BVH (bat ky thu tu kenh) va tinh FK -> vi tri dau khop the gioi [T, so_khop, 3] (don vi cua file).

Dung cho do_sai_so_video.py / ve_video_3d.py / ca_chuan_tong_hop.py (doc lap voi bo nhap Rust:
G = G_cha . T(vi tri kenh hoac OFFSET) . R(tich theo thu tu kenh)).
"""
import numpy as np


def doc_bvh(duong):
    """-> (ten [nb], cha [nb], lech [nb,3], kenh [nb][...], giay_moi_khung, du_lieu [T, tong_kenh])."""
    with open(duong, encoding="utf-8") as f:
        tu = f.read().split()
    ten, cha, lech, kenh, ngan = [], [], [], [], []
    i, trong_end = 0, False
    while tu[i] != "MOTION":
        t = tu[i]
        if t in ("ROOT", "JOINT"):
            ten.append(tu[i + 1])
            cha.append(ngan[-1] if ngan else -1)
            lech.append([0.0, 0.0, 0.0])
            kenh.append([])
            i += 2
        elif t == "End":
            trong_end, i = True, i + 2
        elif t == "{":
            ngan.append(None if trong_end else len(ten) - 1)
            i += 1
        elif t == "}":
            x = ngan.pop()
            trong_end = False if x is None else trong_end
            i += 1
        elif t == "OFFSET":
            if not trong_end:
                lech[-1] = [float(v) for v in tu[i + 1:i + 4]]
            i += 4
        elif t == "CHANNELS":
            n = int(tu[i + 1])
            kenh[-1] = tu[i + 2:i + 2 + n]
            i += 2 + n
        else:
            i += 1
    so_khung = int(tu[i + 2])
    gmk = float(tu[i + 5])
    du = np.asarray(tu[i + 6:], dtype=float).reshape(so_khung, -1)
    return ten, cha, np.asarray(lech), kenh, gmk, du


def _xoay(truc, goc):
    c, s = np.cos(goc), np.sin(goc)
    m = np.zeros(goc.shape + (3, 3))
    a, b = {"X": (1, 2), "Y": (2, 0), "Z": (0, 1)}[truc]
    k = 3 - a - b
    m[..., k, k] = 1
    m[..., a, a], m[..., a, b], m[..., b, a], m[..., b, b] = c, -s, s, c
    return m


def fk(duong):
    """-> (ten, cha, vi_tri [T, nb, 3], fps)."""
    ten, cha, lech, kenh, gmk, du = doc_bvh(duong)
    t_len, nb = len(du), len(ten)
    G = np.zeros((t_len, nb, 4, 4))
    cot = 0
    for j in range(nb):
        t = np.broadcast_to(lech[j], (t_len, 3)).copy()
        r = np.broadcast_to(np.eye(3), (t_len, 3, 3)).copy()
        for k in kenh[j]:
            v = du[:, cot]
            cot += 1
            if k.endswith("position"):
                t[:, "XYZ".index(k[0])] = v
            else:
                r = r @ _xoay(k[0], np.radians(v))
        L = np.zeros((t_len, 4, 4))
        L[:, :3, :3], L[:, :3, 3], L[:, 3, 3] = r, t, 1
        G[:, j] = L if cha[j] < 0 else G[:, cha[j]] @ L
    return ten, cha, G[:, :, :3, 3], (1.0 / gmk if gmk > 0 else 30.0)
