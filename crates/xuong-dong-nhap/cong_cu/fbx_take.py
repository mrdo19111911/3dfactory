"""DONG-8.2 (phần của `fbx_sang_bvh.py`, cũng dùng bởi `fbx_vi_tri_khop.py`): chọn take/action của FBX và lấy
tư thế tham chiếu ("nghỉ") từ một action — chạy trong Blender (bpy).

FBX thật thường (1) có nhiều take → nhiều action, importer gán action ĐẦU TIÊN (vd "Targeting Pose" 2 khung);
(2) rest/bind pose của armature KHÔNG phải tư thế T mà là khung đầu của clip (DCC xuất bind = pose hiện tại).
Khi đó gán chuyển động theo độ lệch so với "nghỉ" sẽ lệch cả clip; `--nghi-action TEN` cho phép lấy tư thế nghỉ từ
khung đầu của một action khác (vd action tư thế T đi kèm).
"""
import bpy
from mathutils import Vector


class Loi(Exception):
    def __init__(self, ma, msg):
        super().__init__(msg)
        self.ma = ma


def ung_vien(arm):
    """[(dải khung, số fcurve xương của armature, action, slot)] của mọi action có fcurve xương của `arm`."""
    xuong = {b.name for b in arm.data.bones}
    ra = []
    for a in bpy.data.actions:
        for s in a.slots:
            fcs = [fc for ly in a.layers for st in ly.strips if hasattr(st, "channelbag") and st.channelbag(s)
                   for fc in st.channelbag(s).fcurves]
            n = sum(fc.data_path.startswith('pose.bones["') and fc.data_path.split('"')[1] in xuong for fc in fcs)
            if n:
                ra.append((a.frame_range[1] - a.frame_range[0], n, a, s))
    return ra


def chon_action(arm, ten_xin, bao=True):
    """Gán cho `arm` action có dải khung dài nhất (hoà: nhiều fcurve hơn), hoặc đúng tên `ten_xin`. Gán cả slot.
    Không có ứng viên (API cũ / không slot) mà không xin tên → giữ action importer đã gán."""
    ung = ung_vien(arm)
    if ten_xin is not None:
        ung = [u for u in ung if u[2].name == ten_xin]
        if not ung:
            raise Loi(2, "không có action '%s' cho armature %s" % (ten_xin, arm.name))
    if not ung:
        return
    ung.sort(key=lambda u: (-u[0], -u[1]))
    if bao and len(ung) > 1:
        print("CANH BAO: %d action: %s; chọn #0" % (len(ung), ", ".join("%s[%g]" % (u[2].name, u[0]) for u in ung)))
    arm.animation_data.action = ung[0][2]
    arm.animation_data.action_slot = ung[0][3]


def nghi_tu_action(arm, xuong, tl, xoay_chuan, ten):
    """Tư thế nghỉ = khung đầu của action `ten`: (đầu khớp, xoay thế giới, đuôi - đầu) theo hệ Y lên, mét
    (`tl` = ma trận đổi điểm armature -> Y lên). Trả về cùng dạng với phần nghỉ lấy từ rest trong `xuat`."""
    chon_action(arm, ten, bao=False)
    sc = bpy.context.scene
    sc.frame_set(int(arm.animation_data.action.frame_range[0]))
    bpy.context.view_layer.update()
    ev = arm.evaluated_get(bpy.context.evaluated_depsgraph_get())
    dau, xoay, duoi = [], [], []
    for b in xuong:
        pb = ev.pose.bones[b.name]
        m = tl @ pb.matrix.to_4x4()
        dau.append(m.to_translation())
        xoay.append(xoay_chuan(m.to_3x3()))
        duoi.append(tl @ Vector(pb.tail) - dau[-1])
    print("nghi tu action: %s" % ten)
    return dau, xoay, duoi
