"""Thi nghiem 2x2 (P) x (A) vung gay bang mo_phong.py; do (i) rang cua, (ii) be doc dai chuyen tiep p50/p90 mm,
(iii) ty le cham o co, (iv) % da lo trong dai; them 'lam tam' trong than toc dac. Ve to anh 2x2 dau + co.
Goi: python -I do_gay.py <thu_muc_ra> [id ...]  -> gay_2x2.tsv, to_2x2_<id>.png"""
import os, sys
import numpy as np
from PIL import Image, ImageDraw
D = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, D)
import mo_phong as mp
import du_lieu as dl

KIEU = ['mh_elvs_50s_updo', 'mh_elvs_maxwell_hair', 'mh_toigo_inverted_bob_with_bangs', 'mh_littleright_bobcut_hair',
        'mh_punkduck_alpha7_long2', 'mh_long01', 'mh_bob02']
O = [('P_cu', 'A_cu'), ('P_cu', 'A_moi'), ('P_moi', 'A_cu'), ('P_moi', 'A_moi')]
NHAN = {('P_cu', 'A_cu'): '1812g (P cu, A cu)', ('P_cu', 'A_moi'): 'P cu + G-6', ('P_moi', 'A_cu'): 'G-9 + alpha cu',
        ('P_moi', 'A_moi'): '1812h (P moi, A moi)'}


def hop3(x):
    p = np.pad(x, 1, mode='edge')
    return sum(p[1 + a:p.shape[0] - 1 + a, 1 + b:p.shape[1] - 1 + b] for a in (-1, 0, 1) for b in (-1, 0, 1)) / 9


def cuc_tri(x):
    """Diem anh khac ca 4 lang gieng cung mot chieu (cuc tri chat)."""
    p = np.pad(x, 1, mode='edge')
    c = p[1:-1, 1:-1]
    nb = [p[:-2, 1:-1], p[2:, 1:-1], p[1:-1, :-2], p[1:-1, 2:]]
    return np.all([c > q for q in nb], 0) | np.all([c < q for q in nb], 0)


def do(k, xmax=0.040):
    phu, co_da, mm = k['phu'], k['co_da'], k['mm_px']
    cot = np.nonzero(np.abs(k['X'][0]) <= xmax)[0]
    phu, co_da = phu[:, cot], co_da[:, cot]
    M = phu >= 0.5
    bien = ((M[1:] != M[:-1]).sum() + (M[:, 1:] != M[:, :-1]).sum())
    Mb = hop3(phu) >= 0.5
    bien_b = ((Mb[1:] != Mb[:-1]).sum() + (Mb[:, 1:] != Mb[:, :-1]).sum())
    ps = hop3(phu)
    ni = phu.shape[0]
    dai, dac, lo = [], np.zeros_like(M), np.zeros_like(M)
    mep = np.full(len(cot), np.nan)
    for j in range(len(cot)):
        c = ps[:, j]
        d0 = np.nonzero(c >= 0.9)[0]
        tren = np.nonzero(c > 0.1)[0]
        if len(d0) == 0 or tren[-1] >= ni - 2:  # khong co toc dac / toc keo toi day khung
            continue
        i0, i1, i2 = d0[0], d0[-1], tren[-1]
        dai.append(max(i2 - i1, 0) * mm)
        dac[i0:i1 + 1, j] = ps[i0:i1 + 1, j] >= 0.9
        lo[i1 + 1:i2 + 1, j] = True
        mep[j] = np.nonzero(c >= 0.5)[0][-1] * mm
    ok = np.isfinite(mep)
    go = np.array([np.nan])
    if ok.sum() > 25:
        m_ = mep[ok]
        tron = np.array([np.median(m_[max(0, i - 12):i + 13]) for i in range(len(m_))])
        go = np.abs(m_ - tron)
    ct = cuc_tri(phu)
    ct2 = cuc_tri(hop3(phu))
    nd = max(lo.sum(), 1)
    nt = max(dac.sum(), 1)
    dai = np.array(dai) if dai else np.array([np.nan])
    return {'rang_cua': bien / len(cot), 'rang_cua_mo': bien_b / len(cot), 'so_cot': len(dai),
            'dai_p50': np.nanpercentile(dai, 50), 'dai_p90': np.nanpercentile(dai, 90),
            'o_co': 100 * (ct & lo).sum() / nd, 'o_co_loc': 100 * (ct2 & lo).sum() / nd,
            'da_lo': 100 * ((phu == 0) & co_da & lo).sum() / nd, 'phu_tb_dai': phu[lo].mean() if lo.any() else np.nan,
            'than_lo': 100 * (dac & (phu < 1)).sum() / nt, 'go_p50': np.nanpercentile(go, 50), 'go_p90': np.nanpercentile(go, 90), 'than_o_co': 100 * (ct & dac).sum() / nt}


def anh8(k):
    return Image.fromarray((np.clip(k['rgb'], 0, 1) * 255).astype(np.uint8))


def main(ra, ids):
    C = dl.chung()
    Oy = C['O'][1]
    cot = ['rang_cua', 'rang_cua_mo', 'so_cot', 'dai_p50', 'dai_p90', 'o_co', 'o_co_loc', 'da_lo', 'phu_tb_dai', 'than_lo', 'than_o_co', 'go_p50', 'go_p90']
    with open(os.path.join(ra, 'gay_2x2.tsv'), 'w', encoding='utf-8') as f:
        f.write('id\tP\tA\t' + '\t'.join(cot) + '\n')
        for id_ in ids:
            to = []
            for P, A in O:
                g = mp.ve(id_, P, A, (0.060, Oy - 0.020, Oy - 0.160))
                s = do(g)
                f.write('%s\t%s\t%s\t' % (id_, P, A) + '\t'.join('%.3f' % s[c] for c in cot) + '\n')
                f.flush()
                print(id_, P, A, ' '.join('%s=%.2f' % (c, s[c]) for c in cot), flush=True)
                tt = mp.ve(id_, P, A, (0.120, Oy + 0.125, Oy - 0.145), z_qua=0.15)
                to.append(anh8(tt))
            w, h = to[0].size
            t = Image.new('RGB', (2 * w, 2 * h + 40), (255, 255, 255))
            dr = ImageDraw.Draw(t)
            for i, (im, ok) in enumerate(zip(to, O)):
                x, y = (i % 2) * w, (i // 2) * h + 20
                t.paste(im, (x, y))
                dr.text((x + 6, y + 6), NHAN[ok], fill=(255, 255, 0))
            dr.text((6, 2), '%s  mo phong (khong phai anh app), nhin tu sau, 0.6 mm/px' % id_, fill=(0, 0, 0))
            t.save(os.path.join(ra, 'to_2x2_%s.png' % id_))


if __name__ == '__main__':
    main(sys.argv[1], sys.argv[2:] or KIEU)
