"""Chạy Khronos glTF-Validator (ngoai/gltf-validator) trên các file GLB/VRM do xưởng xuất. Chỉ ĐỌC file nguồn:
.vrm được chép sang thư mục tạm với đuôi .glb (validator không nhận đuôi .vrm). Báo cáo JSON ghi ở kiem/thu_gltf/ra/<tên>.json.
Thông báo "không hỗ trợ phần mở rộng" (VRM/VRMC_*) xếp riêng, KHÔNG tính lỗi nhưng liệt kê.
In bảng + dòng `DO gltf_validator_so_loi=<tổng lỗi>`; luôn thoát 0 (cổng DO chấm số).
Chạy: python -I kiem/thu_gltf/chay.py   (cwd = xuong/)"""
import json
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

GOC = Path(__file__).resolve().parents[2]
EXE = GOC / "ngoai/gltf-validator/gltf_validator.exe"
RA = Path(__file__).resolve().parent / "ra"
# mã thông báo của validator nói "phần mở rộng này tôi không hiểu" (không phải lỗi của file)
MA_KHONG_HO_TRO = {"UNSUPPORTED_EXTENSION"}
FILE_CO_DINH = ["vang/xuat/nguoi_k8.glb", "vang/xuat/nguoi_phu.glb", "kiem/thu_vrm/ra/nguoi_k8.vrm",
                "kiem/thu_vrm/ra/nguoi_phu.vrm", "kiem/thu_vrm/ra/nguoi_gia.vrm"]


def tim_file():
    """Danh sách (đường dẫn, ghi chú). Bản web nhẹ: tìm tệp tên chứa 'web' trong vang/xuat (hiện không có thì bỏ, ghi rõ)."""
    ds = [(GOC / p, "") for p in FILE_CO_DINH]
    web = sorted(p for p in (GOC / "vang/xuat").glob("*web*") if p.suffix in (".glb", ".gltf"))
    ds += [(p, "web") for p in web]
    return ds, bool(web)


def chay_mot(duong, tam):
    """Trả (báo cáo dict | None, thông điệp lỗi chạy)."""
    vao = duong
    if duong.suffix.lower() == ".vrm":
        vao = tam / (duong.stem + ".glb")
        shutil.copyfile(duong, vao)
    r = subprocess.run([str(EXE), "-o", str(vao)], capture_output=True, timeout=300)
    try:
        return json.loads(r.stdout.decode("utf-8", "replace")), ""
    except json.JSONDecodeError:
        return None, (r.stdout + r.stderr).decode("utf-8", "replace").strip()[:200]


def phan_loai(bc):
    """(lỗi thật, không hỗ trợ ext, cảnh báo, info, hint, [thông báo lỗi thật], [thông báo không hỗ trợ])."""
    ms = bc["issues"]["messages"]
    kht = [m for m in ms if m["code"] in MA_KHONG_HO_TRO]
    loi = [m for m in ms if m["severity"] == 0 and m["code"] not in MA_KHONG_HO_TRO]
    dem = lambda sv: sum(1 for m in ms if m["severity"] == sv and m["code"] not in MA_KHONG_HO_TRO)
    return len(loi), len(kht), dem(1), dem(2), dem(3), loi, kht


def in_bang(hang):
    tieu = ["tệp", "lỗi", "cảnh báo", "info", "gợi ý", "ext không hỗ trợ"]
    r = [max(len(str(x)) for x in c) for c in zip(tieu, *hang)]
    for h in (tieu, ["-" * w for w in r], *hang):
        print(" | ".join(str(x).ljust(w) for x, w in zip(h, r)).rstrip())


def main():
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    if not EXE.is_file():
        print(f"LỖI: thiếu {EXE}")
        print("DO gltf_validator_so_loi=999999")
        return 0
    RA.mkdir(parents=True, exist_ok=True)
    ds, co_web = tim_file()
    hang, tong, chi_tiet = [], 0, []
    with tempfile.TemporaryDirectory(prefix="gltf_val_") as t:
        for p, gc in ds:
            ten = p.name
            if not p.is_file():
                hang.append([ten, "THIẾU FILE", "-", "-", "-", "-"])
                tong += 1  # thiếu file cần kiểm = lỗi (không im lặng)
                continue
            bc, e = chay_mot(p, Path(t))
            if bc is None:
                hang.append([ten, "KHÔNG CHẠY", "-", "-", "-", "-"])
                print(f"  {ten}: {e}")
                tong += 1
                continue
            (RA / f"{ten}.json").write_text(json.dumps(bc, ensure_ascii=False, indent=1), encoding="utf-8")
            loi, kht, cb, inf, gy, ml, mk = phan_loai(bc)
            tong += loi
            hang.append([ten + (" (web)" if gc else ""), loi, cb, inf, gy, kht])
            chi_tiet += [(ten, "LỖI", m) for m in ml] + [(ten, "ext không hỗ trợ", m) for m in mk]
    in_bang(hang)
    if not co_web:
        print("\nBản web nhẹ: KHÔNG có file trên đĩa (vang/xuat/*web*) → bỏ qua, không kiểm.")
    for ten, nhan, m in chi_tiet:
        print(f"  [{nhan}] {ten}: {m['code']} {m['pointer']} — {m['message'][:110]}")
    print(f"\nDO gltf_validator_so_loi={tong}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
