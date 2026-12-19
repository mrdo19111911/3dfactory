# HƯỚNG DẪN NHẬP FILE XUẤT VÀO BLENDER / UNITY / UNREAL (XUAT-6.1)

Nói rõ trước: máy này CHỈ có Blender 5.3. **Unity và Unreal chưa kiểm trên động cơ**; mọi bước của hai động cơ đó
dựa trên tài liệu/hiểu biết chung, không phải đã chạy thật. Phần Blender đã kiểm bằng `kiem/blender_nhap.py`.

## 1. Sự thật của file xuất (lấy từ code)
- Bộ xuất "glb" (`xuong-xuat/src/bo_glb.rs`, ráp ở `rap.rs`) ghi glTF 2.0 nhị phân: 1 mesh (một primitive mỗi
  nhóm lưới), 1 skin, nút gạt = morph target, mỗi chuyển động = 1 animation. Bộ "vrm" (`xuong-vrm`) thêm phần mở rộng
  `VRMC_vrm` (meta, humanoid, expressions, lookAt) và `VRMC_springBone`.
- Hệ trục khoá (`vang/xuat/KHOA.md`): glTF = **mét, y lên, mặt nhìn +z**, quaternion (x,y,z,w); không đổi trục ở bộ xuất.
- Nút 0..B-1 = xương; nút `goc_chung` (nếu nhiều gốc); nút cuối = lưới. Không có scale (luôn 1).
- Người mặc định (`nguoi_k8.glb`): 54 xương, 36 030 đỉnh, 71 980 tam giác, cao 1,7468 m, 1 animation 16 khung,
  K = 8 xương/đỉnh (JOINTS ubyte). Số liệu trong `vang/xuat/nguoi_k8.npz`.
- Tên xương trong GLB là tên của khung (vd `goc`, `spine.001`, `upper_arm.L`, `thigh.R`). Tên VRM (`hips`,
  `leftUpperArm`...) chỉ nằm trong `VRMC_vrm.humanoid.humanBones` (trỏ chỉ số nút). Nếu xuất với `BangTen::Unity`,
  xương có tên VRM được đổi sang tên Unity Humanoid (`doi_ten.rs`).

## 2. Bảng trục / tỉ lệ / tên
| Mục | glTF (file) | Blender sau nhập | Unity | Unreal |
|---|---|---|---|---|
| Đơn vị | 1 = 1 m | 1 = 1 m (đo: cao 1,7468 m) | 1 = 1 m | 1 = 1 cm (nhân 100; chưa kiểm) |
| Trục lên | +y | +Z | +y | +Z |
| Mặt nhìn | +z | -Y (bộ nhập tự xoay) | +z (glTF sang Unity đảo x; chưa kiểm) | +X (chưa kiểm) |
| Quaternion | (x,y,z,w) | (w,x,y,z) tự đổi | (x,y,z,w) | (x,y,z,w) |
| Tên xương | tên khung / VRM trong humanoid | giữ tên khung | VRM: tên trong humanoid; Unity: bảng dưới | giữ tên trong file |

Bảng tên VRM → Unity Humanoid (`doi_ten.rs`, 55 xương): hầu hết giống nhau chỉ đổi hoa/thường kiểu Unity
(`hips`→`Hips`, `leftUpperArm`→`LeftUpperArm`, `leftToes`→`LeftToes`). Chỗ khác:
| VRM 1.0 | Unity |
|---|---|
| `leftIndexProximal` (tương tự Middle/Ring/Little, Intermediate, Distal; Right) | `Left Index Proximal` (có khoảng trắng) |
| `leftThumbMetacarpal` | `Left Thumb Proximal` |
| `leftThumbProximal` | `Left Thumb Intermediate` |
| `leftThumbDistal` | `Left Thumb Distal` |
Ngón cái khớp cách UniVRM chuyển 0.x↔1.0 theo comment trong code; **chưa đối chiếu trên Unity thật**.

## 3. Blender (đã kiểm một lần)
1. Mở Blender, File > Import > glTF 2.0 (.glb/.gltf), chọn file `.glb`.
2. Giữ mặc định nhập (Bone Dir: tự; Shading: Normals). Bộ nhập xoay y-lên sang Z-lên, đơn vị mét.
3. Kết quả: armature `khung` + mesh `nhan_vat` (con của armature) + Action `di_bo`. Blender cũng tạo thêm một lưới
   `Icosphere` làm hình hiển thị xương: bỏ qua, không phải nhân vật.
4. Nút gạt hiện ở Object Data > Shape Keys (người mặc định không có nút gạt: 0 shape key).
5. Phát animation: chọn armature, Timeline, bấm Play (Action đã gán sẵn).
6. Kiểm tự động: `python cau_hinh/chay_an_toan.py --gb 4 --min-free 0.7 --max-proc 2 --timeout 600 --log x.log -- -b --python xuong/kiem/blender_nhap.py -- <glb> [--thong-ke <json>]`.
   Dòng cuối `OK ...` = cao lệch <= 1 mm, số xương/shape key/action khớp; `LECH ...` = lệch.
7. Muốn xuất tiếp sang FBX cho Unreal: File > Export > FBX, Apply Scalings = FBX Units Scale, Forward -Z, Up Y
   (cài đặt khuyến nghị chung, chưa kiểm).
Kết quả thật trên `vang/xuat/nguoi_k8.glb`: 54 xương, 0 shape key, 1 action, cao 1,7468134 m so với 1,7468134 m trong file.

## 4. Unity (chưa kiểm trên động cơ)
1. Unity không nhập glTF sẵn. Mở Package Manager, cài gói glTFast (tên gói `com.unity.cloud.gltfast`)
   hoặc UnityGLTF; để dùng `.vrm` thì cài UniVRM (bản VRM 1.0).
2. Kéo file `.glb` vào Assets. glTFast tạo prefab/asset; kiểm Inspector có mesh Skinned + Animation Clip.
3. Với `.vrm`: UniVRM tự nhận `VRMC_vrm.humanoid` rồi tạo Avatar Humanoid; kiểm Rig > Avatar Configure thấy đủ
   15 xương bắt buộc (hips, spine, head, 4 chi trên, 4 chi dưới, 2 bàn tay, 2 bàn chân).
4. Với `.glb` thường muốn Humanoid: xuất lại với `BangTen::Unity` (tên xương sang tên Unity), vào Import Settings,
   Rig > Animation Type = Humanoid, bấm Apply.
5. Kiểm tỉ lệ: Scale Factor = 1, cao mặc định phải ~1,75 m.
6. Mặt nhìn: glTF là +z; nếu nhân vật quay lưng, xoay gốc 180 độ quanh y (hoặc bật tuỳ chọn đảo trục của gói).
7. Kiểm nút gạt (nếu có) ở SkinnedMeshRenderer > BlendShapes; tên nút = `targetNames` trong `extras` của mesh.
8. Kiểm lò xo tóc/áo: UniVRM đọc `VRMC_springBone`; không có Unity nên chưa biết chuỗi có chạy đúng không.

## 5. Unreal (chưa kiểm trên động cơ)
1. UE không nhập `.glb` skinned mesh ổn định ở mọi bản. Đường chắc chắn nhất (chưa kiểm): nhập `.glb` vào Blender
   (mục 3), xuất FBX (bước 7 mục 3), rồi nhập FBX vào UE.
2. Content Browser > Import, chọn `.fbx`, mục Skeletal Mesh bật Import Skeletal Mesh, Import Animations.
3. Chọn Skeleton: Create New nếu chưa có; bật Import Morph Targets nếu nhân vật có nút gạt.
4. Đơn vị: UE là cm, kiểm cao ~175 cm sau nhập; nếu ra 1,75 thì nhập sai tỉ lệ (đặt Import Uniform Scale = 100).
5. Trục: UE là Z lên, mặt +X; kiểm nhân vật nhìn đúng hướng, nếu không xoay gốc 90 độ quanh Z.
6. Tên xương giữ nguyên tên khung (`spine.001`...); retarget sang mannequin UE qua IK Retargeter, tự khớp tay.
7. Nếu bản UE có Interchange glTF Importer (bật plugin, nhập thẳng `.glb`), thử trước; chưa biết skin/morph có đủ.
8. Có `VRMC_vrm` thì UE bỏ qua phần mở rộng; cần VRM trong UE phải dùng plugin ngoài (không có trong dự án).

## 6. Việc chưa kiểm
- Toàn bộ mục 4 và 5; cột Unity/Unreal ở bảng mục 2 (trừ đơn vị mét của glTF).
- Nhập `.vrm` do `xuong-vrm` ghi vào Blender (có addon VRM) hoặc UniVRM: chưa chạy.
- Chỉ kiểm Blender trên `nguoi_k8.glb`; chưa kiểm ca có nút gạt, ca K > 8, ca xương phụ (`nguoi_phu.glb`).

## 7. VRM và số xương mỗi đỉnh
- VRM chỉ chứa 4 xương/đỉnh, nên bộ `vrm` in cảnh báo (số đỉnh bị cắt, phần trọng số bỏ lớn nhất và trung bình của lần xuất đó).
- Số lệch lưới đo trên Antonia + xương phụ #14, 17 tư thế tĩnh, cắt bằng `xuong_da::cat_k` (có khớp lại trọng số, cách VRM đang dùng): k=4 tới 2,59 mm; k=5 0,83 mm; k=6 0,18 mm. Trên 16 khung đi bộ: k=4 lệch 0,63 mm (54 xương) và 1,39 mm (174 xương). Cắt thường không khớp lại (không dùng) lệch tới 6,67 mm.
- Cần chính xác (đặc biệt tư thế ngồi xổm) thì xuất GLB thường (mặc định k=6), đừng dùng VRM.
- File VRM lưu lưới ở tư thế A nhưng nút nghỉ ở chữ T (IBM giữ nguyên): Blender hiển thị bind ở A, three.js/Unity hiển thị T.
- Chưa kiểm bằng three-vrm/UniVRM.
- Người có xương phụ (`_xoan<k>`/`_sua<k>`/`_khop<k>`) mà thiếu `ghi_chu["xuong_phu"]` bị CHẶN xuất VRM: lỗi `LoiXuat::ThieuGhiXuongPhu` (nêu số xương phụ + tên mẫu), vì thiếu ghi làm lưới vai/khuỷu gãy bậc ~52 mm.
- Ghi có nhưng hỏng, hoặc bỏ sót xương phụ của khung → `LoiXuat::GhiXuongPhuHong`; không bao giờ âm thầm quay về dời cứng. Cách sửa: truyền nhân vật đã qua `xuong_phu::chuoi::them_chuoi` (mang sẵn ghi) vào gói xuất. Người 54 xương không có xương phụ thì xuất bình thường.
