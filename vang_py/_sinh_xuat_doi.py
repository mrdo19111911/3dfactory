"""Dựng `vao.*` (quy ước Rust/`chung`) và phần `ra.*` TÍNH TRỰC TIẾP theo quy ước bộ xuất Rust.

Quy ước Rust (xuong-kieu): thế giới W_r = C4·W_py (hệ cục bộ xương giữ nguyên) ⇒ nghi_r = C4·nghi_py,
ChuyenDong.xoay giữ nguyên, tinh_tien chỉ đổi ở gốc. Bộ xuất Rust KHÔNG đổi trục, nên:
    TRS nút xương   = dong_hoc.nghi_cuc_bo(khung_r)        (gốc: C4·L_py; xương con: L_py y nguyên)
    IBM             = nghi_r⁻¹ = nghi_py⁻¹·C4ᵀ, hàng cuối ép (0,0,0,1)
    kênh hoạt ảnh   = cung_ban_cau(chuẩn hoá(cuc_bo(khung_r, cd_r).q)), tịnh tiến = cuc_bo(khung_r, cd_r).tt
    pháp tuyến      = theo diện tích trên đỉnh_r = C·đỉnh_py; đỉnh lẻ → (0,1,0) (= C·(0,0,1))
Hàm: lam_vao(nv_r, cds_r, K) ; ra_nut(khung_r) ; ra_ibm(khung_r) ; phap_tuyen_r(dinh, tam) ;
     ra_hoat_anh(khung_r, cd_r, ten_hinh, i) ; ra_luoi(nv_py, cds_py, tien_to)
"""
from __future__ import annotations

import numpy as np

import chung
from _sinh_loi_fk import _csr
from bo_xuong import dong_hoc as dh
from bo_xuong._glb_hoat_anh import NGUONG_HINH, NGUONG_TINH_TIEN, NGUONG_XOAY, cung_ban_cau
from bo_xuong._glb_xuong import TEN_GOC_CHUNG

TEN_LUOI = "nhan_vat"


def lam_vao(nv, cds, K) -> dict:
    """nv, cds đã ở quy ước Rust (doi_truc_nv / doi_truc_cd của _sinh_loi_fk)."""
    k = nv.khung
    con_tro, xuong, ts = _csr(nv.da)
    vao = {"dinh": nv.dinh, "tam": nv.tam, "khung.ten": list(k.ten), "khung.cha": k.cha, "khung.nghi": k.nghi,
           "khung.dai": k.dai, "khung.lop": list(k.lop), "da.con_tro": con_tro, "da.xuong": xuong, "da.trong_so": ts,
           "tham_so.so_xuong_moi_dinh": np.int32(K), "tham_so.hinh": True, "tham_so.ten": TEN_LUOI,
           "cd.so": np.int32(len(cds))}
    if k.ten_vrm:
        vao["khung.vrm_ten"] = list(k.ten_vrm)
        vao["khung.vrm_xuong"] = np.array([k.vi_tri(t) for t in k.ten_vrm.values()], np.int32)
    if nv.hinh:
        vao["hinh.ten"] = list(nv.hinh)
        for t, h in nv.hinh.items():
            vao[f"hinh.{t}.chi_so"], vao[f"hinh.{t}.delta"] = h.chi_so, h.delta
    for i, cd in enumerate(cds):
        p = f"cd{i}."
        vao.update({p + "ten": cd.ten, p + "fps": np.float64(cd.fps), p + "lap": bool(cd.lap),
                    p + "xoay": cd.xoay, p + "tinh_tien": cd.tinh_tien})
        if cd.hinh:
            vao[p + "hinh_ten"] = list(cd.hinh)
            for t, v in cd.hinh.items():
                vao[f"{p}hinh.{t}"] = np.asarray(v, np.float64)
    return vao


def ra_nut(khung_r) -> dict:
    """Cây nút: 0..B−1 xương, B = goc_chung (khi nhiều gốc), cuối = lưới. Con dạng CSR."""
    B = khung_r.so_xuong
    tt, q = dh.nghi_cuc_bo(khung_r)
    goc = [int(j) for j in np.flatnonzero(khung_r.cha < 0)]
    co_chung = len(goc) > 1
    ten = list(khung_r.ten) + ([TEN_GOC_CHUNG] if co_chung else []) + [TEN_LUOI]
    n = len(ten)
    T, R = np.zeros((n, 3)), np.zeros((n, 4))
    R[:, 3] = 1.0
    T[:B], R[:B] = tt, q
    con = [[int(j) for j in np.flatnonzero(khung_r.cha == i)] for i in range(B)] + ([goc] if co_chung else []) + [[]]
    con_tro = np.concatenate([[0], np.cumsum([len(c) for c in con])]).astype(np.int32)
    phang = np.array([j for c in con for j in c], np.int32)
    goc_scene = ([B] if co_chung else goc) + [n - 1]
    return {"nut.ten": ten, "nut.t": T, "nut.r": R, "nut.con_tro": con_tro, "nut.con": phang,
            "nut.goc_scene": np.array(goc_scene, np.int32), "nut.goc_chung": co_chung, "nut.luoi": np.int32(n - 1),
            "skin.skeleton": np.int32(B if co_chung else goc[0]), "skin.khop_nut": np.arange(B, dtype=np.int32)}


def ra_ibm(khung_r) -> np.ndarray:
    nb = np.linalg.inv(khung_r.nghi)
    nb[:, 3, :] = (0.0, 0.0, 0.0, 1.0)
    return nb


def phap_tuyen_r(dinh, tam) -> np.ndarray:
    """Như _glb_luoi.phap_tuyen nhưng chạy trên đỉnh hệ Rust; đỉnh lẻ → (0, 1, 0)."""
    v = np.asarray(dinh, np.float64)
    a, b, c = v[tam[:, 0]], v[tam[:, 1]], v[tam[:, 2]]
    mat = np.cross(b - a, c - a)
    n = np.zeros_like(v)
    for k in range(3):
        np.add.at(n, tam[:, k], mat)
    dai = np.linalg.norm(n, axis=1)
    le = dai < 1e-20
    n[le], dai[le] = (0.0, 1.0, 0.0), 1.0
    return n / dai[:, None]


def ra_hoat_anh(khung_r, cd_r, ten_hinh, i) -> dict:
    """Kênh animation thứ i theo đúng luật chọn kênh của _glb_hoat_anh, giá trị ở quy ước Rust (float64)."""
    F, p = cd_r.so_khung, f"ha{i}."
    tt, q = dh.cuc_bo(khung_r, cd_r)
    q = cung_ban_cau(q / np.linalg.norm(q, axis=-1, keepdims=True))
    co_xoay = np.flatnonzero(np.abs(cd_r.xoay[..., :3]).max(axis=(0, 2)) > NGUONG_XOAY)
    co_tt = np.flatnonzero(np.abs(cd_r.tinh_tien).max(axis=(0, 2)) > NGUONG_TINH_TIEN)
    w = np.zeros((F, len(ten_hinh)))
    for t, v in cd_r.hinh.items():
        if t in ten_hinh:
            w[:, ten_hinh.index(t)] = v
    kenh_hinh = bool(ten_hinh) and np.abs(w).max() > NGUONG_HINH
    if not len(co_xoay) and not len(co_tt) and not kenh_hinh:
        co_xoay = np.array([0])
    ra = {p + "ten": cd_r.ten, p + "t": (np.arange(F) / float(cd_r.fps)).astype(np.float32),
          p + "xoay.xuong": co_xoay.astype(np.int32), p + "xoay.gia_tri": np.ascontiguousarray(q[:, co_xoay].transpose(1, 0, 2)),
          p + "tinh_tien.xuong": co_tt.astype(np.int32),
          p + "tinh_tien.gia_tri": np.ascontiguousarray(tt[:, co_tt].transpose(1, 0, 2)),
          p + "so_kenh_xoay": np.int32(len(co_xoay)), p + "so_kenh_tinh_tien": np.int32(len(co_tt)),
          p + "so_kenh_hinh": np.int32(int(kenh_hinh))}
    if kenh_hinh:
        ra[p + "hinh.gia_tri"] = w
    return ra


def ra_luoi(nv_py, cds_py, tien_to="luoi") -> dict:
    """Lưới = đổi trục(dong_hoc.lbs(nv_py, …)) ở mọi khung, float32. Nút gạt cộng trước khi gắn da."""
    ra = {}
    for i, cd in enumerate(cds_py):
        M = dh.ma_tran_da(nv_py.khung, cd)
        ds = [dh.lbs(nv_py, M[f], {t: v[f] for t, v in cd.hinh.items() if t in nv_py.hinh}) for f in range(cd.so_khung)]
        ra[f"{tien_to}.ha{i}"] = chung.doi_truc_diem(np.stack(ds)).astype(np.float32)
    return ra
