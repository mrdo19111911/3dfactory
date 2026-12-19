"""Bộ vẽ nhỏ (numba): chiếu phối cảnh, đệm độ sâu, ảnh chất liệu, bóng môi trường + hai đèn, lấy mẫu 3×3. Không mở cửa sổ."""
from __future__ import annotations

import numba as nb
import numpy as np
from PIL import Image, ImageDraw, ImageFont

from hinh import phap_dinh

DA = np.array([0.80, 0.60, 0.50])


@nb.njit(cache=True, nogil=True, fastmath=True)
def _ve(Q, T, N, uv, anh, mau, z, ra, den):
    """Q: (x, y điểm ảnh, 1/sâu). Ghi thẳng màu đã tô bóng vào `ra`."""
    H, W = z.shape
    ha, wa = anh.shape[0], anh.shape[1]
    for t in range(len(T)):
        i, j, k = T[t, 0], T[t, 1], T[t, 2]
        a, b, c = Q[i], Q[j], Q[k]
        D = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])
        if abs(D) < 1e-9:
            continue
        for y in range(max(0, int(np.ceil(min(a[1], b[1], c[1])))), min(H - 1, int(np.floor(max(a[1], b[1], c[1])))) + 1):
            for x in range(max(0, int(np.ceil(min(a[0], b[0], c[0])))), min(W - 1, int(np.floor(max(a[0], b[0], c[0])))) + 1):
                u = ((b[0] - x) * (c[1] - y) - (c[0] - x) * (b[1] - y)) / D
                v = ((c[0] - x) * (a[1] - y) - (a[0] - x) * (c[1] - y)) / D
                w = 1 - u - v
                if u < 0 or v < 0 or w < 0:
                    continue
                s = u * a[2] + v * b[2] + w * c[2]
                if s <= z[y, x]:
                    continue
                pu, pv, pw = u * a[2] / s, v * b[2] / s, w * c[2] / s
                tu = (pu * uv[i, 0] + pv * uv[j, 0] + pw * uv[k, 0]) % 1.0
                tv = (pu * uv[i, 1] + pv * uv[j, 1] + pw * uv[k, 1]) % 1.0
                m = anh[min(int(tv * ha), ha - 1), min(int(tu * wa), wa - 1)]
                if m[3] * mau[3] < 0.5:
                    continue
                nx = pu * N[i, 0] + pv * N[j, 0] + pw * N[k, 0]
                ny = pu * N[i, 1] + pv * N[j, 1] + pw * N[k, 1]
                nz = pu * N[i, 2] + pv * N[j, 2] + pw * N[k, 2]
                f = 1 / (np.sqrt(nx * nx + ny * ny + nz * nz) + 1e-12)
                f = -f if nz < 0 else f
                sang = 0.42 + 0.12 * ny * f
                for q in range(len(den)):
                    sang += den[q, 3] * max(0.0, f * (nx * den[q, 0] + ny * den[q, 1] + nz * den[q, 2]))
                z[y, x] = s
                for q in range(3):
                    ra[y, x, q] = m[q] * mau[q] * sang


def _tuyen_tinh(a):
    return np.concatenate([(a[..., :3] / 255.0) ** 2.2, a[..., 3:] / 255.0], -1).astype(np.float32)


TRANG = np.ones((1, 1, 4), np.float32)


def vat(V, T, uv=None, anh=None, mau=None, N=None):
    V = np.where(np.isfinite(V), V, 0.0)
    T = np.asarray(T)
    return dict(V=V, T=T, N=phap_dinh(V, T) if N is None else N, uv=np.zeros((len(V), 2)) if uv is None else uv,
                anh=TRANG if anh is None else _tuyen_tinh(anh), mau=np.array([*DA, 1.0]) if mau is None else np.asarray(mau, float))


def _dung(vat_the, goc, nham, cao, W, H, xa=4.0):
    """(ảnh tuyến tính, đệm 1/sâu) của một cỡ ảnh. Nhìn vào điểm `nham`, máy quay quanh trục đứng `goc` độ, `cao` = mét theo chiều đứng."""
    a = np.radians(goc)
    R = np.array([[np.cos(a), 0, -np.sin(a)], [0, 1, 0], [np.sin(a), 0, np.cos(a)]])
    z, ra = np.zeros((H, W)), np.full((H, W, 3), 0.62)
    den = np.array([[0.45, 0.55, 0.70, 0.55], [-0.75, 0.25, 0.60, 0.25]])
    den[:, :3] /= np.linalg.norm(den[:, :3], axis=1, keepdims=True)
    for m in vat_the:
        q = (m["V"] - nham) @ R.T
        s = 1 / (xa - q[:, 2])
        Q = np.stack([W / 2 + q[:, 0] * s * xa * H / cao, H / 2 - q[:, 1] * s * xa * H / cao, s], 1)
        _ve(Q, m["T"], m["N"] @ R.T, np.ascontiguousarray(m["uv"], float), m["anh"], m["mau"], z, ra, den)
    return ra, z


def chup(vat_the: list[dict], goc: float, nham, cao: float, kt=(520, 960), lay=3) -> Image.Image:
    """Góc 0 trước, 90 bên trái người, 180 sau."""
    ra = _dung(vat_the, goc, nham, cao, kt[0] * lay, kt[1] * lay)[0].reshape(kt[1], lay, kt[0], lay, 3).mean((1, 3))
    return Image.fromarray((np.clip(ra, 0, 1) ** (1 / 2.2) * 255).astype(np.uint8))


def do_sau(vat_the, goc, nham, cao, kt=(1200, 1400)) -> np.ndarray:
    """Khoảng cách máy quay → vật gần nhất ở từng điểm ảnh, mét (vô cực = nền)."""
    with np.errstate(divide="ignore"):
        return 1 / _dung(vat_the, goc, nham, cao, *kt)[1]


def ghep(hang: list[list[Image.Image]], chu: list[str]) -> Image.Image:
    """Ghép lưới ảnh, mỗi hàng một dòng chữ."""
    w, h = hang[0][0].size
    ra = Image.new("RGB", (w * len(hang[0]), (h + 34) * len(hang)), "white")
    v, f = ImageDraw.Draw(ra), ImageFont.truetype("arial.ttf", 22)
    for j, (ds, c) in enumerate(zip(hang, chu)):
        v.text((8, j * (h + 34) + 4), c, fill="black", font=f)
        for i, im in enumerate(ds):
            ra.paste(im.resize((w, h)), (i * w, j * (h + 34) + 34))
    return ra


def anh_app(tep: str, kt) -> Image.Image:
    """Cắt vùng 3D của ảnh chụp app (1920×1200)."""
    im = Image.open(tep).convert("RGB")
    w = int(1080 * kt[0] / kt[1] / 2)
    return im.crop((1220 - w, 60, 1220 + w, 1140)).resize(kt)
