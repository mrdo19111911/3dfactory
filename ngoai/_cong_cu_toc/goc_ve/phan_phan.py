"""Chia phan thay doi 1812g -> 1812h cua moi chi so gay thanh phan (A) va (P) (trung binh hai thu tu, kieu Shapley).
Goi: python -I phan_phan.py <gay_2x2.tsv>"""
import sys, csv, math
R = list(csv.DictReader(open(sys.argv[1], encoding='utf-8'), delimiter='\t'))
CS = ['rang_cua', 'rang_cua_mo', 'go_p90', 'dai_p50', 'dai_p90', 'o_co', 'da_lo', 'than_lo', 'than_o_co']
v = {(r['id'], r['P'], r['A']): r for r in R}
for id_ in dict.fromkeys(r['id'] for r in R):
    g = lambda P, A, c: float(v[(id_, P, A)][c])
    if not math.isfinite(g('P_cu', 'A_cu', 'dai_p50')):
        print(id_, '(khong co bien gay trong khung)'); continue
    out = []
    for c in CS:
        a, b, cc, d = g('P_cu', 'A_cu', c), g('P_cu', 'A_moi', c), g('P_moi', 'A_cu', c), g('P_moi', 'A_moi', c)
        A = ((b - a) + (d - cc)) / 2; P = ((cc - a) + (d - b)) / 2
        out.append('%s %.2f->%.2f [A %+.2f | P %+.2f]' % (c, a, d, A, P))
    print(id_ + '\n   ' + '\n   '.join(out))
