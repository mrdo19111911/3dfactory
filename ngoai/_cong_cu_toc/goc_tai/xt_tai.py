"""Bang xuyen tam o cac huong co tai: so voi do doi can de vanh tai A trung vanh tai B. Doc bang.npz (chay_bang.py)."""
import os, sys, json
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
from PIL import Image
import ben, du_lieu as dl, bang_xt as bx, tai, toc_tai as tt

C = dl.chung(); O = C['O']; dy = C['dy']
od = os.path.join(dl.THU_MUC, '..', 'goc_tai')
B = dict(np.load(os.path.join(od, 'bang.npz'))); B['h'] = bx.luoi()[3]
n, b, m = B['n'], B['b'], B['m']
da = tt.da_tai()


def o_cua(P):
    h = (P - O) / np.linalg.norm(P - O, axis=1)[:, None]
    i = np.clip(np.rint(np.arccos(np.clip(h[:, 1], -1, 1)) / b).astype(int), 0, n)
    j = np.rint(np.mod(np.arctan2(h[:, 2], h[:, 0]), 2 * np.pi) / b).astype(int) % m
    return i * m + j


def tap_o(ten, dau):
    d = da[ten]; r = d['tai'][dau]
    V = d['V'] + (np.array([0, dy, 0]) if ten == 'A' else 0)
    P = V[d['T'][r['tg']]].reshape(-1, 3)   # dinh cua cac tam giac tai
    return np.unique(o_cua(P))


def tk(x):
    x = x[np.isfinite(x)]
    return '-' if len(x) == 0 else 'n=%d tb=%.2f p10=%.2f p50=%.2f p90=%.2f' % (len(x), x.mean(), *np.percentile(x, [10, 50, 90]))


def main():
    out = []
    P = lambda *a: out.append(' '.join(str(x) for x in a))
    mm = 1e3
    img = np.zeros((n + 1, m, 3), np.uint8)
    de, tin, tho, trong, ra, rb = B['de'], B['tin'], B['tho'], B['trong'], B['ra_tho'], B['rb']
    img[:] = np.clip(128 + de[:, None] * 0 + 0, 0, 255).reshape(-1)[0]
    g = (np.clip(tin, 0, 1) * 160).astype(np.uint8).reshape(n + 1, m)
    img[:] = g[..., None]
    for dau, ten in ((1, '+x'), (-1, '-x')):
        EA, EB = tap_o('A', dau), tap_o('B', dau)
        both = np.intersect1d(EA, EB); ao = np.setdiff1d(EA, EB); bo = np.setdiff1d(EB, EA)
        P('--- ben %s: o huong tai A=%d, B=%d, ca hai=%d, chi A=%d, chi B=%d (luoi 3 do)' % (ten, len(EA), len(EB), len(both), len(ao), len(bo)))
        for nm, ids in (('ca hai', both), ('chi A', ao), ('chi B', bo)):
            d_raw = (rb - ra)[ids]; 
            P('  [%s] ra_tho(mm)=%s' % (nm, tk(ra[ids] * mm)))
            P('       delta tho rb-ra: hop le %d/%d (|d|<=25mm); %s' % (np.isfinite(tho[ids]).sum(), len(ids), tk(((rb - ra)[ids]) * mm)))
            P('       qua loc ben (giu lai) %d/%d; tin c: %s; de (bang, mm): %s' % (np.isfinite(trong[ids]).sum(), len(ids), tk(tin[ids]), tk(de[ids] * mm)))
        for ids, col in ((ao, (230, 40, 40)), (bo, (40, 90, 230)), (both, (230, 40, 230))):
            img.reshape(-1, 3)[ids] = col
        # so voi do doi can: tren o chong nhau, can = rb - ra (theo tia)
        if len(both):
            need = (rb - ra)[both] * mm
            P('  DO DOI CAN theo tia (rb-ra, o chong): %s ; BANG de: %s ; hieu (can - bang): %s' % (tk(need), tk(de[both] * mm), tk(need - de[both] * mm)))
        # theo phuong x tren anh ben (chong nhau)
        rA, rB = da['A']['tai'][dau], da['B']['tai'][dau]
        ov = rA['mask'] & rB['mask']
        L = rA['L']
        xa, xb = rA['x'][ov], rB['x'][ov]
        y, z = L.Y[ov], L.Z[ov]
        pa = np.stack([dau * xa, y, z], 1)
        dv, h = bx.doi(B, pa, O)
        dxb = dv * h[:, 0] * dau
        P('  PHUONG X (pixel anh ben ma tai A va B chong nhau: %d / A %d / B %d): can xB-xA %s ; bang dx(tai diem tai A) %s' % (ov.sum(), rA['mask'].sum(), rB['mask'].sum(), tk((xb - xa) * mm), tk(dxb * mm)))
        # doc lap: A tai tren anh ben, huong cua tai A khong co tai B (B la mat so): can
        # do dich tam
    Image.fromarray(img).resize((m * 6, (n + 1) * 6), Image.NEAREST).save(os.path.join(od, 'bd_bang_tai.png'))
    open(os.path.join(od, 'xt_tai.txt'), 'w', encoding='utf-8').write('\n'.join(out))
    print('\n'.join(out))


main()
