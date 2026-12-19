# Golden BVH (DONG-6.2): `bvh_<ca>.npz` + `bvh_<ca>.bvh`

Sinh bằng `xuong/vang_py/sinh_dong_bvh.py` (định nghĩa ca + ghi BVH ở `_sinh_dong_bvh_tep.py`), Blender nền:
```
python cau_hinh/chay_an_toan.py --gb 2 --min-free 0.5 --max-proc 2 --timeout 600 --log xuong/vang/dong/bvh_sinh.log -- -b --python xuong/vang_py/sinh_dong_bvh.py
```
File BVH do script tự sinh (hạt numpy cố định, góc đều ±60°, 15 % ô góc lớn ±179°, gốc lệch ±20 cm), rồi nhập bằng
`bpy.ops.import_anim.bvh(target='ARMATURE', global_scale=0.01, frame_start=1, use_fps_scale=False,
rotate_mode='NATIVE', axis_forward, axis_up)`. Vị trí = `C @ (armature.matrix_world @ pbone.head)` mỗi khung.

| Ca | Khớp | Khung | Thứ tự xoay | Ghi chú |
|---|---|---|---|---|
| `nguoi_zxy` | 22 | 20 | ZXY | y lên, `axis_forward='-Z'`, `axis_up='Y'` |
| `nguoi_yxz` | 22 | 25 | YXZ | y lên, như trên, 24 fps |
| `nho_xyz` | 4 | 12 | XYZ | ROOT: kênh vị trí SAU kênh xoay; khớp `A` OFFSET 0; 60 fps |
| `zlen_zyx` | 22 | 15 | ZYX | file z lên, `axis_forward='Y'`, `axis_up='Z'` → Rust `DoiTruc::ZLenSangYLen` |

## Khoá (`_truc` = "gltf")
- `vao.tep_bvh` (chuỗi): tên file BVH cùng thư mục.
- `vao.axis_forward`, `vao.axis_up`, `vao.rotate_mode` (chuỗi): tham số nhập Blender.
- `vao.global_scale` (1,), `vao.don_vi_m` (1,): 0,01 (file cm → mét).
- `vao.truc` (chuỗi): `giu_nguyen` | `z_len_sang_y_len` (tham số `DoiTruc` phía Rust).
- `ra.ten_xuong` (B,): tên xương theo thứ tự khớp trong file BVH.
- `ra.vi_tri` (F, B, 3) float64: đầu xương thế giới, mét, hệ glTF (sau C: (x, y, z) → (x, z, −y)).
- `ra.fps` (1,) = 1 / Frame Time; `ra.so_khung` (1,).
- `_mo_ta`: lệnh, ngày, `blender` (phiên bản), `tep_nguon` = sha256/md5 của file .bvh và hai script.

Test: `cargo test -p xuong-dong-nhap --test bvh_sang_cd` (`so_golden_blender`, ngưỡng 0,1 mm).
