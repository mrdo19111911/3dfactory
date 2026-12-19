"""Viết xuong/vang/loi/KHOA.md: bảng khoá | shape | dtype | ý nghĩa, đọc shape/dtype THẬT từ file đã ghi."""
from __future__ import annotations

from pathlib import Path

import numpy as np

Y_TOAN = {
    "vao.truc_goc.v": "vectơ trục-góc (hướng = trục, độ dài = góc rad); gồm góc 0, < 1e-12, gần π, tới 3π",
    "ra.truc_goc.q": "q_tu_truc_goc: (v·sin(θ/2)/θ, cos(θ/2)), θ ≤ 1e-12 → (0.5·v, cos(θ/2)); w có thể < 0; so từng thành phần",
    "vao.ma_tran_q.m": "ma trận 3×3 (hàng-cột như numpy, m[i][j]); 0..149 sạch (0 = I, 1..30 gần 180°), 150..249 có nhiễu",
    "vao.ma_tran_q.sigma": "độ lệch chuẩn nhiễu Gauss đã cộng vào từng phần tử (0 = sạch)",
    "vao.ma_tran_q.q_sach": "quat sinh ra m trước khi cộng nhiễu (w ≥ 0) — chỉ tham khảo",
    "ra.ma_tran_q.q": "ma_tran_thanh_q Python (trị riêng Bar-Itzhack, w ≥ 0); so bằng goc_lech (q ≡ −q)",
    "vao.khung.dau": "đầu xương (m)", "vao.khung.duoi": "đuôi xương; ‖duoi−dau‖ ∈ [0.01, 1]",
    "vao.khung.truc_phu": "trục phụ, KHÔNG chuẩn hoá; 170..199: song song duoi−dau (nhánh dự phòng)",
    "ra.khung.m": "khung_xuong_tu_dau_duoi: cột0 = X = Y×Z, cột1 = Y = (duoi−dau)/‖·‖, cột2 = Z, cột3 = dau; m[i][j] hàng i cột j",
    "ra.khung.du_phong": "True = ‖phu − (phu·Y)Y‖ < 1e-6 → Z lấy từ (1,0,0) nếu abs(Y.x) < 0.9, không thì (0,0,1)",
    "vao.khung_loi.dau": "ca lỗi: ‖duoi − dau‖ < 1e-9", "vao.khung_loi.duoi": "", "vao.khung_loi.truc_phu": "",
    "ra.khung_loi.la_loi": "True hết = Python ném lỗi (ngưỡng độ dài 1e-9) → Rust phải trả LoiKieu",
}
Y_DA = {
    "vao.con_tro": "CSR theo đỉnh: hàng i = [con_tro[i], con_tro[i+1]); N = 500; 1..12 xương/hàng",
    "vao.xuong": "chỉ số xương, KHÔNG sắp (thứ tự CSR quyết định hoà khi sắp ổn định)",
    "vao.trong_so": "trọng số > 0, Σ hàng (f64 từ f32) lệch 1 ≤ 5e-8", "vao.so_xuong": "số xương B = 40",
    "vao.loai_hang": "0 ngẫu nhiên, 1 bằng nhau hết, 2 nhiều giá trị trùng (thử sắp ỔN ĐỊNH)",
    "ra.k4.chi_so": "da_tu_csr K=4: sắp giảm ỔN ĐỊNH (argsort stable của −w), giữ K đầu, ô đệm = 0",
    "ra.k4.trong_so": "chuẩn hoá Σ=1 SAU khi cắt; ô đệm = 0.0 (ô đệm = mọi ô có trọng số 0)",
    "ra.k4.cat": "max theo đỉnh của Σ phần bị cắt (trên trọng số đã chuẩn hoá trước khi cắt)",
    "ra.k4.cat_k8": "cat[8] từ cùng lời gọi K=4 (= ra.k8.cat)",
    "ra.k8.chi_so": "như k4 với K=8", "ra.k8.trong_so": "", "ra.k8.cat": "",
    "ra.k0.chi_so": "K=0 = không cắt: rộng = max xương/hàng (12), chỉ sắp + chuẩn hoá", "ra.k0.trong_so": "",
    "ra.k0.cat": "= 0",
}
Y_FK = {
    "vao.dinh": "đỉnh lưới nghỉ (m, glTF)", "vao.tam": "tam giác (chỉ số đỉnh)",
    "vao.khung.ten": "tên xương; cha đứng trước con", "vao.khung.cha": "chỉ số cha, gốc = −1",
    "vao.khung.nghi": "xương→thế giới lúc nghỉ, glTF (= C4·nghi_py); M[i][j] hàng i cột j, cột 3 = đầu xương",
    "vao.khung.dai": "dài đầu→đuôi (m)", "vao.khung.vrm_ten": "tên VRM (theo thứ tự dict Python)",
    "vao.khung.vrm_xuong": "chỉ số xương ứng vrm_ten",
    "vao.da.con_tro": "CSR da theo đỉnh (bỏ ô trọng số 0)", "vao.da.xuong": "chỉ số xương, giảm dần theo trọng số",
    "vao.da.trong_so": "trọng số (f32 đúng như Da Python; Σ hàng lệch 1 ≤ 5e-8; antonia ≤ 6 xương/đỉnh)",
    "vao.hinh.phinh.chi_so": "nút gạt \"phinh\": đỉnh bị đổi (tăng dần)", "vao.hinh.phinh.delta": "delta (m, glTF)",
    "vao.cd.xoay": "ChuyenDong.xoay (x,y,z,w), hệ XƯƠNG, KHÔNG đổi trục", "vao.cd.fps": "khung/giây",
    "vao.cd.tinh_tien": "ChuyenDong.tinh_tien (m): hệ CHA; xương gốc: hệ thế giới glTF (đã đổi)",
    "vao.cd.hinh.phinh": "giá trị nút gạt theo khung",
    "ra.nghi_cuc_bo.t": "tịnh tiến nghỉ so với cha (hệ cha; gốc: thế giới)", "ra.nghi_cuc_bo.r": "quat nghỉ so với cha, w ≥ 0",
    "ra.nghi_cuc_bo.s": "toàn 1", "ra.the_gioi": "ma trận xương→thế giới mỗi khung (glTF)",
    "ra.ma_tran_da": "the_gioi · nghi⁻¹", "ra.dinh": "đỉnh sau LBS mỗi khung (có cộng nút gạt trước)",
    "ra.dinh_khong_hinh": "LBS khi mọi nút gạt = 0",
}


def _bang(z, ynghia):
    """Dòng bảng cho một file (bỏ khoá _ chung)."""
    return [f"| `{k}` | {z[k].shape} | {z[k].dtype} | {ynghia.get(k, '?')} |" for k in z.files if not k.startswith("_")]


def viet(thu_muc: Path) -> int:
    mo = {ca: np.load(thu_muc / f"{ca}.npz", allow_pickle=False) for ca in ("toan", "da_cat", "gia_fk", "antonia_fk")}
    d = [
        "# Golden miền LÕI — `xuong/vang/loi/*.npz` (sinh bởi `python xuong/vang_py/sinh_loi.py`; bảng tự sinh)",
        "Mọi file: `_dinh_dang`=\"xuong.vang\", `_phien_ban`=1 (int32), `_truc`=\"gltf\", `_mo_ta` (JSON: lệnh, ngày KHÔNG giờ,",
        "seed, numpy, băm sha256/md5 mọi module bo_xuong/newcharmorph/vang_py đã nạp + dữ liệu). TRÙNG BYTE khi: cùng ngày,",
        "cùng mã nguồn và dữ liệu (băm trong `_mo_ta`), cùng numpy, OPENBLAS_NUM_THREADS=1; khác ngày: chỉ `_mo_ta` khác.",
        "Chuỗi = `<U`. Ma trận (…,4,4)/(…,3,3) lưu hàng-cột như numpy: `M[i][j]` hàng i, cột j (glam là cột-chính:",
        "`Mat4::from_cols_array_2d` cần CHUYỂN VỊ). Quat (x,y,z,w). Đơn vị mét, radian.",
        "Hệ glTF: y lên, mặt +z, +x = trái nhân vật; đổi từ Python bằng C = [[1,0,0],[0,0,1],[0,−1,0]]. Số vô hướng",
        "lưu shape (1,) (chung.ghi_vang ép ≥ 1 chiều): đọc phần tử 0. CSR: hàng i = [con_tro[i], con_tro[i+1]).",
        "## toan.npz — hàm toán thuần (đầu vào ngẫu nhiên, không đổi trục); `goc_lech`: KHÔNG có đáp án Python",
        "| khoá | shape | dtype | ý nghĩa |", "|---|---|---|---|", *_bang(mo["toan"], Y_TOAN),
        "", "## da_cat.npz — `bo_xuong.tu_ncm.da_tu_csr` (không đổi chỉ số xương)",
        "| khoá | shape | dtype | ý nghĩa |", "|---|---|---|---|", *_bang(mo["da_cat"], Y_DA),
        "", "## gia_fk.npz / antonia_fk.npz — FK + LBS bằng `bo_xuong.dong_hoc`, đã đổi trục glTF",
        "gia: `bo_xuong.gia.nhan_vat_gia()` + `chuyen_dong_gia(nv, 16)`. antonia: nguồn mặc định `antonia_e.npz` qua",
        "`tu_ncm.tu_newcharmorph(…, ha_tay_do=0, so_xuong_moi_dinh=0)` (da không cắt), 5 tư thế: mỗi xương xoay ≤ 40°,",
        "gốc tịnh tiến N(0, 5 cm). Lớp xương: toàn \"chinh\". Không ghi = không có trong file đó.",
        "| khoá | shape gia_fk | shape antonia_fk | dtype | ý nghĩa |", "|---|---|---|---|---|",
    ]
    g, a = mo["gia_fk"], mo["antonia_fk"]
    for k in list(g.files) + [k for k in a.files if k not in g.files]:
        if k.startswith("_"):
            continue
        sg = str(g[k].shape) if k in g.files else "—"
        sa = str(a[k].shape) if k in a.files else "—"
        dt = (g if k in g.files else a)[k].dtype
        if k in g.files and k in a.files and g[k].dtype != a[k].dtype:
            dt = f"{g[k].dtype} / {a[k].dtype}"
        d.append(f"| `{k}` | {sg} | {sa} | {dt} | {Y_FK.get(k, '?')} |")
    d += ["", "Công thức (đã tự kiểm ≤ 1e-9 bằng numpy thuần): L0 = nghi[cha]⁻¹·nghi[b] (gốc: nghi[b]);",
          "cục bộ = T(t0 + tinh_tien[f,b]) · R(R0 · R(xoay[f,b])) — xoay nhân BÊN PHẢI (hệ xương); the_gioi = the_gioi[cha]·cục bộ;",
          "LBS: x = dinh + Σ float(giá_trị)·delta (phép nhân làm ở f32 như numpy), rồi Σ_k w_k·(Mda[x_k]·x)."]
    for z in mo.values():
        z.close()
    (thu_muc / "KHOA.md").write_text("\n".join(d) + "\n", encoding="utf-8")
    return len(d)
