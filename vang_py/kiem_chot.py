"""Kiểm bản Python đã chốt: băm lại các file trong `xuong/vang/CHOT_PYTHON.md` và tìm file mới chưa vào bảng.

Chạy: python xuong/vang_py/kiem_chot.py [duong_dan_CHOT_PYTHON.md]
In từng file lệch (đường dẫn, nhóm, md5 cũ → mới). Dòng cuối: OK hoặc LECH; mã thoát 0 / 1.
LECH khi: file nhóm "chốt" đổi/mất, có file MỚI trong vùng phủ (.py + `newcharmorph/du_lieu/*`)
mà bảng chưa có, hoặc LỖI dữ liệu bắt buộc (DU_LIEU_BAT_BUOC): thiếu dòng trong bảng, thiếu file trên
đĩa, hoặc bị ghi "CHỐT SAU", hoặc ô trạng thái trống/gõ sai (không phải "chốt" / "CHỐT SAU …").
Nhóm "CHỐT SAU" đổi thì chỉ báo, không làm LECH.
"""
import glob
import hashlib
import os
import re
import sys

GOC = os.environ.get("SP4_GOC") or os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
BANG_MAC_DINH = os.path.join(GOC, "xuong", "vang", "CHOT_PYTHON.md")
# Vùng phủ: mọi file khớp các mẫu này phải có mặt trong bảng
VUNG_PHU = ("bo_xuong/*.py", "newcharmorph/*.py", "newcharmorph/loi/*.py", "newcharmorph/nap/*.py",
            "newcharmorph/du_lieu/*")
# Dữ liệu golden phụ thuộc: phải có dòng "chốt" trong bảng VÀ có file trên đĩa (thiếu → LỖI nêu tên)
DU_LIEU_BAT_BUOC = tuple(f"newcharmorph/du_lieu/{t}" for t in (
    "antonia_d.npz", "antonia_e.npz", "antonia_d.da.json", "antonia_e.da.json",
    "antonia_d.toc.npz", "antonia_e.toc.npz", "net_mat_antonia.npz",
    "tham_so_makima.json", "tham_so_makima_E_khop_mat_v3.json", "tham_so_makima_chu_T.json",
    "tham_so_nv_giap_tim_canh.json", "tham_so_nv_giap_tim_canh_E_khop_mat.json",
    "tham_so_nv_giap_tim_canh_E_khop_mat_v3.json", "tham_so_nv_giap_tim_canh_chu_T.json",
    "tham_so_nv_giap_tim_canh_mat_mem.json", "tham_so_nv_giap_tim_canh_mat_mem_2.json"))
HEX32 = re.compile(r"^[0-9a-f]{32}$")
HEX64 = re.compile(r"^[0-9a-f]{64}$")


def doc_bang(duong_dan):
    """Trả về {file: (md5, sha256 hoặc None, trạng thái)} từ mọi bảng markdown có cột md5."""
    bang = {}
    with open(duong_dan, encoding="utf-8") as f:
        for dong in f:
            o = [x.strip() for x in dong.strip().strip("|").split("|")]
            if len(o) < 4 or not HEX32.match(o[1]):
                continue  # dòng tiêu đề, gạch ngang hoặc không phải bảng
            bang[o[0].strip("`")] = (o[1], o[2] if HEX64.match(o[2]) else None, o[-1])
    return bang


def bam(duong_dan, kieu):
    """Băm file theo từng khối 1 MiB (file .npz có thể vài chục MB)."""
    h = hashlib.new(kieu)
    with open(duong_dan, "rb") as f:
        for khoi in iter(lambda: f.read(1 << 20), b""):
            h.update(khoi)
    return h.hexdigest()


def kiem_bang(bang):
    """In từng file lệch; trả về (số lệch nhóm chốt, số lệch nhóm CHỐT SAU)."""
    lech_chot = lech_sau = 0
    for ten, (md5, sha, trang_thai) in bang.items():
        p = os.path.join(GOC, ten)
        if not os.path.exists(p):
            ly_do = f"MẤT FILE (md5 cũ {md5})"
        else:
            md5_moi = bam(p, "md5")
            if md5_moi != md5:
                ly_do = f"ĐỔI md5 {md5} → {md5_moi}"
            elif sha and bam(p, "sha256") != sha:
                ly_do = f"ĐỔI sha256 (md5 trùng {md5})"
            else:
                continue
        if trang_thai.upper().startswith("CHỐT SAU"):
            lech_sau += 1
            print(f"  [nhóm CHỐT SAU] {ten}: {ly_do}")
        else:
            lech_chot += 1
            print(f"  [nhóm chốt]     {ten}: {ly_do}")
    return lech_chot, lech_sau


def la_chot_sau(trang_thai):
    return trang_thai.upper().startswith("CHỐT SAU")


def kiem_trang_thai(bang):
    """Ô trạng thái chỉ được là "chốt" hoặc bắt đầu bằng "CHỐT SAU"; trống/gõ sai → LỖI (không coi là chốt)."""
    loi = 0
    for ten, (_, _, trang_thai) in bang.items():
        if trang_thai.lower() != "chốt" and not la_chot_sau(trang_thai):
            loi += 1
            print(f"  [LỖI trạng thái] {ten}: ô trạng thái {trang_thai!r} không phải 'chốt' / 'CHỐT SAU …'")
    return loi


def kiem_du_lieu_bat_buoc(bang, ds=DU_LIEU_BAT_BUOC):
    """In LỖI cho từng file dữ liệu bắt buộc thiếu dòng/thiếu file/không ở nhóm chốt; trả về số lỗi."""
    loi = 0
    for ten in ds:
        ly_do = []
        if ten not in bang:
            ly_do.append("không có dòng trong bảng")
        elif bang[ten][2].upper().startswith("CHỐT SAU"):
            ly_do.append("đang ghi CHỐT SAU (dữ liệu golden phải chốt)")
        if not os.path.isfile(os.path.join(GOC, ten)):
            ly_do.append("không có file trên đĩa")
        if ly_do:
            loi += 1
            print(f"  [LỖI dữ liệu bắt buộc] {ten}: {'; '.join(ly_do)}")
    return loi


def tim_file_moi(bang):
    """In và trả về số file trong vùng phủ (.py, dữ liệu newcharmorph) mà bảng chưa có."""
    moi = 0
    for mau in VUNG_PHU:
        for p in sorted(glob.glob(os.path.join(GOC, mau))):
            if not os.path.isfile(p):
                continue
            ten = os.path.relpath(p, GOC).replace("\\", "/")
            if ten not in bang:
                moi += 1
                print(f"  [FILE MỚI chưa có trong bảng] {ten}: md5 hiện tại {bam(p, 'md5')}")
    return moi


def main():
    duong = sys.argv[1] if len(sys.argv) > 1 else BANG_MAC_DINH
    bang = doc_bang(duong)
    so_sau = sum(1 for v in bang.values() if v[2].upper().startswith("CHỐT SAU"))
    print(f"Bảng: {duong}")
    print(f"Số file trong bảng: {len(bang)} (chốt {len(bang) - so_sau}, CHỐT SAU {so_sau})")
    lech_chot, lech_sau = kiem_bang(bang)
    moi = tim_file_moi(bang)
    loi_dl = kiem_du_lieu_bat_buoc(bang)
    loi_tt = kiem_trang_thai(bang)
    print(f"Lệch nhóm chốt: {lech_chot}; file mới chưa có trong bảng: {moi}; "
          f"lỗi dữ liệu bắt buộc: {loi_dl}/{len(DU_LIEU_BAT_BUOC)}; lệch nhóm CHỐT SAU (chỉ báo): {lech_sau}")
    if loi_tt:
        print(f"Lỗi ô trạng thái: {loi_tt}")
    if not bang or lech_chot or moi or loi_dl or loi_tt:
        print("LECH")
        return 1
    print("OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())
