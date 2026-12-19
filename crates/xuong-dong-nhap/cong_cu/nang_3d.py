"""Nang diem khop 2D (JSON cua do_dang_video) len 3D bang MotionBERT-Lite, chay cuc bo.

Cach goi (python cua _moi_truong_yolo):
  python nang_3d.py <2d.json> <3d.json> [--cao 1.70] [--cat-hz 6] [--giu-truc] [--cpu]

Ra: {"fps", "ten_khop" (17 khop H36M, ten Viet), "khung": [[[x,y,z]x17]...], ...}
  don vi met; truc Y len, nguoi nhin ve +Z (phia camera), trai nguoi = +X (nhu glTF);
  bang chan thap nhat (co chan thap nhat tru do cao co chan) cham y=0; khung dau hong_giua o x=z=0.
Ti le tuyet doi: MotionBERT ra toa do chuan hoa -> nhan sao cho chieu cao khung xuong
  (co chan -> dinh dau, trung vi theo khung) = 0.95 * --cao (mac dinh 1.70 m).
Lam muot: loc Gauss hai chieu (khong lech pha), tan so cat -3 dB = --cat-hz (mac dinh 6 Hz).
Dung thang: xoay nho nhat dua huong "len" trung vi cua than (co chan->hong->nguc) ve +Y
  (bu camera nghieng); --giu-truc de tat.
"""
import argparse
import json
import os

import numpy as np

import nang_tien_xu_ly as tx

THU_MUC = os.path.dirname(os.path.abspath(__file__))
TRONG_SO = os.path.join(THU_MUC, "_trong_so", "motionbert_lite_h36m_global.bin")
DAI_CUA_SO, BUOC_CUA_SO = 243, 121
TRAI, PHAI = [4, 5, 6, 11, 12, 13], [1, 2, 3, 14, 15, 16]
TI_LE_KHUNG_XUONG = 0.95   # (co chan -> dinh dau) / chieu cao nguoi
TI_LE_CO_CHAN = 0.045      # do cao co chan tren san / chieu cao nguoi


def lat(x):
    """Lat ngang (nhu flip_data cua MotionBERT): doi dau x, doi trai/phai."""
    y = x.clone()
    y[..., 0] *= -1
    y[..., TRAI + PHAI, :] = y[..., PHAI + TRAI, :]
    return y


def chay_mo_hinh(vao, thiet_bi):
    """vao [T,17,3] chuan hoa -> [T,17,3] (toa do camera chuan hoa). Cua so 243 khung chong lan,
    can z theo phan chong lan, trung binh co trong so tam giac; kem lat ngang (TTA)."""
    import torch
    from mb_mo_hinh import nap_mo_hinh
    m = nap_mo_hinh(TRONG_SO, thiet_bi)
    t_len = len(vao)
    bat_dau = [0] if t_len <= DAI_CUA_SO else sorted(
        set(list(range(0, t_len - DAI_CUA_SO, BUOC_CUA_SO)) + [t_len - DAI_CUA_SO]))
    tong = np.zeros((t_len, 17, 3))
    trong = np.zeros(t_len)
    with torch.no_grad():
        for a in bat_dau:
            x = torch.from_numpy(vao[a:a + DAI_CUA_SO][None]).to(thiet_bi)
            y = (m(x) + lat(m(lat(x)))) / 2
            y = y[0].float().cpu().numpy()
            y[..., 2] -= y[0, 0, 2]
            n = len(y)
            co = trong[a:a + n] > 0
            if co.any():  # can do sau cua so moi theo phan da co
                cu = tong[a:a + n][co, 0, 2] / trong[a:a + n][co]
                y[..., 2] += np.mean(cu - y[co, 0, 2])
            w = np.minimum(np.arange(1, n + 1), np.arange(n, 0, -1)).astype(float)
            tong[a:a + n] += y * w[:, None, None]
            trong[a:a + n] += w
    return tong / trong[:, None, None]


def xoay_tu_den(a, b):
    """Ma tran xoay nho nhat dua vec don vi a -> b."""
    v, c = np.cross(a, b), float(np.dot(a, b))
    if c < -0.999999:
        return np.diag([1.0, -1.0, -1.0])
    k = np.array([[0, -v[2], v[1]], [v[2], 0, -v[0]], [-v[1], v[0], 0]])
    return np.eye(3) + k + k @ k / (1 + c)


def don_vi(v):
    return v / np.linalg.norm(v, axis=-1, keepdims=True).clip(1e-9)


def dung_thang(p):
    goc, nguc = p[:, 0], p[:, 8]
    chan = (p[:, 3] + p[:, 6]) / 2
    len_ = np.median(don_vi(don_vi(nguc - goc) + don_vi(goc - chan)), axis=0)
    r = xoay_tu_den(don_vi(len_), np.array([0.0, 1.0, 0.0]))
    return p @ r.T


def chieu_cao_khung(p):
    d = lambda i, j: np.median(np.linalg.norm(p[:, i] - p[:, j], axis=-1))
    chan = (d(1, 2) + d(2, 3) + d(4, 5) + d(5, 6)) / 2
    return chan + d(0, 7) + d(7, 8) + d(8, 10)


def lam_muot(p, fps, cat_hz):
    """Loc Gauss khong lech pha; sigma (giay) = 0.1325 / cat_hz (-3 dB tai cat_hz)."""
    sigma = 0.1325 / cat_hz * fps
    if sigma < 0.3 or len(p) < 3:
        return p
    r = int(np.ceil(3 * sigma))
    k = np.exp(-0.5 * (np.arange(-r, r + 1) / sigma) ** 2)
    k /= k.sum()
    pad = np.pad(p, ((r, r), (0, 0), (0, 0)), mode="reflect" if len(p) > r else "edge")
    return np.apply_along_axis(lambda s: np.convolve(s, k, mode="valid"), 0, pad)


def nang(duong_vao, duong_ra, cao=1.70, cat_hz=6.0, giu_truc=False, cpu=False):
    import torch
    thiet_bi = "cuda" if torch.cuda.is_available() and not cpu else "cpu"
    fps, _, _, coco = tx.doc_2d(duong_vao)
    thieu = float(np.mean(~np.isfinite(coco[:, :, 2]).all(1)))
    if thieu > 0.3:
        print("CANH BAO: %.0f%% khung khong thay nguoi -> 3D phan lon la noi suy, khong dang tin" % (100 * thieu))
    h36 = tx.coco_sang_h36m(tx.lap_theo_thoi_gian(coco, khoang_toi_da=max(1, int(0.5 * fps))))
    vao, _ = tx.chuan_hoa(h36)
    p = chay_mo_hinh(vao, thiet_bi)
    p = p * np.array([1.0, -1.0, -1.0])  # camera (y xuong, z vao) -> Y len, nguoi nhin +Z
    if not giu_truc:
        p = dung_thang(p)
    p *= TI_LE_KHUNG_XUONG * cao / chieu_cao_khung(p)
    p = lam_muot(p, fps, cat_hz)
    p[..., 1] -= p[:, [3, 6], 1].min() - TI_LE_CO_CHAN * cao
    p[..., [0, 2]] -= p[0, 0, [0, 2]]
    with open(duong_ra, "w", encoding="utf-8") as f:
        json.dump({"fps": fps, "ten_khop": tx.TEN_KHOP_H36M, "don_vi": "m",
                   "truc": "Y len, nguoi nhin +Z, trai nguoi +X", "chieu_cao_m": cao,
                   "loc_thong_thap_hz": cat_hz, "mo_hinh": "MotionBERT-Lite h36m_global",
                   "khung": np.round(p, 5).tolist()}, f)
    return p, thiet_bi


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("vao")
    ap.add_argument("ra")
    ap.add_argument("--cao", type=float, default=1.70)
    ap.add_argument("--cat-hz", type=float, default=6.0)
    ap.add_argument("--giu-truc", action="store_true")
    ap.add_argument("--cpu", action="store_true")
    a = ap.parse_args()
    p, tb = nang(a.vao, a.ra, a.cao, a.cat_hz, a.giu_truc, a.cpu)
    print("Xong %d khung (%s) -> %s" % (len(p), tb, a.ra))


if __name__ == "__main__":
    main()
