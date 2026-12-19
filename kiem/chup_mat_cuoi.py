"""Chụp 3 ảnh ỨNG VIÊN ca `mat_cuoi` (KIEM-3.1) từ GLB mặt cười của miền Mặt. Dùng (cwd = xuong/):
  python -I kiem/chup_mat_cuoi.py --ra <thư mục mới> --lan2 <thư mục mới khác> --khong-cuoi <thư mục mới> [--exe ...] [--glb ...]
Ra: <ra>/mat_cuoi_{truoc,ben,sau}.bmp (đúng 3 BMP) + <ra>/phu/ (ảnh cắt phóng + chênh lệch);
    --lan2: chụp lần hai để so byte; --khong-cuoi: chụp nguoi_k8.glb (không cười) cùng tư thế/giây để so điểm ảnh.
Hàm chụp import từ chup_anh_chuan.py (chỉ đọc). Không ghi đè: thư mục đích phải chưa có."""
import hashlib
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import chup_anh_chuan as cac  # noqa: E402

GLB_CUOI = "vang/mat/nguoi_k8_cuoi.glb"
GLB_KHONG = "vang/xuat/nguoi_k8.glb"
SHA_CUOI = "c664653b5961dc81fe1115919fd23d9e1aa1e0ceafb668c3b803778cb3f16d19"
CO_CUOI = 3208816


def sha(p):
    return hashlib.sha256(Path(p).read_bytes()).hexdigest()


def chup_bo(exe, glb, ra, ten):
    ra.mkdir(parents=True, exist_ok=False)
    return [cac.chup_mot(exe, glb, ra / f"{ten}_{g}.bmp", g, 0.0) for g in cac.GOC_ANH]


def so_sanh(a, b):
    """Trả (số điểm lệch, hộp bao (x0,y0,x1,y1) hoặc None, mặt nạ lệch)."""
    import numpy as np
    from PIL import Image
    x = np.asarray(Image.open(a).convert("RGB")).astype(int)
    y = np.asarray(Image.open(b).convert("RGB")).astype(int)
    m = (x != y).any(axis=2)
    ys, xs = np.nonzero(m)
    hop = (int(xs.min()), int(ys.min()), int(xs.max()), int(ys.max())) if len(xs) else None
    return int(m.sum()), hop, m


def phu(ra, kc):
    """Ảnh phụ: cắt phóng vùng mặt (từ ảnh truoc) cười vs không cười, kèm ảnh nổi vùng lệch. Trả mô tả vùng cắt."""
    import numpy as np
    from PIL import Image
    n, hop, m = so_sanh(ra / "mat_cuoi_truoc.bmp", kc / "khong_cuoi_truoc.bmp")
    if hop is None:
        return None
    cx, cy = (hop[0] + hop[2]) // 2, (hop[1] + hop[3]) // 2
    r = 40  # nửa cạnh vùng cắt (điểm ảnh gốc), phóng 8x -> 640x640
    box = (max(cx - r, 0), max(cy - r, 0), min(cx + r, 512), min(cy + r, 512))
    (ra / "phu").mkdir(exist_ok=True)
    for ten, nguon in (("can_mat_cuoi", ra / "mat_cuoi_truoc.bmp"), ("can_mat_khong_cuoi", kc / "khong_cuoi_truoc.bmp")):
        Image.open(nguon).convert("RGB").crop(box).resize(((box[2] - box[0]) * 8, (box[3] - box[1]) * 8), Image.NEAREST).save(ra / "phu" / f"{ten}.bmp")
    # ảnh chênh lệch (đỏ trên nền xám) cùng vùng
    nen = np.asarray(Image.open(kc / "khong_cuoi_truoc.bmp").convert("RGB")).copy() // 2 + 64
    nen[m] = (255, 0, 0)
    Image.fromarray(nen.astype("uint8")).crop(box).resize(((box[2] - box[0]) * 8, (box[3] - box[1]) * 8), Image.NEAREST).save(ra / "phu" / "chenh_lech_mat.bmp")
    return box


def main(a):
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    def tham(t, mac=""):
        return a[a.index(t) + 1] if t in a and a.index(t) + 1 < len(a) else mac
    ra, ra2, kc = (Path(tham(t)) if tham(t) else None for t in ("--ra", "--lan2", "--khong-cuoi"))
    if ra is None or ra2 is None or kc is None:
        print("LỖI: cần --ra, --lan2, --khong-cuoi (thư mục mới)")
        return 1
    exe = Path(tham("--exe")) if tham("--exe") else Path("target/debug/xuong-xem.exe")
    glb = Path(tham("--glb", GLB_CUOI))
    if glb.stat().st_size != CO_CUOI or sha(glb) != SHA_CUOI:
        print("LỖI: GLB mặt cười lệch cỡ/sha256 — dừng")
        return 1
    if (thieu := cac.exe_tat_dinh(exe)):
        print("LỖI: exe thiếu biến", thieu)
        return 1
    ok = chup_bo(exe, glb, ra, "mat_cuoi") + chup_bo(exe, glb, ra2, "mat_cuoi") + chup_bo(exe, Path(GLB_KHONG), kc, "khong_cuoi")
    print("chụp xong:", ok)
    td = 0
    for g in cac.GOC_ANH:
        f1, f2 = ra / f"mat_cuoi_{g}.bmp", ra2 / f"mat_cuoi_{g}.bmp"
        td += sha(f1) == sha(f2)
        n, hop, _ = so_sanh(f1, kc / f"khong_cuoi_{g}.bmp")
        print(f"{g}: sha256={sha(f1)} tất định={sha(f1) == sha(f2)} lệch_so_không_cười={n} hộp={hop}")
    print("tất định", td, "/ 3; vùng cắt phóng (x0,y0,x1,y1):", phu(ra, kc))
    print(f"DO chup_mat_cuoi_loi={0 if all(ok) and td == 3 else 1}")
    return 0 if all(ok) and td == 3 else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
