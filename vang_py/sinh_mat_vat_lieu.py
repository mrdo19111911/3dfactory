"""Gọi: python cau_hinh/chay_an_toan.py --gb 4 --min-free 0.7 --max-proc 3 --timeout 600 --log <x.log> -- -b <CM>/char.blend --python-exit-code 1 --python xuong/vang_py/sinh_mat_vat_lieu.py -- <ra.npz>

Đọc material_index THẬT của từng mặt trong `CM/char.blend` (CM = nhan_vat_A/charmorph/tai/CharMorph/data/
characters/Antonia), ghi golden `xuong/vang/mat/vat_lieu_mat.npz` (khoá `vao.*`, `ra.*`, `_mo_ta`, xem
`xuong/vang/mat/KHOA_VAT_LIEU.md`). CHỈ ĐỌC: không lưu .blend, không sửa datablock, không đụng file nào khác.
Chạy trong Blender nền (có numpy). Không ghi đè: nếu tệp ra đã có thì dừng với lỗi.
"""
import datetime
import hashlib
import json
import os
import sys
import traceback

import bpy
import numpy as np

DINH_DANG, PHIEN_BAN = "xuong.vang", 1


def bam_tep(duong_dan):
    """Băm file theo khối 1 MB → "sha256=<hex> md5=<hex>" (giống chung.bam_tep)."""
    s, m = hashlib.sha256(), hashlib.md5()
    with open(duong_dan, "rb") as f:
        for khoi in iter(lambda: f.read(1 << 20), b""):
            s.update(khoi)
            m.update(khoi)
    return "sha256=%s md5=%s" % (s.hexdigest(), m.hexdigest())


def mo_ta_tep(p):
    return dict(duong_dan=p.replace("\\", "/"), kich_thuoc=os.path.getsize(p), bam=bam_tep(p))


def chuoi(ds):
    """Danh sách chuỗi → mảng <U (rỗng vẫn có dtype <U1)."""
    return np.array(list(ds) if len(ds) else [""][:0], dtype=np.str_)


def vo_huong(x, kieu=np.int64):
    """Số vô hướng lưu shape (1,) theo quy ước golden."""
    return np.array([x], dtype=kieu)


def doc_luoi(obj):
    """Đọc dữ liệu thô obj.data (không modifier, không shape key): đỉnh, mặt, vật liệu."""
    me = obj.data
    nv, nf, nl = len(me.vertices), len(me.polygons), len(me.loops)
    vi_tri = np.empty(nv * 3, np.float32)
    me.vertices.foreach_get("co", vi_tri)
    vl = np.empty(nf, np.int32)
    me.polygons.foreach_get("material_index", vl)
    so_dinh = np.empty(nf, np.int32)
    me.polygons.foreach_get("loop_total", so_dinh)
    bat_dau = np.empty(nf, np.int32)
    me.polygons.foreach_get("loop_start", bat_dau)
    dinh_loop = np.empty(nl, np.int32)
    me.loops.foreach_get("vertex_index", dinh_loop)
    # Nối phẳng theo thứ tự polygon rồi thứ tự loop (không giả định loop_start tăng liên tục).
    loop_lien_tuc = bool(nf == 0 or (bat_dau[0] == 0 and np.all(bat_dau[1:] == np.cumsum(so_dinh)[:-1])))
    if loop_lien_tuc:
        dinh_mat = dinh_loop.copy()
    else:
        dinh_mat = np.concatenate([dinh_loop[b:b + n] for b, n in zip(bat_dau, so_dinh)]).astype(np.int32)
    ten_o = [s.material.name if s.material else "" for s in obj.material_slots]
    lien_ket = [s.link for s in obj.material_slots]
    ten_me = [m.name if m else "" for m in me.materials]
    return dict(vi_tri_py=vi_tri.reshape(nv, 3), vat_lieu_mat=vl, so_dinh_mat=so_dinh, dinh_mat=dinh_mat,
                ten_vat_lieu=ten_o, ten_vat_lieu_luoi=ten_me, lien_ket_o=lien_ket,
                loop_lien_tuc=loop_lien_tuc, so_dinh=nv, so_mat=nf, so_loop=nl)


def thong_ke_vat_lieu(d):
    """Mỗi ô vật liệu: số mặt, số đỉnh (đỉnh thuộc ít nhất một mặt của ô)."""
    so_o = max(len(d["ten_vat_lieu"]), int(d["vat_lieu_mat"].max()) + 1 if d["so_mat"] else 0)
    mat_cua_loop = np.repeat(d["vat_lieu_mat"], d["so_dinh_mat"])
    so_mat = np.bincount(d["vat_lieu_mat"], minlength=so_o)
    so_dinh = np.array([np.unique(d["dinh_mat"][mat_cua_loop == i]).size for i in range(so_o)], np.int64)
    return so_mat.astype(np.int64), so_dinh


def chay(duong_ra):
    tep_blend = os.path.abspath(bpy.data.filepath)
    ds_mesh = sorted((o for o in bpy.data.objects if o.type == "MESH"), key=lambda o: o.name)
    if not ds_mesh:
        raise RuntimeError("char.blend không có đối tượng mesh nào")
    chinh = max(ds_mesh, key=lambda o: len(o.data.vertices))
    print("[sinh_mat_vat_lieu] lưới chính:", chinh.name, "mesh:", chinh.data.name, flush=True)
    d = doc_luoi(chinh)
    so_mat_o, so_dinh_o = thong_ke_vat_lieu(d)
    ra = {
        "ten_doi_tuong": np.array(chinh.name), "ten_mesh": np.array(chinh.data.name),
        "so_dinh": vo_huong(d["so_dinh"]), "so_mat": vo_huong(d["so_mat"]), "so_loop": vo_huong(d["so_loop"]),
        "vat_lieu_mat": d["vat_lieu_mat"], "so_dinh_mat": d["so_dinh_mat"], "dinh_mat": d["dinh_mat"],
        "con_tro_mat": np.concatenate([[0], np.cumsum(d["so_dinh_mat"], dtype=np.int64)]),
        "ten_vat_lieu": chuoi(d["ten_vat_lieu"]), "ten_vat_lieu_luoi": chuoi(d["ten_vat_lieu_luoi"]),
        "lien_ket_o": chuoi(d["lien_ket_o"]),
        "so_mat_moi_vat_lieu": so_mat_o, "so_dinh_moi_vat_lieu": so_dinh_o,
        "vi_tri_py": d["vi_tri_py"],
        "vi_tri": np.stack([d["vi_tri_py"][:, 0], d["vi_tri_py"][:, 2], -d["vi_tri_py"][:, 1]], -1),
        "ma_tran_the_gioi_py": np.array([list(r) for r in chinh.matrix_world], np.float64),
        "so_shape_key": vo_huong(len(chinh.data.shape_keys.key_blocks) if chinh.data.shape_keys else 0),
        "so_modifier": vo_huong(len(chinh.modifiers)),
    }
    # Các đối tượng mesh khác: chỉ thống kê.
    khac = [o for o in ds_mesh if o != chinh]
    ra["khac.ten"] = chuoi([o.name for o in khac])
    ra["khac.so_dinh"] = np.array([len(o.data.vertices) for o in khac], np.int64)
    ra["khac.so_mat"] = np.array([len(o.data.polygons) for o in khac], np.int64)
    ra["khac.vat_lieu"] = chuoi(["|".join(s.material.name if s.material else "" for s in o.material_slots)
                                 for o in khac])
    ra["khac.cha"] = chuoi([o.parent.name if o.parent else "" for o in khac])
    ra["tat_ca_doi_tuong.ten"] = chuoi([o.name for o in sorted(bpy.data.objects, key=lambda o: o.name)])
    ra["tat_ca_doi_tuong.kieu"] = chuoi([o.type for o in sorted(bpy.data.objects, key=lambda o: o.name)])
    ra["thu_vien_lien_ket"] = chuoi([l.filepath for l in bpy.data.libraries])
    vao = {"tep": np.array(os.path.relpath(tep_blend, GOC).replace("\\", "/")),
           "doi_tuong": np.array(chinh.name), "phien_ban_blender": np.array(bpy.app.version_string)}
    mo_ta = dict(lenh=" ".join(sys.argv), ngay=datetime.date.today().isoformat(), numpy=np.__version__,
                 ghi_chu="material_index THẬT của char.blend (obj.data thô, không modifier/shape key); "
                         "đọc chỉ, không lưu .blend. Tam giác k của antonia_e.tam thuộc mặt k//2 nếu "
                         "thứ tự mặt trùng faces.npy (xem KHOA_VAT_LIEU.md).",
                 tep_nguon=[mo_ta_tep(tep_blend), mo_ta_tep(os.path.abspath(__file__))])
    du = {"_dinh_dang": np.array(DINH_DANG), "_phien_ban": np.array(PHIEN_BAN, np.int32),
          "_truc": np.array("gltf"), "_mo_ta": np.array(json.dumps(mo_ta, ensure_ascii=False))}
    du.update({"vao." + k: v for k, v in vao.items()})
    du.update({"ra." + k: v for k, v in ra.items()})
    tam = duong_ra + ".dang_ghi"
    with open(tam, "wb") as f:
        np.savez_compressed(f, **du)
    if os.path.exists(duong_ra):
        raise FileExistsError(duong_ra)
    os.rename(tam, duong_ra)
    print("[sinh_mat_vat_lieu] số đỉnh %d, số mặt %d, ô vật liệu %d" % (d["so_dinh"], d["so_mat"],
                                                                      len(d["ten_vat_lieu"])), flush=True)
    for i, (n_m, n_d) in enumerate(zip(so_mat_o, so_dinh_o)):
        ten = d["ten_vat_lieu"][i] if i < len(d["ten_vat_lieu"]) else "?"
        print("[sinh_mat_vat_lieu]  o %2d %-24s mat %6d dinh %6d" % (i, ten, n_m, n_d), flush=True)
    for o in khac:
        print("[sinh_mat_vat_lieu] khac:", o.name, len(o.data.vertices), len(o.data.polygons), flush=True)
    print("[sinh_mat_vat_lieu] DA_GHI", duong_ra, flush=True)


GOC = os.environ.get("SP4_GOC") or r"D:\single-person-v4"

if __name__ == "__main__":
    tham_so = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    duong_ra = os.path.abspath(tham_so[0] if tham_so else os.path.join(GOC, "xuong", "vang", "mat",
                                                                      "vat_lieu_mat.npz"))
    if os.path.exists(duong_ra):
        print("[sinh_mat_vat_lieu] LOI: tệp ra đã có, không ghi đè:", duong_ra, flush=True)
        sys.exit(2)
    try:
        chay(duong_ra)
    except Exception:
        traceback.print_exc()
        print("[sinh_mat_vat_lieu] LOI", flush=True)
        sys.exit(1)
