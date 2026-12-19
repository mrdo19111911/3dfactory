import sys, zipfile, os
zp, dest, prefix = sys.argv[1], os.path.abspath(sys.argv[2]), sys.argv[3]
assert os.path.isdir(dest) and not os.listdir(dest), "thu muc dich phai rong"
z = zipfile.ZipFile(zp); n = 0
for m in z.infolist():
    if not m.filename.startswith(prefix) or m.is_dir(): continue
    t = os.path.abspath(os.path.join(dest, m.filename))
    assert t.startswith(dest + os.sep), m.filename
    os.makedirs(os.path.dirname(t), exist_ok=True)
    with z.open(m) as s, open(t, 'wb') as o: o.write(s.read())
    n += 1
print(n, "tep")
