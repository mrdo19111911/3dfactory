"""Ca golden mặt: vật liệu từng tam giác (SUY RA — chỉ số vật liệu thật chỉ có trong char.blend) và 48 mốc mặt.
Mỗi hàm trả (vao, ra, ghi_chu, tep_dung) như `_sinh_nguon_mat_ca`.
"""
from __future__ import annotations

import json

import numpy as np

import chung
from _sinh_nguon_mat_ca import nen_py, tuong_doi
from _sinh_nguon_mat_doc import N_DINH, TEP, doc_goi_tho, doc_tam_tu_faces

# Mã loại = thứ tự enum xuong_kieu::LoaiBe (Da=0, Mat=1, Rang=2, Luoi=3, Loi=4).
LOAI = {"Da": 0, "Mat": 1, "Rang": 2, "Luoi": 3, "Loi": 4}
# Mảnh suy ra: (tên, loại, ô vật liệu đề nghị trong config.yaml `materials`).
MANH = (("da", "Da", 2), ("cau_mat_L", "Mat", 8), ("cau_mat_R", "Mat", 8), ("mong_mat_L", "Mat", 1),
        ("mong_mat_R", "Mat", 1), ("rang_tren", "Rang", 4), ("rang_duoi", "Rang", 4), ("luoi", "Luoi", 4))
NGUONG = 0.5          # đỉnh thuộc răng/lưỡi khi tổng trọng số nhóm ≥ ngưỡng này


def thanh_phan(tam: np.ndarray, n: int) -> np.ndarray:
    """Nhãn thành phần liên thông theo cạnh tam giác (union–find, nhãn = đỉnh nhỏ nhất của thành phần)."""
    cha = np.arange(n)

    def goc(x):
        while cha[x] != x:
            cha[x] = cha[cha[x]]
            x = cha[x]
        return x
    for a, b in np.concatenate([tam[:, [0, 1]], tam[:, [1, 2]]]):
        ra, rb = goc(a), goc(b)
        if ra != rb:
            cha[max(ra, rb)] = min(ra, rb)
    return np.array([goc(i) for i in range(n)])


def _trong_so(ten_ds, ct, cs, w, ten):
    a = np.zeros(N_DINH)
    i = ten_ds.index(ten)
    a[cs[ct[i]:ct[i + 1]]] = w[ct[i]:ct[i + 1]]
    return a


def manh_dinh(tam, nen):
    """Mảnh của từng đỉnh (chỉ số vào MANH). Mắt: 4 thành phần nhỏ (≠ thành phần lớn nhất), 514 đỉnh = cầu,
    còn lại = mống; bên L khi tâm x > 0 (Python: +x = trái nhân vật). Răng/lưỡi theo trọng số rigify ≥ NGUONG."""
    tp = thanh_phan(tam, N_DINH)
    nhan, dem = np.unique(tp, return_counts=True)
    manh = np.zeros(N_DINH, np.int32)
    for nh, d in zip(nhan, dem):
        if d == dem.max():
            continue
        chon = tp == nh
        manh[chon] = (1 if d == dem[dem < dem.max()].max() else 3) + (0 if nen[chon, 0].mean() > 0 else 1)
    t, ct, cs, w = doc_goi_tho(TEP["w_rigify"], "weights")
    tren, duoi = _trong_so(t, ct, cs, w, "ORG-teeth.T"), _trong_so(t, ct, cs, w, "ORG-teeth.B")
    luoi = sum(_trong_so(t, ct, cs, w, f"DEF-tongue{h}") for h in ("", ".001", ".002"))
    da = manh == 0
    manh[da & (tren + duoi >= NGUONG)] = np.where(tren >= duoi, 5, 6)[da & (tren + duoi >= NGUONG)]
    manh[da & (luoi >= NGUONG) & (manh == 0)] = 7
    return manh, len(nhan)


def ca_vat_lieu():
    with np.load(TEP["antonia_e"], allow_pickle=False) as z:
        tam = z["tam"].astype(np.int64)
    nen = nen_py()
    _, mat_goc = doc_tam_tu_faces()
    manh_d, so_tp = manh_dinh(tam, nen)
    m3 = manh_d[tam]
    # Tam giác: mảnh có ≥ 2/3 đỉnh; ba đỉnh ba mảnh khác nhau → "da".
    manh_t = np.where(m3[:, 0] == m3[:, 1], m3[:, 0], np.where(m3[:, 2] == m3[:, 1], m3[:, 1],
                                                                np.where(m3[:, 0] == m3[:, 2], m3[:, 0], 0)))
    thu_tu = np.argsort(manh_t, kind="stable").astype(np.int32)
    dem = np.bincount(manh_t, minlength=len(MANH))
    bien = np.concatenate([[0], np.cumsum(dem)])
    import yaml
    with open(TEP["cau_hinh"], encoding="utf-8") as f:
        o_vl = list(yaml.safe_load(f)["materials"])
    vao = {"tep_tam": tuong_doi("antonia_e"), "tep_nhom": tuong_doi("w_rigify"), "tep_mat": tuong_doi("faces"),
           "nguong": NGUONG}
    ra = {"nguon": "suy", "manh.ten": [m[0] for m in MANH], "manh.loai": np.array([LOAI[m[1]] for m in MANH], np.int32),
          "manh.vat_lieu": np.array([m[2] for m in MANH], np.int32), "manh_dinh": manh_d, "manh_tam": manh_t,
          "tam_tron": np.count_nonzero((m3[:, 0] != m3[:, 1]) | (m3[:, 1] != m3[:, 2])),
          "thu_tu": thu_tu, "nhom.bat_dau": bien[:-1].astype(np.int32), "nhom.ket_thuc": bien[1:].astype(np.int32),
          "nhom.loai": np.array([LOAI[m[1]] for m in MANH], np.int32),
          "nhom.vat_lieu": np.array([m[2] for m in MANH], np.int32), "mat_goc": mat_goc,
          "o_vat_lieu": o_vl, "so_thanh_phan": so_tp}
    ghi = ("SUY RA (không phải material_index của char.blend): mảnh đỉnh theo thành phần liên thông + trọng số "
           f"ORG-teeth.T/B, DEF-tongue* ≥ {NGUONG}; tam giác theo đa số đỉnh; NhomLuoi sau khi sắp tam giác ổn định "
           "theo mảnh (thu_tu). Lợi/túi miệng (Loi) và giác mạc/lòng trắng/đồng tử KHÔNG tách được → chưa có.")
    return vao, ra, ghi, ["antonia_e", "w_rigify", "faces", "cau_hinh"]


def ca_moc():
    with np.load(TEP["mau_moc"], allow_pickle=False) as z:
        ten, mcs, dg = [str(t) for t in z["moc_ten"]], z["moc_chi_so"], z["meta.dinh_goc"]
        meta, dinh_mau = json.loads(str(z["meta"])), z["dinh"].astype(np.float64)
    nen = nen_py()
    cs = dg[mcs].astype(np.int32)
    M = np.array(meta["M_goc_sang_mau"])
    lech_mau = np.abs(nen[cs] @ M[:3, :3].T + M[:3, 3] - dinh_mau[mcs]).max()
    if lech_mau > 1e-6:
        raise ValueError(f"mốc: đỉnh Antonia ≠ đỉnh mẫu ({lech_mau:.3g} m)")
    uoc = meta.get("moc_uoc_luong", {})
    ut = sorted(uoc)
    ucs = dg[np.array([uoc[t] for t in ut], np.int64)].astype(np.int32) if ut else np.zeros(0, np.int32)
    vao = {"tep": tuong_doi("mau_moc"), "khoa": ["moc_ten", "moc_chi_so", "meta.dinh_goc", "meta"],
           "moc_chi_so_mau": mcs}
    ra = {"ten": ten, "chi_so": cs, "trong_so": np.ones(len(ten), np.float32), "lech": np.zeros((len(ten), 3)),
          "vi_tri": chung.doi_truc_diem(nen[cs]), "vi_tri_py": nen[cs],
          "lech_bat_m": np.array([meta["moc_lech_m"].get(t, np.nan) for t in ten]),
          "nguon_moc": [meta["nguon_moc"].get(t, "") for t in ten], "lech_mau_m": lech_mau,
          "uoc.ten": ut,"uoc.chi_so": ucs, "uoc.vi_tri": chung.doi_truc_diem(nen[ucs]),
          "uoc.tan_man_m": np.array([meta["moc_uoc_luong_tt"][t]["tan_man_m"] for t in ut])}
    trung = len(cs) - len(np.unique(cs))
    ghi = (f"{len(ten)} mốc = đỉnh Antonia dinh_goc[moc_chi_so] của mẫu thu_vien_net (KhopDinh 1 đỉnh, w=1, lech=0); "
           f"{trung} cặp mốc trùng đỉnh; uoc.* = {len(ut)} mốc ƯỚC LƯỢNG (mày, má) — KHÔNG thuộc 48")
    return vao, ra, ghi, ["mau_moc", "antonia_e"]
