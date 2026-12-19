r"""Chạy thử thật plugin humancreator và ghi kết quả vào thư mục này (`ket_qua.json`).

    set PYTHONPATH=D:/single-person-v4 & python xuong/plugins/humancreator/_thu/kiem.py
Chạy từng lệnh như xưởng sẽ gọi (tiến trình con), đo thời gian, đọc lại header + JSON chunk của GLB, so hai lần sinh.
"""
import json
import os
import struct
import subprocess
import sys
import time

import numpy as np

DAY = os.path.dirname(os.path.abspath(__file__))
CHAY = os.path.join(os.path.dirname(DAY), "chay.py")
BIEN_THE = "MR dai than tren=1.5;Breast big=1;Waist narrow=1"


def goi(*doi_so):
    t0 = time.perf_counter()
    kq = subprocess.run([sys.executable, CHAY, *doi_so], capture_output=True, text=True, encoding="utf-8")
    return {"doi_so": list(doi_so), "ma_thoat": kq.returncode, "giay": round(time.perf_counter() - t0, 2),
            "stdout": kq.stdout, "stderr": kq.stderr}


def doc_glb(tep):
    """Đọc tay header + JSON chunk + BIN (không dùng bộ đọc của nguoi3d, để kiểm độc lập)."""
    du = open(tep, "rb").read()
    magic, pb, tong = struct.unpack_from("<III", du, 0)
    dai, kieu = struct.unpack_from("<II", du, 12)
    assert magic == 0x46546C67 and pb == 2 and tong == len(du) and kieu == 0x4E4F534A, "header GLB sai"
    g = json.loads(du[20:20 + dai].decode("utf-8"))
    dai_bin, kieu_bin = struct.unpack_from("<II", du, 20 + dai)
    assert kieu_bin == 0x004E4942 and 28 + dai + dai_bin == len(du), "chunk BIN sai"
    nhi = du[28 + dai:]

    def acc(i):
        a, so = g["accessors"][i], {"SCALAR": 1, "VEC3": 3}[g["accessors"][i]["type"]]
        dt = {5126: np.float32, 5125: np.uint32}[a["componentType"]]
        return np.frombuffer(nhi, dt, a["count"] * so, g["bufferViews"][a["bufferView"]]["byteOffset"]).reshape(-1, so)

    p = g["meshes"][0]["primitives"][0]
    return g, acc(p["attributes"]["POSITION"]), acc(p["attributes"]["NORMAL"]), acc(p["indices"]).reshape(-1, 3)


def soi(tep):
    g, v, n, t = doc_glb(tep)
    a, b, c = v[t[:, 0]].astype(float), v[t[:, 1]].astype(float), v[t[:, 2]].astype(float)
    the_tich = float(np.einsum("ij,ij->i", a, np.cross(b, c)).sum() / 6.0)      # > 0: mặt quấn hướng ra ngoài
    p = g["meshes"][0]["primitives"][0]
    return {"so_dinh": len(v), "so_mat": len(t), "thuoc_tinh": sorted(p["attributes"]),
            "khoa_gltf": sorted(g), "co_skin": "skins" in g, "co_anh": "images" in g or "textures" in g,
            "so_nut": len(g["nodes"]), "so_vat_lieu": len(g.get("materials", [])),
            "cao_theo_y_m": float(np.ptp(v[:, 1])), "rong_x_m": float(np.ptp(v[:, 0])), "day_z_m": float(np.ptp(v[:, 2])),
            "y_nho_nhat": float(v[:, 1].min()), "do_dai_phap_tb": float(np.linalg.norm(n, axis=1).mean()),
            "the_tich_m3": the_tich, "mui_z_tb_dinh_xa_nhat_phia_truoc": float(v[:, 2].max()),
            "byte": os.path.getsize(tep)}, v


def main():
    f = lambda ten: os.path.join(DAY, ten)
    lan = {
        "thanh": goi("thanh", "--ra", f("thanh.json")),
        "thanh_loc": goi("thanh", "--ra", f("thanh_loc_breast.json"), "--loc", "breast"),
        "sinh_mac_dinh": goi("sinh", "--ra", f("mac_dinh.glb"), "--bao_cao", f("mac_dinh.json")),
        "sinh_gach": goi("sinh", "--ra", f("mac_dinh_gach.glb"), "--tham_so", "-", "--du_lieu", "-",
                         "--bao_cao", f("mac_dinh_gach.json")),
        "sinh_bien_the": goi("sinh", "--ra", f("bien_the.glb"), "--bao_cao", f("bien_the.json"), "--tham_so", BIEN_THE),
        "sinh_ten_sai": goi("sinh", "--ra", f("ten_sai.glb"), "--tham_so", "Brest big=1"),
    }
    glb, dinh = {}, {}
    for ten in ("mac_dinh", "mac_dinh_gach", "bien_the"):
        glb[ten], dinh[ten] = soi(f(ten + ".glb"))
        bc = json.load(open(f(ten + ".json"), encoding="utf-8"))
        glb[ten]["khop_bao_cao"] = bc["so_dinh"] == glb[ten]["so_dinh"] and bc["so_mat"] == glb[ten]["so_mat"]
    lech = np.linalg.norm(dinh["bien_the"].astype(float) - dinh["mac_dinh"], axis=1)
    # đối chiếu với nền của gói (mọi thanh mặc định = nền kiểu mặc định) và với kernel numba sinh_luoi
    import newcharmorph as ncm
    nv = ncm.nap_nhan_vat_npz(os.path.join(os.path.dirname(ncm.__file__), "du_lieu", "antonia_e.npz"))
    doi = lambda p: np.stack([p[:, 0], p[:, 2], -p[:, 1]], 1)
    gt = dict(x.rsplit("=", 1) for x in BIEN_THE.split(";"))
    numba = ncm.sinh_luoi(nv, ncm.ThamSo(gia_tri={k: float(x) for k, x in gt.items()}))
    so = {
        "bien_the_vs_mac_dinh_lech_lon_nhat_mm": float(lech.max() * 1000),
        "bien_the_vs_mac_dinh_lech_tb_mm": float(lech.mean() * 1000),
        "so_dinh_lech_tren_1mm": int((lech > 1e-3).sum()),
        "khong_truyen_vs_gach_trung_tung_byte": open(f("mac_dinh.glb"), "rb").read() == open(f("mac_dinh_gach.glb"), "rb").read(),
        "mac_dinh_vs_nen_goi_lech_lon_nhat_m": float(np.abs(dinh["mac_dinh"] - doi(nv.nen[nv.kieu_mac_dinh])).max()),
        "bien_the_vs_sinh_luoi_numba_lech_lon_nhat_m": float(np.abs(dinh["bien_the"] - doi(numba)).max()),
        "ten_sai_khong_de_lai_tep": not os.path.exists(f("ten_sai.glb")),
    }
    json.dump({"lenh": lan, "glb": glb, "so_sanh": so}, open(f("ket_qua.json"), "w", encoding="utf-8"),
              ensure_ascii=False, indent=1)
    for ten, l in lan.items():
        print(f"{ten}: mã {l['ma_thoat']}, {l['giay']} s")
    print(json.dumps({"glb": glb, "so_sanh": so}, ensure_ascii=False, indent=1))
    print("--- stderr tên sai ---\n" + lan["sinh_ten_sai"]["stderr"])


if __name__ == "__main__":
    main()
