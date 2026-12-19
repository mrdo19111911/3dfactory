import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np, co_so as cs
rows = [l.rstrip('\n').split('\t') for l in open(os.path.join(cs.RA, 'lop67.tsv'), encoding='utf-8')]
h = rows[0]; D = [{k: (v if k == 'id' else float(v)) for k, v in zip(h, r)} for r in rows[1:]]
n = len(D)
for v in 'ST':
    dao = np.array([d['dao_mm2_' + v] for d in D]); lap = np.array([d['lap_lo_mm2_' + v] for d in D]); nt = np.array([d['n_tam_dao_' + v] for d in D])
    print('Cai nhin %s: %d kieu; co dao thu tu (>=20 mm2): %d ; >=100 mm2: %d ; >=500 mm2: %d ; tong dao %.0f mm2, tam giac %d ; tong lap lo %.0f mm2; kieu co lap lo>=20: %d' % (v, n, (dao >= 20).sum(), (dao >= 100).sum(), (dao >= 500).sum(), dao.sum(), nt.sum(), lap.sum(), (lap >= 20).sum()))
D2 = sorted(D, key=lambda d: -(d['dao_mm2_S'] + d['dao_mm2_T']))
print('%-40s %9s %9s %7s %7s | %8s %8s %7s | %6s %6s' % ('id', 'daoS', 'lap_loS', 'tamS', 'toiS', 'daoT', 'lap_loT', 'tamT', 'nang_d', 'nang_t'))
for d in D2[:12]:
    print('%-40s %9.0f %9.0f %7d %7.2f | %8.0f %8.0f %7d | %6d %6d' % (d['id'], d['dao_mm2_S'], d['lap_lo_mm2_S'], d['n_tam_dao_S'], d['toi_S'], d['dao_mm2_T'], d['lap_lo_mm2_T'], d['n_tam_dao_T'], d['nang_dinh'], d['nang_tam']))
toi = np.array([d['toi_S'] for d in D if d['dao_mm2_S'] >= 100 and np.isfinite(d['toi_S'])])
print('kieu co dao >=100 mm2 (S): do sang texel tia dao / trung vi: p10 %.2f p50 %.2f p90 %.2f ; so kieu toi (<0.85): %d/%d' % (*np.percentile(toi, [10, 50, 90]), (toi < 0.85).sum(), len(toi)))
print('so kieu khong nang gi:', sum(1 for d in D if d['nang_dinh'] == 0))
