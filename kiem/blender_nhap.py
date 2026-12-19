"""XUAT-6.2: nhập GLB vào Blender, đo rồi so với thống kê xuất. Dòng cuối stdout: `OK ...` hoặc `LECH ...`.

Cách gọi (chạy từ D:\\single-person-v4):
    blender -b --python xuong/kiem/blender_nhap.py -- <glb> [--thong-ke <json>] [--dung-sai-mm 1.0]

Đối chiếu: mặc định tự đọc "đáp án" từ chính GLB (skin.joints, số target, số animation, min/max POSITION trục y).
Nếu có --thong-ke <json> thì khoá trong json đè lên: so_xuong, so_hinh, so_hoat_anh, chieu_cao_m (mét).
Chiều cao đo trên đỉnh lưới thế giới sau nhập (trục Z của Blender = y của glTF), đơn vị mét.
Mã thoát: 0 = OK, 1 = LECH, 2 = lỗi đầu vào/nhập.
"""
import json
import struct
import sys


def doc_tham_so(argv):
    ds = argv[argv.index("--") + 1:] if "--" in argv else []
    kq = {"glb": None, "thong_ke": None, "dung_sai_mm": 1.0}
    i = 0
    while i < len(ds):
        if ds[i] == "--thong-ke":
            kq["thong_ke"] = ds[i + 1]
            i += 2
        elif ds[i] == "--dung-sai-mm":
            kq["dung_sai_mm"] = float(ds[i + 1])
            i += 2
        else:
            kq["glb"] = ds[i]
            i += 1
    return kq


def doc_json_glb(duong_dan):
    """Đọc khối JSON của GLB (chỉ phần đầu tệp, không nạp bộ đệm nhị phân)."""
    with open(duong_dan, "rb") as f:
        dau = f.read(20)
        if dau[:4] != b"glTF":
            raise ValueError("không phải GLB (thiếu magic glTF)")
        dai, loai = struct.unpack("<II", dau[12:20])
        if loai != 0x4E4F534A:
            raise ValueError("khối đầu không phải JSON")
        return json.loads(f.read(dai).decode("utf-8"))


def dap_an_tu_glb(g):
    """Số xương / shape key / action / chiều cao (m) suy từ JSON glTF."""
    so_xuong = max((len(s["joints"]) for s in g.get("skins", [])), default=0)
    mesh = g.get("meshes", [{}])[0]
    prim = mesh.get("primitives", [{}])[0]
    so_hinh = len(prim.get("targets", []))
    cao = None
    if "POSITION" in prim.get("attributes", {}):
        a = g["accessors"][prim["attributes"]["POSITION"]]
        if "min" in a and "max" in a:
            cao = a["max"][1] - a["min"][1]
    return {"so_xuong": so_xuong, "so_hinh": so_hinh, "so_hoat_anh": len(g.get("animations", [])), "chieu_cao_m": cao}


def do_trong_blender(duong_dan):
    import bpy
    from mathutils import Vector

    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=duong_dan)
    moi = list(bpy.data.objects)
    # Bộ nhập glTF tạo thêm một lưới "Icosphere" làm hình hiển thị xương (custom_shape): không phải lưới nhân vật.
    hinh_xuong = {pb.custom_shape for o in moi if o.type == "ARMATURE" for pb in o.pose.bones if pb.custom_shape}
    moi = [o for o in moi if o not in hinh_xuong]
    so_xuong = sum(len(o.data.bones) for o in moi if o.type == "ARMATURE")
    so_hinh = 0
    z_min, z_max = float("inf"), float("-inf")
    for o in moi:
        if o.type != "MESH":
            continue
        k = o.data.shape_keys
        if k:
            so_hinh = max(so_hinh, len(k.key_blocks) - 1)  # bỏ khoá Basis
        mw = o.matrix_world
        for v in o.data.vertices:
            z = (mw @ Vector(v.co)).z
            z_min, z_max = min(z_min, z), max(z_max, z)
    cao = z_max - z_min if z_max >= z_min else None
    return {"so_xuong": so_xuong, "so_hinh": so_hinh, "so_hoat_anh": len(bpy.data.actions), "chieu_cao_m": cao}  # nhập không đổi action nào có sẵn


def so_sanh(do, dap_an, dung_sai_mm):
    """Trả danh sách chỗ lệch (rỗng = OK)."""
    lech = []
    for k in ("so_xuong", "so_hinh", "so_hoat_anh"):
        if do[k] != dap_an[k]:
            lech.append(f"{k}: Blender {do[k]} != xuất {dap_an[k]}")
    if dap_an["chieu_cao_m"] is None or do["chieu_cao_m"] is None:
        lech.append("chieu_cao_m: thiếu số đo")
    else:
        d = abs(do["chieu_cao_m"] - dap_an["chieu_cao_m"]) * 1000.0
        if d > dung_sai_mm:
            lech.append(f"chieu_cao: lệch {d:.3f} mm > {dung_sai_mm} mm")
    return lech


def chay():
    ts = doc_tham_so(sys.argv)
    if not ts["glb"]:
        print("LOI thiếu đường dẫn GLB")
        return 2
    try:
        dap_an = dap_an_tu_glb(doc_json_glb(ts["glb"]))
        if ts["thong_ke"]:
            with open(ts["thong_ke"], encoding="utf-8") as f:
                dap_an.update({k: v for k, v in json.load(f).items() if k in dap_an})
        do = do_trong_blender(ts["glb"])
    except Exception as e:  # noqa: BLE001 — báo mọi lỗi nhập
        print(f"LOI {type(e).__name__}: {e}")
        return 2
    print("DO", json.dumps({"blender": do, "xuat": dap_an}, ensure_ascii=False))
    lech = so_sanh(do, dap_an, ts["dung_sai_mm"])
    if lech:
        print("LECH " + "; ".join(lech))
        return 1
    print(f"OK cao={do['chieu_cao_m']:.4f} m xuong={do['so_xuong']} hinh={do['so_hinh']} action={do['so_hoat_anh']}")
    return 0


if __name__ == "__main__":
    ma = chay()
    sys.stdout.flush()
    sys.exit(ma)
