"""Mốc trên đầu mẫu MakeHuman (G-5): đọc base.obj như VĂN BẢN, cùng hệ toạ độ với dau_mau_makehuman.glb (dm, y lên, mặt +z, không đổi trục).
Ghi JSON: tâm mắt (helper-l/r-eye, joint-l/r-eye), joint-head, đỉnh đầu, cằm, mép helper-hair dải giữa trán.
Gọi: python -I ngoai/_cong_cu_toc/moc_dau_mau.py <base.obj> <ra.json> [--ra-toml <ra.moc.toml>]
(--ra-toml: ghi mat = trung điểm helper-l/r-eye, cùng hệ GLB; không ghi đè tệp có sẵn)"""
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from tao_dau_mau import doc_than, y_cat_co  # noqa: E402


def doc_nhom(duong, pos):
    """{tên nhóm: tập chỉ số đỉnh} cho nhóm helper-*/joint-*/body; có gì ghi nấy."""
    nhom, cur = {}, None
    with open(duong, "r", encoding="utf-8", errors="replace") as f:
        for s in f:
            t = s.split()
            if not t:
                continue
            if t[0] == "g":
                cur = t[1] if len(t) > 1 else None
                nhom.setdefault(cur, set())
            elif t[0] == "f" and cur:
                nhom[cur].update(int(x.split("/")[0]) - 1 for x in t[1:])
    return nhom


def tam(pos, ids):
    n = len(ids)
    return [sum(pos[i][k] for i in ids) / n for k in range(3)]


def pt(v, q):
    v = sorted(v)
    return v[round((len(v) - 1) * q)]


def main(a):
    pos, mats = doc_than(a[0])
    than = sorted({i for m in mats for i in m})
    y0 = y_cat_co(pos, than)
    dau = [i for i in than if pos[i][1] >= y0]
    nhom = doc_nhom(a[0], pos)
    ten = sorted(t for t in nhom if t and any(k in t for k in ("eye", "brow", "hair", "head", "joint-jaw", "joint-neck")) and "lash" not in t)
    lo = [min(pos[i][k] for i in dau) for k in range(3)]
    hi = [max(pos[i][k] for i in dau) for k in range(3)]
    # cằm: da thấp nhất ở dải giữa, cách mặt trước 0..20% bề sâu đầu (như MocDau::moi bắn tia ở 80% bề sâu)
    zt = lo[2] + 0.8 * (hi[2] - lo[2])
    sau = hi[2] - lo[2]
    cam = min(pos[i][1] for i in dau if abs(pos[i][0]) < 0.25 * (hi[0] - hi[0] * 0 - lo[0]) and abs(pos[i][2] - zt) < 0.12 * sau)
    cao = hi[1] - cam
    giua = [(lo[0] + hi[0]) / 2, cam + 0.62 * cao, (lo[2] + hi[2]) / 2]
    out = {"don_vi": "dm (hệ base.obj / dau_mau_makehuman.glb)", "y_cat_co": y0, "hop_dau": [lo, hi], "cam": cam, "dinh": hi[1], "tam_dau": giua,
           "nhom_lien_quan": {t: {"so_dinh": len(nhom[t]), "tam": tam(pos, sorted(nhom[t]))} for t in ten}}
    for k in ("helper-l-eye", "helper-r-eye", "joint-l-eye", "joint-r-eye"):
        if k in nhom:
            out[k.replace("-", "_")] = tam(pos, sorted(nhom[k]))
    if "helper-hair" in nhom:
        import math
        h = [pos[i] for i in nhom["helper-hair"]]
        def pv(p):
            return math.degrees(math.atan2(abs(p[0] - giua[0]), p[2] - giua[2]))
        dai = [p[1] for p in h if pv(p) <= 15 and p[1] > cam]
        out["helper_hair"] = {"so_dinh": len(h), "y_min": min(p[1] for p in h), "y_max": max(p[1] for p in h),
                              "so_dinh_dai_15": len(dai), "mep_p02_dai_15": pt(dai, 0.02) if dai else None,
                              "mep_min_dai_15": min(dai) if dai else None}
    out["co_nhom_long_may"] = any("brow" in t for t in nhom if t)
    with open(a[1], "w", encoding="utf-8") as f:
        json.dump(out, f, ensure_ascii=False, indent=1)
    print(json.dumps(out, indent=1))
    if "--ra-toml" in a:
        ghi_toml(a[a.index("--ra-toml") + 1], out, a[0])


def ghi_toml(duong, out, nguon):
    if os.path.exists(duong):
        sys.stderr.write("BO QUA: da ton tai " + duong + "\n")
        return
    l, r = out["helper_l_eye"], out["helper_r_eye"]
    m = [(l[k] + r[k]) / 2 for k in range(3)]
    with open(duong, "w", encoding="utf-8") as f:
        f.write("# moc mat dau mau MakeHuman; nguon: trung diem helper-l-eye/helper-r-eye cua %s\n" % os.path.basename(nguon))
        f.write("# he toa do = dau_mau_makehuman.glb (dm, y len, mat +z, khong doi truc); sinh bang moc_dau_mau.py --ra-toml, 2026-12-19\n")
        f.write("mat = [%.6f, %.6f, %.6f]\n" % tuple(m))


if __name__ == "__main__":
    main(sys.argv[1:])
