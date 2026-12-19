"""Tien xu ly 2D cho nang_3d: lap khung trong, loc diem tin cay thap, COCO-17 -> H36M-17, chuan hoa.

Thu tu H36M (MotionBERT dung): xem TEN_KHOP_H36M. Diem tong hop tu COCO:
  hong_giua = TB 2 hong; nguc = TB 2 vai; cot_song = TB(hong_giua, nguc);
  mui = mui COCO; dinh_dau = tai + 0.7*(tai - nguc), tai = TB 2 tai co trong so tin cay (COCO khong co dinh dau).
"""
import json

import numpy as np

TEN_KHOP_H36M = ["hong_giua", "hong_phai", "goi_phai", "co_chan_phai", "hong_trai", "goi_trai",
                 "co_chan_trai", "cot_song", "nguc", "mui", "dinh_dau", "vai_trai", "khuyu_trai",
                 "co_tay_trai", "vai_phai", "khuyu_phai", "co_tay_phai"]
# chi so COCO cho cac khop H36M lay thang
COCO_THANG = {1: 12, 2: 14, 3: 16, 4: 11, 5: 13, 6: 15, 9: 0,
              11: 5, 12: 7, 13: 9, 14: 6, 15: 8, 16: 10}
NGUONG_TIN_CAY = 0.3
HE_SO_DINH_DAU = 0.7


def doc_2d(duong):
    """Doc JSON cua do_dang_video -> (fps, rong, cao, mang [T,17,3] COCO, NaN o khung null)."""
    with open(duong, encoding="utf-8") as f:
        d = json.load(f)
    khung = d["khung"]
    a = np.full((len(khung), 17, 3), np.nan)
    for i, k in enumerate(khung):
        diem = k.get("diem") if isinstance(k, dict) else k
        if diem is not None:
            a[i] = np.asarray(diem, dtype=float)
    return float(d.get("fps") or 30.0), int(d.get("rong", 0)), int(d.get("cao", 0)), a


def _do_dai_khoang(thieu):
    """Moi khung: do dai doan thieu lien tiep chua no (0 neu khong thieu)."""
    ra = np.zeros(len(thieu), dtype=int)
    i = 0
    while i < len(thieu):
        if thieu[i]:
            k = i
            while k < len(thieu) and thieu[k]:
                k += 1
            ra[i:k] = k - i
            i = k
        else:
            i += 1
    return ra


def lap_theo_thoi_gian(a, nguong=NGUONG_TIN_CAY, khoang_toi_da=15):
    """Diem tin cay < nguong hoac NaN coi la thieu; noi suy tuyen tinh theo thoi gian tung khop
    (dau/cuoi giu gia tri gan nhat). Diem lap co tin cay = nguong. Khop thieu o MOI khung -> loi.
    Doan tin cay thap DAI hon khoang_toi_da khung ma YOLO van co toa do (khop bi che, tai phia xa) thi GIU
    toa do YOLO va tin cay goc: noi suy qua doan dai lay vi tri o thoi diem xa (nguoi da di cho khac) -> sai lon."""
    t_len = a.shape[0]
    ra = a.copy()
    t = np.arange(t_len)
    for j in range(a.shape[1]):
        tot = np.isfinite(a[:, j, 2]) & (a[:, j, 2] >= nguong)
        if not tot.any():
            tot = np.isfinite(a[:, j, 2]) & (a[:, j, 2] > 0)
        if not tot.any():
            raise ValueError("khop COCO %d khong thay o khung nao" % j)
        lap = ~tot & ~((_do_dai_khoang(~tot) > khoang_toi_da) & np.isfinite(a[:, j, 2]))
        for c in range(2):
            ra[lap, j, c] = np.interp(t[lap], t[tot], a[tot, j, c])
        ra[lap, j, 2] = nguong
    return ra


def coco_sang_h36m(c):
    """[T,17,3] COCO -> [T,17,3] H36M (tin cay diem tong hop = min thanh phan)."""
    h = np.zeros_like(c)
    for i, j in COCO_THANG.items():
        h[:, i] = c[:, j]

    def tb(p, q):
        r = (p + q) / 2
        r[:, 2] = np.minimum(p[:, 2], q[:, 2])
        return r
    h[:, 0] = tb(c[:, 11], c[:, 12])
    h[:, 8] = tb(c[:, 5], c[:, 6])
    h[:, 7] = tb(h[:, 0], h[:, 8])
    # tai: trung binh co trong so tin cay (nhin nghieng chi thay mot tai -> lay tai do, khong lay tai bi che)
    w = np.stack([c[:, 3, 2], c[:, 4, 2]], 1).clip(1e-3)
    tai = tb(c[:, 3], c[:, 4])
    tai[:, :2] = (w[:, :1] * c[:, 3, :2] + w[:, 1:] * c[:, 4, :2]) / w.sum(1, keepdims=True)
    tai[:, 2] = w.max(1)
    h[:, 10] = tai
    h[:, 10, :2] = tai[:, :2] + HE_SO_DINH_DAU * (tai[:, :2] - h[:, 8, :2])
    h[:, 10, 2] = np.minimum(tai[:, 2], h[:, 8, 2])
    return h


def chuan_hoa(h):
    """Nhu crop_scale cua MotionBERT (scale_range [1,1]): khung vuong bao toan clip -> [-1,1].
    Tra (mang chuan hoa, (xs, ys, scale)) de doi nguoc neu can."""
    xy = h[..., :2]
    xmin, ymin = xy[..., 0].min(), xy[..., 1].min()
    xmax, ymax = xy[..., 0].max(), xy[..., 1].max()
    s = max(xmax - xmin, ymax - ymin)
    if s <= 0:
        raise ValueError("diem 2D suy bien (khung bao bang 0)")
    xs, ys = (xmin + xmax - s) / 2, (ymin + ymax - s) / 2
    ra = h.copy()
    ra[..., :2] = np.clip(((xy - [xs, ys]) / s - 0.5) * 2, -1, 1)
    return ra.astype(np.float32), (xs, ys, s)
