"""Phép thử DA-0.3: so bảng SOI_DA cũ phải BÁO và tính LỆCH khi thiếu/thừa tư thế (trước đây bỏ qua lặng lẽ).

Không cần sinh lại: dùng xuong/vang/da/do_tong.json + do_soi_da_goc.json, chép ra thư mục tạm rồi xoá/thêm tư thế.
Chạy từ D:\\single-person-v4: python xuong/vang_py/kiem_da_0_3/thu_thieu_tu_the.py   → dòng cuối THU_OK | THU_HONG
"""
import copy, json, os, subprocess, sys, tempfile  # noqa: E401
from pathlib import Path

VP = Path(__file__).resolve().parents[1]
DA = VP.parent / "vang" / "da"
sys.path.insert(0, str(VP))


def chay_so(tong, goc, tam):
    """Chạy so_da_goc.py như người gọi thật; trả (mã thoát, stdout)."""
    pt, pg = Path(tam) / "tong.json", Path(tam) / "goc.json"
    pt.write_text(json.dumps(tong, ensure_ascii=False), encoding="utf-8")
    pg.write_text(json.dumps(goc, ensure_ascii=False), encoding="utf-8")
    env = dict(os.environ, PYTHONIOENCODING="utf-8")
    r = subprocess.run([sys.executable, str(VP / "so_da_goc.py"), "--tong", str(pt), "--goc", str(pg)],
                       capture_output=True, text=True, encoding="utf-8", env=env)
    return r.returncode, r.stdout


def main():
    tong0 = json.loads((DA / "do_tong.json").read_text(encoding="utf-8"))
    goc0 = json.loads((DA / "do_da_goc_2026-12-11.json").read_text(encoding="utf-8"))
    hong = []

    def kiem(ten, dieu_kien, ma, ra):
        print(f"[{'đạt' if dieu_kien else 'HỎNG'}] {ten}: mã {ma}; {[d for d in ra.splitlines() if 'TU_THE' in d][:3]}")
        if not dieu_kien:
            hong.append(ten)

    with tempfile.TemporaryDirectory() as tam:
        ma_goc, ra_goc = chay_so(tong0, goc0, tam)
        kiem("đủ tư thế: không có dòng THIEU/THUA, bit 16 tắt", "_TU_THE" not in ra_goc and not ma_goc & 16, ma_goc, ra_goc)
        # 1) thiếu tư thế khuỷu trong kết quả
        t = copy.deepcopy(tong0); del t["tu_the"]["khuyu_gap_90"]
        ma, ra = chay_so(t, goc0, tam)
        kiem("thiếu khuyu_gap_90 trong kết quả", ma != 0 and ma & 16 and "THIEU_TU_THE khuyu/gap_90" in ra, ma, ra)
        # 2) thiếu tư thế khớp (tên bắt đầu khuyu_ nhưng là bảng khớp — trước đây bị xếp nhầm, bỏ qua)
        t = copy.deepcopy(tong0); del t["tu_the"]["khuyu_120"]
        ma, ra = chay_so(t, goc0, tam)
        kiem("thiếu khop/khuyu_120 trong kết quả", ma & 16 and "THIEU_TU_THE khop/khuyu_120" in ra, ma, ra)
        # 3) thừa tư thế: có trong kết quả, không có trong bảng gốc
        g = copy.deepcopy(goc0); del g["khop_lan2"]["dui_90"]
        ma, ra = chay_so(tong0, g, tam)
        kiem("dui_90 không có trong bảng gốc", ma & 16 and "THUA_TU_THE khop/dui_90" in ra, ma, ra)
        # 4) bỏ hết tư thế đi bộ (nhóm dong_tac_doi biến mất khỏi bảng) thì phải báo thiếu, không thành "khớp" giả
        t = copy.deepcopy(tong0)
        for k in [k for k in t["tu_the"] if "dibo" in k]:
            del t["tu_the"][k]
        ma, ra = chay_so(t, goc0, tam)
        kiem("bỏ tư thế đi bộ khỏi kết quả", ma & 16 and "THIEU_TU_THE khuyu/dibo_f15" in ra, ma, ra)
    # 5) đường của sinh_da_do.py mặc định (so_voi_goc dùng chung so_da_goc) — gọi trực tiếp, không sinh lại
    import contextlib, io  # noqa: E401
    import sinh_da_do as sd
    t = copy.deepcopy(tong0); del t["tu_the"]["co_cui_40"]
    with contextlib.redirect_stdout(io.StringIO()):         # bảng từng ô dài ~950 dòng
        _, _, tt = sd.so_voi_goc(t)
    kiem("sinh_da_do.so_voi_goc báo thiếu co_cui_40", ("THIEU", "khop/co_cui_40") in tt, len(tt), "")
    with contextlib.redirect_stdout(io.StringIO()):
        _, _, tt2 = sd.so_voi_goc(t, chi=["dui_90"])
    tt = tt2
    kiem("sinh_da_do --tu_the dui_90: không báo thiếu tư thế không được yêu cầu", not tt, len(tt), "")
    print("THU_OK" if not hong else f"THU_HONG {hong}")
    return 1 if hong else 0


if __name__ == "__main__":
    sys.exit(main())
