"""Phep do cho anh gia tri lien tuc (H2). Dung lai goc_ve/do_gay.do, them:
  o_co, o_co_loc, than_o_co : tinh tren anh do phu LUONG TU 4 muc (round(4*phu)/4), nhu cu voi g/h (g/h da la 4 muc).
  da_lo_lt  : trung binh (1 - phu) tren diem anh co da trong dai chuyen tiep, % (da lo 'lien tuc').
  da_lo_g   : nhu da_lo_lt nhung tren dai CUA ANH g (dai co dinh, so duoc giua cac cach ve).
  co2       : nang luong o co chu ky 2 diem anh |p00 - p01 - p10 + p11|/4 trong dai, % (do thang hoa tiet A2C).
  than_hut  : trung binh (1 - phu) trong than toc dac (ps >= 0,9), %.
  dinh(k)   : vung vien dinh: moi cot |x| <= 0,05 m, tu diem anh dau tien (tu tren) co phu > 0,15, 40 diem anh (24 mm):
              % dac (phu >= 0,6), % nua trong (0,15..0,6), do dam 3 mm dau d = 1 - L/L_nen (L = do sang Rec.709)."""
import os, sys
import numpy as np
D = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(D, '..', 'goc_ve'))
import do_gay
import mo_phong as mp

L_NEN = float(mp.NEN @ [0.2126, 0.7152, 0.0722])


def dai_mask(phu, xmax_cot):
    """Mat na dai chuyen tiep (lo) va than dac (dac), giong do_gay.do."""
    ps = do_gay.hop3(phu)
    ni = phu.shape[0]
    lo, dac = np.zeros(phu.shape, bool), np.zeros(phu.shape, bool)
    for j in range(phu.shape[1]):
        c = ps[:, j]
        d0 = np.nonzero(c >= 0.9)[0]
        tren = np.nonzero(c > 0.1)[0]
        if len(d0) == 0 or tren[-1] >= ni - 2:
            continue
        i0, i1, i2 = d0[0], d0[-1], tren[-1]
        dac[i0:i1 + 1, j] = ps[i0:i1 + 1, j] >= 0.9
        lo[i1 + 1:i2 + 1, j] = True
    return lo, dac


def do(k, xmax=0.040, lo_g=None):
    """lo_g: mat na dai cua anh g (cung khung) -> them da_lo_g = trung binh (1 - phu) tren da trong DAI CUA g (dai co dinh)."""
    s = do_gay.do(k, xmax)
    kq = dict(k, phu=np.round(4 * k['phu']) / 4)
    s4 = do_gay.do(kq, xmax)
    for c in ('o_co', 'o_co_loc', 'than_o_co'):
        s[c] = s4[c]
    cot = np.nonzero(np.abs(k['X'][0]) <= xmax)[0]
    phu, co_da = k['phu'][:, cot], k['co_da'][:, cot]
    lo, dac = dai_mask(phu, xmax)
    m = lo & co_da
    s['da_lo_lt'] = 100 * (1 - phu[m]).mean() if m.any() else np.nan
    s['than_hut'] = 100 * (1 - phu[dac]).mean() if dac.any() else np.nan
    mg = (lo if lo_g is None else lo_g) & co_da
    s['da_lo_g'] = 100 * (1 - phu[mg]).mean() if mg.any() else np.nan
    s['_lo'] = lo
    # nang luong o co chu ky 2 (dung mau hoa tiet A2C): |p00 - p01 - p10 + p11| / 4 tren o 2x2, trung binh trong dai
    ch = np.abs(phu[:-1, :-1] - phu[:-1, 1:] - phu[1:, :-1] + phu[1:, 1:]) / 4
    s['co2'] = 100 * ch[lo[:-1, :-1]].mean() if lo.any() else np.nan
    return s


def dinh(k, xmax=0.05, n=40, n3=5):
    phu, rgb = k['phu'], k['rgb']
    L = rgb @ np.array([0.2126, 0.7152, 0.0722])
    cot = np.nonzero(np.abs(k['X'][0]) <= xmax)[0]
    dac = nua = tong = 0
    d3 = []
    for j in cot:
        c = phu[:, j]
        on = np.nonzero(c > 0.15)[0]
        if len(on) == 0 or on[0] == 0 or on[0] + n > len(c):
            continue
        b = c[on[0]:on[0] + n]
        dac += (b >= 0.6).sum()
        nua += ((b >= 0.15) & (b < 0.6)).sum()
        tong += n
        d3.append(1 - L[on[0]:on[0] + n3, j].mean() / L_NEN)
    tong = max(tong, 1)
    return {'dinh_dac': 100 * dac / tong, 'dinh_nua': 100 * nua / tong, 'dinh_dam3': float(np.mean(d3)) if d3 else np.nan}


def lech_thu_tu(k, xmax=0.040):
    """Lech mau (thang 0..255) giua cac thu tu tron, trong dai + than: trung binh, p99, cuc dai."""
    cot = np.nonzero(np.abs(k['X'][0]) <= xmax)[0]
    lo, dac = dai_mask(k['phu'][:, cot], xmax)
    m = lo | dac
    ra = {}
    if not m.any():
        return ra
    for a, b in (('ve', 'sap'), ('ve', 'nguoc')):
        if 'rgb_' + a in k and 'rgb_' + b in k:
            d = np.abs(k['rgb_' + a] - k['rgb_' + b])[:, cot].max(-1)[m] * 255
            ra['%s_%s' % (a, b)] = (d.mean(), np.percentile(d, 99), d.max(), 100 * (d > 8).mean())
    return ra
