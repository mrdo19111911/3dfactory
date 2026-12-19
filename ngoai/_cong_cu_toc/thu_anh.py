"""Chuan hoa anh mau toc: nhung nguyen byte chi khi la PNG 8 bit RGBA/RGB, khong xen ke, canh <= 2048, CRC sach;
con lai giai ma bang PIL -> PNG RGBA 8 bit canh <= 2048 (alpha nhan truoc, LANCZOS, khong metadata, tat dinh).
Goi: python -I ngoai/_cong_cu_toc/thu_anh.py <vao> <ra.png> [canh=2048]   (can PIL; khong nap duoc thi dung -E)"""
import struct
import sys
import zlib


def nguyen_byte_ok(duong, canh=2048):
    """True neu nhung nguyen byte duoc (theo luat tren; kieu 2 co khoi tRNS thi khong)."""
    d = open(duong, "rb").read()
    if d[:8] != b"\x89PNG\r\n\x1a\n" or d[12:16] != b"IHDR":
        return False
    r, c, bit, kieu, _, _, xenke = struct.unpack(">IIBBBBB", d[16:29])
    if bit != 8 or kieu not in (2, 6) or xenke or max(r, c) > canh:
        return False
    o = 8
    while o + 12 <= len(d):
        n, t = struct.unpack(">I4s", d[o:o + 8])
        if kieu == 2 and t == b"tRNS":
            return False
        if o + 12 + n > len(d) or struct.unpack(">I", d[o + 8 + n:o + 12 + n])[0] != zlib.crc32(t + d[o + 8:o + 8 + n]):
            return False
        o += 12 + n
    return True


def thu_png(vao, ra, canh=2048):
    """Tra (rong_goc, cao_goc, rong_moi, cao_moi, da_ghi). da_ghi False = nhung nguyen byte tep goc, khong ghi gi."""
    from PIL import Image, ImageFile
    ImageFile.LOAD_TRUNCATED_IMAGES = True  # khoi phu (iCCP...) sai CRC / tep cut
    im = Image.open(vao)
    r, c = im.size
    if nguyen_byte_ok(vao, canh):
        return r, c, r, c, False
    k = min(1.0, canh / max(r, c))
    kich = (max(1, round(r * k)), max(1, round(c * k)))
    out = im.convert("RGBA")
    if k < 1.0:
        out = out.convert("RGBa").resize(kich, Image.LANCZOS).convert("RGBA")
    out.info.clear()
    out.save(ra, "PNG", optimize=False, compress_level=6)
    return r, c, kich[0], kich[1], True


def anh_nho(vao, ra, kich):
    """Doi cot .thumb ve dung kich (rong, cao), PNG RGBA."""
    from PIL import Image
    im = Image.open(vao).convert("RGBA")
    if im.size != tuple(kich):
        im = im.convert("RGBa").resize(tuple(kich), Image.LANCZOS).convert("RGBA")
    im.info.clear()
    im.save(ra, "PNG", optimize=False, compress_level=6)


def co_alpha_that(duong):
    from PIL import Image, ImageFile
    ImageFile.LOAD_TRUNCATED_IMAGES = True
    im = Image.open(duong)
    if im.mode not in ("RGBA", "LA", "PA") and "transparency" not in im.info:
        return False
    return im.convert("RGBA").getchannel("A").getextrema()[0] < 255


if __name__ == "__main__":
    if len(sys.argv) < 3:
        sys.exit("LOI: dung: thu_anh.py <vao> <ra.png> [canh]")
    print(thu_png(sys.argv[1], sys.argv[2], int(sys.argv[3]) if len(sys.argv) > 3 else 2048))
