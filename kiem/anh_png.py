"""Đổi BMP 24-bit (đầu ra của xuong-xem, ve/chup.rs) sang PNG và kiểm PNG hợp lệ. Thuần Python, không cần thư viện ngoài."""
import struct
import zlib

CHU_KY = b"\x89PNG\r\n\x1a\n"


def _khoi(loai, d):
    return struct.pack(">I", len(d)) + loai + d + struct.pack(">I", zlib.crc32(loai + d) & 0xFFFFFFFF)


def kiem_co_512(b, rong=512, cao=512):
    """Ảnh chuẩn phải đúng rộng×cao (mặc định 512×512); đọc từ tiêu đề BMP, trước khi ghi bất cứ gì. Sai thì ValueError."""
    if b[:2] != b"BM" or len(b) < 54:
        raise ValueError("không phải BMP")
    if struct.unpack_from("<I", b, 10)[0] < 54:
        raise ValueError("BMP có offset điểm ảnh < 54 (tiêu đề giả)")
    w, h = struct.unpack_from("<ii", b, 18)
    if (w, abs(h)) != (rong, cao):
        raise ValueError(f"BMP phải {rong}x{cao}, đang {w}x{abs(h)}")


def bmp_sang_png(b):
    """BMP 24-bit không nén (dòng từ dưới lên, BGR, độn 4 byte) → bytes PNG RGB 8-bit. Sai dạng thì ValueError."""
    if b[:2] != b"BM" or len(b) < 54:
        raise ValueError("không phải BMP")
    off = struct.unpack_from("<I", b, 10)[0]
    if off < 54:
        raise ValueError("BMP có offset điểm ảnh < 54 (tiêu đề giả)")
    w, h = struct.unpack_from("<ii", b, 18)
    bit = struct.unpack_from("<H", b, 28)[0]
    nen = struct.unpack_from("<I", b, 30)[0]
    if bit != 24 or nen != 0 or w <= 0 or h == 0:
        raise ValueError(f"chỉ nhận BMP 24-bit không nén (bit={bit}, nén={nen})")
    xuoi = h < 0
    h = abs(h)
    dong = (w * 3 + 3) & ~3
    if len(b) < off + dong * h:
        raise ValueError("BMP bị cụt")
    raw = bytearray()
    for y in range(h):
        r = b[off + (y if xuoi else h - 1 - y) * dong: off + (y if xuoi else h - 1 - y) * dong + w * 3]
        px = bytearray(r)
        px[0::3], px[2::3] = r[2::3], r[0::3]  # BGR -> RGB
        raw += b"\x00" + px
    return CHU_KY + _khoi(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0)) + _khoi(b"IDAT", zlib.compress(bytes(raw), 9)) + _khoi(b"IEND", b"")


def la_png_hop_le(b, toi_thieu=1024):
    """Chữ ký PNG + IHDR ngay sau + kết thúc bằng IEND + cỡ > toi_thieu byte (ảnh rỗng/cụt không qua)."""
    return len(b) > toi_thieu and b[:8] == CHU_KY and b[12:16] == b"IHDR" and b[-12:-8] == b"\x00\x00\x00\x00" and b[-8:-4] == b"IEND"


def kiem_png_cong(png):
    """Kiểm danh sách PNG sắp ghi theo ĐÚNG điều kiện cổng KIEM-3.1 (la_png_hop_le: > 1 KB; rộng, cao ≥ 64; không trùng nội dung). Sai thì ValueError."""
    thay = set()
    for i, b in enumerate(png):
        if not la_png_hop_le(b):
            raise ValueError(f"ảnh thứ {i + 1} đổi ra PNG chỉ {len(b)} byte (cổng đòi > 1024; ảnh đặc/rỗng)")
        rong, cao = struct.unpack(">II", b[16:24])
        if rong < 64 or cao < 64:
            raise ValueError(f"ảnh thứ {i + 1} quá nhỏ ({rong}x{cao}; cổng đòi ≥ 64)")
        if b in thay:
            raise ValueError("có ảnh trùng nội dung nhau (cổng không nhận)")
        thay.add(b)
