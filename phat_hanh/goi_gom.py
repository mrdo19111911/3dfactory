"""Gom thứ có sẵn vào thư mục ra của gói phát hành (XUAT-7.2). KHÔNG build, KHÔNG ghi đè, KHÔNG xoá: thiếu thì báo thiếu."""
import hashlib
import shutil
from pathlib import Path

import goi_duong_dan

# exe chính của gói. xuong-app là giao diện: phải là bản cuối của miền GD (GD-8.1) mới tính là xong.
BIN = ("xuong.exe", "xuong-xem.exe", "xuong-kiem.exe", "kiem-vrm.exe", "xuong-app.exe")
# tên nguồn trong xuong/ -> tên đích trong gói. HUONG_DAN.md là bản cho người có mã nguồn nên đổi tên; hướng dẫn chính
# của gói là phat_hanh/HUONG_DAN_GOI.md (chép riêng, ở gốc gói).
TAI_LIEU = ("HUONG_DAN.md", "HUONG_DAN_XUAT.md", "VAI_TRO_CLI_CU.md")
DOI_TEN = {"HUONG_DAN.md": "HUONG_DAN_NGUON.md"}
HUONG_DAN_GOI = "HUONG_DAN_GOI.md"


def sha256_tep(p):
    h = hashlib.sha256()
    with open(p, "rb") as f:
        for khoi in iter(lambda: f.read(1 << 20), b""):
            h.update(khoi)
    return h.hexdigest()


def _chep(nguon, dich):
    dich.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(nguon, dich)


def gom_bin(thu_muc_bin, ra):
    """Chép exe chính từ `thu_muc_bin` (mặc định target/release). Trả (danh sách đã chép, danh sách thiếu)."""
    co, thieu = [], []
    for ten in BIN:
        f = thu_muc_bin / ten
        if not f.is_file():
            thieu.append(f"thiếu {ten} trong thư mục exe (miền sở hữu build lại; script không tự build)")
            continue
        _chep(f, ra / ten)
        co.append({"ten": ten, "co": f.stat().st_size, "sha256": sha256_tep(f)})
    return co, thieu


def goi_duong_dan_can(dich):
    """Văn bản (toml/md) đi qua bộ làm sạch đường dẫn; mẫu nhị phân chép nguyên."""
    return dich.endswith((".toml", ".md"))


def gom_tai_nguyen(goc, ra, kem_mau):
    """Tài liệu, luồng mẫu, khai báo plugin, (tuỳ chọn) file mẫu. Trả (danh sách tệp tương đối đã chép, thiếu)."""
    ds, thieu = [], []

    def lay(nguon, dich):
        if nguon.is_file() and goi_duong_dan_can(dich):
            # văn bản: chép BẢN SAO đã thay đường dẫn máy bằng chỗ giữ chỗ (nguồn giữ nguyên)
            txt = goi_duong_dan.lam_sach(dich, nguon.read_text(encoding="utf-8"), bo_nguoi_k8=dich.endswith(".md"))
            if dich == "HUONG_DAN_NGUON.md":
                txt = goi_duong_dan.DONG_DAU_NGUON + txt
            (ra / dich).parent.mkdir(parents=True, exist_ok=True)
            (ra / dich).write_text(txt, encoding="utf-8", newline="\n")
            ds.append(dich)
        elif nguon.is_file():
            _chep(nguon, ra / dich)
            ds.append(dich)
        else:
            thieu.append(f"thiếu {nguon.relative_to(goc)}")

    lay(goc / "phat_hanh" / HUONG_DAN_GOI, HUONG_DAN_GOI)
    for t in TAI_LIEU:
        lay(goc / t, DOI_TEN.get(t, t))
    for f in sorted((goc / "luong").glob("*.toml")):
        lay(f, f"luong/{f.name}")
    lay(goc / "plugins/README.md", "plugins/README.md")
    for f in sorted((goc / "plugins").glob("*/plugin.toml")):
        lay(f, f"plugins/{f.parent.name}/plugin.toml")
    # Người giả (4 xương, không từ dữ liệu nhân vật) luôn kèm; người thật Antonia chỉ kèm khi người dùng chốt giấy phép dữ liệu.
    for m in ("gia.glb",) + (("nguoi_k8.glb", "nguoi_k8.vrm") if kem_mau else ()):
        nguon = goc / "vang/xuat" / m if m.endswith(".glb") else goc / "kiem/thu_vrm/ra" / m
        lay(nguon, f"mau/{m}")
    return ds, thieu


def ghi_bang_sha(ra):
    """BANG_SHA256.txt (dạng `<sha>  <đường dẫn>`, sắp theo tên), trừ chính nó và GOI.json. Trả số dòng."""
    dong = []
    for f in sorted(p for p in ra.rglob("*") if p.is_file() and p.name not in ("BANG_SHA256.txt", "GOI.json")):
        dong.append(f"{sha256_tep(f)}  {f.relative_to(ra).as_posix()}")
    (ra / "BANG_SHA256.txt").write_text("\n".join(dong) + "\n", encoding="utf-8")
    return len(dong)
