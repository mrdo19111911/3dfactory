"""Golden DONG-6.2: tự SINH vài file BVH thử, nhập bằng Blender (`bpy.ops.import_anim.bvh`), ghi vị trí đầu xương
THẾ GIỚI mọi khung → xuong/vang/dong/bvh_<ca>.npz (hệ glTF sau đổi trục C), file BVH → xuong/vang/dong/bvh_<ca>.bvh.

Chạy (từ D:\\single-person-v4):
  python cau_hinh/chay_an_toan.py --gb 2 --min-free 0.5 --max-proc 2 --timeout 600 \
      --log xuong/vang/dong/bvh_sinh.log -- -b --python xuong/vang_py/sinh_dong_bvh.py
Khoá: xem xuong/vang/dong/KHOA_BVH.md.
"""
import os
import sys

_DAY = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(_DAY)), "cau_hinh"))
sys.path.insert(0, _DAY)

import bpy  # noqa: E402
import numpy as np  # noqa: E402
from mathutils import Vector  # noqa: E402

import chung  # noqa: E402
from _sinh_dong_bvh_tep import CA, ghi_tep_bvh  # noqa: E402

THU_MUC = os.path.join(_DAY, "..", "vang", "dong")


def nhap_va_do(duong, ca):
    """Nhập BVH vào cảnh trống, trả (tên xương theo thứ tự khớp, vị trí đầu thế giới (F,B,3) hệ Blender)."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_anim.bvh(
        filepath=duong, target="ARMATURE", global_scale=ca["global_scale"], frame_start=1,
        use_fps_scale=False, update_scene_fps=False, update_scene_duration=True, use_cyclic=False,
        rotate_mode="NATIVE", axis_forward=ca["axis_forward"], axis_up=ca["axis_up"])
    ob = next(o for o in bpy.context.scene.objects if o.type == "ARMATURE")
    ten = [k[0] for k in ca["khop"]]
    sc = bpy.context.scene
    ra = np.zeros((ca["so_khung"], len(ten), 3))
    for f in range(ca["so_khung"]):
        sc.frame_set(1 + f)
        dg = bpy.context.evaluated_depsgraph_get()
        oe = ob.evaluated_get(dg)
        for b, t in enumerate(ten):
            p = oe.matrix_world @ Vector(oe.pose.bones[t].head)
            ra[f, b] = (p.x, p.y, p.z)
    return ten, ra


def main():
    os.makedirs(THU_MUC, exist_ok=True)
    for ten_ca, ca in CA.items():
        duong = os.path.abspath(os.path.join(THU_MUC, f"bvh_{ten_ca}.bvh"))
        ghi_tep_bvh(duong, ca)
        ten, vt = nhap_va_do(duong, ca)
        vao = dict(tep_bvh=f"bvh_{ten_ca}.bvh", axis_forward=ca["axis_forward"], axis_up=ca["axis_up"],
                   global_scale=float(ca["global_scale"]), rotate_mode="NATIVE", don_vi_m=float(ca["don_vi_m"]),
                   truc=ca["truc"])
        ra = dict(ten_xuong=ten, vi_tri=chung.doi_truc_diem(vt), fps=float(1.0 / ca["giay_moi_khung"]),
                  so_khung=int(ca["so_khung"]))
        mt = chung.mo_ta_chuan("blender -b --python xuong/vang_py/sinh_dong_bvh.py",
                               [duong, os.path.abspath(__file__), os.path.join(_DAY, "_sinh_dong_bvh_tep.py")])
        mt.update(blender=bpy.app.version_string, ghi_chu="vi_tri = C @ (armature.matrix_world @ pbone.head), mét")
        p = chung.ghi_vang("dong", f"bvh_{ten_ca}", vao, ra, mt, truc="gltf")
        print(f"DA GHI {p}  F={vt.shape[0]} B={vt.shape[1]}")
    print("OK sinh_dong_bvh")


main()
