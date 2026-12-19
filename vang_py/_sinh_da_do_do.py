"""DA-0.3 — đo MỘT tư thế (hai biến thể tat/bat) trên dữ liệu glTF; trả bảng số dạng như so_do.json của SOI_DA
cùng các mảng vao/ra cho golden. Cách chọn vùng cắt chép khuyu.chon_tam / soi_lib.tam_trong_hop."""
from __future__ import annotations

import numpy as np

import _sinh_da_do_chi_so as cs
import _sinh_da_do_dung as dg
import _sinh_da_do_goi as goi
from bo_xuong import do_da, phu as ph
from bo_xuong.dong_hoc import lbs


class NguCanh:
    """Nhân vật dựng một lần: bản Python (để đặt tư thế, chọn hộp) và bản glTF (để đo, để ghi)."""

    def __init__(self):
        self.nv, self.nv_phu, self.nv4, self.cat_k4 = dg.dung()
        self.g = {"tat": goi.sang_gltf(self.nv), "bat": goi.sang_gltf(self.nv4)}
        self.ho = {b: dg.ho_tay(self.nv, b) for b in dg.BEN}
        self.doi, self.kc_doi_xung = dg.doi_xung(self.nv)
        self.vao_chung = {"dinh_nghi": self.g["tat"].dinh, "tam": self.nv.tam, "doi_xung": self.doi.astype(np.int32)}
        for b in ("tat", "bat"):
            self.vao_chung.update(goi.vao_khung(self.g[b], b))

    def ix(self, ten_vrm):
        return self.nv.khung.vi_tri(self.nv.khung.ten_vrm[ten_vrm])


def _nhom_khuyu(ctx, x4p, W4p):
    """Mục 1: mỗi bên một vùng cắt = đỉnh tay bên ấy trong hộp ±12 cm quanh tâm khuỷu (đặt bằng bat)."""
    ds = {}
    for b in dg.BEN:
        i = ctx.ix(b + "LowerArm")
        giua = W4p[i, :3, 3]
        trong = (np.abs(x4p - giua) <= 0.12).all(1) & ctx.ho[b]
        ds[dg.NHOM_BEN[b]] = dict(tam=np.where(trong[ctx.nv.tam].all(1))[0], xuong=i, giua=giua, nua=0.12)
    giua = W4p[ctx.ix("leftLowerArm"), :3, 3]
    dv_lech = np.where(ctx.ho["left"] & (np.abs(x4p - giua) <= 0.12).all(1))[0]
    return ds, dv_lech


def _nhom_khop(ctx, ten, x4p, W4p):
    """Mục 2: một vùng cắt = tam giác có cả 3 đỉnh (bat) trong hộp quanh khớp trái (+ lệch tâm)."""
    _, xuong, nua, lech, _ = dg.TU_THE_KHOP[ten]
    i = ctx.ix(xuong)
    giua = W4p[i, :3, 3] + np.asarray(lech, float)
    trong = (np.abs(x4p - giua) <= nua).all(1)
    chon = np.where(trong[ctx.nv.tam].all(1))[0]
    return {"khop": dict(tam=chon, xuong=i, giua=giua, nua=nua)}, np.unique(ctx.nv.tam[chon])


def _do_nhom(ctx, bien, Mg, xg, Wg_bat, nhom, dv_lech, vao, ra, xuyen_nghi):
    """Mọi chỉ số trên tập tam giác của từng nhóm; ghi ra.<bien>.nhom.<g>.*; trả {g: bảng số}."""
    nvg, tam_all, x0 = ctx.g[bien], ctx.nv.tam, ctx.g["tat"].dinh
    kq = {}
    for g, d in nhom.items():
        chon = d["tam"]
        tam = tam_all[chon]
        so, mn = cs.lat_va_gian(nvg, Mg, xg, tam)
        if g not in xuyen_nghi:
            xuyen_nghi[g] = chon[cs.cap_tu_xuyen(x0, tam)]
        c1 = chon[cs.cap_tu_xuyen(xg, tam)]
        nep, nep_canh, nd_max = cs.nep_gat(x0, xg, tam)
        tam_nghi, tam_moi = ctx.g["bat"].khung.nghi[d["xuong"], :3, 3], Wg_bat[d["xuong"], :3, 3]
        mom = cs.loi_lom(x0, xg, np.unique(tam), tam_nghi, tam_moi)
        so.update(cap_nghi=int(len(xuyen_nghi[g])), cap_moi=int(len(c1)), tam_dinh_liu=int(len(np.unique(c1))),
                  xuyen=int(len(c1) - len(xuyen_nghi[g])), nep_gat_moi=nep, nhi_dien_max=nd_max, **mom)
        kq[g] = so
        p = f"{bien}.nhom.{g}."
        ra.update({p + "lat": so["lat"], p + "mat_na_lat": mn["lat"], p + "bep": so["bep_duoi_0.5"],
                   p + "mat_na_bep": mn["bep"], p + "gian": so["gian_tren_2"], p + "mat_na_gian": mn["gian"],
                   p + "ti_le_dien_tich": mn["ti_le_dt"], p + "ti_le_canh": mn["ti_le_canh"],
                   p + "canh_min": so["canh_min"], p + "canh_max": so["canh_max"], p + "xuyen_moi": c1,
                   p + "xuyen_them": so["xuyen"], p + "nep_moi": nep, p + "nep_canh": nep_canh,
                   p + "nhi_dien_max": nd_max, p + "loi_mm": mom["loi_xa_nhat_mm"], p + "lom_mm": mom["lom_nhat_mm"],
                   p + "kc_tam_max": mom["kc_tam_max"], p + "kc_tam_min": mom["kc_tam_min"]})
        ra[f"nhom.{g}.xuyen_nghi"] = xuyen_nghi[g]
        vao.update({f"nhom.{g}.tam": chon, f"nhom.{g}.xuong": d["xuong"], f"nhom.{g}.tam_khop_nghi": tam_nghi,
                    f"nhom.{g}.hop_tam_gltf": goi.chung.doi_truc_diem(d["giua"]), f"nhom.{g}.hop_nua": d["nua"]})
    lech = cs.lech_trai_phai(xg, dv_lech, ctx.doi)
    ra[f"{bien}.lech_tp_mm"] = lech
    vao["dinh_lech_tp"] = dv_lech
    return kq, lech


def _do_vung(ctx, bien, Mg, xg, ds_v, ds_r, vao, ra):
    """V/V0 theo đoạn (do_da.ti_le_the_tich) và r/r0 (do_da.ban_kinh_nho_nhat) cho biến thể `bien`."""
    nvg, kq = ctx.g[bien], {"V": {}, "r": {}}
    for nhan, vrm, tu, den in ds_v:
        i = ctx.ix(vrm)
        kq["V"][nhan] = (do_da.ti_le_the_tich(nvg, Mg, do_da.VungKhop(i, tu, den)), int(len(do_da.tam_doan(nvg, i, tu, den))))
        vao.update({f"vung.{nhan}.{bien}.xuong": i, f"vung.{nhan}.{bien}.tu": tu, f"vung.{nhan}.{bien}.den": den,
                    f"vung.{nhan}.{bien}.tam": do_da.tam_doan(nvg, i, tu, den)})
        ra[f"{bien}.vung.{nhan}.V"] = kq["V"][nhan][0]
    for nhan, vrm in ds_r:
        i = ctx.ix(vrm)
        r0, r1 = do_da.ban_kinh_nho_nhat(nvg, nvg.dinh, i), do_da.ban_kinh_nho_nhat(nvg, xg, i)
        kq["r"][nhan] = r1 / max(r0, 1e-30)
        t = do_da._doc_truc(nvg, i, nvg.dinh)
        dv = np.where((t >= 0) & (t <= 1) & do_da._dinh_ho(nvg, i))[0]
        vao.update({f"ban_kinh.{nhan}.{bien}.xuong": i, f"ban_kinh.{nhan}.{bien}.dinh": dv,
                    f"ban_kinh.{nhan}.{bien}.lat": np.minimum((t[dv] * 16).astype(int), 15)})
        ra.update({f"{bien}.ban_kinh.{nhan}.r": kq["r"][nhan], f"{bien}.ban_kinh.{nhan}.r0": r0,
                   f"{bien}.ban_kinh.{nhan}.r1": r1})
    return kq


def do_tu_the(ctx, ten, cd, kieu):
    """kieu "khuyu" (mục 1) | "khop" (mục 2). Trả (bảng số dạng so_do.json, vao, ra)."""
    cdp = ph.nuong(ctx.nv, ctx.nv_phu, cd)
    x0p, M0p, W0p = dg.luoi(ctx.nv, cd)
    x4p, M4p, W4p = dg.luoi(ctx.nv4, cdp)
    if kieu == "khuyu":
        nhom, dv_lech = _nhom_khuyu(ctx, x4p, W4p)
        ds_v = [(dg.NHOM_BEN[b], b + "LowerArm", -0.4, 0.4) for b in dg.BEN]
        ds_r = [(f"{dg.NHOM_BEN[b]}_{t}", b + x) for b in dg.BEN for t, x in (("cang", "LowerArm"), ("canh", "UpperArm"))]
    else:
        nhom, dv_lech = _nhom_khop(ctx, ten, x4p, W4p)
        ds_v = [(nhan, vrm, tu, den) for nhan, vrm, tu, den, _ in dg.TU_THE_KHOP[ten][4]]
        ds_r = [(nhan, bk) for nhan, _, _, _, bk in dg.TU_THE_KHOP[ten][4]]
    vao, ra, xuyen_nghi, so = dict(ctx.vao_chung), {}, {}, {}
    Wg_bat, xs = goi.chung.doi_truc_ma_tran(W4p), {}
    for bien, Mp, Wp in (("tat", M0p, W0p), ("bat", M4p, W4p)):
        Mg = goi.ma_tran_gltf(Mp)
        xg = xs[bien] = lbs(ctx.g[bien], Mg)
        vao.update({f"{bien}.ma_tran_da": Mg, f"{bien}.the_gioi": goi.chung.doi_truc_ma_tran(Wp), f"{bien}.dinh_moi": xg})
        so[bien] = (_do_nhom(ctx, bien, Mg, xg, Wg_bat, nhom, dv_lech, vao, ra, xuyen_nghi),
                    _do_vung(ctx, bien, Mg, xg, ds_v, ds_r, vao, ra))
    if kieu == "khuyu":
        goc = {b: float(dg.goc_khuyu(ctx.nv.khung, cd, b)[0]) for b in dg.BEN}
        ra.update({"goc.trai": goc["left"], "goc.phai": goc["right"]})
        # lệch bật/tắt (mm) trên đỉnh tay trái (như khuyu.py: ho_tay(nv, "left"))
        ra["lech_bat_tat_mm"] = float(np.linalg.norm(xs["bat"] - xs["tat"], axis=1)[ctx.ho["left"]].max() * 1000)
        vao["dinh_tay_trai"] = np.where(ctx.ho["left"])[0]
        so["lech_bat_tat_mm"] = ra["lech_bat_tat_mm"]
    else:
        goc = None
    return so, nhom, goc, vao, ra
