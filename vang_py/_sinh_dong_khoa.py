"""Viết `xuong/vang/dong/KHOA.md` tự động từ các npz: bảng khoá–shape–dtype–đơn vị–hệ–nghĩa và bảng băm nguồn.

    viet(thu_muc) -> số dòng
Nghĩa lấy theo luật đuôi khoá (LUAT, khớp đầu tiên thắng); khoá lạ → "xem _mo_ta.ghi_chu".
"""
from __future__ import annotations

import json
import re
from pathlib import Path

import numpy as np

# (regex trên tên khoá đầy đủ, đơn vị, hệ, nghĩa)
LUAT = [
    (r"\.py\.|^(vao|ra)\.py\.", "như bản glTF", "py", "bản HỆ PYTHON (z lên, mặt −y) của khoá cùng tên bỏ đoạn `py`"),
    (r"\.nghi_cuc_bo\.t$", "m", "gltf", "tịnh tiến nghỉ so với cha (hệ cha; gốc: thế giới)"),
    (r"\.nghi_cuc_bo\.r$", "—", "gltf", "quat nghỉ so với cha (x,y,z,w), w ≥ 0"),
    (r"\.nghi$", "m", "gltf", "ma trận xương→thế giới lúc nghỉ, M[i][j] hàng i cột j; cột 1 = hướng đầu→đuôi, cột 3 = đầu"),
    (r"\.cha$", "—", "—", "chỉ số cha (−1 = gốc), cha đứng trước con"),
    (r"\.dai$", "m", "—", "độ dài đầu→đuôi"),
    (r"khung\.dau$|^ra\.h\d_\w+\.dau$", "m", "gltf", "đầu xương lúc nghỉ"),
    (r"khung\.duoi$|^ra\.h\d_\w+\.duoi$", "m", "gltf", "đuôi xương lúc nghỉ = đầu + cột1·dai"),
    (r"\.vrm_ten$", "—", "—", "tên VRM (thứ tự dict Python)"),
    (r"\.vrm_xuong$", "—", "—", "chỉ số xương ứng vrm_ten"),
    (r"\.ten_ca$|^vao\.ten_ca$", "—", "—", "tên ca khung giả (xem bảng khung)"),
    (r"\.hat_giong$", "—", "—", "hạt RNG roll của khung_nguoi_gia"),
    (r"\.co_ngon$", "—", "—", "khung có xương ngón tay / kết quả co_ngon"),
    (r"\.bo$", "—", "—", "tên VRM đã bỏ, ngăn bởi dấu phẩy (rỗng = không bỏ)"),
    (r"\.lop$", "—", "—", "lớp xương (toàn \"chinh\")"),
    (r"\.so_xuong$", "—", "—", "số xương"),
    (r"^ra\.ten$", "—", "—", "cd.ten (tên clip)"),
    (r"^vao\.(dong_tac|tham_so_json)$", "—", "—", "tên hàm động tác / tham số gọi (JSON)"),
    (r"\.ten_vrm$|\.ten_loai$|\.ten$|\.ben$|\.khung$|ghi_chu$", "—", "—", "tên (xương nguồn / VRM / loại ca / bên / khung)"),
    (r"\.the_gioi\.dau$", "m", "gltf", "VỊ TRÍ THẾ GIỚI đầu xương từng khung (F,B,3)"),
    (r"\.the_gioi\.duoi$", "m", "gltf", "VỊ TRÍ THẾ GIỚI đuôi xương từng khung = đầu + cột1(xoay)·dai"),
    (r"\.the_gioi\.xoay$", "—", "gltf", "ma trận xoay xương→thế giới 3×3 từng khung (cột = 3 trục xương; = C·R_py)"),
    (r"cd_truoc\.xoay$", "—", "xương", "ChuyenDong.xoay TRƯỚC khi gọi hàm (quat cục bộ x,y,z,w, không đổi trục)"),
    (r"cd_truoc\.tinh_tien$", "m", "gltf*", "ChuyenDong.tinh_tien TRƯỚC khi gọi hàm (hệ cha; gốc: thế giới glTF)"),
    (r"\.xoay$", "—", "xương", "ChuyenDong.xoay SAU khi gọi (quat cục bộ (x,y,z,w), q nhân SAU xoay nghỉ, KHÔNG đổi trục)"),
    (r"\.tinh_tien$", "m", "gltf*", "ChuyenDong.tinh_tien (hệ cha; xương gốc: hệ thế giới glTF)"),
    (r"meta_json$", "—", "—", "toàn bộ cd.meta dạng JSON (nguyên văn Python)"),
    (r"\.meta\.goc_do$", "độ", "—", "góc của đoạn đang chạy theo từng khung (đã làm tròn 4 số như Python)"),
    (r"\.meta\.doan\.", "khung/độ", "—", "cột của meta.doan: tên, khung đầu, khung cuối (tính cả), khớp VRM, góc tối đa"),
    (r"\.meta\.", "SI (m, m/s, s)", "—", "một mục của cd.meta (số/bool/chuỗi)"),
    (r"^(vao|ra)\.(goc|dich|giua|mut)$", "m", "gltf", "ik_hai_doan: khớp gốc / đích / khớp giữa / đầu mút"),
    (r"^ra\.(d1|d2)$", "—", "gltf", "ik_hai_doan: hướng đơn vị đoạn 1 / đoạn 2"),
    (r"quy_dao_buoc\.\w+\.(ngoai\.)?tien$", "m", "—", "mũi lệch về TRƯỚC so với nghỉ (vô hướng, hệ máy chạy bộ)"),
    (r"quy_dao_buoc\.\w+\.(ngoai\.)?ho$", "m", "—", "khoảng hở điểm thấp nhất của đế với sàn"),
    (r"quy_dao_buoc\.\w+\.(ngoai\.)?bam$|nam_tay\.muc$|\.bam$", "0..1", "—", "độ bám ngón chân / mức nắm tay"),
    (r"quy_dao_buoc\.\w+\.ts\.|quy_dao_buoc\.\w+\.(ngoai\.)?goc$", "m / độ / tỉ lệ (goc: rad)", "—",
     "tham số quy_dao_buoc (ts.*: sai_buoc m, goc_* độ, còn lại tỉ lệ chu kỳ) / góc chúc mũi (rad)"),
    (r"noi_muot\.|\.u$|u_ngoai$|\.t$", "—", "—", "u, mốc, giá trị của noi_muot / pha"),
    (r"diem_de\.co$", "—", "—", "điểm tì có mặt [got, de, dau_ngon]"),
    (r"diem_de\.xuong$|\.xuong$", "—", "—", "chỉ số xương (mang điểm tì / được gọi hàm)"),
    (r"sat_bien$", "—", "—", "ô θ nhạy √eps (đối số arccos sát ±1): so ngưỡng 1e-7 thay vì 1e-9"),
    (r"la_loi$", "—", "—", "Python ném ValueError → kết quả NaN; Rust phải trả lỗi"),
    (r"\.loai$", "—", "—", "loại ca (chỉ số vào ten_loai)"),
    (r"gap_san_dung$", "rad", "—", "góc gập sẵn dùng để dựng hình (tham khảo; đáp án là goc_gap)"),
    (r"phan_ra\.(f|v)$", "—", "gltf", "phan_ra: f = trục gập lý tưởng (⟂ u và toi), v = f×u (phía toi)"),
    (r"phan_ra\.(lam0|phi0|g0)$|\.(lam0|phi0|g0)$", "rad", "—",
     "phan_ra: lam0 = lệch ngang (góc mang), phi0 = phần gập quanh f, g0 = góc gập sẵn"),
    (r"q_gap\.q$|\.q_gap$", "—", "gltf", "q_gap: quat THẾ GIỚI cho đoạn giữa (…, lech, goc_tuyet_doi, 4)"),
    (r"\.lech$", "—", "—", "tham số lech của q_gap (phần góc mang được giữ)"),
    (r"luoi\.(gap_do|phia_do)$", "độ", "—", "trục lưới ca: góc gập sẵn / phía gập sẵn (0 trước, 45 chéo, 90 ngang, 180 ngược)"),
    (r"phia_dung$", "rad", "—", "phía gập sẵn đã dùng dựng hình (0 = về toi, π/2 = về f)"),
    (r"(DON_TOI_DA|NGUONG_LAN|PHAN_LAN|LAN_TOI_DA)$", "rad (PHAN_*: tỉ lệ)", "—", "hằng nhịp vai–xương đòn"),
    (r"goc_dang_nghi", "độ", "—", "goc_dang_nghi [left, right]"),
    (r"goc_gio$", "độ", "—", "góc giơ tay mục tiêu (từ buông thẳng) của khung 0..30"),
    (r"co_D_ngon$", "—", "—", "True = có truyền D_ngon; False = D_ngon=None (ngón theo bàn chân)"),
    (r"truc_gap\.d$", "—", "gltf", "hướng xương d của truc_gap"),
    (r"\.(fps|lap|so_khung|ha_hong|SAN|TI_LE_\w+|PHAN_DON|PHA_THAN|GOC_NAM_\w+|dau_ben\.\w+|du|dai1|dai2|cach_dich)$",
     "SI (fps 1/s; ha_hong, SAN, dai*, cach_dich: m; GOC_NAM: độ)", "—", "hằng số / vô hướng (xem tên)"),
    (r"q_tg$|\.q$|q_xoan_ve\.q$|\.left$|\.right$|mac_dinh$|q_tren$", "—", "gltf", "quaternion THẾ GIỚI (x,y,z,w)"),
    (r"\.D(_ban|_ngon)?$", "—", "gltf", "ma trận xoay THẾ GIỚI 3×3 (độ lệch so với nghỉ) = C·D_py·Cᵀ"),
    (r"(goc|theta|goc_san|goc_gap|goc_ban|goc_tuyet_doi|goc_nang\w*|goc_ngoai|ket_qua|nghieng|hong\.xoay|GAP_\w+|"
     r"NGUONG_VAI|MEM_VAI)$", "rad (goc_dang_nghi, goc_gio: độ)", "—", "góc / kết quả vô hướng"),
    (r"(co_chan|mui|mui_nghi|diem|dau_nghi|dau_tren|dau_giua|dau_duoi|goc|dich|giua|mut|r_got|\.v)$", "m", "gltf",
     "điểm/vectơ thế giới"),
    (r"(truc|huong_gap|huong_goi|toi|d0|d1|d2|TRUOC|TRAI|LEN|ket_qua|du_phong|co_du_phong|khong_du_phong|\.a|\.b)$",
     "—", "gltf", "hướng / vectơ"),
]


def _luat(k: str):
    for rg, dv, he, nghia in LUAT:
        if re.search(rg, k):
            return dv, he, nghia
    return "—", "—", "xem `_mo_ta.ghi_chu`"


def _bang_npz(p: Path) -> list:
    with np.load(p, allow_pickle=False) as z:
        mt = json.loads(str(z["_mo_ta"]))
        dong = [f"\n## {p.name}  ({p.stat().st_size / 1e6:.3f} MB, `_truc`={z['_truc']}"
                f"{', **TẠM — sẽ sinh lại khi _dong_khop/_dong_thu chốt**' if mt.get('tam') else ''})",
                f"{mt.get('ghi_chu', '')}", "", "| khoá | shape | dtype | đơn vị | hệ | nghĩa |", "|---|---|---|---|---|---|"]
        for k in z.files:
            if k.startswith("_"):
                continue
            a = z[k]
            dv, he, nghia = _luat(k)
            dong.append(f"| `{k}` | {a.shape} | {a.dtype} | {dv} | {he} | {nghia} |")
    return dong


def _bang_bam(ds: list) -> list:
    bam = {}
    for p in ds:
        with np.load(p, allow_pickle=False) as z:
            for t in json.loads(str(z["_mo_ta"])).get("tep_nguon", []):
                bam.setdefault(t["duong_dan"].split("/bo_xuong/")[-1], {}).setdefault(t["bam"], []).append(p.stem)
    dong = ["\n## Băm nguồn Python đã dùng (sha256 + md5; `--kiem` so lại)", "| file bo_xuong | sha256 | md5 | số npz |",
            "|---|---|---|---|"]
    for t, cac in sorted(bam.items()):
        for b, npz in cac.items():
            s, m = (x.split("=")[1] for x in b.split())
            dong.append(f"| `{t}` | `{s}` | `{m}` | {len(npz)}{'' if len(cac) == 1 else ': ' + ', '.join(npz)} |")
    return dong


DAU = """# Golden miền CHUYỂN ĐỘNG — `xuong/vang/dong/*.npz` (DONG-0.1; bảng tự sinh bởi `python xuong/vang_py/sinh_dong.py`)
Mọi file: `_dinh_dang`="xuong.vang", `_phien_ban`=1, `_truc`="gltf", `_mo_ta` (JSON: lenh, ngay, tep_nguon [sha256+md5
của bo_xuong/dong_tac.py, _dong_*.py, kieu.py, dong_hoc.py], tep_sinh, tam, seed, he_truc, ghi_chu). Chuỗi `<U`.
Số vô hướng lưu shape (1,). Ma trận lưu hàng-cột như numpy (glam cột-chính: CHUYỂN VỊ). Quat (x, y, z, w). Mét, radian.
**Hệ glTF** (y lên, mặt +z, +x = trái nhân vật), đổi từ Python bằng `chung.C` = [[1,0,0],[0,0,1],[0,−1,0]]:
điểm/hướng p→C·p; ma trận xương thế giới C4·M; xoay thế giới 3×3 C·D·Cᵀ; quat thế giới (x,y,z,w)→(x,z,−y,w);
quat CỤC BỘ ChuyenDong.xoay KHÔNG đổi; tinh_tien chỉ đổi ở xương gốc (cột "hệ" = `gltf*`). Hệ "xương" = hệ cục bộ.
Khoá có đoạn `.py.` = bản hệ Python. Hằng hướng glTF: TRUOC=(0,0,1), TRAI=(1,0,0), LEN=(0,1,0), sàn y = 0.
So sánh động tác bên Rust theo VỊ TRÍ/HƯỚNG THẾ GIỚI (`the_gioi.*`), không theo quat cục bộ (roll giả do RNG numpy).
FK (đã tự kiểm ≤ 1e-9 từ chính khoá đã lưu): L0 = nghi[cha]⁻¹·nghi[b]; cục bộ = T(t0 + tinh_tien)·R(R0·R(xoay));
the_gioi = the_gioi[cha]·cục bộ. Khung giả dùng chung: xem `khung_gia.npz` (prefix = tên ca khung).

**TẠM (`_chot_sau`, `_mo_ta.tam = true`)**: phụ thuộc `_dong_khop.py`/`_dong_thu.py` đang sửa → sẽ sinh lại bằng
`python xuong/vang_py/sinh_dong.py --chi chot_sau`. di_bo gọi `_dong_khop` GIÁN TIẾP (tay: phan_ra, q_xoan_ve,
q_gap, dat_canh_tay) nên cũng là tạm; tho KHÔNG gọi `_dong_khop`/`_dong_thu`.
"""


def viet(thu_muc: Path) -> int:
    ds = sorted(thu_muc.glob("*.npz"))
    dong = DAU.splitlines() + ["", "| npz | MB | tạm |", "|---|---|---|"]
    for p in ds:
        with np.load(p, allow_pickle=False) as z:
            tam = json.loads(str(z["_mo_ta"])).get("tam")
        dong.append(f"| `{p.name}` | {p.stat().st_size / 1e6:.3f} | {'TẠM' if tam else 'chốt'} |")
    dong += _bang_bam(ds)
    for p in ds:
        dong += _bang_npz(p)
    (thu_muc / "KHOA.md").write_text("\n".join(dong) + "\n", encoding="utf-8")
    return len(dong)
