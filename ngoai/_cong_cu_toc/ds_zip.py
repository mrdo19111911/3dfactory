import sys, zipfile, hashlib, os, collections
for p in sys.argv[1:]:
    print("==", p, os.path.getsize(p))
    h = hashlib.sha256()
    with open(p, 'rb') as f:
        for b in iter(lambda: f.read(1 << 20), b''): h.update(b)
    print("sha256", h.hexdigest())
    z = zipfile.ZipFile(p)
    print("testzip", z.testzip())
    names = z.namelist()
    print("entries", len(names))
    ext = collections.Counter(os.path.splitext(n)[1].lower() for n in names if not n.endswith('/'))
    print(dict(ext))
    bad = [n for n in names if '..' in n.split('/') or n.startswith('/') or ':' in n or '\\' in n]
    exe = [n for n in names if os.path.splitext(n)[1].lower() in ('.exe','.dll','.bat','.cmd','.ps1','.sh','.py','.js','.vbs','.lnk','.scr','.msi','.com','.jar','.so','.dylib')]
    print("duong_dan_xau", bad); print("chay_duoc", exe)
    top = collections.Counter('/'.join(n.split('/')[:3]) for n in names)
    for k, v in sorted(top.items()): print(v, k)
