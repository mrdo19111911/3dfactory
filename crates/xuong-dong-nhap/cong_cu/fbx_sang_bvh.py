"""DONG-8.2: đổi MỘT file FBX (có armature + animation) thành BVH để bộ đọc DONG-6.1 (`bvh_doc.rs`) đọc được.

Cách gọi (Blender chạy nền, API 5.x):
    blender -b --python fbx_sang_bvh.py -- <vao.fbx> <ra.bvh> [--fps N] [--action TEN] [--nghi-action TEN] [--de]
Qua trình chạy an toàn của dự án:
    python cau_hinh/chay_an_toan.py --gb 4 --min-free 0.7 --max-proc 3 --timeout 600 --log x.log -- \
        -b --python fbx_sang_bvh.py -- vao.fbx ra.bvh

Quy ước đầu ra (khớp `bvh_sang_cd`/`ghi_bvh`; nhập lại bằng `bvh_sang_cd(&b, 1.0, DoiTruc::GiuNguyen)`):
  * ĐƠN VỊ: mét (đơn vị Blender x scale_length của scene x scale của object armature). Đọc với don_vi_m = 1.0.
  * HỆ TRỤC: Y lên. Phép đổi từ Blender (Z lên, mặt trước -y): (x, y, z) -> (x, z, -y), cùng phép với bộ nhập BVH
    của Blender (axis_forward -Z, axis_up Y) nên khứ hồi BVH -> Blender -> BVH không xoay. Đọc bằng DoiTruc::GiuNguyen.
  * XOAY: thứ tự kênh khớp `Zrotation Xrotation Yrotation` (R = Rz.Rx.Ry), độ. Lúc nghỉ hệ khớp trùng trục
    thế giới (OFFSET = đầu xương nghỉ trừ đầu cha); xoay khớp = D_cha^T . D_j, D = xoay thế giới tư thế . nghịch đảo
    xoay thế giới nghỉ. Gốc luôn 6 kênh (Xposition..Zposition + 3 góc, vị trí tuyệt đối, THAY OFFSET); khớp khác
    chỉ có 6 kênh nếu đầu khớp lệch khỏi vị trí do OFFSET > 1e-6 m (có tịnh tiến), còn lại 3 kênh.
  * FPS: mặc định fps của scene sau nhập FBX (fps / fps_base); `--fps N` lấy mẫu lại theo thời gian (khung phụ).
    Dải khung: toàn dải action (frame_range). Frame Time = 1/fps.
  * Armature chọn: có animation_data.action, nhiều fcurve nhất. Không có -> LOI, mã thoát 2. Action (take FBX):
    dải khung dài nhất trong các action có fcurve xương của armature, hoặc `--action TEN` (fbx_take.chon_action).
  * NGHỈ: mặc định rest của armature; `--nghi-action TEN` lấy khung đầu của action TEN làm nghỉ (fbx_take).
  * TÊN XƯƠNG: khoảng trắng (dấu cách, tab) trong tên đổi thành '_', trùng thì thêm _2, _3...; tên đã đổi được in cảnh báo trước dòng OK/LOI.
  * Không ghi đè file vào; file ra đã có thì từ chối (mã 3) trừ khi có --de. Dòng stdout cuối: OK hoặc LOI.
Mã thoát: 0 ok; 1 tham số sai; 2 không armature/animation; 3 file ra đã tồn tại; 4 lỗi khác (nhập FBX...).
"""
import math
import os
import re
import sys

import bpy
from mathutils import Euler, Matrix, Vector

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fbx_take import Loi, chon_action, nghi_tu_action  # noqa: E402,F401  (chon_action dùng lại ở fbx_vi_tri_khop)

# Blender (Z lên) -> Y lên: (x, y, z) -> (x, z, -y)
C = Matrix(((1, 0, 0), (0, 0, 1), (0, -1, 0)))
NGUONG_TT = 1e-6  # m


def doc_tham_so(argv):
    a = argv[argv.index("--") + 1:] if "--" in argv else []
    de, fps, ten, vi_tri, i = False, None, {}, [], 0
    while i < len(a):
        if a[i] == "--de":
            de = True
        elif a[i] in ("--action", "--nghi-action"):
            if i + 1 >= len(a):
                raise Loi(1, a[i] + " cần tên")
            ten[a[i]] = a[i + 1]
            i += 1
        elif a[i] == "--fps":
            i += 1
            try:
                fps = float(a[i])
            except (IndexError, ValueError):
                raise Loi(1, "--fps cần một số")
            if not (fps > 0 and math.isfinite(fps)):
                raise Loi(1, "--fps phải > 0")
        elif a[i].startswith("--"):
            raise Loi(1, "tham số lạ: " + a[i])
        else:
            vi_tri.append(a[i])
        i += 1
    if len(vi_tri) != 2:
        raise Loi(1, "cách gọi: -- <vao.fbx> <ra.bvh> [--fps N] [--de]")
    vao, ra = (os.path.abspath(p) for p in vi_tri)
    if not os.path.isfile(vao):
        raise Loi(1, "không có file vào: " + vao)
    if os.path.normcase(vao) == os.path.normcase(ra):
        raise Loi(1, "file ra trùng file vào")
    if os.path.exists(ra) and not de:
        raise Loi(3, "file ra đã tồn tại (dùng --de để ghi đè): " + ra)
    return vao, ra, fps, ten.get("--action"), ten.get("--nghi-action")


def so_fcurve(ob):
    ad = ob.animation_data
    if not ad or not ad.action:
        return 0
    try:
        return sum(len(ly.channelbag(s).fcurves) for ly in ad.action.layers for st in ly.strips
                   for s in ad.action.slots if hasattr(st, "channelbag") and st.channelbag(s))
    except Exception:
        return len(getattr(ad.action, "fcurves", ()))  # API cũ


def chon_armature():
    ung = [(so_fcurve(o), o) for o in bpy.data.objects
           if o.type == 'ARMATURE' and o.animation_data and o.animation_data.action]
    if not ung:
        raise Loi(2, "FBX không có armature nào có animation")
    ung.sort(key=lambda p: -p[0])
    if len(ung) > 1:
        print("CANH BAO: %d armature có animation, chọn %s" % (len(ung), ung[0][1].name))
    return ung[0][1]


def xoay_chuan(m3):
    return m3.to_quaternion().to_matrix()  # bỏ scale/shear


def duyet(arm):
    """Thứ tự duyệt sâu trước từ các gốc (cha trước con)."""
    ra, ngan = [], [b for b in arm.data.bones if b.parent is None][::-1]
    while ngan:
        b = ngan.pop()
        ra.append(b)
        ngan.extend(reversed(b.children))
    return ra


def so(x):
    return repr(round(x, 7)) if abs(x) > 1e-9 else "0"


def ten_bvh_sach(ten_goc):
    """Tên khớp an toàn cho BVH: khoảng trắng -> '_', trùng -> thêm _2, _3... Trả (tên mới, danh sách 'cũ -> mới')."""
    da_dung, ra, doi = set(), [], []
    for ten in ten_goc:
        moi, k = re.sub(r"\s", "_", ten), 2
        goc = moi
        while moi in da_dung:
            moi, k = "%s_%d" % (goc, k), k + 1
        da_dung.add(moi)
        ra.append(moi)
        if moi != ten:
            doi.append("%s -> %s" % (ten, moi))
    return ra, doi


def tieu_de(ten_xuong, cha, nghi_dau, la_lai, kenh6, duoi):
    """Chuỗi HIERARCHY. Chỉ số theo thứ tự duyệt."""
    con = {i: [j for j, c in enumerate(cha) if c == i] for i in range(len(cha))}
    d = ["HIERARCHY"]

    def viet(i, sau):
        tab = "  " * sau
        d.append("%s%s %s" % (tab, "ROOT" if cha[i] is None else "JOINT", ten_xuong[i]))
        d.append(tab + "{")
        o = nghi_dau[i] - (nghi_dau[cha[i]] if cha[i] is not None else Vector((0, 0, 0)))
        d.append("%s  OFFSET %s %s %s" % (tab, so(o.x), so(o.y), so(o.z)))
        if kenh6[i]:
            d.append(tab + "  CHANNELS 6 Xposition Yposition Zposition Zrotation Xrotation Yrotation")
        else:
            d.append(tab + "  CHANNELS 3 Zrotation Xrotation Yrotation")
        for j in con[i]:
            viet(j, sau + 1)
        if la_lai[i]:
            d.append(tab + "  End Site")
            d.append(tab + "  {")
            e = duoi[i]
            d.append("%s    OFFSET %s %s %s" % (tab, so(e.x), so(e.y), so(e.z)))
            d.append(tab + "  }")
        d.append(tab + "}")

    for i, c in enumerate(cha):
        if c is None:
            viet(i, 0)
    return d


def lay_khung(arm, xuong, tl):
    """Mỗi xương: (đầu thế giới Y-lên, xoay thế giới Y-lên) ở khung hiện tại. tl = ma trận đổi (C @ world)."""
    ra = []
    ev = arm.evaluated_get(bpy.context.evaluated_depsgraph_get())  # pose đã tính (không dựa bản gốc)
    for b in xuong:
        pb = ev.pose.bones[b.name]
        m = tl @ pb.matrix.to_4x4()
        ra.append((m.to_translation(), xoay_chuan(m.to_3x3())))
    return ra


def euler_zxy(r, truoc):
    """R = Rz(a).Rx(b).Ry(c)  <=> Euler Blender thứ tự 'YXZ' (x=b, y=c, z=a). Trả (Z, X, Y) độ."""
    e = r.to_euler('YXZ', truoc) if truoc is not None else r.to_euler('YXZ')
    return e, (math.degrees(e.z), math.degrees(e.x), math.degrees(e.y))


def xuat(arm, vao_fps, fps_ra, ra, action_xin=None, nghi_action=None):
    sc = bpy.context.scene
    don_vi = sc.unit_settings.scale_length or 1.0
    xuong = duyet(arm)
    if not xuong:
        raise Loi(2, "armature không có xương")
    chi_so = {b.name: i for i, b in enumerate(xuong)}
    cha = [chi_so[b.parent.name] if b.parent else None for b in xuong]
    mw = arm.matrix_world
    tl = Matrix.Scale(don_vi, 4) @ C.to_4x4() @ mw  # điểm armature -> Y lên, mét
    r_tl = C @ xoay_chuan(mw.to_3x3())
    nghi_dau = [tl @ Vector(b.head_local) for b in xuong]
    r0 = [r_tl @ xoay_chuan(b.matrix_local.to_3x3()) for b in xuong]
    la_lai = [not b.children for b in xuong]
    duoi = [(tl @ Vector(b.tail_local)) - nghi_dau[i] for i, b in enumerate(xuong)]
    if nghi_action is not None:  # nghỉ = khung đầu của action khác (rest của FBX không phải tư thế T)
        nghi_dau, r0, duoi = nghi_tu_action(arm, xuong, tl, xoay_chuan, nghi_action)
        chon_action(arm, action_xin, bao=False)
    a0, a1 =arm.animation_data.action.frame_range
    t_xong = (a1 - a0) / vao_fps
    n = int(round(t_xong * fps_ra)) + 1
    dong, truoc, di_chuyen = [], [None] * len(xuong), [False] * len(xuong)
    for k in range(n):
        f = a0 + (k / fps_ra) * vao_fps
        sc.frame_set(int(math.floor(f)), subframe=f - math.floor(f))
        bpy.context.view_layer.update()
        kh = lay_khung(arm, xuong, tl)
        d = [kh[i][1] @ r0[i].transposed() for i in range(len(xuong))]  # xoay thế giới nghỉ -> tư thế (không đổi trục)
        gia_tri = []
        for i in range(len(xuong)):
            cr = d[i] if cha[i] is None else d[cha[i]].transposed() @ d[i]
            e, zxy = euler_zxy(cr, truoc[i])
            truoc[i] = e
            if cha[i] is None:
                t = kh[i][0]
            else:
                t = d[cha[i]].transposed() @ (kh[i][0] - kh[cha[i]][0])
                lech = t - (nghi_dau[i] - nghi_dau[cha[i]])
                if lech.length > NGUONG_TT:
                    di_chuyen[i] = True
            gia_tri.append((t, zxy))
        dong.append(gia_tri)
    kenh6 = [cha[i] is None or di_chuyen[i] for i in range(len(xuong))]
    ten_ra, doi = ten_bvh_sach([b.name for b in xuong])
    if doi:
        print("CANH BAO: %d ten xuong co khoang trang da doi: %s" % (len(doi), "; ".join(doi)))
    van = tieu_de(ten_ra, cha, nghi_dau, la_lai, kenh6, duoi)
    van += ["MOTION", "Frames: %d" % n, "Frame Time: %.8f" % (1.0 / fps_ra)]
    for gt in dong:
        so_ = []
        for i, (t, zxy) in enumerate(gt):
            if kenh6[i]:
                so_ += [so(t.x), so(t.y), so(t.z)]
            so_ += [so(v) for v in zxy]
        van.append(" ".join(so_))
    with open(ra, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(van) + "\n")
    return n, len(xuong), sum(kenh6)


def chay():
    vao, ra, fps_xin, action_xin, nghi_action = doc_tham_so(sys.argv)
    bpy.ops.wm.read_factory_settings(use_empty=True)
    try:
        bpy.ops.import_scene.fbx(filepath=vao)
    except Exception as e:
        raise Loi(4, "không nhập được FBX: %s" % e)
    arm = chon_armature()
    chon_action(arm, action_xin)
    sc = bpy.context.scene
    fps_vao = sc.render.fps / (sc.render.fps_base or 1.0)
    fps_ra = fps_xin or fps_vao
    n, nx, n6 = xuat(arm, fps_vao, fps_ra, ra, action_xin, nghi_action)
    print("armature=%s xuong=%d khung=%d fps=%.4g (nguon %.4g) xuong_co_tinh_tien=%d -> %s"
          % (arm.name, nx, n, fps_ra, fps_vao, n6, ra))


def main():
    ma = 0
    try:
        chay()
    except Loi as e:
        print("LOI: %s" % e)
        ma = e.ma
    except Exception as e:  # noqa: BLE001
        import traceback
        traceback.print_exc()
        print("LOI: %s" % e)
        ma = 4
    print("OK" if ma == 0 else "LOI")
    sys.stdout.flush()
    os._exit(ma)


if __name__ == "__main__":
    main()
