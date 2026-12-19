"""Dung vi tri dinh toc tu .mhclo + base.obj (MakeHuman): moi dinh = w1 v1 + w2 v2 + w3 v3 + lech * ti_le_truc.
Ham thuan, khong ghi tep. Chi dung thu vien chuan."""


class LoiMhclo(Exception):
    pass


def doc_base(duong):
    """Toa do 'v' cua base.obj (list (x, y, z))."""
    v = []
    with open(duong, encoding="utf-8", errors="replace") as f:
        for s in f:
            if s.startswith("v "):
                t = s.split()
                v.append((float(t[1]), float(t[2]), float(t[3])))
    if not v:
        raise LoiMhclo("base.obj khong co dinh")
    return v


def doc_mhclo(duong):
    """Tra (obj_file, {'x'|'y'|'z': (i, j, ti_so_mau)}, refs); moi ref la list so (1 hoac 9 so)."""
    ts, refs, obj, trong = {}, [], None, False
    with open(duong, encoding="utf-8", errors="replace") as f:
        for s in f:
            t = s.split()
            if not t or t[0].startswith("#"):
                continue
            if trong:
                try:
                    so = [float(x) for x in t]
                except ValueError:
                    trong = t[0] != "delete_verts"
                else:
                    refs.append(so)
                    continue
            if t[0] == "obj_file":
                obj = t[1]
            elif t[0] in ("x_scale", "y_scale", "z_scale"):
                ts[t[0][0]] = (int(t[1]), int(t[2]), float(t[3]))
            elif t[0] == "verts":
                trong = True
    return obj, ts, refs


def dung_vi_tri(base, ts, refs):
    """Vi tri tung dinh toc (list (x, y, z)) theo thu tu refs. Chi so ngoai base hoac dong la -> LoiMhclo."""
    n, ti = len(base), []
    for k, truc in (("x", 0), ("y", 1), ("z", 2)):
        if k in ts:
            a, b, d = ts[k]
            if not (0 <= a < n and 0 <= b < n) or d == 0:
                raise LoiMhclo("%s_scale sai (chi so %d,%d hoac mau %g)" % (k, a, b, d))
            ti.append(abs(base[a][truc] - base[b][truc]) / d)
        else:
            ti.append(1.0)
    ra = []
    for r in refs:
        if len(r) == 1:
            i = int(r[0])
            if not 0 <= i < n:
                raise LoiMhclo("chi so dinh %d ngoai base" % i)
            ra.append(base[i])
        elif len(r) == 9:
            i, j, k = int(r[0]), int(r[1]), int(r[2])
            if not (0 <= i < n and 0 <= j < n and 0 <= k < n):
                raise LoiMhclo("chi so dinh (%d,%d,%d) ngoai base" % (i, j, k))
            w, o = r[3:6], r[6:9]
            ra.append(tuple(w[0] * base[i][c] + w[1] * base[j][c] + w[2] * base[k][c] + o[c] * ti[c] for c in range(3)))
        else:
            raise LoiMhclo("dong verts co %d so (can 1 hoac 9)" % len(r))
    return ra


def vi_tri_dinh(base, duong_mhclo, so_dinh_obj=None):
    """Doc .mhclo va dung vi tri; neu cho so_dinh_obj thi bat buoc bang so dinh trong .mhclo (lech -> LoiMhclo)."""
    _, ts, refs = doc_mhclo(duong_mhclo)
    if so_dinh_obj is not None and len(refs) != so_dinh_obj:
        raise LoiMhclo("lech so dinh: mhclo %d, obj %d" % (len(refs), so_dinh_obj))
    return dung_vi_tri(base, ts, refs)
