import re, os, statistics as S, glob, sys
sys.stdout.reconfigure(encoding='utf8')
def doc(ten):
    r = {'thanh': None, 'cpu': [], 'fps': [], 'dai': [], 'cx': {}}
    kb = {}
    for d in open(f'log_{ten}.txt', encoding='utf8', errors='replace'):
        m = re.match(r'\[\s*([\d.]+)\] (.*)', d)
        if not m: continue
        t, s = float(m[1]), m[2]
        if 'mốc thân hiện' in s: r['than_hien'] = t
        if 'mốc khung đầu' in s: r['khung_dau'] = t
        m = re.search(r'OK dòng (\d+) \(([\d.]+) s\): (.*)', s)
        if m: kb[int(m[1])] = (float(m[2]), m[3])
        m = re.search(r'do_khung: ([\d.]+) khung/s, dài nhất (\d+) ms \| egui ([\d.]+) giao_dien [\d.]+ app ([\d.]+) .* gpu_ghi ([\d.]+) ve ([\d.]+)', s)
        if m and t > 4: r['fps'].append(float(m[1])); r['dai'].append(int(m[2])); r['cpu'].append(float(m[3]) + float(m[4]) + float(m[5]) + float(m[6]))
    ks = sorted(kb)
    r['cx'] = [round(kb[b][0] - kb[a][0], 2) for a, b in zip(ks, ks[1:]) if 'cho_xong' in kb[b][1]]
    ts = open(f'mau_{ten}.tsv').read().strip().split('\n')[1:]
    r['ws'] = max(float(l.split('\t')[4]) for l in ts) if ts else None
    r['kac'] = round(S.mean(float(l.split('\t')[5]) for l in ts), 1) if ts else None
    return r
def p(v, q): v = sorted(v); return v[min(len(v) - 1, int(q * len(v)))] if v else float('nan')
for c in 'C D E W F5 G'.split():
    for x in ('old', 'new'):
        R = []
        for n in map(int, os.environ.get('RONDS','123')):
            if os.path.exists(f'log_{c}_{x}_{n}.txt'): R.append(doc(f'{c}_{x}_{n}'))
        if not R: continue
        cpu = [v for r in R for v in r['cpu']]; fps = [v for r in R for v in r['fps']]; dai = [v for r in R for v in r['dai']]
        print(c, x, 'n=', len(R), '| than_hien', [r.get('than_hien') for r in R], '| cho_xong', [r['cx'] for r in R],
              '| cpu ms/khung p50 %.2f p95 %.2f' % (p(cpu, .5), p(cpu, .95)), '| fps p50 %.1f min %.1f' % (p(fps, .5), min(fps) if fps else 0),
              '| dài nhất p50 %s p95 %s' % (p(dai, .5), p(dai, .95)), '| RAM đỉnh', [round(r['ws']) for r in R], '| CPU khác', [r['kac'] for r in R])
