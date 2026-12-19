"""Cổng tổng cả app (KIEM-4.2): gom MỌI miền kiem/cong/*.toml, chạy bằng `xuong-kiem cong`, in bảng tổng hợp cổng + biên bản.
Dùng (cwd = xuong/):
  python kiem/cong_tong.py --khung            kiểm KHUNG (không chạy cổng): đọc được mọi cổng/biên bản/checklist, bảng miền
  python kiem/cong_tong.py [--tang nhanh|day-du] [--ra <thư mục mới>] [--tran <giây/miền, 0 = không>]
                                              --tang nhanh (mặc định): chỉ cổng tầng nhanh, trần 900 s THỜI GIAN TƯỜNG ép NGAY lúc chạy (quá thì dừng, in cổng đang chạy);
                                              --tang day-du: mọi cổng (cả `tang = "cham"` trong kiem/cong/*.toml), KHÔNG trần giờ, vẫn
                                              đòi mọi cổng đạt (chạy trước khi phát hành). Luật xếp tầng + bảng cổng chậm: kiem/TANG_CONG.md
                                              chạy TUẦN TỰ từng miền, từng cổng (giờ tường ổn định), lưu mien_<m>.json + tong.json (đồng hồ
                                              tường thật của cả lượt) vào thư mục ra (mặc định kiem/ra_tong/<giờ>/; --ra đã có = LỖI).
                                              Mã thoát 0 chỉ khi mọi cổng của tầng đạt, đủ 11 miền, và (tầng nhanh) tường ≤ 15 phút (không nới)
  python kiem/cong_tong.py --mien xuat        chỉ một miền (không tính là cổng toàn dự án)
  python kiem/cong_tong.py --tu-json <thư mục|tệp>  gộp lại kết quả đã lưu, không chạy. KHÔNG có đồng hồ tường của lượt này → với tầng nhanh
                                              KHÔNG kết luận trần (DO tong_tran_chua_do=1, mã ≠ 0); chỉ lượt chạy thật mới kết luận "trong trần".
                                              Mã 0 CHỈ khi --tang day-du và thư mục có tong.json hợp lệ (đúng tầng, khớp số cổng) của lượt chạy thật
In dòng `DO tong_*=<số>`. Thiếu cổng cuối *-99.1 của miền = TRƯỢT (không có đường tắt)."""
import argparse
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import cong_tong_chay  # noqa: E402
import cong_tong_do  # noqa: E402
import cong_tong_dung  # noqa: E402
import cong_tong_tang  # noqa: E402
import phu_san_pham  # noqa: E402
from cong_tong_doc import MIEN_DU, doc_bien_ban, doc_cong, loi_khung, muc_xong  # noqa: E402,F401
from cong_tong_in import TINH_TRANG, in_bien_ban, in_cham_loi, in_cong  # noqa: E402

TRAN_GIAY = 900  # KIEM-4.2: toàn bộ ≤ 15 phút (KHÔNG nới)


def _doc_tham_so(a):
    ap = argparse.ArgumentParser()
    ap.add_argument("--goc", type=Path, default=Path("."))
    ap.add_argument("--khung", action="store_true")
    ap.add_argument("--mien")
    ap.add_argument("--tu-json", type=Path)
    ap.add_argument("--ra", type=Path)
    ap.add_argument("--tran", type=int, default=0)  # trần RIÊNG mỗi miền (0 = không); trần tầng nhanh 900 s luôn áp cho cả lượt
    ap.add_argument("--tang", choices=cong_tong_tang.TANG_HOP_LE, default="nhanh")  # nhanh: trần 900 s; day-du: mọi cổng, không trần giờ
    return ap.parse_args(a)


def _loi_tang(goc):
    """(tang, lỗi tầng, bảng, số đo thiếu): lỗi cấu trúc toml, tong_hop, TANG_CONG.md và chiều ngược của luật xếp tầng."""
    tang, loi_t = cong_tong_tang.doc_tang(goc)
    so_do, loi_sd = cong_tong_do.doc_so_do(goc)
    loi_b, bang = cong_tong_tang.loi_bang(goc, tang)
    l_nguoc, thieu = cong_tong_do.loi_nguoc(tang, so_do, bang)
    loi = loi_t + loi_sd + loi_b + l_nguoc + cong_tong_do.loi_do_goc(tang, so_do, goc)
    if thieu:
        tep = cong_tong_do.tep_so_do(goc)
        loi.append(f"{len(thieu)} cổng chưa có số đo ({'chưa đo: không có tong_hop_*.json' if tep is None else 'tệp ' + tep.name + ' chưa phủ'}): " + ", ".join(thieu[:12]) + (" ..." if len(thieu) > 12 else ""))
    return tang, loi, so_do, thieu


def _chay_that(o, goc, cong, tang):
    """Chạy thật: DỰNG SẴN (cargo --no-run, tính vào trần 900 s) rồi từng miền; trả (kq, tt, tường, dựng sẵn). tường = đồng hồ tường CỦA TIẾN TRÌNH NÀY cho cả lượt
    (gồm dựng sẵn); trần miền = 900 s trừ giờ dựng sẵn."""
    ds = [o.mien] if o.mien else [m for m in MIEN_DU if m in cong] + [m for m in sorted(cong) if m not in MIEN_DU]
    ra = o.ra or goc / "kiem/ra_tong" / time.strftime("%Y%m%d_%H%M%S")
    ids_mien = {m: list(dict.fromkeys(i for i, _ in cong.get(m, []))) for m in ds}
    t_bd, t0 = time.strftime("%Y-%m-%dT%H:%M:%S"), time.perf_counter()
    nhanh = o.tang == "nhanh"
    dung = cong_tong_dung.dung_san(goc, ds, o.tang, TRAN_GIAY if nhanh else None)
    cong_tong_dung.in_dung_san(dung)
    kq, tt, _ = cong_tong_chay.chay_cac_mien(goc, ds, o.tran, ra, o.tang, ids_mien, max(TRAN_GIAY - dung["giay"], 0.01) if nhanh else None)
    tuong = time.perf_counter() - t0
    cong_tong_chay.ghi_tong(ra, t_bd, time.strftime("%Y-%m-%dT%H:%M:%S"), tuong, o.tang, TRAN_GIAY if nhanh else None, tt, len(kq), dung)
    print("thư mục ra:", ra)
    return kq, tt, tuong, dung


def _loc_tang_nhanh(kq, tt, tang):
    """Giữ kết quả cổng chậm (để báo trượt chậm) rồi lọc còn tầng nhanh (exe cũ không biết --tang vẫn chạy hết)."""
    kq_cham = [k for k in kq if tang.get(cong_tong_tang.khoa(k)) == "cham"]
    kq, tt = cong_tong_tang.ap_dung_tang(kq, tt, tang)
    return kq, tt, kq_cham


def main(a):
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    o = _doc_tham_so(a)
    goc = o.goc
    cong, loi = doc_cong(goc)
    o.doc_lai = False  # True = kết quả đọc lại, không phải lượt chạy thật (--tu-json không có tong.json hợp lệ)
    tang, tang_loi, so_do, thieu_sd = _loi_tang(goc)
    if o.khung:
        tep = cong_tong_do.tep_so_do(goc)
        print("SỐ ĐO TẦNG: dùng", tep.name if tep else "(chưa có tệp tong_hop_*.json hợp lệ)")
    so_nhanh, so_cham = cong_tong_tang.dem_tang(tang)
    cong_het = cong  # mọi cổng (cả hai tầng): dùng cho đối chiếu mục 'xong'
    if o.tang == "nhanh":
        cong = {m: [(i, t) for i, t in v if tang.get((m, i, t), "nhanh") == "nhanh"] for m, v in cong.items()}
    print(f"TẦNG: {o.tang} — {so_nhanh} cổng nhanh, {so_cham} cổng chậm" + (" (cổng chậm KHÔNG chạy; chạy bằng --tang day-du)" if o.tang == "nhanh" else " (chạy cả hai tầng, không trần giờ)"))
    bb, loi_bb = doc_bien_ban(goc)
    xong = muc_xong(goc)
    kq, tt, tuong, kq_cham, dung = None, {}, None, [], None
    if o.tu_json:
        kq, tt, e = cong_tong_chay.doc_tu_json(o.tu_json)
        if e:
            print("LỖI --tu-json:", e)
            return 1
        o.doc_lai = not (o.tang == "day-du" and o.tu_json.is_dir() and cong_tong_chay.tong_that(o.tu_json, o.tang, len(kq)))  # K2b
    elif not o.khung:
        if o.ra and o.ra.exists():
            print(f"LỖI --ra: {o.ra} đã tồn tại (cần thư mục MỚI, không ghi đè)")
            return 1
        kq, tt, tuong, dung = _chay_that(o, goc, cong, tang)
    if kq is not None and o.tang == "nhanh":
        kq, tt, kq_cham = _loc_tang_nhanh(kq, tt, tang)
    if kq is not None:
        tang_loi += cong_tong_do.loi_nhanh_chay(kq, tang)  # cổng nhanh mà lượt này chạy >= 10 s
        if tuong is not None:  # lượt chạy THẬT (không phải --tu-json): cổng tầng chậm mà chạy < 10 s (không phải quá giờ) cũng sai tầng
            tang_loi += cong_tong_do.loi_cham_chay(kq, tang)
    giay = sum(g for _, g in tt.values()) if tt else sum(cong_tong_chay.giay_cong(k) for k in kq or [])
    in_cong(cong, kq, tt)
    if kq:
        in_cham_loi(kq)
    in_bien_ban(bb)
    cham_chua_chay, cham_truot = cong_tong_do.in_tang_cham(tang, so_do, xong, kq_cham) if o.tang == "nhanh" and not o.khung else (0, 0)
    cham_qg = cong_tong_do.dem_cham_qua_gio(tang, so_do, kq_cham) if o.tang == "nhanh" and not o.khung else 0
    return _ket_luan(o, goc, cong, cong_het, tang, kq, tt, tuong, giay, (loi, loi_bb, tang_loi), (xong, bb), (so_nhanh, so_cham, cham_chua_chay, cham_truot, len(thieu_sd), cham_qg), dung)


def _ket_luan(o, goc, cong, cong_het, tang, kq, tt, tuong, giay, loi3, xb, so, dung=None):
    """In phần cuối (cổng *-99.1, lỗi, dòng DO) và tính mã thoát."""
    loi, loi_bb, tang_loi = loi3
    xong, bb = xb
    so_nhanh, so_cham, cham_chua_chay, cham_truot, n_thieu_sd, cham_qg = so
    thieu_99 = phu_san_pham.toan_du_an(goc)
    print("\n== Cổng cuối miền *-99.1 ==")
    print("\n".join(thieu_99) if thieu_99 else f"đủ cả {len(phu_san_pham.MIEN_99)} miền")
    loi_id = cong_tong_chay.doi_chieu_id(cong, kq, [o.mien] if o.mien else sorted(cong), tt) if kq is not None else []
    for x in loi_id:
        print("LỖI ID CỔNG:", x)
    ids_cong = {i for v in cong_het.values() for i, _ in v}
    xong_khong_cong = [i for i in xong if i not in ids_cong and bb.get(i) != "dat"]
    xong_hong = sorted({k.get("id") for k in kq or [] if k.get("id") in xong and k.get("trang_thai") != "dat"})  # bo_qua cũng là không đạt
    print(f"\nMục 'xong' trong CHECKLIST: {len(xong)}; không có cổng và không có biên bản đạt: {len(xong_khong_cong)}; cổng không đạt: {len(xong_hong)}")
    loi_k = loi_khung(goc, cong_het, bb)
    for ten, ds in (("LỖI ĐỌC", loi + loi_bb), ("LỖI TẦNG", tang_loi), ("LỖI KHUNG", loi_k)):
        for x in ds:
            print(f"{ten}:", x)
    khong_dat = sum(1 for k in kq if k.get("trang_thai") != "dat") if kq else -1  # bo_qua, trạng thái lạ: KHÔNG đạt
    if kq is not None and not o.mien and len(kq) != sum(map(len, cong.values())):
        print(f"CẢNH BÁO: chỉ có {len(kq)}/{sum(map(len, cong.values()))} cổng trong kết quả → không tính là cổng toàn dự án")
    hong = sorted(m for m, v in tt.items() if v[0] != "xong")
    if hong:
        print("MIỀN KHÔNG CÓ KẾT QUẢ ĐỦ:", ", ".join(f"{m} ({TINH_TRANG.get(tt[m][0], tt[m][0])})" for m in hong))
    tran_chua_do = kq is not None and o.tang == "nhanh" and tuong is None  # --tu-json: không có đồng hồ tường của lượt này
    if tran_chua_do:
        print("KHÔNG có đồng hồ tường của lượt này → KHÔNG kết luận trần 900 s (chỉ lượt chạy thật mới đo được)")
    if o.doc_lai:
        print("KẾT QUẢ ĐỌC LẠI, KHÔNG PHẢI LƯỢT CHẠY: --tu-json không có tong.json hợp lệ của lượt chạy thật khớp tầng → mã thoát ≠ 0")
    n_loi = len(loi) + len(loi_bb) + len(loi_k) + len(tang_loi)
    print(f"DO tong_khung_loi={n_loi}\nDO tong_cong_nhanh={so_nhanh}\nDO tong_cong_cham={so_cham}\nDO tong_cham_chua_chay={cham_chua_chay}\nDO tong_cham_truot_biet={cham_truot}\nDO tong_cham_qua_gio_biet={cham_qg}")
    if o.khung:
        print(f"DO tong_cong_chua_co_so_do={n_thieu_sd}")
    if o.tang == "nhanh" and tuong is not None and tuong > TRAN_GIAY:
        print(f"TRƯỢT TRẦN: tầng nhanh {tuong:.0f} s tường > {TRAN_GIAY} s")
    print(f"DO tong_thieu_99_1={len(thieu_99)}")
    if dung is not None:
        print(f"DO tong_dung_san_giay={dung['giay']:.1f}\nDO tong_dung_san_loi={len(dung['loi'])}\nDO tong_dung_san_khong_duoc={len(dung['khong_duoc'])}\nDO tong_dung_san_bi_loai={len(dung['bi_loai'])}")
    if kq is not None:
        print(f"DO tong_cong_khong_dat={khong_dat}\nDO tong_xong_khong_dat={len(xong_hong) + len(xong_khong_cong)}\nDO tong_giay={giay:.0f}\nDO tong_id_cong_loi={len(loi_id)}")
        print((f"DO tong_giay_tuong={tuong:.0f}\n" if tuong is not None else "") + f"DO tong_tran_chua_do={int(tran_chua_do)}")
    if o.khung:
        return 0 if not (loi or loi_bb or loi_k or tang_loi) else 1
    sach = not (hong or loi_id or loi or loi_bb or loi_k or thieu_99 or xong_hong or xong_khong_cong or tang_loi or tran_chua_do or o.doc_lai or (dung and dung['loi']))
    dat_het = khong_dat == 0 and not o.mien and len(kq) == sum(map(len, cong.values()))
    trong_tran = o.tang == "day-du" or (tuong is not None and tuong <= TRAN_GIAY)  # trần 900 s theo ĐỒNG HỒ TƯỜNG của chính lượt chạy thật
    return 0 if (sach and dat_het and trong_tran) else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
