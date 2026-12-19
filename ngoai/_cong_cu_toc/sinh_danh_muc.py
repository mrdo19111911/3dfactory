"""Sinh xuong/toc_tep/danh_muc.toml.
Chay: python -I ngoai/_cong_cu_toc/sinh_danh_muc.py [--loai <tep: id<TAB>ly do>] [--dau-mau <duong .glb tu SP4_GOC>] [--ra <tep>] [--thu-muc-glb <thu muc>]
--dau-mau: ghi them `dau_mau = ...` vao moi [[toc]] (G-5); --ra: ghi ra tep khac thay vi danh_muc.toml.
--thu-muc-glb: duong `tep` tro vao thu muc nay (vd ngoai/makehuman_toc/glb_khop, tinh tu xuong/); duong `anh` van tro glb/."""
import csv, os, sys, time
AN = ["sinh_ngang_cam", "sinh_mai_ngang", "sinh_dai_thang", "sinh_dai_song", "sinh_bui_cao"]
CD = os.path.dirname(os.path.abspath(__file__))
XUONG = os.path.dirname(os.path.dirname(CD)) if os.path.basename(os.path.dirname(CD)) == 'ngoai' else None
XUONG = os.path.dirname(CD[:-len('/_cong_cu_toc')]) if False else os.path.dirname(CD)   # .../xuong/ngoai
XUONG = os.path.dirname(XUONG)                                                         # .../xuong
GOC = os.path.dirname(XUONG)                                                           # D:\single-person-v4
GLB = os.path.join(XUONG, 'ngoai', 'makehuman_toc', 'glb')
DS = os.path.join(GLB, 'danh_sach.tsv')
RA = os.path.join(XUONG, 'toc_tep', 'danh_muc.toml')

def q(s):  # chuoi TOML co ban
    o = ['"']
    for c in s:
        o.append({'\\': '\\\\', '"': '\\"', '\n': ' ', '\r': ' ', '\t': ' '}.get(c, c if ord(c) >= 32 else ' '))
    return ''.join(o) + '"'

def doc(p):
    with open(p, encoding='utf-8', newline='') as f:
        return list(csv.DictReader(f, delimiter='\t', quoting=csv.QUOTE_NONE))

def main():
    loai = {}
    if '--loai' in sys.argv:
        for ln in open(sys.argv[sys.argv.index('--loai') + 1], encoding='utf-8'):
            if ln.strip():
                a = ln.rstrip('\n').split('\t', 1); loai[a[0]] = a[1] if len(a) > 1 else ''
    dau_mau = sys.argv[sys.argv.index('--dau-mau') + 1] if '--dau-mau' in sys.argv else None
    ra = sys.argv[sys.argv.index('--ra') + 1] if '--ra' in sys.argv else RA
    rel_tep = 'xuong/' + sys.argv[sys.argv.index('--thu-muc-glb') + 1].strip('/\\').replace('\\', '/') + '/' if '--thu-muc-glb' in sys.argv else None
    for _ in range(11):
        if os.path.exists(DS): break
        print('cho', DS); time.sleep(60)
    else:
        sys.exit('LOI: khong co danh_sach.tsv sau 10 phut')
    glb = {r['id']: r for r in doc(DS)}
    ten = {r['id']: r for r in doc(os.path.join(CD, 'ten_kieu.tsv'))}
    for i in glb:
        if i not in ten: print('CANH BAO: co GLB, thieu ten:', i)
    for i in ten:
        if i not in glb: print('CANH BAO: co ten, thieu GLB:', i)
    out = ['# Sinh boi ngoai/_cong_cu_toc/sinh_danh_muc.py - dung sua tay', 'an = [' + ', '.join(q(a) for a in AN) + ']', '']
    n = nb = 0
    for i, t in sorted(ten.items(), key=lambda kv: int(kv[1]['thu_tu'])):
        if i not in glb: continue
        if t['dung'] != '1' or i in loai:
            nb += 1; print('LOAI', i, loai.get(i) or t['ghi_chu']); continue
        g = glb[i]
        rel = 'xuong/ngoai/makehuman_toc/glb/'
        out += ['[[toc]]', f'id = {q(i)}', f'ten = {q(t["ten"])}', f'tep = {q((rel_tep or rel) + g["tep_glb"])}']
        if os.path.exists(os.path.join(GLB, i + '.png')): out.append(f'anh = {q(rel + i + ".png")}')
        if g['tac_gia']: out.append(f'tac_gia = {q(g["tac_gia"])}')
        if g['giay_phep']: out.append(f'giay_phep = {q(g["giay_phep"])}')
        if dau_mau: out.append(f'dau_mau = {q(dau_mau)}')
        out.append(''); n += 1
    os.makedirs(os.path.dirname(os.path.abspath(ra)), exist_ok=True)
    open(ra, 'w', encoding='utf-8', newline='\n').write('\n'.join(out))
    print(f'Ghi {n} kieu, loai {nb} -> {ra}')
main()
