"""Phương án B của ca `mat_cuoi`: mặt cười ở tư thế ĐỨNG NGHỈ chữ A (GLB mặt cười bỏ khoá animations). Dùng (cwd = xuong/):
  python -I kiem/chup_mat_cuoi_dung.py --ra <thư mục mới> --lan2 <thư mục mới khác> [--exe target/debug/xuong-xem.exe]
Ra: <ra>/mat_cuoi_{truoc,ben,sau}.bmp + <ra>/glb_bo_hoat_anh/nguoi_k8_cuoi_nghi.glb + <ra>/phu/ (cắt phóng 8x vùng mặt).
So điểm ảnh với kiem/anh_moi/cho_duyet_dung_nghi_121103/dung_nghi_*.bmp (cùng tư thế, không cười). Không ghi đè."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import chup_anh_chuan as cac  # noqa: E402
import chup_dung_nghi as cdn  # noqa: E402
from chup_mat_cuoi import GLB_CUOI, SHA_CUOI, CO_CUOI, sha, so_sanh  # noqa: E402

DUNG_NGHI = Path("kiem/anh_moi/cho_duyet_dung_nghi_121103")


def chup_bo(exe, glb, ra):
    ra.mkdir(parents=True, exist_ok=True)
    return [cac.chup_mot(exe, glb, ra / f"mat_cuoi_{g}.bmp", g, 0.0) for g in cac.GOC_ANH]


def phu(ra):
    """Ảnh phụ: cắt phóng 8x vùng mặt góc truoc (cười / không cười / chênh lệch). Trả vùng cắt."""
    import numpy as np
    from PIL import Image
    kc = DUNG_NGHI / "dung_nghi_truoc.bmp"
    n, hop, m = so_sanh(ra / "mat_cuoi_truoc.bmp", kc)
    if hop is None:
        return None
    cx, cy = (hop[0] + hop[2]) // 2, (hop[1] + hop[3]) // 2
    r = 40
    box = (max(cx - r, 0), max(cy - r, 0), min(cx + r, 512), min(cy + r, 512))
    (ra / "phu").mkdir(exist_ok=True)
    kich = ((box[2] - box[0]) * 8, (box[3] - box[1]) * 8)
    for ten, nguon in (("can_mat_cuoi", ra / "mat_cuoi_truoc.bmp"), ("can_mat_khong_cuoi", kc)):
        Image.open(nguon).convert("RGB").crop(box).resize(kich, Image.NEAREST).save(ra / "phu" / f"{ten}.bmp")
    nen = np.asarray(Image.open(kc).convert("RGB")).copy() // 2 + 64
    nen[m] = (255, 0, 0)
    Image.fromarray(nen.astype("uint8")).crop(box).resize(kich, Image.NEAREST).save(ra / "phu" / "chenh_lech_mat.bmp")
    return box


def main(a):
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    def tham(t):
        return a[a.index(t) + 1] if t in a and a.index(t) + 1 < len(a) else ""
    if not tham("--ra") or not tham("--lan2"):
        print("LỖI: cần --ra và --lan2 (thư mục mới)")
        return 1
    ra, ra2 = Path(tham("--ra")), Path(tham("--lan2"))
    exe = Path(tham("--exe")) if tham("--exe") else Path("target/debug/xuong-xem.exe")
    if ra.exists() or ra2.exists():
        print("LỖI: thư mục đích đã có; không ghi đè")
        return 1
    if Path(GLB_CUOI).stat().st_size != CO_CUOI or sha(GLB_CUOI) != SHA_CUOI:
        print("LỖI: GLB mặt cười lệch cỡ/sha256 — dừng")
        return 1
    if (thieu := cac.exe_tat_dinh(exe)):
        print("LỖI: exe thiếu biến", thieu)
        return 1
    glb = ra / "glb_bo_hoat_anh" / "nguoi_k8_cuoi_nghi.glb"
    glb.parent.mkdir(parents=True)
    print(f"đã bỏ {cdn.bo_hoat_anh(GLB_CUOI, glb)} hoạt ảnh; sha256 GLB bản sao = {sha(glb)}")
    ok = chup_bo(exe, glb, ra) + chup_bo(exe, glb, ra2)
    print("chụp xong:", ok)
    td = 0
    for g in cac.GOC_ANH:
        f1, f2 = ra / f"mat_cuoi_{g}.bmp", ra2 / f"mat_cuoi_{g}.bmp"
        td += sha(f1) == sha(f2)
        n, hop, _ = so_sanh(f1, DUNG_NGHI / f"dung_nghi_{g}.bmp")
        print(f"{g}: sha256={sha(f1)} tất định={sha(f1) == sha(f2)} lệch_so_dung_nghi={n} hộp={hop}")
    print("tất định", td, "/ 3; vùng cắt phóng:", phu(ra))
    loi = 0 if all(ok) and td == 3 else 1
    print(f"DO chup_mat_cuoi_dung_loi={loi}")
    return loi


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
