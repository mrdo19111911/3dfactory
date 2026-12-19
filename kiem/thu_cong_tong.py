"""Dùng chung cho test_cong_tong*.py: fixture bản sao cây, exe giả, trình tạo số đo. Không phụ thuộc tệp tong_hop thật (tệp tên ngày 2099 luôn thắng)."""
import json
import shutil
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import cong_tong  # noqa: E402
import cong_tong_do  # noqa: E402
import cong_tong_tang  # noqa: E402

GOC = Path(__file__).resolve().parent.parent
SD = "kiem/so_do_tang/tong_hop_2099-12-31.json"  # tên ngày lớn nhất: luôn thắng tệp thật


def sd(giay, tt="dat"):
    return {"giay": giay, "trang_thai": tt, "nguon": "thử"}


def exe_gia(tmp, giay):
    """exe giả: ngủ `giay` giây rồi in một cổng đạt cho mã ở đối số 5 (cong --mien m --muc ID --json)."""
    f = tmp / "xk.bat"
    f.write_text('@echo off\nping -n %d 127.0.0.1 >nul\necho [{"id":"%%~5","mien":"%%~3","ten":"","trang_thai":"dat","giay":1}]\n' % (giay + 1), encoding="ascii")
    return f


@pytest.fixture
def ban_sao(tmp_path):
    for d in ("kiem/cong", "kiem/bien_ban", "kiem/so_do_tang", "ke_hoach"):
        shutil.copytree(GOC / d, tmp_path / d, ignore=shutil.ignore_patterns("__pycache__"))
    shutil.copy(GOC / "kiem/TANG_CONG.md", tmp_path / "kiem/TANG_CONG.md")
    return tmp_path


def chay_khung(g):
    return cong_tong.main(["--khung", "--goc", str(g)])


def ghi_so_do(g, bat_thuong=None, ten=SD):
    """Tệp số đo tên ngày 2099: cổng nhanh 1 s, cổng chậm = số trong TANG_CONG.md (hoặc 30 s nếu thiếu dòng); `bat_thuong` {khoá: giây} ghi đè."""
    tang = cong_tong_tang.doc_tang(g)[0]
    bang = cong_tong_tang.doc_bang(g)[0]
    d = [{"mien": k[0], "id": k[1], "ten": k[2], "giay": (bat_thuong or {}).get(k, bang.get(k, 30) if t == "cham" else 1), "trang_thai": "dat", "nguon": "thử"} for k, t in tang.items()]
    (g / ten).write_text(json.dumps(d), encoding="utf-8")
    ghi_do_lai(g, d)
    return tang


def ghi_do_lai(g, so_do, ten="kiem/so_do_tang/do_lai_2099-12-31.json", **them):
    """Bản ghi đo gốc SẠCH + ĐỦ TRƯỜNG (gio_do, tran_giay = tổng hạn toml của mục, cpu) khớp từng cổng trong `so_do` (cùng giây); `them` ghi đè trường mỗi bản ghi (vd sach=False)."""
    han = cong_tong_do.han_cong(g)
    d = [{"mien": x["mien"], "muc": x["id"], "gio_do": "2099-12-31T00:00:00", "tran_giay": cong_tong_do.han_muc(han, x["mien"], x["id"]), "cpu_truoc": 3, "cpu_sau": 3,
          "giay_tuong": x["giay"], "cong": [{"ten": x["ten"], "giay": x["giay"], "trang_thai": x["trang_thai"], "ma_thoat": 0}],
          "tien_trinh_truoc": 0, "tien_trinh_sau": 0, "sach": True, **them} for x in so_do]
    (g / ten).write_text(json.dumps(d), encoding="utf-8")


def cham_dau(tang):
    return next(k for k, t in tang.items() if t == "cham")


def tu_json(g, kq, *them):
    (g / "r.json").write_text(json.dumps(kq), encoding="utf-8")
    return cong_tong.main(["--tu-json", str(g / "r.json"), "--goc", str(g), *them])


def kq_het(g, giay=1, ghi_de=None):
    """Kết quả đạt cho MỌI cổng (cả hai tầng); `ghi_de` {khoá: giây}."""
    return [{"mien": k[0], "id": k[1], "ten": k[2], "trang_thai": "dat", "giay": (ghi_de or {}).get(k, giay)} for k in cong_tong_tang.doc_tang(g)[0]]


def chen_cham(t, so):
    """Đặt tang = "cham" cho `so` cổng đầu (None = mọi cổng) của một toml miền, bỏ dòng tang cũ."""
    out, n = [], 0
    for s in t.splitlines():
        if s.startswith("tang = "):
            continue
        out.append(s)
        if s.strip() == "[[cong]]" and (so is None or n < so):
            out.append('tang = "cham"')
            n += 1
    return "\n".join(out) + "\n"


def mini_cay(g, n=2):
    """Cây tối thiểu: miền xuat có n cổng; không số đo (lỗi tầng là điều không liên quan ở đây)."""
    (g / "kiem/cong").mkdir(parents=True)
    (g / "kiem/cong/xuat.toml").write_text("".join(f'[[cong]]\nid = "XUAT-{i}.1"\nlenh = ["x"]\ndoc = "ma_thoat"\n' for i in range(n)), encoding="utf-8")
    for d in ("kiem/bien_ban", "kiem/so_do_tang", "ke_hoach"):
        (g / d).mkdir(parents=True)
