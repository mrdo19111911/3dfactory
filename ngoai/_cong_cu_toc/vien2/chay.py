"""Chay mo phong H2: bang do gay (7 kieu x 6 cach) + vien dinh + mang alpha hang long01 + to anh.
Goi: python -I chay.py <thu_muc_ra> [id ...]   -> vien2.tsv, thu_tu.tsv, mang_long01.tsv, to_<id>.png, to_dinh_<id>.png"""
import os, sys
import numpy as np
from PIL import Image, ImageDraw
D = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, D)
import mo_phong2 as m2, do2
import du_lieu as dl
from ve_ly_tuong import lay
import mo_phong as mp

KIEU = ['mh_elvs_50s_updo', 'mh_elvs_maxwell_hair', 'mh_toigo_inverted_bob_with_bangs', 'mh_littleright_bobcut_hair',
        'mh_bob02', 'mh_punkduck_alpha7_long2', 'mh_long01']
TO = {'mh_elvs_50s_updo', 'mh_littleright_bobcut_hair'}
NHAN = {'g': 'g = 1812g (alpha goc, A2C)', 'h': 'h = 1812h (G-6, A2C)', 'a': 'a: dac a>=0.5 + mep f=a',
        'b': 'b: dac a>=0.5 + mep f=a/0.5', 'b35': 'b35: dac a>=0.35 + mep f=a/0.35', 'd': 'd: b khi phong to, alpha mip khi thu nho', 'c': 'c: h + mep alpha goc'}
COT = ['rang_cua', 'rang_cua_mo', 'dai_p50', 'dai_p90', 'go_p50', 'go_p90', 'o_co', 'o_co_loc', 'co2', 'da_lo', 'da_lo_lt', 'da_lo_g',
       'phu_tb_dai', 'than_lo', 'than_hut', 'than_o_co']


def anh8(k, phong=1):
    im = Image.fromarray((np.clip(k['rgb'], 0, 1) * 255).astype(np.uint8))
    return im.resize((im.width * phong, im.height * phong), Image.NEAREST) if phong > 1 else im


def to_anh(tiles, nhan, tieu_de, duong):
    w, h = tiles[0].size
    t = Image.new('RGB', (w * len(tiles), h + 24), (255, 255, 255))
    dr = ImageDraw.Draw(t)
    for i, (im, s) in enumerate(zip(tiles, nhan)):
        t.paste(im, (i * w, 24))
        dr.rectangle([i * w + 2, 26, i * w + 8 + 6 * len(s), 40], fill=(0, 0, 0))
        dr.text((i * w + 5, 27), s, fill=(255, 255, 0))
    dr.text((4, 6), tieu_de, fill=(0, 0, 0))
    t.save(duong)


def mang_long01(id_, khung, f):
    """Diem anh ma giao truoc nhat cham texel alpha goc 0,86..0,89 (mang alpha hang 223): phu va do lech sang."""
    r, t, tg, q, rho, t_da, L = m2.giao_tia(id_, khung, 0.6, 0.15)
    n = len(L.o)
    thu = np.lexsort((t, r))
    r, q = r[thu], q[thu]
    dau = np.r_[0, np.nonzero(np.diff(r))[0] + 1]
    a0 = lay(mp.anh(id_)[0], np.zeros(len(dau), int), q[dau])[:, 3]
    mang = np.zeros(n, bool)
    mang[r[dau]] = (a0 > 0.86) & (a0 < 0.89)
    mang = mang.reshape(L.ni, L.nj)
    f.write('# %s: %d diem anh trong mang (khung to anh)\n' % (id_, mang.sum()))
    for cach in m2.CACH:
        k = m2.ve2(id_, cach, khung, z_qua=0.15)
        p = k['phu'][mang]
        Ls = (k['rgb'] @ [0.2126, 0.7152, 0.0722])[mang]
        f.write('%s\t%s\tphu_tb=%.3f\tphu==1=%.1f%%\tdo_lech_sang=%.4f\n' % (id_, cach, p.mean(), 100 * (p >= 0.999).mean(), Ls.std()))
        f.flush()


def main(ra, ids):
    os.makedirs(ra, exist_ok=True)
    Oy = dl.chung()['O'][1]
    gay = (0.060, Oy - 0.020, Oy - 0.160)
    to = (0.120, Oy + 0.125, Oy - 0.145)
    dinh = (0.080, Oy + 0.180, Oy + 0.060)
    with open(os.path.join(ra, 'vien2.tsv'), 'w', encoding='utf-8') as f, \
            open(os.path.join(ra, 'thu_tu.tsv'), 'w', encoding='utf-8') as ft:
        f.write('id\tcach\t' + '\t'.join(COT) + '\tdinh_dac\tdinh_nua\tdinh_dam3\n')
        ft.write('id\tcach\tcap\tlech_tb\tlech_p99\tlech_max\tdiem>8/255_%\n')
        for id_ in ids:
            tiles, tiles_d, tiles_z = [], [], []
            lo_g = None
            for cach in m2.CACH:
                tt = ('sap', 've', 'nguoc') if cach not in ('g', 'h') else ('sap',)
                k = m2.ve2(id_, cach, gay, cac_thu_tu=tt)
                s = do2.do(k, lo_g=lo_g)
                if cach == 'g':
                    lo_g = s['_lo']
                for cap, v in do2.lech_thu_tu(k).items():
                    ft.write('%s\t%s\t%s\t%.2f\t%.1f\t%.1f\t%.2f\n' % ((id_, cach, cap) + v))
                kd = m2.ve2(id_, cach, dinh, z_qua=0.15)
                s.update(do2.dinh(kd))
                f.write('%s\t%s\t' % (id_, cach) + '\t'.join('%.3f' % s[c] for c in COT + ['dinh_dac', 'dinh_nua', 'dinh_dam3']) + '\n')
                f.flush()
                ft.flush()
                print(id_, cach, ' '.join('%s=%.2f' % (c, s[c]) for c in COT), flush=True)
                if id_ in TO:
                    im = anh8(m2.ve2(id_, cach, to, z_qua=0.15))
                    tiles.append(im)
                    z = im.crop((70, 290, 330, 440))
                    tiles_z.append(z.resize((z.width * 3, z.height * 3), Image.NEAREST))
                if id_ == 'mh_punkduck_alpha7_long2':
                    tiles_d.append(anh8(kd, 2))
            if tiles:
                to_anh(tiles, [NHAN[c] for c in m2.CACH], '%s  MO PHONG (khong phai anh app), dau + co nhin tu sau, hinh hoc s3, 0.6 mm/px' % id_,
                       os.path.join(ra, 'to_%s.png' % id_))
            if tiles_z:
                for i in (0, 4):
                    to_anh(tiles_z[i:i + 4] if i == 0 else tiles_z[4:], [NHAN[c] for c in m2.CACH][i:i + 4] if i == 0 else [NHAN[c] for c in m2.CACH][4:],
                           '%s  GAY phong 3x (0.2 mm/px hien thi), MO PHONG' % id_, os.path.join(ra, 'to_gay_%s_%d.png' % (id_, i // 4 + 1)))
            if tiles_d:
                to_anh(tiles_d, [NHAN[c] for c in m2.CACH], '%s  vien dinh, MO PHONG nhin tu sau, s3, 0.3 mm/px hien thi (0.6 mm/px do)' % id_,
                       os.path.join(ra, 'to_dinh_%s.png' % id_))
    if 'mh_long01' in ids:
        with open(os.path.join(ra, 'mang_long01.tsv'), 'w', encoding='utf-8') as f:
            mang_long01('mh_long01', to, f)


if __name__ == '__main__':
    main(sys.argv[1], sys.argv[2:] or KIEU)
