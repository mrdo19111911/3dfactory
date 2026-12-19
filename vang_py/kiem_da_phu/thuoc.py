"""Thước đo ĐỘC LẬP cho đợt kiểm xương phụ (người kiểm tự viết; không dùng _phu_do / do_da của tác giả làm thước).

    the_tich_nap(x, tam)            thể tích mảnh lưới, đóng mỗi vòng biên bằng nắp quạt về trọng tâm vòng
    phap_tuyen(x, tam)              pháp tuyến chưa chuẩn hoá (n, 3)
    dem_lat(n0, n1, R_tam)          tam giác có pháp tuyến mới ngược pháp tuyến nghỉ đã xoay theo xương trội
    cap_xuyen(x, tam)               mặt nạ tam giác dính vào ít nhất một cặp tự xuyên + số cặp
    nep_moi(x0, x1, tam)            cạnh trong có góc nhị diện > 60° mà lúc nghỉ < 30°
    gian(x0, x1, tam)               cạnh giãn lớn nhất, số tam giác diện tích > 2 lần, < 0,5 lần
"""
import numpy as np
from scipy.spatial import cKDTree


def _canh(tam):
    return np.concatenate([tam[:, [0, 1]], tam[:, [1, 2]], tam[:, [2, 0]]]).astype(np.int64)


def the_tich_nap(x, tam):
    """|thể tích có dấu| (m³) sau khi đóng nắp quạt từng vòng biên (vòng = thành phần liên thông của cạnh biên)."""
    tam = np.asarray(tam, np.int64)
    o = x[np.unique(tam)].mean(0)
    p = x - o
    v = np.einsum("ni,ni->", p[tam[:, 0]], np.cross(p[tam[:, 1]], p[tam[:, 2]]))
    e = _canh(tam)
    khoa = e[:, 0] * (len(x) + 1) + e[:, 1]
    nguoc = e[:, 1] * (len(x) + 1) + e[:, 0]
    bien = e[~np.isin(khoa, nguoc)]
    if len(bien):
        # gom vòng bằng hợp-tìm trên đỉnh biên
        dinh = np.unique(bien)
        chi = {int(d): k for k, d in enumerate(dinh)}
        cha = np.arange(len(dinh))

        def tim(a):
            while cha[a] != a:
                cha[a] = cha[cha[a]]
                a = cha[a]
            return a
        for a, b in bien:
            ra, rb = tim(chi[int(a)]), tim(chi[int(b)])
            if ra != rb:
                cha[ra] = rb
        goc = np.array([tim(chi[int(a)]) for a in bien[:, 0]])
        for g in np.unique(goc):
            eb = bien[goc == g]
            m = x[np.unique(eb)].mean(0) - o
            # nắp (j, i, m) đi ngược chiều cạnh biên (i → j) của mảnh lưới
            v += np.einsum("ni,ni->", p[eb[:, 1]], np.cross(p[eb[:, 0]], np.broadcast_to(m, (len(eb), 3))))
    return abs(float(v)) / 6.0


def phap_tuyen(x, tam):
    a, b, c = x[tam[:, 0]], x[tam[:, 1]], x[tam[:, 2]]
    return np.cross(b - a, c - a)


def dem_lat(n0, n1, R_tam):
    """R_tam (n,3,3): xoay kỳ vọng của mỗi tam giác. Trả mặt nạ lật."""
    ky_vong = np.einsum("nij,nj->ni", R_tam, n0)
    return np.einsum("ni,ni->n", ky_vong, n1) < 0


def _canh_cat_tam(p, q, A, B, C):
    """Đoạn p→q có xuyên qua trong tam giác ABC không — cách mặt phẳng + kiểm cùng phía (khác thuật toán MT)."""
    n = np.cross(B - A, C - A)
    dp = np.einsum("ni,ni->n", n, p - A)
    dq = np.einsum("ni,ni->n", n, q - A)
    cat = dp * dq < 0
    t = dp / np.where(cat, dp - dq, 1.0)
    s = p + t[:, None] * (q - p)
    c1 = np.einsum("ni,ni->n", np.cross(B - A, s - A), n)
    c2 = np.einsum("ni,ni->n", np.cross(C - B, s - B), n)
    c3 = np.einsum("ni,ni->n", np.cross(A - C, s - C), n)
    return cat & (c1 > 0) & (c2 > 0) & (c3 > 0)


def cap_xuyen(x, tam):
    """(mặt nạ tam giác dính cặp xuyên, số cặp) — cặp tam giác KHÔNG chung đỉnh cắt nhau."""
    P = x[tam]
    tam_tam = P.mean(1)
    rho = np.linalg.norm(P - tam_tam[:, None], axis=2).max(1)
    cay = cKDTree(tam_tam)
    cap = cay.query_pairs(2.0 * rho.max() + 1e-12, output_type="ndarray")
    if len(cap) == 0:
        return np.zeros(len(tam), bool), 0
    i, j = cap[:, 0], cap[:, 1]
    gan = np.linalg.norm(tam_tam[i] - tam_tam[j], axis=1) <= rho[i] + rho[j]
    i, j = i[gan], j[gan]
    chung = (tam[i][:, :, None] == tam[j][:, None, :]).any((1, 2))
    i, j = i[~chung], j[~chung]
    cat = np.zeros(len(i), bool)
    for a, b in ((i, j), (j, i)):
        for k in range(3):
            cat |= _canh_cat_tam(P[a, k], P[a, (k + 1) % 3], P[b, 0], P[b, 1], P[b, 2])
    m = np.zeros(len(tam), bool)
    m[i[cat]] = True
    m[j[cat]] = True
    return m, int(cat.sum())


def nep_moi(x0, x1, tam):
    """Số cạnh trong (đúng 2 tam giác) có nhị diện > 60° ở tư thế mới mà < 30° lúc nghỉ; và mặt nạ tam giác."""
    e = np.sort(_canh(tam), axis=1)
    so_tam = np.tile(np.arange(len(tam)), 3)
    khoa = e[:, 0] * (int(tam.max()) + 1) + e[:, 1]
    thu_tu = np.argsort(khoa, kind="stable")
    k = khoa[thu_tu]
    doi = np.nonzero(k[1:] == k[:-1])[0]
    t1, t2 = so_tam[thu_tu[doi]], so_tam[thu_tu[doi + 1]]

    def goc(x):
        n = phap_tuyen(x, tam)
        n = n / np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-30)
        return np.degrees(np.arccos(np.clip(np.einsum("ni,ni->n", n[t1], n[t2]), -1, 1)))
    moi = (goc(x0) < 30) & (goc(x1) > 60)
    m = np.zeros(len(tam), bool)
    m[t1[moi]] = True
    m[t2[moi]] = True
    return int(moi.sum()), m


def gian(x0, x1, tam):
    d = lambda x: np.linalg.norm(x[tam] - x[tam][:, [1, 2, 0]], axis=2)  # noqa: E731
    ti_canh = d(x1) / np.maximum(d(x0), 1e-12)
    dt = np.linalg.norm(phap_tuyen(x1, tam), axis=1) / np.maximum(np.linalg.norm(phap_tuyen(x0, tam), axis=1), 1e-30)
    return {"canh_max": float(ti_canh.max()), "canh_min": float(ti_canh.min()),
            "gian2": int((dt > 2).sum()), "bep05": int((dt < 0.5).sum())}
