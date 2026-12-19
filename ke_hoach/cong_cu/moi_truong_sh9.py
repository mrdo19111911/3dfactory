# Dùng: python -I moi_truong_sh9.py <ảnh.hdr> [góc_xoay_độ]
# Tính hệ số điều hoà cầu 9 hệ (SH9, Ramamoorthi–Hanrahan 2001) của RADIANCE từ ảnh 360° (equirect, RGBE .hdr),
# theo hệ trục app (y lên, vật nhìn về +z), ảnh xoay quanh y một góc; in ra hằng `SH9` cho `xuong-ve/src/den.rs`.
# Quy ước ảnh (như three.js): cột u → φ = (u − 0,5)·2π, hướng = (cos φ·sin θ, cos θ, sin φ·sin θ), θ = 0 ở mép trên.
# Bản Rust kiểm chéo: `xuong-ve/tests/moi_truong.rs` (đọc lại tệp, so hằng).
import sys
import numpy as np


def doc_hdr(duong):
    b = open(duong, 'rb').read()
    dau = b.index(b'\n\n') + 2
    dong_co = b[dau:b.index(b'\n', dau)].split()
    h, w = int(dong_co[1]), int(dong_co[3])
    i = b.index(b'\n', dau) + 1
    anh = np.zeros((h, w, 4), np.uint8)
    for y in range(h):
        assert b[i] == 2 and b[i + 1] == 2, 'chỉ đọc RLE kiểu mới'
        i += 4
        for k in range(4):
            x = 0
            while x < w:
                n = b[i]; i += 1
                if n > 128:
                    anh[y, x:x + n - 128, k] = b[i]; i += 1; x += n - 128
                else:
                    anh[y, x:x + n, k] = np.frombuffer(b[i:i + n], np.uint8); i += n; x += n
    e = anh[..., 3].astype(np.float64)
    k = np.where(anh[..., 3] > 0, np.ldexp(1.0, (e - 136).astype(int)), 0.0)
    return anh[..., :3].astype(np.float64) * k[..., None]


def co_so(x, y, z):
    # 9 hàm cơ sở trực chuẩn, y là trục cực
    return np.stack([0.282095 * np.ones_like(x), 0.488603 * x, 0.488603 * y, 0.488603 * z,
                     1.092548 * x * y, 1.092548 * y * z, 1.092548 * x * z,
                     0.315392 * (3 * y * y - 1), 0.546274 * (x * x - z * z)], -1)


def chieu(anh, goc):
    h, w, _ = anh.shape
    th = (np.arange(h) + 0.5) / h * np.pi
    ph = ((np.arange(w) + 0.5) / w - 0.5) * 2 * np.pi + goc
    th, ph = np.meshgrid(th, ph, indexing='ij')
    x, y, z = np.cos(ph) * np.sin(th), np.cos(th), np.sin(ph) * np.sin(th)
    dw = (2 * np.pi / w) * (np.pi / h) * np.sin(th)
    return np.einsum('hwi,hwc,hw->ic', co_so(x, y, z), anh, dw)


A_PI = np.array([1, 2 / 3, 2 / 3, 2 / 3, .25, .25, .25, .25, .25])  # Â_l / π (quy ước không chia π)
DO_SANG = np.array([0.2126, 0.7152, 0.0722])


def do_roi(L, n):
    n = np.asarray(n, float); n = n / np.linalg.norm(n)
    return (co_so(*n) * A_PI) @ L


if __name__ == '__main__':
    anh = doc_hdr(sys.argv[1])
    L0 = chieu(anh, 0.0)
    # hướng trội (luma) của bậc 1 → góc xoay đưa nó về phía đèn có bóng (−hướng đi của Den::default)
    d = L0[[1, 2, 3]] @ DO_SANG
    den = np.array([0.4, 1.0, 0.6]); den /= np.linalg.norm(den)
    goc = float(sys.argv[2]) * np.pi / 180 if len(sys.argv) > 2 else np.arctan2(den[2], den[0]) - np.arctan2(d[2], d[0])
    goc = (goc + np.pi) % (2 * np.pi) - np.pi
    L = chieu(anh, goc)
    k = 1.0 / (L[0] * 0.282095 @ DO_SANG)  # chuẩn: độ rọi trung bình (luma) = 1
    L = L * k
    print(f'cỡ {anh.shape[1]}x{anh.shape[0]}, hướng trội gốc {d / np.linalg.norm(d)}, góc xoay {np.degrees(goc):.3f}°, hệ số chuẩn {k:.6g}')
    print('pub const SH9: [[f32; 3]; 9] = [')
    for r in L:
        print('    [' + ', '.join(f'{v:.6}' for v in r) + '],')
    print('];')
    for ten, n in [('trên', (0, 1, 0)), ('dưới', (0, -1, 0)), ('+x', (1, 0, 0)), ('-x', (-1, 0, 0)), ('trước', (0, 0, 1)),
                   ('sau', (0, 0, -1)), ('về đèn', den), ('má sáng', (.6, 0, .8)), ('má khuất', (-.6, 0, .8)),
                   ('eo sáng', (.9, 0, .4)), ('eo khuất', (-.9, 0, .4))]:
        e = do_roi(L, n)
        print(f'{ten:9s} E = {np.round(e, 3)}  luma {e @ DO_SANG:.3f}')
