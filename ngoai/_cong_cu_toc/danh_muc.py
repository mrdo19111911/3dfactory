import sys, os, json, shutil, re
from PIL import Image
# doi so: <goc giai nen> <ra_json> <thu muc xem truoc>
roots = {'hair01': sys.argv[1], 'system': sys.argv[2]}
out, prev = sys.argv[3], sys.argv[4]
res = []
for pack, root in roots.items():
    hd = os.path.join(root, 'hair')
    for name in sorted(os.listdir(hd)):
        d = os.path.join(hd, name)
        if not os.path.isdir(d): continue
        e = {'pack': pack, 'name': name, 'files': {}, 'images': [], 'meta': {}, 'mat_meta': []}
        for f in sorted(os.listdir(d)):
            p = os.path.join(d, f); e['files'][f] = os.path.getsize(p)
            ext = f.lower().rsplit('.', 1)[-1]
            if ext == 'obj':
                v = []; nf = 0; nt = 0; nq = 0; ng = 0
                for ln in open(p, errors='replace'):
                    if ln.startswith('v '):
                        v.append(tuple(map(float, ln.split()[1:4])))
                    elif ln.startswith('f '):
                        k = len(ln.split()) - 1; nf += 1; nt += k - 2
                        if k == 4: nq += 1
                    elif ln.startswith('g ') or ln.startswith('o '): ng += 1
                e['obj'] = f; e['nv'] = len(v); e['nf'] = nf; e['ntri'] = nt; e['nquad'] = nq; e['ngroups'] = ng
                if v:
                    e['bbox'] = [[min(a[i] for a in v) for i in range(3)], [max(a[i] for a in v) for i in range(3)]]
            elif ext == 'png':
                im = Image.open(p); alpha = im.mode in ('RGBA', 'LA', 'PA') or 'transparency' in im.info
                amin = None
                if im.mode == 'RGBA': amin = im.getchannel('A').getextrema()
                e['images'].append({'f': f, 'size': im.size, 'mode': im.mode, 'alpha': alpha, 'alpha_ext': amin})
            elif ext == 'mhclo':
                for ln in open(p, errors='replace'):
                    if ln.startswith('verts'): break
                    ln = ln.strip()
                    if ln.startswith('#') or re.match(r'^(name|author|license|description|tag|homepage|basemesh|material|obj_file)\b', ln):
                        e['meta'].setdefault('mhclo', []).append(ln)
            elif ext == 'mhmat':
                for ln in open(p, errors='replace'):
                    l = ln.strip()
                    if re.search(r'author|licen|copyright|cc0|cc-by|by-sa|(?<![a-z])opacity|transparent|alphaToCoverage|backfaceCull|diffuseTexture|autoBlend', l, re.I):
                        e['mat_meta'].append(l)
            elif ext == 'thumb':
                shutil.copyfile(p, os.path.join(prev, f'{pack}__{name}.png')); e['thumb'] = f
        res.append(e)
json.dump(res, open(out, 'w'), indent=1, ensure_ascii=False)
print(len(res), 'kieu')
