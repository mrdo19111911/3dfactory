"""KIỂM ĐỘC LẬP DONG-8.2 (FBX thật) — script của người kiểm, KHÔNG dùng code của fbx_sang_bvh.py / fbx_take.py.

Cách gọi (Blender nền, qua cau_hinh/chay_an_toan.py):
    blender -b --python kiem_fbx_doc_lap.py -- <vao.fbx> <bvh_cua_tac_gia> <fps_bvh> <ra.txt>
Làm:
  1. Nhập FBX; liệt kê action; mô tả tư thế rest / "Targeting Pose" / khung đầu clip (góc tay so mặt ngang, góc đùi
     so phương đứng, chiều cao, hướng mặt, phía trái).
  2. Nhập BVH của tác giả bằng BỘ NHẬP BVH CỦA BLENDER (axis_forward -Z, axis_up Y) — không dùng FK Rust của tác giả.
  3. So vị trí đầu khớp thế giới (obj.matrix_world @ pose_bone.head, mét) FBX ↔ BVH theo tên, mọi khung.
Dòng stdout cuối: OK / LOI.
"""
import math
import os
import sys

import bpy
from mathutils import Vector


def deg(x):
    return math.degrees(x)


def mo_ta_tu_the(arm, nhan, ra):
    """Đầu/đuôi thế giới của pose hiện tại (sau frame_set)."""
    mw = arm.matrix_world
    pb = arm.pose.bones

    def dt(n):
        b = pb[n]
        return mw @ b.head, mw @ b.tail

    out = [f"[{nhan}]"]
    for n in ("LeftArm", "LeftForeArm", "RightArm", "RightForeArm"):
        h, t = dt(n)
        d = (t - h).normalized()
        out.append(f"  {n}: ha xuong so mat ngang {deg(math.asin(max(-1, min(1, -d.z)))):6.1f} deg, huong {tuple(round(c, 3) for c in d)}")
    for n in ("LeftUpLeg", "LeftLeg", "RightUpLeg", "RightLeg"):
        h, t = dt(n)
        d = (t - h).normalized()
        out.append(f"  {n}: lech phuong dung {deg(math.acos(max(-1, min(1, -d.z)))):6.1f} deg")
    dau = (mw @ pb["Head_end"].head).z if "Head_end" in pb else (mw @ pb["Head"].tail).z
    ngon = min((mw @ pb[n].head).z for n in ("LeftToes", "RightToes", "LeftFoot", "RightFoot"))
    hong = mw @ pb["Hips"].head
    out.append(f"  cao dinh dau {dau:.4f} m, thap nhat ban chan/ngon {ngon:.4f} m, hong z {hong.z:.4f} m -> chieu cao ~ {dau - ngon:.4f} m")
    lx = (mw @ pb["LeftArm"].head).x - hong.x
    out.append(f"  vai TRAI x - hong x = {lx:+.4f} (Blender: nhan vat nhin -Y thi trai = +X)")
    f_, t_ = mw @ pb["LeftFoot"].head, mw @ pb["LeftToes"].head
    out.append(f"  ban chan trai -> ngon (huong mat) = ({t_.x - f_.x:+.4f}, {t_.y - f_.y:+.4f}, {t_.z - f_.z:+.4f})")
    ra.extend(out)


def main():
    a = sys.argv[sys.argv.index("--") + 1:]
    fbx, bvh, fps_bvh, ra_p = a[0], a[1], float(a[2]), a[3]
    ra = []
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.fbx(filepath=fbx)
    sc = bpy.context.scene
    arms = [o for o in bpy.data.objects if o.type == "ARMATURE"]
    arm = arms[0]
    fps_src = sc.render.fps / sc.render.fps_base
    ra.append(f"FBX {os.path.basename(fbx)}: {len(arms)} armature, ten {arm.name}, so xuong {len(arm.data.bones)}, "
              f"scale_length {sc.unit_settings.scale_length}, fps nguon {fps_src}, matrix_world scale {tuple(round(s, 5) for s in arm.matrix_world.to_scale())}")
    acts = list(bpy.data.actions)
    for ac in acts:
        ra.append(f"  action '{ac.name}' frame_range {tuple(ac.frame_range)}")
    tp = next(ac for ac in acts if "Targeting" in ac.name)
    clip = max((ac for ac in acts if ac is not tp), key=lambda x: x.frame_range[1] - x.frame_range[0])

    def gan(ac):
        arm.animation_data.action = ac
        if hasattr(arm.animation_data, "action_suitable_slots") and ac.slots:
            arm.animation_data.action_slot = ac.slots[0]

    # rest: tắt action
    arm.data.pose_position = "REST"
    sc.frame_set(1)
    bpy.context.view_layer.update()
    mo_ta_tu_the(arm, "REST (bind pose cua armature)", ra)
    arm.data.pose_position = "POSE"
    gan(tp)
    sc.frame_set(int(tp.frame_range[0]))
    bpy.context.view_layer.update()
    mo_ta_tu_the(arm, f"TARGETING POSE '{tp.name}' khung {tp.frame_range[0]}", ra)
    gan(clip)
    a0, a1 = clip.frame_range
    sc.frame_set(int(a0))
    bpy.context.view_layer.update()
    mo_ta_tu_the(arm, f"CLIP '{clip.name}' khung dau", ra)
    # quỹ đạo hông + thấp nhất chân cả clip (ở fps nguồn)
    hz, ymin = [], 1e9
    mw = arm.matrix_world
    for f in range(int(a0), int(a1) + 1):
        sc.frame_set(f)
        bpy.context.view_layer.update()
        h = mw @ arm.pose.bones["Hips"].head
        hz.append(h)
        ymin = min(ymin, *((mw @ arm.pose.bones[n].head).z for n in ("LeftToes", "RightToes")))
    ra.append(f"  hong: x [{min(p.x for p in hz):.3f},{max(p.x for p in hz):.3f}] y [{min(p.y for p in hz):.3f},{max(p.y for p in hz):.3f}] "
              f"z [{min(p.z for p in hz):.3f},{max(p.z for p in hz):.3f}] m; ngon thap nhat ca clip z = {ymin:.4f} m")
    # BVH tác giả qua bộ nhập BVH của Blender
    truoc = set(bpy.data.objects)
    bpy.ops.import_anim.bvh(filepath=bvh, axis_forward="-Z", axis_up="Y", global_scale=1.0, frame_start=1,
                            use_fps_scale=False, rotate_mode="NATIVE")
    ob = next(o for o in bpy.data.objects if o not in truoc and o.type == "ARMATURE")
    n_bvh = int(ob.animation_data.action.frame_range[1])
    chung = [b.name for b in ob.pose.bones if b.name in arm.pose.bones]
    n = int(round((a1 - a0) / fps_src * fps_bvh)) + 1
    lech_max, o_dau = 0.0, ""
    for k in range(n):
        fr = a0 + (k / fps_bvh) * fps_src
        sc.frame_set(int(math.floor(fr)), subframe=fr - math.floor(fr))
        bpy.context.view_layer.update()
        p_fbx = {nm: arm.matrix_world @ arm.pose.bones[nm].head for nm in chung}
        sc.frame_set(1 + k)
        bpy.context.view_layer.update()
        for nm in chung:
            d = (ob.matrix_world @ ob.pose.bones[nm].head - p_fbx[nm]).length * 1000
            if d > lech_max:
                lech_max, o_dau = d, f"{nm} khung {k}"
    ra.append(f"BVH (bo nhap Blender) {n_bvh} khung vs FBX lay mau {n} khung @ {fps_bvh} fps; {len(chung)} xuong chung; "
              f"lech dau khop lon nhat {lech_max:.4f} mm ({o_dau})")
    with open(ra_p, "w", encoding="utf-8") as t:
        t.write("\n".join(ra) + "\n")
    print("\n".join(ra))


if __name__ == "__main__":
    ma = 0
    try:
        main()
    except Exception as e:  # noqa: BLE001
        import traceback
        traceback.print_exc()
        print("LOI: %s" % e)
        ma = 4
    print("OK" if ma == 0 else "LOI")
    sys.stdout.flush()
    os._exit(ma)
