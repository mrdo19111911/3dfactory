"""Golden `loi/gia_fk` và `loi/antonia_fk`: nhân vật + ChuyenDong → FK + LBS, mọi thứ ở hệ glTF.

    doi_truc_nv(nv) / doi_truc_cd(khung, cd)  -> bản đã đổi trục (Python → glTF) của NhanVatKhung / ChuyenDong
    ca_fk(nv, cd, co_tam=True) -> (vao, ra)   đáp án tính bằng bo_xuong.dong_hoc trên bản đã đổi trục + tự kiểm
    ca_gia() / ca_antonia(rng, nguon)          -> (vao, ra)
Tự kiểm (≤ 1e-9, lệch → RuntimeError): FK/LBS đã đổi trục == đổi trục(FK/LBS Python), và FK viết lại bằng numpy
thuần từ chính `vao.*` (_sinh_loi_fk_thuan.py) ra đúng `ra.*`.
"""
from __future__ import annotations

import numpy as np

import chung
from _sinh_loi_fk_thuan import fk_thuan, lbs_thuan
from bo_xuong import dong_hoc as dh
from bo_xuong.kieu import BoKhung, ChuyenDong, Hinh, NhanVatKhung

NGUONG = 1e-9


def doi_truc_nv(nv: NhanVatKhung) -> NhanVatKhung:
    k = nv.khung
    k2 = BoKhung(list(k.ten), k.cha.copy(), chung.doi_truc_ma_tran(k.nghi), k.dai.copy(), list(k.lop), dict(k.ten_vrm))
    hinh = {t: Hinh(h.chi_so, chung.doi_truc_huong(h.delta).astype(np.float32)) for t, h in nv.hinh.items()}
    return NhanVatKhung(chung.doi_truc_diem(nv.dinh), nv.tam, k2, nv.da, hinh)


def doi_truc_cd(khung: BoKhung, cd: ChuyenDong) -> ChuyenDong:
    """xoay (hệ xương) giữ nguyên; tinh_tien chỉ đổi ở xương gốc (hệ thế giới)."""
    tt = cd.tinh_tien.copy()
    goc = np.flatnonzero(khung.cha < 0)
    tt[:, goc] = chung.doi_truc_diem(tt[:, goc])
    return ChuyenDong(cd.ten, cd.fps, cd.xoay.copy(), tt, {t: v.copy() for t, v in cd.hinh.items()}, cd.lap)


def _csr(da):
    """Da (N,K) có đệm (chỉ số 0, trọng số 0) → CSR bỏ ô trọng số 0, giữ thứ tự giảm dần trong hàng."""
    co = da.trong_so > 0
    con_tro = np.concatenate([[0], np.cumsum(co.sum(1))]).astype(np.int32)
    return con_tro, da.chi_so[co].astype(np.int32), da.trong_so[co].astype(np.float32)


def _tinh(nv, cd):
    """FK + LBS bằng bo_xuong.dong_hoc: (W (F,B,4,4), Mda, dinh (F,N,3), dinh_khong_hinh)."""
    W, Mda = dh.the_gioi(nv.khung, cd), dh.ma_tran_da(nv.khung, cd)
    dinh = np.stack([dh.lbs(nv, Mda[f], {t: v[f] for t, v in cd.hinh.items()}) for f in range(cd.so_khung)])
    dinh0 = np.stack([dh.lbs(nv, Mda[f]) for f in range(cd.so_khung)]) if cd.hinh else None
    return W, Mda, dinh, dinh0


def _lech(ten, a, b, bao):
    d = float(np.abs(np.asarray(a) - np.asarray(b)).max())
    bao.append(f"  {ten}: lệch max {d:.3g}")
    if not d <= NGUONG:
        raise RuntimeError(f"TỰ KIỂM HỎNG {ten}: lệch {d:.3g} > {NGUONG}")


def ca_fk(nv_py: NhanVatKhung, cd_py: ChuyenDong, co_tam=True):
    """Trả (vao, ra, bao_cao_tu_kiem). nv_py, cd_py ở hệ Python."""
    bao = []
    nv, cd = doi_truc_nv(nv_py), doi_truc_cd(nv_py.khung, cd_py)
    W, Mda, dinh, dinh0 = _tinh(nv, cd)
    Wp, _, dinh_p, _ = _tinh(nv_py, cd_py)
    _lech("the_gioi gltf vs C4·the_gioi py", W, chung.doi_truc_ma_tran(Wp), bao)
    _lech("lbs gltf vs doi_truc(lbs py)", dinh, chung.doi_truc_diem(dinh_p), bao)
    k = nv.khung
    con_tro, xuong, ts = _csr(nv.da)
    vao = {"dinh": nv.dinh, "khung.ten": list(k.ten), "khung.cha": k.cha, "khung.nghi": k.nghi, "khung.dai": k.dai,
           "khung.vrm_ten": list(k.ten_vrm), "khung.vrm_xuong": np.array([k.vi_tri(t) for t in k.ten_vrm.values()],
                                                                          np.int32),
           "da.con_tro": con_tro, "da.xuong": xuong, "da.trong_so": ts,
           "cd.xoay": cd.xoay, "cd.tinh_tien": cd.tinh_tien, "cd.fps": np.float64(cd.fps)}
    if co_tam:
        vao["tam"] = nv.tam
    for t, h in nv.hinh.items():
        vao[f"hinh.{t}.chi_so"], vao[f"hinh.{t}.delta"] = h.chi_so, h.delta
        vao[f"cd.hinh.{t}"] = cd.hinh[t]
    t0, r0 = dh.nghi_cuc_bo(k)
    ra = {"nghi_cuc_bo.t": t0, "nghi_cuc_bo.r": r0, "nghi_cuc_bo.s": np.ones_like(t0),
          "the_gioi": W, "ma_tran_da": Mda, "dinh": dinh}
    if dinh0 is not None:
        ra["dinh_khong_hinh"] = dinh0
    _tu_kiem_thuan(vao, ra, bao)
    return vao, ra, bao


def _tu_kiem_thuan(vao, ra, bao):
    """FK/LBS viết lại bằng numpy thuần, chỉ từ vao.* (đã đổi trục), phải trùng ra.* ≤ 1e-9."""
    hinh = {k.split(".")[2]: vao[k] for k in vao if k.startswith("cd.hinh.")}
    W, Mda, t0, R0 = fk_thuan(vao["khung.cha"], vao["khung.nghi"], vao["cd.xoay"], vao["cd.tinh_tien"])
    _lech("nghi_cuc_bo.t (thuần)", t0, ra["nghi_cuc_bo.t"], bao)
    _lech("nghi_cuc_bo.r → ma trận (thuần)", R0, dh.q_thanh_ma_tran(ra["nghi_cuc_bo.r"]), bao)
    _lech("the_gioi (thuần)", W, ra["the_gioi"], bao)
    _lech("ma_tran_da (thuần)", Mda, ra["ma_tran_da"], bao)
    dinh = lbs_thuan(vao, Mda, hinh)
    _lech("dinh LBS (thuần)", dinh, ra["dinh"], bao)
    if "dinh_khong_hinh" in ra:
        _lech("dinh_khong_hinh LBS (thuần)", lbs_thuan(vao, Mda, {}), ra["dinh_khong_hinh"], bao)


def ca_gia():
    from bo_xuong.gia import chuyen_dong_gia, nhan_vat_gia
    nv = nhan_vat_gia()
    return ca_fk(nv, chuyen_dong_gia(nv, 16))


def ca_antonia(rng, nguon):
    """Antonia (nguồn mặc định) qua tu_ncm, da KHÔNG cắt (K = 0), hạ tay 0; 5 tư thế ngẫu nhiên ≤ 40°."""
    from bo_xuong.kieu import chuyen_dong_nghi
    from bo_xuong.tu_ncm import tu_newcharmorph
    nv = tu_newcharmorph(nguon, None, ha_tay_do=0.0, so_xuong_moi_dinh=0)
    B = nv.khung.so_xuong
    cd = chuyen_dong_nghi(nv.khung, 5, 30.0, "ngau_nhien")
    v = rng.normal(size=(5, B, 3))
    v /= np.linalg.norm(v, axis=2, keepdims=True)
    cd.xoay[:] = dh.q_tu_truc_goc(v * rng.uniform(0, np.radians(40), (5, B, 1)))
    goc = np.flatnonzero(nv.khung.cha < 0)
    cd.tinh_tien[:, goc] = rng.normal(0, 0.05, (5, len(goc), 3))
    vao, ra, bao = ca_fk(nv, cd)
    return vao, ra, bao, nv.meta
