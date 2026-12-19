"""K3: dữ liệu hợp lệ — CSR, cha < con, tam giác, NaN, bộ ba == CSR da_phu, hệ trục glTF, thể tích dương."""
from __future__ import annotations

import json

import numpy as np

from _kc import CA_LBS, CA_PHU, doc


def _csr(ct, xs, ws, n_dinh, n_xuong):
    hang = np.repeat(np.arange(len(ct) - 1), np.diff(ct))
    w = ws.astype(np.float64)
    tong = np.bincount(hang, w, len(ct) - 1)
    tang = (np.diff(w) > 0) & (hang[1:] == hang[:-1])
    return {"con_tro_khong_giam": bool((np.diff(ct) >= 0).all() and ct[0] == 0 and ct[-1] == len(xs)),
            "so_hang_dung": len(ct) - 1 == n_dinh, "lech_tong_w_max": float(np.abs(tong - 1).max()),
            "w_giam_dan": not bool(tang.any()), "w_duong": bool((w > 0).all()),
            "chi_so_xuong_hop_le": bool(((xs >= 0) & (xs < n_xuong)).all()),
            "trung_xuong_trong_hang": int(sum(len(set(xs[ct[i]:ct[i + 1]])) != ct[i + 1] - ct[i]
                                              for i in range(len(ct) - 1)))}


def _the_tich(v, t):
    a, b, c = v[t[:, 0]], v[t[:, 1]], v[t[:, 2]]
    return float(np.einsum("ij,ij->i", a, np.cross(b, c)).sum() / 6)


def _truc(d, kp):
    ten = [str(x) for x in d[f"{kp}.ten"]]
    vrm = dict(zip([str(x) for x in d[f"{kp}.vrm_ten"]], d[f"{kp}.vrm_xuong"]))
    dau = d[f"{kp}.nghi"][:, :3, 3]
    r = {}
    if "head" in vrm and "hips" in vrm:
        r["dau_cao_hon_hong_theo_y"] = bool(dau[vrm["head"], 1] > dau[vrm["hips"], 1] + 0.3)
    if "leftToes" in vrm:
        r["mui_ban_chan_ve_z_duong"] = bool(dau[vrm["leftToes"], 2] > dau[vrm["leftFoot"], 2])
    L = [i for i, s in enumerate(ten) if s.endswith(".L")]
    R = [i for i, s in enumerate(ten) if s.endswith(".R")]
    if L:
        r["xuong_L_o_x_duong"] = bool((dau[L, 0] > 0).all()) and bool((dau[R, 0] < 0).all())
    for x in ("leftUpperArm", "leftLowerArm"):
        if x in vrm:  # cánh tay trái duỗi ngang (tư thế T/A) phải chĩa về +x
            r[x + "_huong_x_duong"] = bool(d[f"{kp}.nghi"][vrm[x], 0, 1] > 0.5)
    return r


def _phap_tuyen_ra_ngoai(d) -> float:
    """Tỉ lệ tam giác có pháp tuyến (theo thứ tự đỉnh) hướng XA trục xương gần nhất (đoạn đầu→đuôi)."""
    v, t, n = d["vao.dinh"], d["vao.tam"], d["vao.khung.nghi"]
    a = n[:, :3, 3]
    b = a + n[:, :3, 1] * d["vao.khung.dai"][:, None]
    c = v[t].mean(1)
    nt = np.cross(v[t[:, 1]] - v[t[:, 0]], v[t[:, 2]] - v[t[:, 0]])
    ab = b - a
    s = np.clip(np.einsum("tbk,bk->tb", c[:, None] - a[None], ab) / np.maximum((ab * ab).sum(1), 1e-12), 0, 1)
    p = a[None] + s[..., None] * ab[None]
    k = np.linalg.norm(c[:, None] - p, axis=2).argmin(1)
    r = c - p[np.arange(len(c)), k]
    return float((np.einsum("ij,ij->i", nt, r) > 0).mean())


def _mot_ca(ca, phu):
    d = doc(ca)
    v, t = d["vao.dinh"], d["vao.tam"]
    nan = any(np.issubdtype(a.dtype, np.floating) and not np.isfinite(a).all()
              for k, a in d.items() if k.startswith(("vao.", "ra.")))
    kq = {"nan_inf": nan, "tam_hop_le": bool(((t >= 0) & (t < len(v))).all()),
          "tam_suy_bien": int(((t[:, 0] == t[:, 1]) | (t[:, 1] == t[:, 2]) | (t[:, 0] == t[:, 2])).sum()),
          "the_tich_nghi_m3": _the_tich(v, t), "ti_le_phap_tuyen_ra_ngoai": _phap_tuyen_ra_ngoai(d)}
    for kp, dp in (("vao.khung", "vao.da"),) + ((("ra.khung_phu", "ra.da_phu"),) if phu else ()):
        cha = d[f"{kp}.cha"]
        B = len(cha)
        kq[kp + ".so_xuong"] = B
        kq[kp + ".cha_nho_hon_con"] = bool(all(cha[b] < b for b in range(B)) and (cha[0] == -1))
        kq[kp + ".csr"] = _csr(d[f"{dp}.con_tro"], d[f"{dp}.xuong"], d[f"{dp}.trong_so"], len(v), B)
        kq[kp + ".truc"] = _truc(d, kp)
    if phu:
        ct = d["ra.da_phu.con_tro"]
        hang = np.repeat(np.arange(len(ct) - 1), np.diff(ct))
        kq["bo_ba_trung_csr"] = bool(np.array_equal(d["ra.da.dinh"], hang) and np.array_equal(
            d["ra.da.xuong"], d["ra.da_phu.xuong"]) and np.array_equal(d["ra.da.w"], d["ra.da_phu.trong_so"]))
        kq["khung_goc_la_tien_to_khung_phu"] = bool(np.array_equal(
            d["ra.khung_phu.nghi"][:len(d["vao.khung.cha"])], d["vao.khung.nghi"]))
    return kq


def main():
    out = {ca: _mot_ca(ca, False) for ca in CA_LBS}
    out.update({ca: _mot_ca(ca, True) for ca in CA_PHU})
    print(json.dumps(out, ensure_ascii=False, indent=1))


if __name__ == "__main__":
    main()
