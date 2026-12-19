"""Bản Python của luật NỚI VÙNG TRỘN Rust `xuong-phu/src/vung_tron.rs` (+ `vung_tron/gap.rs`, `vung_tron/vanh.rs`), DA-2.8.
Chép đúng dãy phép tính Rust (thứ tự cộng dồn theo ô, nhân trái → phải) để trọng số khớp tới làm tròn; KHÔNG sửa
`bo_xuong` (chỉ dùng `_phu_da`, `_phu_vong.them_vong`, `_phu_can.can_bang` của nó, chỉ đọc).

    noi_tat_ca(nv_phu, dai, vanh, k_tran) -> NhanVatKhung mới   nới mọi khớp bản lề trong meta["phu"]["sua"]

Luật (xem lời đầu `vung_tron.rs`): mỗi khớp bản lề, r = bán kính chi, h₀ = nửa dải cũ, trần = 0,5 × xương ngắn hơn:
  1. h₁ = clamp(h₀ + dai·r, h₀, trần): gấp múi về hai họ (khôi phục s) rồi chia lại bằng `them_vong` với h₁;
  2. vành f = 0 / f = 1 (4 múi mỗi vành) nhận phần p(x) trọng số họ trên / dưới: 1 trong |x| ≤ h₁, cos² về 0 ở
     h₂ = clamp(h₁ + vanh·r, h₁, trần); +8 xương sửa (con của `tren`) nối cuối khung;
  3. đo lại bảng K (`can_bang`, trần `k_tran`) cho các khớp đã nới.
Như Rust, h₀ và r đọc ở độ chính xác f32 (GhiPhu lưu f32); dài xương vành = r (f32).
"""
from __future__ import annotations

import numpy as np

from bo_xuong import _phu_da as pd
from bo_xuong._phu_can import can_bang
from bo_xuong._phu_vong import them_vong
from bo_xuong.kieu import NhanVatKhung

TRAN_DAI = 0.5
KHOA_NOI = "noi_vung"
SO_MUI = pd.SO_MUI


def _f32(x) -> float:
    return float(np.float32(x))


def doc_truc(kh, dinh, idu) -> np.ndarray:
    """Toạ độ dọc trục Y của xương `idu` (như Rust `ban_le::doc_truc`)."""
    return (dinh - kh.nghi[idu, :3, 3]) @ kh.nghi[idu, :3, 1]


def u_doc(x, h):
    """(u = cos²(π/2·|x|/h) kẹp, doc = (x + h)/(2h) kẹp), như Rust `ban_le::u_doc`."""
    x = np.asarray(x, np.float64)
    if h <= 0:
        return np.zeros_like(x), np.zeros_like(x)
    u = np.cos(0.5 * np.pi * np.clip(np.abs(x) / h, 0.0, 1.0)) ** 2
    return u, np.clip((x + h) / (2.0 * h), 0.0, 1.0)


def phan_vanh(x, h, h_noi):
    """p(x): 1 khi |x| ≤ h, cos² giảm tới 0 ở |x| = h_noi (Rust `vanh::phan_vanh`)."""
    a = np.abs(np.asarray(x, np.float64))
    if h_noi <= h:
        return np.where(a <= h, 1.0, 0.0)
    return np.where(a <= h, 1.0, u_doc(a - h, h_noi - h)[0])


class Khop:
    """Dữ liệu một khớp bản lề đã ghi (Rust `vung_tron::Khop`)."""

    def __init__(self, kh, luat):
        self.it, self.idu = kh.vi_tri(luat["tren"]), kh.vi_tri(luat["duoi"])
        self.dau = kh.vi_tri(luat["ten"][0])
        if len(luat["ten"]) % SO_MUI or any(kh.vi_tri(t) != self.dau + i for i, t in enumerate(luat["ten"])):
            raise ValueError(f"{luat['tren']}: múi phải liền nhau, bội {SO_MUI}")
        self.ho_t = [self.it] + pd.xuong_phu_con(kh, self.it, "xoan")
        self.ho_d = [self.idu] + pd.xuong_phu_con(kh, self.idu, "xoan")
        self.phan = [_f32(f) for f in luat["phan"]]
        self.h0, self.r = _f32(luat["rong"]), _f32(luat["ban_kinh"])
        self.tran = TRAN_DAI * float(min(np.float32(kh.dai[self.it]), np.float32(kh.dai[self.idu])))

    def nua_dai(self, dai, vanh):
        h1 = max(min(self.h0 + max(dai, 0.0) * self.r, self.tran), self.h0)
        return h1, max(min(h1 + max(vanh, 0.0) * self.r, self.tran), h1)


def _gap_mui(bb, kh, dinh, k: Khop, so_cot):
    """Gấp các múi về hai họ (Rust `gap::gap_mui`). Trả bộ ba mới (không còn cột múi của khớp)."""
    hang, cot, gt = bb
    N = len(dinh)
    vai = np.zeros(so_cot, np.int8)                    # 0 khác, 1 trên, 2 dưới, 3 múi
    f = np.zeros(so_cot)
    vai[k.ho_t], vai[k.ho_d] = 1, 2
    vai[k.dau:k.dau + len(k.phan)], f[k.dau:k.dau + len(k.phan)] = 3, k.phan
    v_o = vai[cot]
    co = v_o > 0
    tt = np.bincount(hang[co], gt[co], N)
    wt = np.bincount(hang[v_o == 1], gt[v_o == 1], N)
    wd = np.bincount(hang[v_o == 2], gt[v_o == 2], N)
    me = (v_o == 2) | (v_o == 3)
    e = np.bincount(hang[me], np.where(v_o == 2, gt, f[cot] * gt)[me], N)
    ev = np.clip(e / np.where(tt > 0, tt, 1.0), 0.0, 1.0)
    u, doc = u_doc(doc_truc(kh, dinh, k.idu), k.h0)
    mau = 1.0 - u
    s = np.where(mau > 1e-9, np.clip((ev - u * doc) / np.where(mau > 1e-9, mau, 1.0), 0.0, 1.0), ev)
    s = np.where(tt > 0, s, 0.0)
    g = gt.copy()
    tren, duoi = v_o == 1, v_o == 2
    g[tren] = gt[tren] * (1.0 - s[hang[tren]]) * tt[hang[tren]] / wt[hang[tren]]
    g[duoi] = gt[duoi] * s[hang[duoi]] * tt[hang[duoi]] / wd[hang[duoi]]
    giu = v_o != 3
    can = np.stack([(1.0 - s) * tt, s * tt], 1)
    them = (np.stack([wt, wd], 1) <= 0.0) & (can > 1e-12)
    v_t, ben = np.nonzero(them)                        # thứ tự: đỉnh, rồi trên → dưới (như vòng lặp Rust)
    return (np.concatenate([hang[giu], v_t]), np.concatenate([cot[giu], np.where(ben == 0, k.it, k.idu)]),
            np.concatenate([g[giu], can[v_t, ben]]))


def _noi_dai(bb, kh, dinh, k: Khop, h, so_cot):
    gap = _gap_mui(bb, kh, dinh, k, so_cot)
    N = len(dinh)
    w_t, w_d = pd.tong_theo_dinh(gap, k.ho_t, N), pd.tong_theo_dinh(gap, k.ho_d, N)
    return them_vong(kh, dinh, gap, k.it, k.idu, k.ho_t, k.ho_d, w_t, w_d, h, k.dau, len(k.phan) // SO_MUI)[0]


def _them_vanh(bb, kh, dinh, k: Khop, h, h_noi, dau, so_cot):
    """Hai vành f = 0 / f = 1 (Rust `vanh::them_vanh`). Trả (bộ ba mới, ma trận nghỉ 8 múi)."""
    hang, cot, gt = bb
    N = len(dinh)
    phia = np.zeros(so_cot, np.int8)
    phia[:kh.so_xuong][k.ho_t], phia[:kh.so_xuong][k.ho_d] = 1, 2
    phia[kh.so_xuong:] = 0                             # cột ≥ B: vành của khớp trước
    p = phan_vanh(doc_truc(kh, dinh, k.idu), h, h_noi)
    ph = phia[cot]
    nh = np.zeros((N, 2))
    for b in (1, 2):
        m = ph == b
        nh[:, b - 1] = np.bincount(hang[m], gt[m] * p[hang[m]], N)
    g = np.where(ph > 0, gt * (1.0 - p[hang]), gt)
    nghi_mui, w_mui, _ = pd.mui(kh, dinh, k.idu)
    X = nh[:, :, None] * w_mui[:, None, :]
    v, b, j = np.nonzero(X > 1e-12)
    return ((np.concatenate([hang, v]), np.concatenate([cot, dau + b * SO_MUI + j]), np.concatenate([g, X[v, b, j]])),
            np.tile(nghi_mui, (2, 1, 1)))


def noi_tat_ca(nv, dai: float, vanh: float, k_tran: float) -> NhanVatKhung:
    """Nới mọi khớp bản lề (luật `sua` không có kieu "cau") của `nv` (đã có xương phụ). Tắt → trả nguyên `nv`."""
    kh, dinh, N = nv.khung, nv.dinh, len(nv.dinh)
    phu = pd.ghi_phu(kh)
    ds = [l for l in phu["sua"] if l.get("kieu", "ban_le") in ("ban_le", "ngon")]
    if (dai <= 0 and vanh <= 0) or not ds:
        return nv
    bb = pd.da_bo_ba(nv.da)
    so_cot = kh.so_xuong + 2 * SO_MUI * len(ds)
    ten, cha, nghi, dai_x, doi = [], [], [], [], []
    for l in ds:
        if KHOA_NOI in l:
            raise ValueError(f"{l['duoi']}: đã nới")
        k = Khop(kh, l)
        h1, h2 = k.nua_dai(dai, vanh)
        if h1 > k.h0:
            bb = _noi_dai(bb, kh, dinh, k, h1, so_cot)
        if vanh > 0:
            n = len(l["ten"])
            moi = [f"{l['duoi']}_sua{i + 1}" for i in range(n, n + 2 * SO_MUI)]
            if any(t in kh.ten for t in moi):
                raise ValueError(f"{moi[0]}: đã có xương")
            bb, ng = _them_vanh(bb, kh, dinh, k, h1, h2, kh.so_xuong + len(ten), so_cot)
            l["ten"] = list(l["ten"]) + moi
            l["phan"] = list(l["phan"]) + [0.0] * SO_MUI + [1.0] * SO_MUI
            ten += moi
            cha += [k.it] * (2 * SO_MUI)
            dai_x += [k.r] * (2 * SO_MUI)
            nghi += list(ng)
        l["rong"] = _f32(h1)
        l[KHOA_NOI] = f"{np.float32(h1)},{np.float32(h2)}"
        doi.append(l["duoi"])
    khung = pd.noi_xuong(kh, ten, cha, np.array(nghi).reshape(-1, 4, 4), dai_x, "sua", phu)
    ra = NhanVatKhung(dinh.copy(), nv.tam.copy(), khung, pd.bo_ba_thanh_da(*bb, N, None), dict(nv.hinh), dict(nv.meta))
    can_bang(ra, set(doi), k_tran)
    return ra
