"""Golden `nguon/da`: bo_xuong.tu_ncm.da_tu_csr (CSR nguồn → Da (N,K)), K ∈ {0, 4, 8}.

    ca_da(nguon, rng) -> (vao, ra, ghi_chu)
Ca:
  antonia   CSR da của nguồn mặc định (36 030 đỉnh, ≤ 6 xương/đỉnh), doi_chi_so = None (Antonia đã cha-trước-con,
            tu_ncm dùng hoán vị đơn vị)
  hoa       CSR nhỏ tự dựng, nhiều trọng số BẰNG NHAU (thử sắp ỔN ĐỊNH) + doi_chi_so là một hoán vị, chỉ số xương
            trong hàng KHÔNG sắp; hàng 1..10 xương
Đầu ra mỗi ca và K: chi_so (N,K') int32, trong_so (N,K') float32, cat_k4, cat_k8, cat (= cat[K]; K=0 → 0).
K=0 → K' = số xương/đỉnh lớn nhất.
"""
from __future__ import annotations

import numpy as np

from bo_xuong.tu_ncm import da_tu_csr


def _hoa(rng):
    N, B = 300, 30
    dem = rng.integers(1, 11, N)
    con_tro = np.concatenate([[0], np.cumsum(dem)]).astype(np.int64)
    xuong = np.concatenate([rng.choice(B, d, replace=False) for d in dem]).astype(np.int32)
    w = []
    for i, d in enumerate(dem):
        loai = i % 3
        if loai == 0:
            v = rng.random(d) + 0.01
        elif loai == 1:
            v = np.ones(d)                                    # bằng nhau hết
        else:
            v = rng.choice([0.1, 0.2, 0.2, 0.3], d)           # trùng một phần
        w.append(v / v.sum())
    doi = rng.permutation(B).astype(np.int32)
    return con_tro, xuong, np.concatenate(w), doi


def ca_da(nguon, rng):
    r = nguon.xuong
    ds = {"antonia": (np.asarray(r.d_con_tro, np.int64), np.asarray(r.d_xuong, np.int32),
                      np.asarray(r.d_trong_so, np.float64), None),
          "hoa": _hoa(rng)}
    vao, ra, tom = {}, {}, []
    for ca, (ct, x, w, doi) in ds.items():
        vao.update({f"{ca}.con_tro": ct, f"{ca}.xuong": x, f"{ca}.trong_so": w})
        if doi is not None:
            vao[f"{ca}.doi_chi_so"] = doi
        for K in (0, 4, 8):
            da, cat = da_tu_csr(ct, x, w, K, doi)
            p = f"{ca}.k{K}"
            ra.update({f"{p}.chi_so": da.chi_so, f"{p}.trong_so": da.trong_so, f"{p}.cat_k4": cat[4],
                       f"{p}.cat_k8": cat[8], f"{p}.cat": cat[K]})
            tom.append(f"{p}: {da.chi_so.shape}, cat_k4 {cat[4]:.6g}, cat_k8 {cat[8]:.6g}")
    return vao, ra, tom
