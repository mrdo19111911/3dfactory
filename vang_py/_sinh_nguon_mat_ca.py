"""Ca golden mặt có SẴN trong dữ liệu nguồn — NGUON-7.1: L3 (33 hình), 93 nhóm trọng số đầu, khớp rigify mặt.
Mỗi hàm trả (vao: dict, ra: dict, ghi_chu: str, tep_dung: list[khoá TEP]). Hệ glTF qua `chung.doi_truc_*`.
"""
from __future__ import annotations

import numpy as np

import chung
from _sinh_nguon_mat_doc import GOC, GOC_MAT, TEP, doc_goi_tho, goc_ten, la_nhom_mat

HINH_THAN = ("ToeCurl", "ToeSpread")          # 2 hình L3 không thuộc mặt
GOC_KHOP_THEM = ("face", "lip-handle")         # xương rigify mặt không có nhóm trọng số (gốc mặt, tay nắm môi)


def tuong_doi(k: str) -> str:
    return str(TEP[k].relative_to(GOC)).replace("\\", "/")


def nen_py() -> np.ndarray:
    """Lưới nền mặc định của antonia_e.npz (float32 → float64), hệ Python."""
    with np.load(TEP["antonia_e"], allow_pickle=False) as z:
        return z["nen"][int(z["kieu_mac_dinh"])].astype(np.float64)


def ca_l3():
    ten, ct, cs, dl = doc_goi_tho(TEP["l3"], "delta")
    dl = np.asarray(dl, np.float32)
    so = np.diff(ct).astype(np.int32)
    max_mm = np.array([np.linalg.norm(dl[ct[i]:ct[i + 1]].astype(np.float64), axis=1).max() * 1e3
                       if so[i] else 0.0 for i in range(len(ten))])
    vao = {"tep": tuong_doi("l3"), "khoa": ["names", "cnt", "idx", "delta"]}
    ra = {"ten": ten, "con_tro": ct, "chi_so": cs, "so_dinh": so,
          "delta": chung.doi_truc_huong(dl).astype(np.float32),     # đổi dấu/hoán trục → không mất bit
          "delta_py": dl, "o_mat": np.array([t not in HINH_THAN for t in ten]), "max_mm": max_mm}
    ghi = (f"{len(ten)} hình L3 ({int(ra['o_mat'].sum())} ở mặt + {', '.join(HINH_THAN)}); CSR theo hình, "
           "delta glTF = (dx, dz, −dy) của delta_py; giữ nguyên mọi ô (kể cả delta = 0) và thứ tự tệp")
    return vao, ra, ghi, ["l3", "antonia_e"]


def ca_nhom():
    ten, ct, cs, w = doc_goi_tho(TEP["w_rigify"], "weights")
    chon = [i for i, t in enumerate(ten) if la_nhom_mat(t)]
    cs_ds, w_ds, con_tro = [], [], [0]
    for i in chon:
        a, b = ct[i], ct[i + 1]
        if (np.diff(cs[a:b]) <= 0).any():
            raise ValueError(f"nhóm {ten[i]}: chỉ số đỉnh không tăng ngặt")
        cs_ds.append(cs[a:b]), w_ds.append(np.asarray(w[a:b], np.float32)), con_tro.append(con_tro[-1] + b - a)
    w93 = np.concatenate(w_ds)
    vao = {"tep": tuong_doi("w_rigify"), "khoa": ["names", "cnt", "idx", "weights"], "so_nhom_tep": len(ten)}
    ra = {"ten": [ten[i] for i in chon], "chi_so_tep": np.array(chon, np.int32),
          "vung": [goc_ten(ten[i]) for i in chon], "con_tro": np.array(con_tro, np.int64),
          "chi_so": np.concatenate(cs_ds), "trong_so": w93, "so_o_khong": int((w93 == 0).sum())}
    ghi = (f"{len(chon)}/{len(ten)} nhóm (gốc tên ∈ {list(GOC_MAT)}, tiền tố DEF-/MCH-/ORG-), thứ tự tệp, KHÔNG gộp "
           f"vào head; CSR theo nhóm, đỉnh tăng ngặt; giữ {ra['so_o_khong']} ô trọng số = 0 như tệp")
    return vao, ra, ghi, ["w_rigify"]


def _khop_mat(ten_khop: list) -> list:
    """Chỉ số khớp thuộc mặt: xương (bỏ 'joint_' và '_head'/'_tail') có gốc ∈ GOC_MAT ∪ GOC_KHOP_THEM."""
    return [j for j, t in enumerate(ten_khop) if goc_ten(t[6:-5]) in GOC_MAT + GOC_KHOP_THEM]


def ca_khop():
    with np.load(TEP["antonia_e"], allow_pickle=False) as z:
        kt = [str(t) for t in z["xuong.khop_ten"]]
        kct, kcs, kw, klech = (z[f"xuong.{k}"] for k in ("k_con_tro", "k_chi_so", "k_trong_so", "k_lech"))
    nen = nen_py()
    chon = _khop_mat(kt)
    cs_ds, w_ds, con_tro, vt = [], [], [0], []
    for j in chon:
        a, b = int(kct[j]), int(kct[j + 1])
        cs_ds.append(kcs[a:b]), w_ds.append(kw[a:b]), con_tro.append(con_tro[-1] + b - a)
        vt.append((nen[kcs[a:b]] * kw[a:b, None]).sum(0) + klech[j])
    vt, lech = np.array(vt), klech[chon]
    xuong = [kt[j][6:-5] for j in chon]
    ds_xuong = list(dict.fromkeys(xuong))
    dau = [next((i for i, j in enumerate(chon) if kt[j] == f"joint_{x}_head"), -1) for x in ds_xuong]
    duoi = [next((i for i, j in enumerate(chon) if kt[j] == f"joint_{x}_tail"), -1) for x in ds_xuong]
    # Đầu thiếu (xương nối liền cha trong metarig): suy theo chuỗi số X.00k ← đuôi X.00(k−1) (X.001 ← đuôi X).
    def _truoc(x):
        g, _, so = x.rpartition(".")
        return None if not (so.isdigit() and len(so) == 3) else (g if int(so) == 1 else f"{g}.{int(so) - 1:03d}")
    dau_suy = [d if d >= 0 else (duoi[ds_xuong.index(_truoc(x))] if _truoc(x) in ds_xuong else -1)
               for x, d in zip(ds_xuong, dau)]
    w64 = np.concatenate(w_ds)
    vao = {"tep": tuong_doi("antonia_e"), "khoa": ["xuong.khop_ten", "xuong.k_con_tro", "xuong.k_chi_so",
                                                  "xuong.k_trong_so", "xuong.k_lech", "nen"]}
    ra = {"ten": [kt[j] for j in chon], "chi_so_tep": np.array(chon, np.int32), "xuong": xuong,
          "la_duoi": np.array([kt[j].endswith("_tail") for j in chon]), "con_tro": np.array(con_tro, np.int64),
          "chi_so": np.concatenate(cs_ds).astype(np.int32), "trong_so": w64.astype(np.float32),
          "trong_so_f64": w64, "lech": chung.doi_truc_diem(lech), "lech_py": lech,
          "vi_tri": chung.doi_truc_diem(vt), "vi_tri_py": vt,
          "ds_xuong.ten": ds_xuong, "ds_xuong.khop_dau": np.array(dau, np.int32),
          "ds_xuong.khop_duoi": np.array(duoi, np.int32), "ds_xuong.dau_suy": np.array(dau_suy, np.int32),
          "ds_xuong.co_nhom": np.array([goc_ten(x) in GOC_MAT for x in ds_xuong])}
    ghi = (f"{len(chon)} khớp mặt / {len(kt)} khớp của {len(ds_xuong)} xương (gốc ∈ GOC_MAT + {list(GOC_KHOP_THEM)}); "
           f"{sum(d < 0 for d in dau)} xương không có khớp đầu riêng, suy theo chuỗi số còn "
           f"{sum(d < 0 for d in dau_suy)} (đầu chuỗi: nối cha trong metarig.blend, cần MAT/Blender); "
           "trọng số ĐÃ chuẩn hoá Σ=1 (antonia_e), lech = k_lech (toàn 0 ở Antonia); vi_tri = Σ w·nen + lech (f64)")
    return vao, ra, ghi, ["antonia_e", "k_rigify", "cau_hinh"]
