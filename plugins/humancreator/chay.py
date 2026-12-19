r"""Lối vào dòng lệnh của plugin humancreator: sinh người 3D từ thanh trượt của newcharmorph (không cần Blender).

    python chay.py sinh  --ra <tep.glb> [--tham_so "ten=gia_tri;ten2=gia_tri2"] [--du_lieu <npz>] [--bao_cao <tep.json>]
    python chay.py sinh_xuong --ra <tep.glb> --ma <tep.bd> [--tham_so ...] [--dong_tac "walk_cycle(...)"] [--ha_tay 50]
    python chay.py thanh --ra <tep.json> [--loc <chuỗi con>] [--du_lieu <npz>]
Giá trị "-" ở --tham_so / --du_lieu / --loc nghĩa là "không truyền". Cần PYTHONPATH trỏ gốc dự án
(D:\single-person-v4) để import `newcharmorph` và `nguoi3d`. File này chỉ phân tích đối số rồi gọi `hc_lenh`.
"""
import os

os.environ.setdefault("OPENBLAS_NUM_THREADS", "1")

import argparse  # noqa: E402
import sys  # noqa: E402


def _doi_so(argv=None) -> argparse.Namespace:
    ap = argparse.ArgumentParser(prog="humancreator", description="Sinh người 3D từ thanh trượt (newcharmorph)")
    con = ap.add_subparsers(dest="lenh", required=True)
    s = con.add_parser("sinh", help="sinh lưới thân, ghi GLB")
    s.add_argument("--ra", required=True, help="file GLB ra")
    s.add_argument("--tham_so", default="-", help='"ten=gia_tri;ten2=gia_tri2"; "-" = không chỉnh gì')
    s.add_argument("--du_lieu", default="-", help='file npz nhân vật newcharmorph; "-" = bộ mặc định (Antonia E)')
    s.add_argument("--bao_cao", default=None, help="file JSON báo cáo (tuỳ chọn)")
    t = con.add_parser("thanh", help="ghi danh sách thanh trượt ra JSON")
    t.add_argument("--ra", required=True, help="file JSON ra")
    t.add_argument("--loc", default="-", help='chỉ lấy thanh có tên chứa chuỗi này; "-" = lấy hết')
    t.add_argument("--du_lieu", default="-", help='file npz nhân vật; "-" = bộ mặc định')
    x = con.add_parser("sinh_xuong", help="sinh lưới dáng chữ A + mã BoneDry (xương, da, động tác)")
    x.add_argument("--ra", required=True, help="file GLB ra (mặt quay theo hướng đi của BoneDry)")
    x.add_argument("--ma", required=True, help="file mã BoneDry (.bd) ra")
    x.add_argument("--tham_so", default="-")
    x.add_argument("--du_lieu", default="-")
    x.add_argument("--dong_tac", default="walk_cycle(speed=1.2, stride=0.65)", help="các lệnh BoneDry sau animate()")
    x.add_argument("--ha_tay", type=float, default=50.0, help="hạ tay bao nhiêu độ từ dáng chữ T")
    x.add_argument("--thoi_luong", type=float, default=1.0, help="độ dài đoạn hoạt ảnh (giây)")
    x.add_argument("--do_phan_giai", type=int, default=64, help="độ phân giải lưới khối khi gắn da")
    return ap.parse_args(argv)


def main(argv=None) -> int:
    for luong in (sys.stdout, sys.stderr):
        if hasattr(luong, "reconfigure"):
            luong.reconfigure(encoding="utf-8")
    a = _doi_so(argv)
    import hc_lenh
    if a.lenh == "sinh":
        return hc_lenh.lenh_sinh(a.ra, a.tham_so, a.du_lieu, a.bao_cao)
    if a.lenh == "sinh_xuong":
        import hc_lenh_xuong
        return hc_lenh_xuong.lenh_sinh_xuong(a.ra, a.ma, a.tham_so, a.du_lieu, a.dong_tac, a.ha_tay, a.thoi_luong,
                                             a.do_phan_giai)
    return hc_lenh.lenh_thanh(a.ra, a.loc, a.du_lieu)


if __name__ == "__main__":
    sys.exit(main())
