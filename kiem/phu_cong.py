"""Cổng phụ cho XUAT/KIEM (kiểm tệp/tài liệu, không cần cargo). Dùng (cwd = xuong/):
    python kiem/phu_cong.py huong-dan | quy-trinh | anh-chuan | phu-id | golden-xuat | quan-ao | san-pham <ID> [zip]
Lệnh in dòng `DO <ten>=<số>` rồi mã thoát 0 = đạt, 1 = trượt."""
import os
import re
import subprocess
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))  # python -I không tự thêm thư mục script
import anh_png  # noqa: E402
import chup_anh_chuan  # noqa: E402
import phu_san_pham  # noqa: E402

GOC = Path(".")


def doc(p):
    return (GOC / p).read_text(encoding="utf-8").splitlines()


def huong_dan():
    d = doc("HUONG_DAN_XUAT.md")
    print(f"DO dong_huong_dan={len(d)}")
    loi = []
    muc = {"Blender": "## 3.", "Unity": "## 4.", "Unreal": "## 5."}
    chi = [i for i, s in enumerate(d) if s.startswith("## ")]
    for ten, dau in muc.items():
        i = next((i for i in chi if d[i].startswith(dau) and ten in d[i]), None)
        if i is None:
            loi.append(f"thiếu mục {ten}")
            continue
        j = next((k for k in chi if k > i), len(d))
        buoc = [s for s in d[i:j] if re.match(r"\d+\. ", s)]
        print(f"{ten}: {len(buoc)} bước")
        if not 1 <= len(buoc) <= 10:
            loi.append(f"{ten}: {len(buoc)} bước (cần 1..10)")
    if "Bảng trục" not in "\n".join(d) and "trục" not in "\n".join(d):
        loi.append("thiếu bảng trục/tỉ lệ/tên xương")
    return loi


def quy_trinh():
    n = len(doc("kiem/QUY_TRINH.md"))
    print(f"DO dong_quy_trinh={n}")
    loi = [] if n <= 80 else [f"QUY_TRINH.md {n} dòng > 80"]
    for p in ("kiem/bien_ban/_mau.toml", "kiem/bien_ban/XUAT-1.2.toml"):
        if not (GOC / p).is_file():
            loi.append(f"thiếu {p}")
    return loi


def anh_chuan():
    """KIEM-3.1: DO so_anh_chuan = số ảnh PNG hợp lệ đúng tên; chỉ đạt 12 khi DUYET.toml đủ và khớp. Thiếu → in lý do, thoát 0 (cổng chấm TRƯỢT)."""
    d = GOC / "kiem/anh_chuan/kiem"
    so = sum(1 for t in chup_anh_chuan.ten_anh_chuan() if (d / t).is_file() and anh_png.la_png_hop_le((d / t).read_bytes()))
    thieu = phu_san_pham.duyet_anh_chuan(GOC)
    so = min(so, 11) if thieu else so
    print(f"DO so_anh_chuan={so}")
    for x in thieu:
        print("DO:", x)
    return []


def phu_id():
    ids = set()
    for s in doc("ke_hoach/07_xuat_kiem.md"):
        m = re.match(r"((?:XUAT|KIEM)-\d+\.\d+) \|", s)
        if m and not s.rstrip().endswith("| bỏ") and "ĐÃ GỘP" not in s:
            ids.add(m.group(1))
    co = set()
    for t in ("xuat", "kiem"):
        co |= set(re.findall(r'^id = "((?:XUAT|KIEM)-[\d.]+)"', "\n".join(doc(f"kiem/cong/{t}.toml")), re.M))
    thieu = sorted(ids - co)
    print(f"DO so_id_thieu_cong={len(thieu)}")
    print(f"so mục kế hoạch: {len(ids)}, so mục có cổng: {len(ids & co)}")
    return [f"thiếu cổng: {thieu}"] if thieu else []


def golden_xuat():
    """KIEM-2.2: sinh lại golden XUAT vào thư mục tạm (không ghi đè vang/xuat), so với đĩa."""
    import numpy as np
    ra = Path(tempfile.gettempdir()) / "xuong_cong_vang" / "xuat_22"
    goc = GOC.resolve()
    env = dict(os.environ, OPENBLAS_NUM_THREADS="1", PYTHONIOENCODING="utf-8", PYTHONPATH=str(goc.parent),
               SP4_GOC=str(goc.parent), XUONG_VANG=str(ra))
    t0 = time.time()
    kq = subprocess.run([sys.executable, str(goc / "vang_py/sinh_xuat.py")], cwd=goc.parent, env=env,
                        capture_output=True, text=True, encoding="utf-8", errors="replace")
    giay = time.time() - t0
    print(f"DO giay_sinh={giay:.1f}")
    loi = [] if kq.returncode == 0 else [f"sinh_xuat.py thoát {kq.returncode}: {kq.stderr[-400:]}"]
    moi, cu = ra / "xuat", goc / "vang/xuat"
    tong = sum(p.stat().st_size for p in cu.glob("*") if p.suffix in (".npz", ".glb"))
    print(f"tổng golden trên đĩa {tong / 1e6:.1f} MB")
    if tong > 200e6:
        loi.append("tổng golden > 200 MB")
    for g in sorted(cu.glob("*.glb")):
        if not (moi / g.name).is_file() or (moi / g.name).read_bytes() != g.read_bytes():
            loi.append(f"{g.name}: GLB khác byte")
    for n in sorted(cu.glob("*.npz")):
        if not (moi / n.name).is_file():
            loi.append(f"{n.name}: thiếu bản sinh lại")
            continue
        with np.load(n) as a, np.load(moi / n.name) as b:
            ks = sorted(k for k in a.files if k != "_mo_ta")
            if ks != sorted(k for k in b.files if k != "_mo_ta"):
                loi.append(f"{n.name}: khác tập khoá")
            elif any(a[k].shape != b[k].shape or a[k].tobytes() != b[k].tobytes() for k in ks):
                loi.append(f"{n.name}: có mảng khác bit")
    return loi

def quan_ao():
    """XUAT-8.2: chạy doc_quan_ao (#[ignore]); test in `DO so_bo_khop=<khớp>/<tổng>` hoặc `=chua_kiem`
    → đổi thành số sạch: `DO so_bo_khop_dat` = 1 chỉ khi tổng > 0 và khớp = tổng (thiếu kho/dòng DO → 0 = trượt)."""
    lenh = ["cargo", "test", "--offline", "-p", "xuong-glb", "--test", "doc_quan_ao", "--", "--ignored", "--nocapture"]
    kq = subprocess.run(lenh, capture_output=True, text=True, encoding="utf-8", errors="replace")
    ra = kq.stdout + kq.stderr
    m = re.findall(r"^DO so_bo_khop=(\S+)", ra, re.M)
    kh = re.fullmatch(r"(\d+)/(\d+)", m[-1]) if m else None
    dat = bool(kh) and kq.returncode == 0 and int(kh[2]) > 0 and kh[1] == kh[2]
    print(f"DO so_bo_khop_dat={int(dat)}")
    print(f"test: mã {kq.returncode}, dòng DO = {m[-1] if m else 'KHÔNG CÓ'}")
    return [] if dat else ["doc_quan_ao: thiếu kho/dòng DO, có lệch hoặc test đỏ (không im lặng qua)"]


def san_pham(ma, *them):
    """Cổng TRƯỢT cho tới khi sản phẩm thật của mục tồn tại và đạt (logic ở phu_san_pham.py).
    In `DO san_pham_<ID>=<số điều còn thiếu>`; cổng đặt toi_da = 0."""
    thieu = phu_san_pham.kiem(ma, GOC, *them)
    if thieu is None:
        print(__doc__)
        return ["ID không hỗ trợ: " + ma]
    print(f"DO san_pham_{ma}={len(thieu)}")
    return thieu


def main(a):
    sys.stdout.reconfigure(encoding="utf-8")
    f = {"huong-dan": huong_dan, "quy-trinh": quy_trinh, "anh-chuan": anh_chuan, "phu-id": phu_id, "golden-xuat": golden_xuat,
         "quan-ao": quan_ao}.get(a[0] if a else "")
    if a and a[0] == "san-pham" and len(a) > 1:
        f = lambda: san_pham(*a[1:])  # noqa: E731
    if f is None:
        print(__doc__)
        return 2
    loi = f()
    for x in loi:
        print("LỖI:", x)
    # san-pham / quan-ao / anh-chuan: thiếu sản phẩm là TRƯỢT do cổng chấm số DO (mã thoát 0), không phải lỗi chạy.
    return 0 if a[0] in ("san-pham", "quan-ao", "anh-chuan") else (1 if loi else 0)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
