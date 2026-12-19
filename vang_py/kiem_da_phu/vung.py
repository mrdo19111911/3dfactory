"""Chọn vùng đo (ở TƯ THẾ NGHỈ, trên da GỐC của nhân vật chưa có xương phụ → cùng một tập cho mọi phương án)."""
import numpy as np
from scipy.spatial import cKDTree


def cay_con(kh, i):
    m = np.zeros(kh.so_xuong, bool)
    m[i] = True
    for j in range(i + 1, kh.so_xuong):
        m[j] = kh.cha[j] >= 0 and m[kh.cha[j]]
    return m


def w_tren(nv, mat_na_xuong):
    """(N,) tổng trọng số của đỉnh trên tập xương."""
    return (nv.da.trong_so.astype(np.float64) * mat_na_xuong[nv.da.chi_so]).sum(1)


def tam_khop(kh, vrm):
    return kh.nghi[kh.vi_tri(kh.ten_vrm[vrm]), :3, 3]


def tam_V(nv, vrm_duoi):
    """Tam giác của đoạn −0,4…0,4 chiều dài xương dưới quanh khớp, đỉnh thuộc nhánh (dưới + cha) ≥ 0,5, cùng bên."""
    kh = nv.khung
    i = kh.vi_tri(kh.ten_vrm[vrm_duoi])
    m = cay_con(kh, i)
    m[kh.cha[i]] = True
    t = (nv.dinh - kh.nghi[i, :3, 3]) @ kh.nghi[i, :3, 1] / kh.dai[i]
    c0 = kh.nghi[i, :3, 3]
    chon = (t >= -0.4) & (t <= 0.4) & (w_tren(nv, m) >= 0.5) & (nv.dinh[:, 0] * np.sign(c0[0]) > 0)
    return nv.tam[chon[nv.tam].all(1)]


def tam_vung(nv, vrm_duoi, R, vrm_ho=None):
    """Tam giác có cả ba đỉnh cách tâm khớp < R, cùng bên; vrm_ho: thêm điều kiện đỉnh thuộc nhánh xương ấy ≥ 0,5."""
    kh = nv.khung
    c0 = tam_khop(kh, vrm_duoi)
    chon = (np.linalg.norm(nv.dinh - c0, axis=1) < R) & (nv.dinh[:, 0] * np.sign(c0[0]) > 0)
    if vrm_ho is not None:
        chon &= w_tren(nv, cay_con(kh, kh.vi_tri(kh.ten_vrm[vrm_ho]))) >= 0.5
    return nv.tam[chon[nv.tam].all(1)]


def dinh_gan(nv, vrm_duoi, R, vrm_ho=None):
    kh = nv.khung
    c0 = tam_khop(kh, vrm_duoi)
    chon = (np.linalg.norm(nv.dinh - c0, axis=1) < R) & (nv.dinh[:, 0] * np.sign(c0[0]) > 0)
    if vrm_ho is not None:
        chon &= w_tren(nv, cay_con(kh, kh.vi_tri(kh.ten_vrm[vrm_ho]))) >= 0.5
    return np.nonzero(chon)[0]


def ban_doi_xung(nv, tol=1e-5):
    """(chỉ số đỉnh, chỉ số đỉnh gương) cho các đỉnh có cặp gương x → −x trong tol."""
    d, j = cKDTree(nv.dinh).query(nv.dinh * [-1.0, 1.0, 1.0])
    co = (d < tol) & (nv.dinh[:, 0] > 1e-4)
    return np.nonzero(co)[0], j[co]


def R_troi(nv, M):
    """(N,3,3) xoay của xương có trọng số lớn nhất ở mỗi đỉnh (da gốc)."""
    k = np.argmax(nv.da.trong_so, axis=1)
    return M[nv.da.chi_so[np.arange(len(k)), k], :3, :3]
