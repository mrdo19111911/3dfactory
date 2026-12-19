"""Chụp ca ĐỨNG NGHỈ THẬT (ứng viên, KIEM-3.1): cùng người `vang/xuat/nguoi_k8.glb` nhưng BỎ khối hoạt ảnh → xuong-xem dựng tư thế nghỉ gốc.
Không đổi tên chuẩn / ảnh chuẩn / cổng. Dùng (cwd = xuong/):
  python kiem/chup_dung_nghi.py --ra <thư mục mới> [--lan2 <thư mục mới khác>] [--exe target/debug/xuong-xem.exe]
Ra: <ra>/dung_nghi_{truoc,ben,sau}.bmp + <ra>/glb_bo_hoat_anh/nguoi_k8_nghi.glb; --lan2 chụp lần hai để so byte (tất định).
Hàm chụp lấy từ chup_anh_chuan.py (import). Không ghi đè: thư mục đích phải chưa có."""
import hashlib
import json
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import chup_anh_chuan as cac  # noqa: E402

NGUON = "vang/xuat/nguoi_k8.glb"
CA_CU = ["nguoi_nghi", "di_bo_0_5s"]


def bo_hoat_anh(glb_vao, glb_ra):
    """Chép GLB, bỏ khoá "animations" trong khối JSON (khối nhị phân giữ nguyên, truy cập thừa vô hại). Trả số hoạt ảnh đã bỏ."""
    b = Path(glb_vao).read_bytes()
    ma, ban, _ = struct.unpack_from("<4sII", b, 0)
    dj, loai = struct.unpack_from("<I4s", b, 12)
    if ma != b"glTF" or loai != b"JSON":
        raise ValueError("không phải GLB có khối JSON đầu")
    j = json.loads(b[20:20 + dj].rstrip(b" \x00"))
    so = len(j.pop("animations", []))
    moi = json.dumps(j, separators=(",", ":"), ensure_ascii=False).encode("utf-8")
    moi += b" " * (-len(moi) % 4)
    phan = b[20 + dj:]
    Path(glb_ra).parent.mkdir(parents=True, exist_ok=True)
    Path(glb_ra).write_bytes(struct.pack("<4sII", b"glTF", ban, 12 + 8 + len(moi) + len(phan)) + struct.pack("<I4s", len(moi), b"JSON") + moi + phan)
    return so


def doc_bmp(p):
    from PIL import Image
    return Image.open(p).convert("RGB")


def lech(a, b):
    """Số điểm ảnh khác nhau giữa hai BMP cùng cỡ."""
    import numpy as np
    x, y = np.asarray(doc_bmp(a)), np.asarray(doc_bmp(b))
    return int((x != y).any(axis=2).sum()), x.shape[0] * x.shape[1]


def sha(p):
    return hashlib.sha256(Path(p).read_bytes()).hexdigest()


def main(a):
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    def tham(t):
        return a[a.index(t) + 1] if t in a and a.index(t) + 1 < len(a) else ""
    if not tham("--ra"):
        print("LỖI: cần --ra <thư mục mới>")
        return 1
    ra, ra2 = Path(tham("--ra")), (Path(tham("--lan2")) if tham("--lan2") else None)
    exe = Path(tham("--exe")) if tham("--exe") else cac.tim_exe(Path("."))
    if exe is None or not exe.is_file():
        print("LỖI: không thấy exe xuong-xem")
        return 1
    if (thieu := cac.exe_tat_dinh(exe)):
        print(f"LỖI: exe thiếu biến tất định {thieu}")
        return 1
    glb = ra / "glb_bo_hoat_anh" / "nguoi_k8_nghi.glb"
    if ra.exists():
        print(f"LỖI: {ra} đã có; không ghi đè")
        return 1
    glb.parent.mkdir(parents=True)
    print(f"đã bỏ {bo_hoat_anh(NGUON, glb)} hoạt ảnh → {glb}")
    ok = [cac.chup_mot(exe, glb, ra / f"dung_nghi_{g}.bmp", g, 0.0) for g in cac.GOC_ANH]
    if ra2 is not None:
        ra2.mkdir(parents=True, exist_ok=False)
        ok += [cac.chup_mot(exe, glb, ra2 / f"dung_nghi_{g}.bmp", g, 0.0) for g in cac.GOC_ANH]
    print("chụp xong:", ok)
    for g in cac.GOC_ANH:
        f = ra / f"dung_nghi_{g}.bmp"
        dong = [f"{g}: sha256={sha(f)}"]
        if ra2 is not None:
            dong.append("tất định=" + str(sha(f) == sha(ra2 / f.name)))
        for ca in CA_CU:
            cu = Path("kiem/anh_moi/cho_duyet_062152") / f"{ca}_{g}.bmp"
            n, tong = lech(f, cu)
            dong.append(f"lệch {ca}={n}/{tong} ({100 * n / tong:.2f}%)")
        print("  ".join(dong))
    print(f"DO chup_dung_nghi_loi={0 if all(ok) else 1}")
    return 0 if all(ok) else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
