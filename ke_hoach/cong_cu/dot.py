# Tính đợt + đường găng từ muc.txt → kq.json. Gọi: python dot.py [thư mục chứa muc.txt] (mặc định: thư mục của script).
# Dòng muc.txt: ID|việc|pass|phụ thuộc|cỡ|trạng thái[|ghi chú[|báo cáo kiểm]]
import sys, os, re, collections, json
D = sys.argv[1] if len(sys.argv) > 1 else os.path.dirname(os.path.abspath(__file__))
muc = {}
thu_tu = []
for dong in open(D + '/muc.txt', encoding='utf-8'):
    dong = dong.rstrip('\n')
    if not dong.strip():
        continue
    p = dong.split('|')
    assert 6 <= len(p) <= 8, dong
    p += [''] * (8 - len(p))
    i, viec, pa, dep, co, tt, gc, bc = p
    assert i not in muc, 'trung ' + i
    muc[i] = dict(id=i, viec=viec, pass_=pa, dep=[x for x in dep.split(',') if x], co=co, tt=tt, gc=gc, bc=bc)
    thu_tu.append(i)
loi = []
for i, m in muc.items():
    for d in m['dep']:
        if d not in muc:
            loi.append(f'{i} phu thuoc {d} khong co')
        elif muc[d]['tt'] == 'bỏ':
            loi.append(f'{i} phu thuoc muc bo {d}')
EP0 = {'LOI-1.1', 'LOI-3.1'}
CHUOI = {'TOC-0.2': 'TOC-0.1', 'TOC-0.3': 'TOC-0.1', 'VAI-0.1': 'TOC-0.1', 'VAI-0.2': 'TOC-0.1',
         'MAT-0.2': 'MAT-0.1', 'KIEM-1.8': 'KIEM-1.2'}
dot = {}
def tinh(i, ngan=()):
    if i in dot:
        return dot[i]
    assert i not in ngan, 'vong ' + str(ngan + (i,))
    m = muc[i]
    if (m['tt'] == 'bỏ' or m['tt'].startswith('xong')):
        dot[i] = -1
        return -1
    if i in EP0:
        for d in m['dep']:
            tinh(d, ngan + (i,))
        dot[i] = 0
        return 0
    if i in CHUOI:
        w = tinh(CHUOI[i], ngan + (i,))
        for d in m['dep']:
            tinh(d, ngan + (i,))
        dot[i] = w
        return w
    w = 0
    for d in m['dep']:
        wd = tinh(d, ngan + (i,))
        w = max(w, wd + 1)
    dot[i] = w
    return w
for i in thu_tu:
    tinh(i)
# kiem thu tu
for i in thu_tu:
    for d in muc[i]['dep']:
        if dot[d] > dot[i] or (dot[d] == dot[i] and dot[i] >= 0 and not (i in EP0 or i in CHUOI)):
            loi.append(f'thu tu sai {i}({dot[i]}) <- {d}({dot[d]})')
# duong gang: trong so
W = {'S': 1, 'M': 2, 'L': 4}
dai = {}
truoc = {}
def gang(i):
    if i in dai:
        return dai[i]
    m = muc[i]
    if (m['tt'] == 'bỏ' or m['tt'].startswith('xong')):
        dai[i] = 0; truoc[i] = None; return 0
    best, bd = 0, None
    for d in m['dep']:
        v = gang(d)
        if v > best:
            best, bd = v, d
    dai[i] = best + W[m['co']]; truoc[i] = bd
    return dai[i]
for i in thu_tu:
    gang(i)
cuoi = max(thu_tu, key=lambda x: dai[x])
duong = []
x = cuoi
while x:
    duong.append(x); x = truoc[x]
duong.reverse()
mien = lambda i: i.split('-')[0]
theo_dot = collections.defaultdict(list)
for i in thu_tu:
    if dot[i] >= 0:
        theo_dot[dot[i]].append(i)
kq = dict(loi=loi, duong=duong, dai=dai[cuoi], so_dot=max(theo_dot, default=-1) + 1,
          dot={k: v for k, v in sorted(theo_dot.items())})
json.dump(dict(kq=kq, dot=dot, muc=muc, thu_tu=thu_tu), open(D + '/kq.json', 'w', encoding='utf-8'), ensure_ascii=False)
print('loi', loi)
print('duong', ' -> '.join(duong), dai[cuoi])
for k, v in sorted(theo_dot.items()):
    print(k, len(v), ' '.join(v))
