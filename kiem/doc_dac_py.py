"""XUAT-2.11 (vế Python): `bo_xuong.doc_glb` đọc được bản Dac do Rust ghi và dựng lại lưới khớp golden.
Tự sinh GLB bằng test có sẵn của xuong-xuat (`bo_glb::khu_hoi_golden_moi_ca`, biến XUAT_B_RA ghi `<ca>_dac.glb`;
không sửa crate), rồi đọc bằng Python, so lưới mọi khung với `vang/xuat/<ca>.npz`. Dùng (cwd = xuong/):
    python -I kiem/doc_dac_py.py
In `DO doc_dac_py_lech_mm=<max>`, `DO doc_dac_py_so_ca=<n>`; thoát 0 khi đọc đủ mọi ca, 1 khi lỗi (cổng chấm ngưỡng)."""
import os
import subprocess
import sys
import tempfile
from pathlib import Path

GOC = Path(".").resolve()
# Ngưỡng 0,05 mm lấy từ XUAT-2.11 (khứ hồi); kế hoạch không ghi số riêng cho vế Python.
os.environ.update(OPENBLAS_NUM_THREADS="1", PYTHONIOENCODING="utf-8", SP4_GOC=str(GOC.parent))
sys.path.insert(0, str(GOC.parent))


def sinh_glb(ra):
    """Chạy test ghi GLB Dac vào `ra`; trả mã thoát (0 = test xanh)."""
    env = dict(os.environ, XUAT_B_RA=str(ra), XUONG_VANG_BAT_BUOC="1")
    lenh = ["cargo", "test", "--offline", "-p", "xuong-xuat", "--test", "bo_glb", "--", "khu_hoi_golden_moi_ca"]
    kq = subprocess.run(lenh, cwd=GOC, env=env, capture_output=True, text=True, encoding="utf-8", errors="replace")
    if kq.returncode:
        print((kq.stdout + kq.stderr)[-1500:])
    return kq.returncode


def lech_mot_ca(ca, glb, npz):
    """Lệch lớn nhất (m) theo khoảng cách điểm giữa lưới Python dựng lại và golden, mọi animation, mọi khung."""
    import numpy as np
    from bo_xuong.doc_glb import doc_glb, dung_lai_luoi
    du = doc_glb(str(glb))
    z = np.load(npz, allow_pickle=False)
    lon = 0.0
    so_ha = int(z["vao.cd.so"][0])
    if len(du["hoat_anh"]) != so_ha:
        raise ValueError(f"{ca}: số animation {len(du['hoat_anh'])} != {so_ha}")
    for i in range(so_ha):
        khoa = f"ra.luoi_cat.ha{i}" if f"ra.luoi_cat.ha{i}" in z.files else f"ra.luoi.ha{i}"
        g = z[khoa]
        for f in range(g.shape[0]):
            x = dung_lai_luoi(du, i, f, he_goi=False)
            lon = max(lon, float(np.linalg.norm(x - g[f], axis=1).max()))
    return lon


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    ra = Path(tempfile.gettempdir()) / "xuong_cong_vang" / "doc_dac_py"
    ra.mkdir(parents=True, exist_ok=True)
    if sinh_glb(ra):
        print("LỖI: test sinh GLB Dac đỏ")
        return 1
    ca_ds = sorted(p.stem for p in (GOC / "vang/xuat").glob("*.glb"))
    if not ca_ds:
        print("LỖI: không có ca golden trong vang/xuat")
        return 1
    lon, loi = 0.0, []
    for ca in ca_ds:
        glb = ra / f"{ca}_dac.glb"
        if not glb.is_file():
            loi.append(f"thiếu {glb.name}")
            continue
        try:
            d = lech_mot_ca(ca, glb, GOC / f"vang/xuat/{ca}.npz")
        except Exception as e:  # doc_glb đọc lỗi = trượt thật, in rõ
            loi.append(f"{ca}: {type(e).__name__}: {e}")
            continue
        print(f"{ca}: lệch {d * 1000:.5f} mm")
        lon = max(lon, d)
    print(f"DO doc_dac_py_so_ca={len(ca_ds) - len(loi)}")
    for x in loi:
        print("LỖI:", x)
    if loi:
        return 1
    print(f"DO doc_dac_py_lech_mm={lon * 1000:.5f}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
