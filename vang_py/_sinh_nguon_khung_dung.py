"""Golden `nguon/dung`: dựng người = phần chính của bo_xuong.ghep.dung_nguoi KHÔNG có xương phụ/mặt/động tác,
tức bo_xuong.tu_ncm.tu_newcharmorph(nguon mặc định, ThamSo.gia_tri, ha_tay_do=h, so_xuong_moi_dinh=K).

    ca_dung(nguon) -> (vao, ra, ghi_chu)
Lưới: (tham số p) × (hạ tay h ∈ {0, 45}); da: K ∈ {0, 8}. Mọi điểm/ma trận đã đổi trục glTF (chung.doi_truc_*).
Mảng lớn KHÔNG lặp: đỉnh chỉ phụ thuộc (p, h) → ra.<p>.h<h>.dinh; da chỉ phụ thuộc K → ra.da.k<K>.* (tự kiểm
giống hệt ở mọi (p, h)); tên/cha giống mọi ca → ra.khung.*. Bản Python của đỉnh = chung.doi_truc_nguoc_diem(dinh)
(đổi trục chỉ hoán vị + đổi dấu nên khứ hồi đúng từng bit); nghi Python lưu kèm (nghi_py).
"""
from __future__ import annotations

import numpy as np

import chung
from _sinh_nguon_khung_vrm import chuoi
from bo_xuong.tu_ncm import KHOA_TAM, tu_newcharmorph
from newcharmorph.tham_so import nap_tham_so

THAM_SO = {"makima": "tham_so_makima.json", "nv_giap_tim_canh": "tham_so_nv_giap_tim_canh.json"}
HA_TAY, KS = (0, 45), (0, 8)


def tep_tham_so(goc_du_lieu):
    return {p: goc_du_lieu / t for p, t in THAM_SO.items()}


def _bang_bao_cao(nv):
    m, km = nv.meta, nv.khung.meta
    return {"ha_tay_do": float(m["ha_tay_do"]), "so_xuong": int(m["so_xuong"]),
            "so_xuong_moi_dinh": int(m["so_xuong_moi_dinh"]),
            "so_xuong_moi_dinh_nguon": int(m["so_xuong_moi_dinh_nguon"]),
            "cat_k4": float(m["cat_lon_nhat_K4"]), "cat_k8": float(m["cat_lon_nhat_K8"]),
            "cat": float(m["cat_lon_nhat"]), "vrm_thieu_bat_buoc": chuoi(km["vrm_thieu_bat_buoc"]),
            "vrm_sai_cay": chuoi(km["vrm_sai_cay"])}


def _giong(ten, a, b):
    if not np.array_equal(a, b):
        raise RuntimeError(f"dung: {ten} lẽ ra giống nhau giữa các ca")


def ca_dung(nguon, goc_du_lieu):
    vao, ra, tom, da_chung, khung_chung = {}, {}, [], {}, None
    for p, tep in tep_tham_so(goc_du_lieu).items():
        P = nap_tham_so(str(tep))
        vao.update({f"{p}.tep": tep.name, f"{p}.thanh_ten": chuoi(P.gia_tri),
                    f"{p}.thanh_gia_tri": np.array(list(P.gia_tri.values()), np.float64)})
        for h in HA_TAY:
            dinh0 = None
            for K in KS:
                nv = tu_newcharmorph(nguon, P.gia_tri, ha_tay_do=h, so_xuong_moi_dinh=K)
                k, c = nv.khung, f"{p}.h{h}.k{K}"
                if dinh0 is None:
                    dinh0 = nv.dinh
                    ra[f"{p}.h{h}.dinh"] = chung.doi_truc_diem(nv.dinh)
                _giong("đỉnh theo K", dinh0, nv.dinh)
                if K in da_chung:
                    _giong("da", da_chung[K][0], nv.da.chi_so), _giong("da", da_chung[K][1], nv.da.trong_so)
                else:
                    da_chung[K] = (nv.da.chi_so, nv.da.trong_so)
                    ra[f"da.k{K}.chi_so"], ra[f"da.k{K}.trong_so"] = nv.da.chi_so, nv.da.trong_so
                if khung_chung is None:
                    khung_chung = (list(k.ten), k.cha.copy())
                    ra["khung.ten"], ra["khung.cha"] = chuoi(k.ten), k.cha
                if khung_chung[0] != list(k.ten) or not np.array_equal(khung_chung[1], k.cha):
                    raise RuntimeError("dung: tên/cha khác giữa các ca")
                tam = k.meta.get(KHOA_TAM, {})
                co = np.array([t in tam for t in k.ten])
                diem = np.array([tam.get(t, [0.0, 0.0, 0.0]) for t in k.ten], np.float64)
                ra.update({f"{c}.nghi": chung.doi_truc_ma_tran(k.nghi), f"{c}.nghi_py": k.nghi, f"{c}.dai": k.dai,
                           f"{c}.vrm_ten": chuoi(k.ten_vrm), f"{c}.vrm_nguon": chuoi(k.ten_vrm.values()),
                           f"{c}.tam_xoay.co": co,
                           f"{c}.tam_xoay.diem": np.where(co[:, None], chung.doi_truc_diem(diem), 0.0)})
                ra.update({f"{c}.bao_cao.{t}": v for t, v in _bang_bao_cao(nv).items()})
                if f"{p}.thanh_da_ap" not in ra:
                    da_ap = nv.meta["thanh"]
                    ra[f"{p}.thanh_da_ap"] = np.array([da_ap[t] for t in P.gia_tri], np.float64)
                    ra[f"{p}.thanh_da_kep"] = np.array([da_ap[t] != float(P.gia_tri[t]) for t in P.gia_tri])
                    tom.append(f"{p}: {len(P.gia_tri)} thanh, kẹp {int(ra[f'{p}.thanh_da_kep'].sum())}")
                y = ra[f"{p}.h{h}.dinh"][:, 1]
                tom.append(f"{c}: {len(nv.dinh)} đỉnh, cao {y.max() - y.min():.4f} m, da {nv.da.chi_so.shape}, "
                           f"cat_k4 {nv.meta['cat_lon_nhat_K4']:.6g}, tâm lệch {list(tam)}")
    return vao, ra, tom
