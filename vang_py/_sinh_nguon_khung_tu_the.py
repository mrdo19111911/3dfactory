"""Golden `nguon/tu_the_doi` (NGUON-4.6): tư thế newcharmorph → ChuyenDong 1 khung (bo_xuong.tu_ncm.
tu_the_sang_chuyen_dong) trên nhân vật dựng bằng `dung` (antonia_e + tham_so_makima.json, hạ tay 0°, K = 0), và
lưới Python newcharmorph.tu_the.dat_tu_the để so LBS. Đầu ra đã đổi trục glTF (`_truc=gltf`).

    ca_tu_the(nguon, goc_du_lieu, rng) -> (vao, ra, ghi_chu, tep_them)
5 tư thế (trục-góc THẾ GIỚI Python, rad): 0 chỉ xương gốc `goc` (lệch tâm: xoay quanh gốc toạ độ) 35°;
1 mọi xương ngẫu nhiên ≤ 40°; 2 tay/chân/cột sống chọn tay; 3 nửa số xương ngẫu nhiên ≤ 40°; 4 mọi xương ≤ 10° + goc 40°.
Tự kiểm: LBS(bo_xuong.dong_hoc, da K=0) của ChuyenDong kỳ vọng so dat_tu_the ≤ 2e-5 m (toàn bộ đỉnh, trước lấy mẫu).
"""
from __future__ import annotations

import numpy as np

import chung
from _sinh_loi_fk import doi_truc_cd
from _sinh_nguon_khung_vrm import chuoi
from bo_xuong import dong_hoc as dh
from bo_xuong.tu_ncm import KHOA_TAM, tu_newcharmorph, tu_the_sang_chuyen_dong
from newcharmorph.tham_so import nap_tham_so
from newcharmorph.tu_the import dat_tu_the

SO_MAU, NGUONG = 4000, 2e-5


def _truc_goc(rng, n, max_do):
    v = rng.normal(size=(n, 3))
    v /= np.linalg.norm(v, axis=1, keepdims=True)
    return v * rng.uniform(0, np.radians(max_do), (n, 1))


def _tu_the(rng, ten):
    B, r = len(ten), np.radians
    t2 = {"upper_arm.L": (0, r(40), 0), "forearm.L": (r(-35), 0, 0), "upper_arm.R": (0, 0, r(25)),
          "thigh.R": (r(30), 0, 0), "shin.R": (r(-40), 0, 0), "spine.001": (r(15), 0, 0), "neck": (0, 0, r(20)),
          "hand.L": (0, r(10), r(-30)), "foot.L": (r(20), 0, 0)}
    nua = sorted(rng.choice(B, B // 2, replace=False).tolist())
    g4 = dict(zip(ten, _truc_goc(rng, B, 10)))
    g4["goc"] = (0.0, 0.0, r(40))
    return [{"goc": (r(35) / np.sqrt(3),) * 3},
            dict(zip(ten, _truc_goc(rng, B, 40))),
            t2,
            dict(zip([ten[i] for i in nua], _truc_goc(rng, len(nua), 40))),
            g4]


def ca_tu_the(nguon, goc_du_lieu, rng):
    tep = goc_du_lieu / "tham_so_makima.json"
    P = nap_tham_so(str(tep))
    nv = tu_newcharmorph(nguon, P.gia_tri, ha_tay_do=0.0, so_xuong_moi_dinh=0)
    k = nv.khung
    mau = np.sort(rng.choice(len(nv.dinh), SO_MAU, replace=False)).astype(np.int32)
    tam = k.meta.get(KHOA_TAM, {})
    co = np.array([t in tam for t in k.ten])
    vao = {"tep": tep.name, "ha_tay_do": 0.0, "so_xuong_moi_dinh": 0, "mau": mau}
    ra = {"khung.ten": chuoi(k.ten), "khung.cha": k.cha, "khung.nghi": chung.doi_truc_ma_tran(k.nghi),
          "tam_xoay.co": co,
          "tam_xoay.diem": np.where(co[:, None], chung.doi_truc_diem(
              np.array([tam.get(t, [0.0, 0.0, 0.0]) for t in k.ten], np.float64)), 0.0),
          "dinh_nghi_mau": chung.doi_truc_diem(nv.dinh[mau])}
    tom = []
    for i, tt in enumerate(_tu_the(rng, list(k.ten))):
        ten = sorted(tt)                                          # thứ tự BTreeMap (Rust); kết quả không phụ thuộc
        v = np.array([np.asarray(tt[t], np.float64).reshape(3) for t in ten])
        cd = tu_the_sang_chuyen_dong(k, {t: v[j] for j, t in enumerate(ten)})
        dinh_py = dat_tu_the(nguon.xuong, nv.dinh, {t: v[j] for j, t in enumerate(ten)})
        lbs = dh.lbs(nv, dh.ma_tran_da(k, cd)[0])
        lech = float(np.linalg.norm(lbs - dinh_py, axis=1).max())
        if not lech <= NGUONG:
            raise RuntimeError(f"tu_the {i}: LBS lệch dat_tu_the {lech:.3g} > {NGUONG}")
        cg = doi_truc_cd(k, cd)
        p = f"t{i}"
        vao.update({f"{p}.ten": chuoi(ten), f"{p}.goc_py": v, f"{p}.goc_gltf": chung.doi_truc_huong(v)})
        ra.update({f"{p}.xoay": cg.xoay, f"{p}.tinh_tien": cg.tinh_tien,
                   f"{p}.dinh_dat_tu_the": chung.doi_truc_diem(dinh_py[mau]),
                   f"{p}.dinh_lbs": chung.doi_truc_diem(lbs[mau]), f"{p}.lech_lbs_max": lech})
        tom.append(f"tu_the {i}: {len(ten)} xương, max góc {np.degrees(np.linalg.norm(v, axis=1).max()):.1f}°, "
                   f"tịnh tiến ≠ 0 ở {int((np.abs(cd.tinh_tien[0]).max(1) > 0).sum())} xương, "
                   f"LBS vs dat_tu_the {lech:.3g} m")
    return vao, ra, tom, [tep]
