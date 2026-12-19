"""Định nghĩa các ca BVH thử của DONG-6.2 và hàm ghi file BVH (Python thuần + numpy, hạt cố định).

Mỗi ca: khung xương dạng người (cm) hoặc chuỗi nhỏ 4 khớp, thứ tự xoay khác nhau, góc ngẫu nhiên có góc lớn.
Ca `zlen`: file z lên (điểm y-lên v=(x,y,z) ghi thành (x, −z, y)), nhập Blender với trục đồng nhất,
phía Rust đọc bằng `DoiTruc::ZLenSangYLen`.
"""
import numpy as np

# (tên, cha, OFFSET cm y lên, End Site hoặc None)
_NGUOI = [
    ("Hips", None, (0, 95, 0), None),
    ("Spine", "Hips", (0, 10, 0), None),
    ("Spine1", "Spine", (0, 12, 0), None),
    ("Spine2", "Spine1", (0, 12, 0), None),
    ("Neck", "Spine2", (0, 14, 0), None),
    ("Head", "Neck", (0, 10, 1), (0, 18, 0)),
]
for _b, _s in (("Left", 1), ("Right", -1)):
    _NGUOI += [
        (f"{_b}Shoulder", "Spine2", (3 * _s, 10, 0), None),
        (f"{_b}Arm", f"{_b}Shoulder", (12 * _s, 0, 0), None),
        (f"{_b}ForeArm", f"{_b}Arm", (27 * _s, 0, 0), None),
        (f"{_b}Hand", f"{_b}ForeArm", (25 * _s, 0, 0), (18 * _s, 0, 0)),
        (f"{_b}UpLeg", "Hips", (9 * _s, -5, 0), None),
        (f"{_b}Leg", f"{_b}UpLeg", (0, -42, 0), None),
        (f"{_b}Foot", f"{_b}Leg", (0, -41, -1), None),
        (f"{_b}ToeBase", f"{_b}Foot", (0, -6, 13), (0, 0, 6)),
    ]
# Thứ tự khớp phải là thứ tự duyệt sâu (như BVH): sắp lại theo cây.


def _duyet(ds):
    con = {}
    for k in ds:
        con.setdefault(k[1], []).append(k)
    ra = []

    def di(k):
        ra.append(k)
        for c in con.get(k[0], []):
            di(c)
    for g in con[None]:
        di(g)
    return ra


_NHO = [  # khớp A có OFFSET 0 (xương dài 0 → đuôi dự phòng)
    ("Goc", None, (0, 100, 0), None),
    ("A", "Goc", (0, 0, 0), None),
    ("B", "A", (0, 20, 5), None),
    ("C", "B", (10, 15, 0), (5, 5, 5)),
]

_ROT = {"ZXY": "Zrotation Xrotation Yrotation", "YXZ": "Yrotation Xrotation Zrotation",
        "XYZ": "Xrotation Yrotation Zrotation", "ZYX": "Zrotation Yrotation Xrotation"}
_POS = "Xposition Yposition Zposition"


def _ca(khop, thu_tu, so_khung, hat, ft, zlen=False, vi_tri_sau=False):
    return dict(khop=_duyet(khop), thu_tu=thu_tu, so_khung=so_khung, hat=hat, giay_moi_khung=ft, zlen=zlen,
                vi_tri_sau=vi_tri_sau, global_scale=0.01, don_vi_m=0.01,
                axis_forward="Y" if zlen else "-Z", axis_up="Z" if zlen else "Y",
                truc="z_len_sang_y_len" if zlen else "giu_nguyen")


CA = {
    "nguoi_zxy": _ca(_NGUOI, "ZXY", 20, 11, 1 / 30),
    "nguoi_yxz": _ca(_NGUOI, "YXZ", 25, 12, 1 / 24),
    "nho_xyz": _ca(_NHO, "XYZ", 12, 13, 1 / 60, vi_tri_sau=True),
    "zlen_zyx": _ca(_NGUOI, "ZYX", 15, 14, 1 / 30, zlen=True),
}


def _v(v, zlen):
    x, y, z = (float(a) for a in v)
    return (x, -z, y) if zlen else (x, y, z)


def _so(v):
    return " ".join(f"{a:.6f}" for a in v)


def ghi_tep_bvh(duong, ca):
    """Ghi file BVH của `ca` (ROOT 6 kênh, khớp 3 kênh, End Site); trả nội dung."""
    zl, khop = ca["zlen"], ca["khop"]
    rot = _ROT[ca["thu_tu"]]
    dong = ["HIERARCHY"]
    sau = {}
    for i, (ten, cha, lech, cuoi) in enumerate(khop):
        d = 0 if cha is None else sau[cha] + 1
        sau[ten] = d
        tl = "  " * d
        if i > 0:  # đóng các khối sâu hơn hoặc bằng khớp này
            dong += ["  " * s + "}" for s in range(sau[khop[i - 1][0]], d - 1, -1)]
        dong += [f"{tl}{'ROOT' if cha is None else 'JOINT'} {ten}", tl + "{", f"{tl}  OFFSET {_so(_v(lech, zl))}"]
        kenh = (f"6 {rot} {_POS}" if ca["vi_tri_sau"] else f"6 {_POS} {rot}") if cha is None else f"3 {rot}"
        dong.append(f"{tl}  CHANNELS {kenh}")
        if cuoi is not None:
            dong += [f"{tl}  End Site", tl + "  {", f"{tl}    OFFSET {_so(_v(cuoi, zl))}", tl + "  }"]
    dong += ["  " * s + "}" for s in range(sau[khop[-1][0]], -1, -1)]
    rng = np.random.default_rng(ca["hat"])
    F, B = ca["so_khung"], len(khop)
    dong += ["MOTION", f"Frames: {F}", f"Frame Time: {ca['giay_moi_khung']:.8f}"]
    goc0 = np.array(_v(khop[0][2], zl))
    for f in range(F):
        g = rng.uniform(-60, 60, (B, 3))
        lon = rng.random((B, 3)) < 0.15
        g[lon] = rng.uniform(-179, 179, lon.sum())
        p = goc0 + np.array(_v(rng.uniform(-20, 20, 3), zl))
        hang = []
        for b in range(B):
            if b == 0:
                hang += [_so(g[b]), _so(p)] if ca["vi_tri_sau"] else [_so(p), _so(g[b])]
            else:
                hang.append(_so(g[b]))
        dong.append(" ".join(hang))
    chu = "\n".join(dong) + "\n"
    with open(duong, "w", encoding="utf-8", newline="\n") as fh:
        fh.write(chu)
    return chu
