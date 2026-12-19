"""Ban sao Python cua hai buoc app lam tren anh toc truoc khi len GPU:
- anh_tu_tep (crates/xuong-toc/src/toc_the_kieu.rs:100): mau trung binh theo alpha, pha RGB ve mau nen theo a/128,
  tang tuong phan (tang) neu anh nhat.
- bang_tra / lam_sac G-6 (crates/xuong-app/src/lam_sac.rs).
Va hai phep dung nguoc de tao GLB thu (xem tao_glb.py)."""
import numpy as np

SANG_TOI_DA = 0.42
LECH_SOI = 0.4
_c = np.arange(256) / 255.0
TU_SRGB = np.where(_c <= 0.04045, _c / 12.92, ((_c + 0.055) / 1.055) ** 2.4).astype(np.float32)


def ra_srgb(x):
    c = np.clip(np.asarray(x, np.float64), 0, 1)
    s = np.where(c <= 0.0031308, c * 12.92, 1.055 * c ** (1 / 2.4) - 0.055)
    return np.round(s * 255).astype(np.int64)


def bang_tra():
    i = np.arange(256)
    return ((np.clip(16 * i - 1173, 0, 510) + 1) // 2).astype(np.uint8)


BANG = bang_tra()


def lam_sac(rgba):
    r = rgba.copy()
    r[..., 3] = BANG[r[..., 3]]
    return r


def thong_so(rgba):
    """(trung_binh tuyen tinh [3], nen sRGB [3], tang) nhu anh_tu_tep."""
    p = rgba.reshape(-1, 4)
    m = p[:, 3] >= 128
    a = p[m, 3].astype(np.float64)
    w = a.sum()
    lin = TU_SRGB[p[m, :3]].astype(np.float64)
    if w > 0:
        tb = (lin * a[:, None]).sum(0) / w
    else:
        tb = np.ones(3)
    nen = ra_srgb(tb)
    lech2 = (a * (lin[:, 1] - tb[1]) ** 2).sum() if w > 0 else 0.0
    lech = np.sqrt(lech2 / max(w, 1.0)) / max(tb[1], 1e-4)
    tang = float(np.clip(LECH_SOI / max(lech, 1e-4), 1.0, 2.0))
    return tb, nen, tang


def he_so(alpha, tang):
    k = np.minimum(alpha.astype(np.float64) / 128.0, 1.0)
    return k * (1.0 + (tang - 1.0) * k)


def anh_tu_tep(rgba):
    """Tra (rgba ra, trung_binh, mau_goc, tang)."""
    tb, nen, tang = thong_so(rgba)
    k = he_so(rgba[..., 3], tang)[..., None]
    rgb = np.round(nen + (rgba[..., :3].astype(np.float64) - nen) * k)
    ra = rgba.copy()
    ra[..., :3] = np.clip(rgb, 0, 255).astype(np.uint8)  # Rust `as u8` kep bao hoa
    k2 = min(SANG_TOI_DA / max(tb.max(), 1e-12), 1.0)
    return ra, tb, tb * k2, tang


def nguoc_rgb(T, alpha_x, lap=6):
    """Tim RGB_x sao cho anh_tu_tep((RGB_x, alpha_x)).rgb ~ T (lap diem bat dong vi nen / tang phu thuoc RGB_x)."""
    x = np.dstack([T[..., :3], alpha_x]).astype(np.uint8)
    for _ in range(lap):
        tb, nen, tang = thong_so(x)
        k = he_so(alpha_x, tang)[..., None]
        with np.errstate(divide='ignore', invalid='ignore'):
            v = np.where(k > 1e-9, nen + (T[..., :3].astype(np.float64) - nen) / np.maximum(k, 1e-9), T[..., :3])
        x[..., :3] = np.clip(np.round(v), 0, 255).astype(np.uint8)
    return x


def nguoc_alpha_g6(a):
    """Byte vao i sao cho BANG[i] gan a nhat; hoa thi chon i LON nhat (a=0 -> 73: he so pha RGB con 0,57 nen RGB o
    texel trong suot van dat duoc mau dich; a=255 -> 255: anh co texel >=128 nen mau nen / tang tinh nhu anh that)."""
    d = np.abs(BANG[None, :].astype(int) - np.arange(256)[:, None])
    tra = (255 - d[:, ::-1].argmin(1)).astype(np.uint8)
    return tra[a]
