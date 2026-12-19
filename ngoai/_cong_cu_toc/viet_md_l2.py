import json, sys, re
dm, sysj, hj, out = sys.argv[1:5]
meta = json.load(open(hj)); meta.update(json.load(open(sysj)))
L = ["# Danh muc kieu toc (35 kieu) - do bang ngoai/_cong_cu_toc/danh_muc.py", "",
     "Khung bao theo don vi MakeHuman (decimet; dau nguoi khoang 2 don vi cao). 'GP file' = dong license/author trong .mhclo; 'GP json' = packs/*.json.", "",
     "| goi | ten | dinh | mat | tam giac | anh mau (cap, mode, alpha min-max) | GP file (nguyen dong) | GP json | tac gia json | bbox x/y/z | dung luong |", "|-|-|-|-|-|-|-|-|-|-|-|"]
for e in json.load(open(dm)):
    mh = e['meta'].get('mhclo', [])
    gp = '; '.join(l for l in mh if re.search(r'licen|CC0|CC-0|CC ?-?by|author', l, re.I)) or '(khong co dong license; dong dau: %s)' % (mh[0] if mh else '')
    m = meta[e['name']]; b = e['bbox']
    im = '; '.join(f"{i['f']} {i['size'][0]}x{i['size'][1]} {i['mode']}" + (f" a{i['alpha_ext'][0]}-{i['alpha_ext'][1]}" if i['alpha_ext'] else '') for i in e['images'])
    L.append(f"| {e['pack']} | {e['name']} | {e['nv']} | {e['nf']} | {e['ntri']} | {im} | {gp} | {m.get('license')} | {m.get('author')} | x{b[0][0]:.2f}..{b[1][0]:.2f} y{b[0][1]:.2f}..{b[1][1]:.2f} z{b[0][2]:.2f}..{b[1][2]:.2f} | {sum(e['files'].values())//1024} KB |")
open(out, 'a', encoding='utf-8').write('\n' + '\n'.join(['## Luot 2: hair02 + hair03 (nguoi dung duyet dung ca nhan, khong thuong mai)', ''] + L[4:]) + '\n')
