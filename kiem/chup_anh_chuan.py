"""Dựng khung ảnh chuẩn XUAT (KIEM-3.1): 4 ca × 3 góc, 512×512, chụp tất định bằng xuong-xem. Dùng (cwd = xuong/):
  python kiem/chup_anh_chuan.py                  in kế hoạch + điều kiện còn thiếu (không chụp)
  python kiem/chup_anh_chuan.py --chup [--glb-mat-cuoi <tệp.glb>]   chụp vào kiem/anh_moi/kiem_cho_duyet/ (CHƯA phải ảnh chuẩn)
  python kiem/chup_anh_chuan.py --duyet "<tên người dùng>" --loi-duyet "<lời nguyên văn>" [--nguon-loi "<nguồn>"]
                                                 CHỈ chạy SAU KHI người dùng đã xem và đồng ý:
                                                 đổi sang PNG, ghi vào kiem/anh_chuan/kiem/ + DUYET.toml (sha256 từng ảnh); KHÔNG ghi đè ảnh/DUYET cũ
  python kiem/chup_anh_chuan.py --duyet-them "<lời duyệt>" --nguon-loi "<nguồn>" --tu <thư mục chỉ có BMP còn thiếu>
                                                 bổ sung đúng các ảnh còn thiếu vào bộ đã duyệt (duyet_them.py); không đổi ảnh/sha cũ
  python kiem/chup_anh_chuan.py --duyet-thay "<lời>" --nguon-loi "<nguồn>" --bo <ca cũ> --tu <thư mục chỉ có 3 BMP ca mới>
                                                 THAY một ca đã duyệt bằng ca mới (duyet_thay.py): ca cũ chuyển sang kiem/anh_chuan/kiem/_thay_the/, không xoá
Không có đường tắt: thiếu exe tất định, thiếu GLB hoặc chưa có người duyệt thì cổng KIEM-3.1 vẫn trượt."""
import hashlib
import json
import os
import subprocess
import sys
import time
import tomllib
from pathlib import Path

GOC_ANH = ["truoc", "ben", "sau"]
# (tên ca, GLB tương đối với xuong/, giây hoạt ảnh, ghi chú). Ca mặt cười chờ GLB có biểu cảm từ miền MAT.
CA = [("gia", "vang/xuat/gia.glb", 0.0, ""),
      ("dung_nghi", "vang/xuat/nguoi_k8.glb", 0.0, "tư thế nghỉ gốc chữ A: GLB BỎ hoạt ảnh (như chup_dung_nghi.py); thay ca nguoi_nghi 2026-12-12"),
      ("di_bo_0_5s", "vang/xuat/nguoi_k8.glb", 0.5, ""),
      ("mat_cuoi", "vang/mat/nguoi_k8_cuoi.glb", 0.0, "GLB mặt cười của miền MAT, BỎ hoạt ảnh (đứng nghỉ chữ A; như chup_mat_cuoi_dung.py); --glb-mat-cuoi để ghi đè")]
BIEN_CAN = (b"XUONG_XEM_GOC", b"XUONG_XEM_THOAT_SAU", b"XUONG_XEM_AN_BANG", b"XUONG_XEM_DT", b"XUONG_XEM_GIAY")
BO_HOAT_ANH = {"dung_nghi": "nguoi_k8_nghi.glb", "mat_cuoi": "nguoi_k8_cuoi_nghi.glb"}  # ca chụp bằng GLB đã bỏ khối hoạt ảnh (chup_dung_nghi.bo_hoat_anh), ghi ở NHAP/glb_bo_hoat_anh/
NHAP, CHUAN = "kiem/anh_moi/kiem_cho_duyet", "kiem/anh_chuan/kiem"


def tim_exe(goc):
    ung = [os.environ.get("XUONG_XEM_EXE"), goc / "target/release/xuong-xem.exe"]
    return next((Path(p) for p in ung if p and Path(p).is_file()), None)


def exe_tat_dinh(exe):
    """True nếu exe có đủ biến chụp tất định (tìm chuỗi tên biến trong file; exe 12-10 thiếu)."""
    b = exe.read_bytes()
    return [v.decode() for v in BIEN_CAN if v not in b]


def chup_mot(exe, glb, ra, goc_anh, giay):
    env = dict(os.environ, XUONG_XEM_CHUP=str(ra), XUONG_XEM_GOC=goc_anh, XUONG_XEM_CO="512x512", XUONG_XEM_GIAY=str(giay),
               XUONG_XEM_DT="1/60", XUONG_XEM_THOAT_SAU="10k", XUONG_XEM_AN_CUA_SO="1", XUONG_XEM_KHONG_VSYNC="1", XUONG_XEM_AN_BANG="1")
    t = time.time()
    kq = subprocess.run([str(exe), str(glb)], env=env, capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=60)
    return kq.returncode == 0 and ra.is_file() and ra.stat().st_mtime >= t - 0.2


def danh_sach(goc, glb_cuoi):
    for ten, glb, giay, ghi in CA:
        g = glb_cuoi if (ten == "mat_cuoi" and glb_cuoi) else (goc / glb if glb else None)
        yield ten, g, giay, ghi


def ke_hoach(goc, glb_cuoi):
    exe = tim_exe(goc)
    cho = []
    if exe is None:
        cho.append("CHỜ MIỀN XEM: không thấy xuong-xem.exe (target/release hoặc XUONG_XEM_EXE)")
    elif (thieu := exe_tat_dinh(exe)):
        cho.append(f"CHỜ MIỀN XEM: {exe.name} thiếu biến chụp tất định {thieu}; cần build lại release (không ghi đè ở đây)")
    for ten, g, giay, ghi in danh_sach(goc, glb_cuoi):
        ton_tai = g is not None and Path(g).is_file()
        print(f"  {ten:12s} giây={giay:<4} {'có GLB' if ton_tai else 'THIẾU GLB'}  {ghi}")
        if not ton_tai:
            cho.append(f"ca {ten}: thiếu GLB ({ghi or g})")
    print("12 ảnh = 4 ca × 3 góc", GOC_ANH, "→", NHAP)
    for c in cho:
        print(c)
    return exe, cho


def chup(goc, glb_cuoi):
    exe, cho = ke_hoach(goc, glb_cuoi)
    if cho:
        print(f"DO chup_anh_chuan_thieu={len(cho)}")
        return 1
    (goc / NHAP).mkdir(parents=True, exist_ok=True)
    loi = 0
    for ten, g, giay, _ in danh_sach(goc, glb_cuoi):
        if ten in BO_HOAT_ANH:
            import chup_dung_nghi  # nạp muộn: chup_dung_nghi cũng import module này
            glb_nghi = goc / NHAP / "glb_bo_hoat_anh" / BO_HOAT_ANH[ten]
            print(f"đã bỏ {chup_dung_nghi.bo_hoat_anh(g, glb_nghi)} hoạt ảnh → {glb_nghi}")
            g = glb_nghi
        for goc_anh in GOC_ANH:
            ok = chup_mot(exe, g, goc / NHAP / f"{ten}_{goc_anh}.bmp", goc_anh, giay)
            loi += 0 if ok else 1
            print(("đã chụp " if ok else "LỖI chụp ") + f"{ten}_{goc_anh}")
    print(f"DO chup_anh_chuan_loi={loi}\nCHƯA phải ảnh chuẩn: người dùng xem {NHAP} rồi mới chạy --duyet")
    return 1 if loi else 0


def ten_anh_chuan():
    """12 tên ảnh chuẩn (PNG) = 4 ca × 3 góc, theo CA/GOC_ANH. Cổng KIEM-3.1 đòi ĐÚNG tập này."""
    return [f"{ca[0]}_{g}.png" for ca in CA for g in GOC_ANH]


def duyet(goc, nguoi, loi="", nguon=""):
    """Đổi 12 BMP nháp (đúng 512×512) sang PNG và ghi DUYET.toml. KHÔNG ghi đè: có DUYET.toml hoặc ảnh đích rồi thì từ chối.
    Mọi kiểm tra xong rồi mới tạo thư mục đích; ghi qua tên tạm, lỗi giữa chừng thì dọn tệp mới của chính lần chạy."""
    import anh_png
    import duyet_them
    ten = ten_anh_chuan()
    bmp_nguon = [goc / NHAP / (t[:-4] + ".bmp") for t in ten]
    thieu = [f.name for f in bmp_nguon if not f.is_file()]
    if not nguoi.strip() or not loi.strip():
        print("LỖI: cần --duyet \"<tên người duyệt>\" và --loi-duyet \"<lời nguyên văn>\" không rỗng")
        return 1
    if thieu:
        print(f"LỖI: {NHAP} thiếu {thieu} (cần đúng 12 ảnh 4 ca × 3 góc; chạy --chup khi đủ điều kiện)")
        return 1
    dich = goc / CHUAN
    co = [t for t in ten + ["DUYET.toml"] if (dich / t).exists()]
    if co:
        print(f"LỖI: {CHUAN} đã có {co}; không ghi đè (đặt thư mục khác nếu cần duyệt lại)")
        return 1
    try:
        bmp = [f.read_bytes() for f in bmp_nguon]
        for b in bmp:
            anh_png.kiem_co_512(b)
        png = [anh_png.bmp_sang_png(b) for b in bmp]
        anh_png.kiem_png_cong(png)  # đúng điều kiện cổng: PNG > 1 KB, không trùng nhau
    except ValueError as e:
        print("LỖI: BMP nguồn không hợp lệ:", e)
        return 1
    dong = [f"nguoi_duyet = {json.dumps(nguoi, ensure_ascii=False)}", f"loi_duyet = {json.dumps(loi, ensure_ascii=False)}",
            f'ngay = "{time.strftime("%Y-%m-%d")}"']
    dong += [f"nguon_loi_duyet = {json.dumps(nguon, ensure_ascii=False)}"] if nguon.strip() else []
    dong += ["anh_lan_dau = [" + ", ".join(f'"{t}"' for t in ten) + "]", "", "[anh]"]
    dong += [f'"{t}" = "{hashlib.sha256(d).hexdigest()}"' for t, d in zip(ten, png)]
    van = "\n".join(dong) + "\n"
    try:
        tomllib.loads(van)
    except tomllib.TOMLDecodeError as e:
        print("LỖI: tên/lời duyệt/nguồn có ký tự không hợp lệ trong TOML, không ghi gì:", e)
        return 1
    try:
        duyet_them.ghi_bo(dich, list(zip(ten, png)), van)
    except OSError as e:
        print("LỖI ghi tệp (đã dọn tệp mới của lần chạy này):", e)
        return 1
    print(f"đã ghi {len(ten)} ảnh PNG + DUYET.toml vào {CHUAN}")
    return 0


def main(a):
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    goc = Path(".")
    glb_cuoi = Path(a[a.index("--glb-mat-cuoi") + 1]) if "--glb-mat-cuoi" in a else None
    def tham(ten):
        i = a.index(ten) + 1 if ten in a else len(a)
        return a[i] if i < len(a) and not a[i].startswith("--") else ""  # không lấy cờ kế tiếp làm giá trị
    if "--duyet-thay" in a:
        import duyet_thay
        return duyet_thay.duyet_thay(goc, CHUAN, ten_anh_chuan(), tham("--duyet-thay"), tham("--nguon-loi"), tham("--bo"), tham("--tu"))
    if "--duyet-them" in a:
        import duyet_them
        return duyet_them.duyet_them(goc, CHUAN, ten_anh_chuan(), tham("--duyet-them"), tham("--nguon-loi"), tham("--tu"))
    if "--duyet" in a:
        return duyet(goc, tham("--duyet"), tham("--loi-duyet"), tham("--nguon-loi"))
    if "--chup" in a:
        return chup(goc, glb_cuoi)
    _, cho = ke_hoach(goc, glb_cuoi)
    print(f"DO chup_anh_chuan_thieu={len(cho)}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
