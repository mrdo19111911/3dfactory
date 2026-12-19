"""DONG-8.2 (thước đo): ghi VỊ TRÍ ĐẦU KHỚP thế giới của mọi xương, mọi khung, đọc thẳng từ FBX trong Blender —
làm "đáp án" để so với FK của BVH do `fbx_sang_bvh.py` sinh (test `tests/fbx_that.rs`).

Cách gọi (Blender chạy nền):
    blender -b --python fbx_vi_tri_khop.py -- <vao.fbx> <ra.txt> [--action TEN] [--fps N]   (luôn ghi đè <ra.txt>)
Dùng lại đúng các bước của `fbx_sang_bvh.py` (chọn armature, chọn action/take, thứ tự duyệt, đổi trục Y lên,
đơn vị mét, cùng cách lấy mẫu khung theo fps của scene), nên số khung/thứ tự khớp trùng BVH.
Định dạng ra (văn bản): dòng 1 = tên xương (tab ngăn, khoảng trắng trong tên đổi '_' như BVH);
mỗi dòng sau = một khung: x y z của từng xương (mét, Y lên) cách nhau bởi dấu cách. Dòng stdout cuối OK / LOI.
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bpy  # noqa: E402
from mathutils import Matrix  # noqa: E402

import fbx_sang_bvh as f  # noqa: E402


def chay():
    a = sys.argv[sys.argv.index("--") + 1:]
    act = a[a.index("--action") + 1] if "--action" in a else None
    fps_xin = float(a[a.index("--fps") + 1]) if "--fps" in a else None
    vao, ra = (os.path.abspath(p) for p in a[:2])
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.fbx(filepath=vao)
    arm = f.chon_armature()
    f.chon_action(arm, act)
    sc = bpy.context.scene
    fps_vao = sc.render.fps / (sc.render.fps_base or 1.0)
    fps = fps_xin or fps_vao
    don_vi = sc.unit_settings.scale_length or 1.0
    xuong = f.duyet(arm)
    tl = Matrix.Scale(don_vi, 4) @ f.C.to_4x4() @ arm.matrix_world
    a0, a1 = arm.animation_data.action.frame_range
    n = int(round((a1 - a0) / fps_vao * fps)) + 1  # cùng công thức lấy mẫu với fbx_sang_bvh.xuat
    ten, _ = f.ten_bvh_sach([b.name for b in xuong])
    dong = ["\t".join(ten)]
    for k in range(n):
        fr = a0 + (k / fps) * fps_vao
        sc.frame_set(int(math.floor(fr)), subframe=fr - math.floor(fr))
        bpy.context.view_layer.update()
        kh = f.lay_khung(arm, xuong, tl)
        dong.append(" ".join("%.7f %.7f %.7f" % (p.x, p.y, p.z) for p, _ in kh))
    with open(ra, "w", encoding="utf-8", newline="\n") as t:
        t.write("\n".join(dong) + "\n")
    print("vi_tri_khop: %d xuong, %d khung, fps %.4g -> %s" % (len(xuong), n, fps, ra))


if __name__ == "__main__":
    ma = 0
    try:
        chay()
    except Exception as e:  # noqa: BLE001
        import traceback
        traceback.print_exc()
        print("LOI: %s" % e)
        ma = 4
    print("OK" if ma == 0 else "LOI")
    sys.stdout.flush()
    os._exit(ma)
