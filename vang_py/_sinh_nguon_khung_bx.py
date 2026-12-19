"""Golden `nguon/bx_*`: file npz do CHÍNH bo_xuong ghi (kieu.luu_nhan_vat / luu_chuyen_dong, np.savez_compressed,
khoá json) cho người giả bo_xuong.gia + chuyển động giả, và `bx_ky_vong.npz` (xuong.vang, glTF) = giá trị Rust
`doc_bo_xuong` phải đọc ra sau đổi trục.

    ghi_bx(thu_muc) -> (vao, ra, ghi_chu)   ghi bx_nhan_vat.npz, bx_chuyen_dong.npz; trả nội dung cho bx_ky_vong
Chuyển động giả = gia.chuyen_dong_gia(nv, 16) + tịnh tiến gốc "goc" khác 0 (để thử đổi trục ở xương gốc) + tịnh
tiến nhỏ ở "cang_tay" (hệ cha, KHÔNG đổi trục) + meta ghi chú.
"""
from __future__ import annotations

import json
import os

import numpy as np

import chung
from _sinh_loi_fk import _csr, doi_truc_cd, doi_truc_nv
from _sinh_nguon_khung_vrm import chuoi
from bo_xuong import dong_hoc as dh
from bo_xuong.gia import chuyen_dong_gia, nhan_vat_gia
from bo_xuong.kieu import luu_chuyen_dong, luu_nhan_vat, nap_chuyen_dong, nap_nhan_vat


def _cd_gia(nv):
    cd = chuyen_dong_gia(nv, 16)
    t = np.linspace(0, 2 * np.pi, cd.so_khung, endpoint=False)
    cd.tinh_tien[:, 0] = np.stack([0.1 * np.sin(t), 0.05 * t / (2 * np.pi), 0.02 * np.cos(t)], 1)
    cd.tinh_tien[:, nv.khung.vi_tri("cang_tay")] = np.outer(np.sin(t), [0.01, 0.0, 0.005])
    cd.meta["ghi_chu"] = "chuyen_dong_gia + tịnh tiến gốc/cẳng tay (golden NGUON-6.2)"
    return cd


def _ghi(tep, ham, doi_tuong):
    tam = tep.with_name(tep.stem + ".dang_ghi.npz")
    ham(str(tam), doi_tuong)
    os.replace(tam, tep)


def _bang(a, b, ten):
    if not np.array_equal(np.asarray(a), np.asarray(b)):
        raise RuntimeError(f"bx: {ten} khác sau khi bo_xuong nạp lại")


def ghi_bx(thu_muc):
    nv, tom = nhan_vat_gia(), []
    cd = _cd_gia(nv)
    tnv, tcd = thu_muc / "bx_nhan_vat.npz", thu_muc / "bx_chuyen_dong.npz"
    _ghi(tnv, luu_nhan_vat, nv), _ghi(tcd, luu_chuyen_dong, cd)
    nv2, cd2 = nap_nhan_vat(str(tnv)), nap_chuyen_dong(str(tcd))
    for ten, a, b in (("dinh", nv.dinh, nv2.dinh), ("nghi", nv.khung.nghi, nv2.khung.nghi),
                      ("da", nv.da.trong_so, nv2.da.trong_so), ("xoay", cd.xoay, cd2.xoay),
                      ("tinh_tien", cd.tinh_tien, cd2.tinh_tien), ("hinh", cd.hinh["phinh"], cd2.hinh["phinh"])):
        _bang(a, b, ten)
    g, gc = doi_truc_nv(nv2), doi_truc_cd(nv2.khung, cd2)
    k = g.khung
    W, Wp = dh.the_gioi(k, gc), dh.the_gioi(nv2.khung, cd2)
    Mda = dh.ma_tran_da(k, gc)
    dinh = np.stack([dh.lbs(g, Mda[f], {t: v[f] for t, v in gc.hinh.items()}) for f in range(gc.so_khung)])
    Mp = dh.ma_tran_da(nv2.khung, cd2)
    dinh_p = np.stack([dh.lbs(nv2, Mp[f], {t: v[f] for t, v in cd2.hinh.items()}) for f in range(cd2.so_khung)])
    lech = max(np.abs(W - chung.doi_truc_ma_tran(Wp)).max(), np.abs(dinh - chung.doi_truc_diem(dinh_p)).max())
    if lech > 1e-9:
        raise RuntimeError(f"bx: FK/LBS glTF ≠ đổi trục(Python): {lech:.3g}")
    tom.append(f"bx: {len(nv.dinh)} đỉnh, {k.so_xuong} xương, {gc.so_khung} khung; lệch đổi trục FK/LBS {lech:.3g}")
    con_tro, xuong, ts = _csr(g.da)
    vao = {"tep_nhan_vat": tnv.name, "tep_chuyen_dong": tcd.name}
    ra = {"nv.dinh": g.dinh, "nv.tam": g.tam, "nv.khung.ten": chuoi(k.ten), "nv.khung.cha": k.cha,
          "nv.khung.nghi": k.nghi, "nv.khung.dai": k.dai, "nv.khung.lop": chuoi(k.lop),
          "nv.khung.vrm_ten": chuoi(k.ten_vrm), "nv.khung.vrm_nguon": chuoi(k.ten_vrm.values()),
          "nv.khung.vrm_xuong": np.array([k.vi_tri(t) for t in k.ten_vrm.values()], np.int32),
          "nv.da.chi_so": g.da.chi_so, "nv.da.trong_so": g.da.trong_so,
          "nv.da.con_tro": con_tro, "nv.da.xuong": xuong, "nv.da.trong_so_csr": ts,
          "nv.meta": json.dumps(nv2.meta, ensure_ascii=False), "nv.meta_khung": json.dumps(
              {t: v for t, v in nv2.khung.meta.items() if not t.startswith("_")}, ensure_ascii=False),
          "cd.ten": gc.ten, "cd.fps": float(gc.fps), "cd.lap": bool(gc.lap), "cd.xoay": gc.xoay,
          "cd.tinh_tien": gc.tinh_tien, "cd.meta": json.dumps(cd2.meta, ensure_ascii=False),
          "fk.the_gioi": W, "fk.dinh": dinh}
    for t, h in g.hinh.items():
        ra[f"nv.hinh.{t}.chi_so"], ra[f"nv.hinh.{t}.delta"] = h.chi_so, h.delta
        ra[f"cd.hinh.{t}"] = gc.hinh[t]
    ra["nv.hinh_ten"], ra["cd.hinh_ten"] = chuoi(g.hinh), chuoi(gc.hinh)
    return vao, ra, tom
