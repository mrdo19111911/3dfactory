# -*- coding: utf-8 -*-
"""Sinh biểu tượng app: xuong.ico, xuong_64.rgba, xuong_256.png, xuong_32.png. Chỉ thư viện chuẩn, tất định.
Chạy: python sinh_bieu_tuong.py   (ghi cạnh script). Mỗi cỡ vẽ riêng từ công thức hình học, lấy mẫu 4x4/điểm ảnh."""
import os
import struct
import zlib

NEN = (0x00, 0x5C, 0x80)  # = egui::Visuals::dark().selection.bg_fill (màu hàng đang chọn trong giao diện)
TRANG = (255, 255, 255)
MAU = 4  # 4x4 mẫu mỗi điểm ảnh
CAC_CO = (16, 24, 32, 48, 64, 256)


def trong_o_bo(x, y, x0, y0, x1, y1, rt, rd):
    """Hình chữ nhật có bán kính góc trên rt, góc dưới rd (đơn vị 0..1)."""
    if not (x0 <= x <= x1 and y0 <= y <= y1):
        return False
    for r, cy_, ngang in ((rt, y0 + rt, y < y0 + rt), (rd, y1 - rd, y > y1 - rd)):
        if ngang and r > 0:
            cx = x0 + r if x < x0 + r else (x1 - r if x > x1 - r else None)
            if cx is not None and (x - cx) ** 2 + (y - cy_) ** 2 > r * r:
                return False
    return True


def hinh(co):
    """Tham số hình theo cỡ: cỡ nhỏ béo hơn để vẫn rõ."""
    be = 1.0 if co >= 48 else (1.12 if co >= 32 else 1.25)
    rh = 0.125 * be           # bán kính đầu
    tay = 0.26 * be           # nửa rộng thân
    return rh, tay


def mau_tai(x, y, co):
    """Màu (r,g,b,a) tại điểm (x,y) trong 0..1."""
    if not trong_o_bo(x, y, 0.0, 0.0, 1.0, 1.0, 0.22, 0.22):
        return (0, 0, 0, 0)
    rh, nr = hinh(co)
    top, bot = 0.15, 0.85                 # lề 15 %
    cy = top + rh
    if (x - 0.5) ** 2 + (y - cy) ** 2 <= rh * rh:
        return TRANG + (255,)
    y_than = cy + rh + 0.05 * (1.0 if co >= 48 else 0.8)
    if trong_o_bo(x, y, 0.5 - nr, y_than, 0.5 + nr, bot, 0.20, 0.06):
        return TRANG + (255,)
    return NEN + (255,)


def ve(co):
    """Trả bytes RGBA thô co*co*4, hàng trên trước, không nhân trước alpha."""
    out = bytearray()
    n = MAU * MAU
    for py in range(co):
        for px in range(co):
            r = g = b = a = 0
            for sy in range(MAU):
                for sx in range(MAU):
                    c = mau_tai((px + (sx + 0.5) / MAU) / co, (py + (sy + 0.5) / MAU) / co, co)
                    r += c[0] * c[3]; g += c[1] * c[3]; b += c[2] * c[3]; a += c[3]
            if a == 0:
                out += b"\x00\x00\x00\x00"
            else:
                out += bytes((round(r / a), round(g / a), round(b / a), round(a / n)))
    return bytes(out)


def png(rgba, co):
    def chunk(t, d):
        return struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d) & 0xFFFFFFFF)
    raw = b"".join(b"\x00" + rgba[y * co * 4:(y + 1) * co * 4] for y in range(co))
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", co, co, 8, 6, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b""))


def bmp_ico(rgba, co):
    """Mục ICO dạng DIB 32-bit (BGRA, dưới lên) + mặt nạ AND 1 bit toàn 0."""
    dong = []
    for y in range(co - 1, -1, -1):
        h = rgba[y * co * 4:(y + 1) * co * 4]
        dong.append(b"".join(bytes((h[i + 2], h[i + 1], h[i], h[i + 3])) for i in range(0, len(h), 4)))
    mat_na = b"\x00" * (((co + 31) // 32) * 4 * co)
    tieu = struct.pack("<IiiHHIIiiII", 40, co, co * 2, 1, 32, 0, 0, 0, 0, 0, 0)
    return tieu + b"".join(dong) + mat_na


def ico(anh):
    muc, du, vi_tri = [], [], 6 + 16 * len(anh)
    for co, rgba in anh:
        d = png(rgba, co) if co >= 256 else bmp_ico(rgba, co)
        muc.append(struct.pack("<BBBBHHII", co % 256, co % 256, 0, 0, 1, 32, len(d), vi_tri))
        du.append(d)
        vi_tri += len(d)
    return struct.pack("<HHH", 0, 1, len(anh)) + b"".join(muc) + b"".join(du)


def main():
    thu_muc = os.path.dirname(os.path.abspath(__file__))
    anh = [(co, ve(co)) for co in CAC_CO]
    d = dict(anh)
    ghi = lambda ten, b: open(os.path.join(thu_muc, ten), "wb").write(b)
    ghi("xuong.ico", ico(anh))
    assert len(d[64]) == 64 * 64 * 4
    ghi("xuong_64.rgba", d[64])
    ghi("xuong_256.png", png(d[256], 256))
    ghi("xuong_32.png", png(d[32], 32))


if __name__ == "__main__":
    main()
