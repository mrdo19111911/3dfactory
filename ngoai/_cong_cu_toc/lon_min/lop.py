"""Phep "lop" (them lop soi) dung chung cho danh muc thu va chuyen ca loat. Ham thuan, tat dinh (hat = crc32(id)).
tham: buoc_soi (mm, buoc soi trong anh), rong (be rong soi / buoc, 2 so), doi (mm, khoang doi moi lop), so_lop, toi (he so toi lop goc).
sac=True: ap san duong cong "lam sac mep alpha" cua app 1812h (a' = clamp((a-0,35)*8+0,5)) de xem truoc tren app 1812g."""
import io
import zlib

import numpy as np
from PIL import Image

from anh_soi import anh_soi, ghep_doc
from dao_uv import nhan_dao, phap_ra_ngoai, truc_dao
from glb_doc import doc
from hinh import nhan_lop

TAM = np.array([0.0, 7.3, 0.65])
MAC_DINH = {"buoc_soi": 1.5, "rong_lo": 0.45, "rong_hi": 0.75, "doi": 2.5, "so_lop": 2, "toi": 0.72, "dich": 0.37, "dem": 1}


def lam_sac(anh):
    """Duong cong alpha cua app 1812h (ap truoc mipmap), tren ban sao anh."""
    a = np.asarray(anh, dtype=np.float64).copy()
    x = np.clip((a[..., 3] / 255.0 - 0.35) * 8.0 + 0.5, 0.0, 1.0)
    a[..., 3] = np.round(x * 255.0)
    return Image.fromarray(a.astype(np.uint8), "RGBA")


def png(im):
    b = io.BytesIO()
    im.save(b, "PNG", compress_level=6)
    return b.getvalue()


def lop(duong, id_, tham=None, sac=False):
    """-> P, UV, I, N, anh RGBA (W x 2H) sau khi them lop soi cho GLB `duong`."""
    t = dict(MAC_DINH, **(tham or {}))
    P, _, UV, I, anh = doc(duong)
    if t.get("goc"):  # doi chung: giu nguyen luoi + anh goc (chi lam sac neu sac)
        return P, UV, I, phap_ra_ngoai(P, I, TAM), lam_sac(anh) if sac else anh
    hat = zlib.crc32(id_.encode())
    W, H = anh.size
    lab = nhan_dao(len(P), I)
    truc, mmpx = truc_dao(P, UV * [W, H], I, lab)
    dao_dinh = np.zeros(len(P), dtype=np.int64)
    dao_dinh[I.ravel()] = np.repeat(lab, 3)
    dem = -1  # dem < 0: giu nguyen vung ngoai dao (cach cu)
    if t["dem"]:
        dem = min(64, int(np.ceil((t["dich"] * t["so_lop"] * t["buoc_soi"] / np.maximum(mmpx, 1e-6)).max())) + 2)
    soi = anh_soi(anh, UV * [W, H], I, lab, truc, mmpx, hat + 2, buoc_mm=t["buoc_soi"], rong=(t["rong_lo"], t["rong_hi"]),
                  dem_px=dem)
    P2, UV2, I2 = nhan_lop(P, UV, I, dao_dinh, truc, mmpx, W, H, TAM, hat + 3, so_lop=int(t["so_lop"]),
                           buoc_mm=t["doi"], buoc_soi_mm=t["buoc_soi"], dich=t["dich"])
    a = ghep_doc(anh, soi, toi=t["toi"])
    if sac:
        a = lam_sac(a)
    return P2, UV2, I2, phap_ra_ngoai(P2, I2, TAM), a
