# Nghiên cứu hai repo của BCM98: XCE-Engine-Public và AST-Public (2026-12-19)

## Tóm tắt bằng lời đời thường

1. Hai kho mã này do cùng một người (BCM98) đăng, cùng ngày 15/12/2026. Cả hai đều là bản thử nghiệm sớm, giấy phép cho dùng tự do. Chưa ai góp ý hay báo lỗi.
2. **XCE** là "xưởng làm nhân vật tiên hiệp" tự động. Gõ một lệnh là ra một nhân vật mặc áo choàng, có bộ xương, có 4 động tác (đứng thở, cúi chào, đi, ngoái nhìn), kèm ảnh xem trước.
3. Nhưng thân người của XCE được ghép từ những ống tròn nối nhau, như nặn đất sét quanh lõi dây. Chỉ đầu và cổ lấy từ mẫu người thật của MakeHuman. Không có thanh kéo chỉnh dáng người như app của ta. Về độ đẹp và độ linh hoạt của nhân vật, app ta đã đi xa hơn nhiều.
4. **AST** không dựng nhân vật. Nó tự giới thiệu là "hộp đồ nghề cho trợ lý AI", nhưng bên trong không gọi AI nào. Việc thật của nó là soi ảnh, soi tệp 3D, kiểm động tác, rồi ghi biên bản, giống một "phòng kiểm hàng". Nhánh mới nhất có thêm trình dựng một bản đồ phong cảnh rộng 512 m có hồ sen.
5. Hai kho không gọi lẫn nhau. Chúng chỉ dùng chung bộ cập nhật phần mềm và cùng cách đóng gói. Nên đọc XCE trước vì gần việc của ta hơn, AST đọc sau.
6. Thứ đáng học nhất là cách họ **kiểm tra**. Họ đo khe hở giữa áo và da ở 5 tư thế, khe dưới 1 mm là báo lỗi. Họ chụp nhân vật từ 4 hướng, mỗi món tô một màu riêng, để bắt chỗ da lòi qua áo. Họ cũng kiểm xem động tác trong tệp xuất có thật sự chuyển động không.
7. Về **đặt tóc**, họ có một mẹo nhỏ: cắt một "mũ da đầu" theo đường chân tóc vẽ bằng công thức (cao hơn mắt một khoảng, vòng dần ra trán), rồi phủ màu tóc. Kể cả khi tóc thưa, da đầu vẫn không lộ ra. Ta làm được trong khoảng 1 ngày.
8. Về **da**, nhánh mới tô bản đồ da theo vùng bằng công thức, không cần ảnh chụp: má hồng hơn, mũi bóng hơn, môi đỏ hơn. Cách này hợp với mục "da có ảnh" mà app ta còn thiếu.
9. Về **ánh sáng, da và tóc**, họ không có gì hơn ta. Họ dùng cách tô bóng kiểu cũ, không có ánh sáng xuyên vào da, không có kiểu bóng riêng cho tóc.
10. Về **xuất tệp**, họ không xuất VRM và không có lò xo tóc trong tệp. Chỉ bộ kiểm tệp xuất là đáng học.
11. Về **an toàn**, không thấy mã độc, không thấy gửi dữ liệu ra ngoài, không thấy khoá bí mật. Lần tải nào cũng hỏi người dùng trước và so "dấu vân tay" của tệp. Bộ cài Windows của họ chưa ký và chưa được thử trên máy thật, nên tôi không tải và không chạy.
12. **Cờ đỏ**: không thấy MB-Lab, không thấy tệp của Epic, không thấy nhân vật vị thành niên (mọi chỗ đều ghi "người trưởng thành"). **Cờ vàng**: bản cũ có đường cắt mặt từ ảnh người thật rồi dán vào nhân vật; có một tệp giấy phép GPL nằm lạc chỗ; nguồn của mẫu đầu mới chỉ do họ tự khai.
13. **Đề xuất** mượn 3 thứ trước, tổng khoảng 5–7 ngày công: bộ đo khe áo và da ở nhiều tư thế, mũ da đầu theo đường chân tóc, bản đồ da theo vùng.

---

## 1. Phạm vi và cách làm

- **Đã tải** về `xuong/ngoai/xce_engine/tai_ve/`. Chi tiết commit, mã băm và phần cố ý không tải có trong `xuong/ngoai/xce_engine/NGUON.md`.
  - XCE: main `2970a81` (2026-12-18), đủ 25 nhánh, 37 commit. Có thêm bản chụp nhánh mới nhất `feature/xce-art-master-high-20261219` @ `d47f6eb`.
  - AST: main `52a0a52` (2026-12-16), đủ 18 nhánh, 36 commit. Có thêm bản chụp nhánh `feat/ast-unity-scene-512` @ `c17778c`.
- **Không tải** bộ cài .exe/.zip của cả hai repo, vì là tệp thực thi chưa ký và không cần cho việc đọc mã.
- **Không chạy** bất kỳ mã nào của repo, kể cả cài phụ thuộc, dựng hay test. Chỉ đọc bằng git, grep, sed. Hai tệp `.npz` được đọc bằng script riêng với `python -I` và `allow_pickle=False`.
- **Ghi chú chi tiết** của 8 lượt đọc nằm trong `xuong/ngoai/xce_engine/ghi_chu/1..8_*.md`. Báo cáo này là bản tổng hợp. Agent chính đã tự đọc lại các dòng then chốt (mục 7).
- **Nhãn**: [đọc từ mã] là đã thấy trong tệp; [suy đoán] là suy luận; [chưa kiểm] là chưa xác minh được.
- **Quy ước đường dẫn**: `X:` là đường dẫn trong repo XCE main, `XB:` trong bản chụp nhánh XCE mới, `A:` trong AST main, `AB:` trong bản chụp nhánh AST mới.

## 2. XCE-Engine-Public: phần kỹ thuật

### 2.1 Thông tin chung
- **Mục đích**: "Xianxia Character Engine" 4.3 preview, sinh tự động nhân vật 3D cho game tiên hiệp. Đầu ra gồm GLB có skin và animation, ảnh xem trước, gói giao nhận (ZIP) và các tệp băm SHA256SUMS. [đọc từ mã]
- **Tác giả**: một mình BCM98, 37 commit trong 5 ngày (15–19/12/2026). Có 25 nhánh, phần lớn là `qa/*`, `release/*`, `feature/*`. Không có issue hay PR nào. Có 8 sao, 3 fork. [đọc từ mã + GitHub API]
  - Nhịp commit dày, nhiều nhánh "QA candidate", mô tả máy móc. [suy đoán] Có thể phần lớn do agent AI viết.
- **Công nghệ**: Python 3.12, NumPy, SciPy, OpenCV-contrib, ModernGL/glcontext (kết xuất xem trước), Pillow, Pydantic.
  - Godot 4.7.2 dùng để kiểm nhập GLB (tuỳ chọn). Blender 5.3.1 tuỳ chọn ở nhánh mới. Three.js r187 cho trình xem web.
  - Mã: Apache-2.0. Đầu MPFB: CC0.
- **Bản đồ thư mục** [đọc từ mã]:
  - `X:scripts/premium41/`: lõi hình học 3D, gồm `forms, mesh, cloth, hair_sweep, scalp_clip, realhuman, rig_tiers, motion, gait, retarget, render, ocular, anatomy, produce41…`.
  - `X:scripts/`: dòng ảnh 2D cũ (`reference.py, art_transfer.py, pair31.py, segment.py…`) và `audit_robe_walk.py`.
  - `X:src/xce/`: CLI `xce`, hợp đồng dữ liệu, workflow, giao nhận.
  - `X:distribution/`: launcher cục bộ, cài đặt, cập nhật, đóng gói Windows/macOS.
  - `X:adapters/`: Godot, Unity 6, web (Three.js); nhánh mới thêm Blender.
  - `X:recipes/`: công thức JSON và `real-human/{female,male}.npz`.
  - Ngoài ra: `docs/v42, v43`, `tests/`, `studio/`.

### 2.2 Luồng dữ liệu
- **`xce produce`** chạy tiến trình con `flow_g02.py`, đi theo chuỗi geometry → master → handoff → sprites.
  - Khoá cache băm toàn bộ mã nguồn (`X:scripts/flow_g02.py:225-267`).
  - Master có SHA256SUMS và pin (`X:scripts/premium41/master.py:173-199`). Cổng tái lập ở `src/xce/reproducibility.py:19-33`. [đọc từ mã]
- **`xce master3d`**, theo `X:scripts/produce41.py:121-254`:
  1. dựng hình;
  2. tạo animation;
  3. chỉnh váy theo bước đi;
  4. kiểm chân chạm đất;
  5. ghi GLB;
  6. Godot headless nhập thử (tiến trình con, timeout 60 s);
  7. SHA256SUMS. [đọc từ mã]
- **Ngưỡng kiểm**:
  - vòng lặp clip ≤ 1e-5;
  - trôi, xuyên và đường nối ≤ 1 mm (`X:scripts/produce41.py:203-217`). [đọc từ mã]

### 2.3 Thuật toán chính
**Thân và đầu**
- **Thân, tay, chân, áo, tóc** đều là mặt quét (loft) qua các vòng elip.
  - Mã ở `X:scripts/premium41/mesh.py:25-39` và `forms.py:113-449`.
  - Bàn tay gồm 1 khối trứng làm lòng bàn tay và 5 khối trứng làm ngón (`forms.py:404-421`). [đọc từ mã]
- **Chỉ đầu và cổ** của hai profile `real-*` là lấy từ MPFB2 `base.obj` (nhóm body 19.158 đỉnh), áp morph "adult", rồi cắt từ cổ trở lên (`X:scripts/premium41/rebuild_licensed_arrays.py:30-50`). [đọc từ mã]
  - Nữ: 4.436 đỉnh, 8.436 tam giác. Nam: 4.367 đỉnh, 8.308 tam giác.
  - Mã băm khớp manifest. Không có cạnh phi đa tạp.
- **Màu da nền** không phải ảnh chụp. Mỗi tam giác được tô màu Gauss theo vùng má, môi, mày rồi vẽ lên UV 768² (`rebuild_licensed_arrays.py:78-98`). [đọc từ mã]
- **Không có morph target.** Chỉ có vài hệ số "Edit" như cơ thể, gió, tay 0,94–1,06, vóc 0,9–1,1, độ dài tóc (`X:scripts/premium41/master.py:41-113`). [đọc từ mã]

**Xương và trọng số**
- **Trọng số skin** gán theo chiều cao, tối đa 2 xương mỗi đỉnh (`mesh.py:72-83`). [đọc từ mã]
- **Xương**: 20 khớp đặt tên riêng, không theo VRM hay Mixamo, không có vai, ngón chân, mắt (`forms.py:138-153`).
  - Bind không xoay. Mặt nhìn về +Z.
  - "Tier 256" là 20 xương gốc + 20 xương ngón + các xương neo, lấy mẫu điểm xa nhất cho 18 vùng. 65% trọng số được chuyển sang neo (`X:scripts/premium41/rig_tiers.py:53-145`). [đọc từ mã]

**Chuyển động**
- **Animation**: 4 clip, 24 fps, tạo thủ tục bằng sin/cos (`motion.py:25-76`).
  - Lò xo tóc và áo được bake ở 96 Hz.
  - Bước đi dùng IK 2 xương, dậm tại chỗ (`gait.py:35-130`). Mỗi chu kỳ chỉ tiến 2–20 cm (`locomotion.py:12-13`).
  - Retarget chỉ chạy giữa các nhân vật XCE cùng cấu trúc (`retarget.py:156-231`). [đọc từ mã]

**Bộ ghi GLB** (tự viết bằng `struct`, `X:scripts/premium41/mesh.py:155-332`) [đọc từ mã]
- Dữ liệu ghi:
  - 1 skin; inverse bind matrix chỉ có tịnh tiến;
  - chỉ mục uint32, JOINTS uint16, WEIGHTS float32;
  - animation quaternion LINEAR.
- Vật liệu:
  - PBR có roughness theo vật liệu (da 0,58);
  - `baseColorFactor = rgb^2,2`;
  - mọi vật liệu `doubleSided`.
- Không có: VRM, KHR extension, TANGENT.
- Trọng số không được chuẩn hoá lúc ghi; `qa()` chỉ kiểm (`:115-152`).
- Ghi bằng mode `"xb"`, tức không ghi đè. Tôi đã tự đọc phần header 12+8 byte ở `:316-332`.

**Chống xuyên váy** (`X:scripts/premium41/cloth.py:122-212`, đã tự đọc lại) [đọc từ mã]
- Phạm vi hẹp: chỉ áp cho phần váy thấp hơn 0,55 × chiều cao, chỉ so với 2 chân, chỉ ở pose Walk.
- Cách làm:
  1. Lấy mẫu chân đã skin theo nhiều khung.
  2. Bắn tia ngang từ tâm từng lát cắt ra, lập "trường thiếu hụt" 64 lát × 96 hướng.
  3. Lọc cực đại (`maximum_filter`) rồi làm mờ Gauss.
  4. Đẩy vải ra theo chiều ngang, tối đa 12 cm, lặp tối đa 5 vòng.
- Đích là khe hở 4 mm. Nếu vẫn xuyên quá 0,5 mm thì quăng lỗi và không lưu gì.

**Kiểm xuyên bằng kết xuất** (`X:scripts/audit_robe_walk.py:25-67, 207-274`) [đọc từ mã]
- Vẽ mỗi món một mã màu (ID), kèm độ sâu 16-bit, từ 4 hướng.
- Pixel da nằm trước áo là xuyên. Có "nắp" bịt lỗ ở gấu áo để không bị báo nhầm.

**Tóc** [đọc từ mã]
- 11 lọn, mỗi lọn là ống elip quét theo đường PCHIP (`hair_sweep.py:17-43`).
- Bám vào xương Head, HairRoot, HairTip (`forms.py:245-252`).
- Va chạm chỉ tính với 2 quả cầu; HairRoot xoay tối đa 42° (`motion.py:119-149`).

**Mũ da đầu theo đường chân tóc** (đã tự đọc lại) [đọc từ mã]
- Đường chân tóc tính bằng công thức `hairline = eye_y − 0,050 + 0,095·front^0,65 + 0,005·sin(48x + 0,65)`, trong đó `front = clip((z + 0,028)/0,090, 0, 1)` (`X:scripts/premium41/realhuman.py:84-87`).
- Hàm `clip_scalp` (`X:scripts/premium41/scalp_clip.py:4-48`) cắt lưới theo mức 0 của một trường vô hướng trên đỉnh:
  - nội suy tuyến tính trên cạnh;
  - đỉnh cắt dùng chung giữa hai tam giác kề nhau, nên mép không bị nứt;
  - bỏ các tam giác suy biến.
- Mũ sau đó được đẩy ra ngoài 1,5 mm theo pháp tuyến và tô texture tóc thủ tục. Không dùng alpha (`realhuman.py:88-93`).

**Mắt, tô bóng xem trước, kiểm hình học** [đọc từ mã]
- **Mắt**: texture mống mắt thủ tục (`ocular.py:20-46`).
- **Tô bóng xem trước** (`render.py`):
  - ModernGL GL3.3, chiếu trực giao, skin tối đa 256 ma trận;
  - Lambert + 3 đèn key/fill/rim + Blinn;
  - không đổ bóng, không tone map, không SSS.
- **Kiểm hình học**: `anatomy.py:85-148` (bend probe, topology); `geometry_snapshot.py:10-115` (định dạng nhị phân an toàn).

**Dòng ảnh 2D cũ, chỉ profile `female` cũ dùng** [đọc từ mã]
- Dò 478 mốc mặt bằng MediaPipe FaceLandmarker (`X:scripts/reference.py:133-150`).
- Cắt mảnh mặt từ ảnh nguồn, lưu thành `art/face.png` (`:310-379`, lưu ở `:358`).
- Ghép bằng affine 3 điểm (`X:scripts/art_transfer.py`, `pair31.py:199-267`).
- Các profile `real-*` mới không dùng dòng này.
- Phần dở dang: requirements thiếu `mediapipe`/`pymatting`; thiếu tệp recipe, research và test tương ứng. [đọc từ mã]

### 2.4 Nhánh mới `feature/xce-art-master-high` (d47f6eb, chưa gộp main)
Nhánh hơn main 5 commit trong ngày 19/12, sửa 81 tệp (+6.272 / −348 dòng). [đọc từ mã]

**Danh tính nhân vật**
- 3 preset trưởng thành: jade-scholar, ember-guard, mist-wanderer.
- Mỗi preset có bộ tỷ lệ thân (`XB:scripts/premium41/identity_body.py:11-15`) và 7 tham số mặt.
- Mặt được biến dạng bằng các dải Gauss theo độ cao so với mắt, nhân thêm cổng smoothstep (`identity_face.py:49-77`).
- Pháp tuyến được tính lại có weld ở đường may UV (`:83-97`).

**Sửa độ vừa áo** (commit afd4ee4)
- Thân và áo dùng chung một bộ "mỏ neo" `torso_binding`, nên không còn lệch khi skin.
- Tay áo lùi ra theo `cuff_z`.
- Có test hồi quy (`XB:tests/regression/test_identity_body_fit.py:37-85`):
  - bắn tia +Z hoặc ngang từ vải vào da đã skin;
  - chạy ở 5 khung pose (Idle, Walk ×2, Bow ×2), cho 4 danh tính × 2 giới;
  - khe phải > 1 mm.

**Da thủ tục trên UV thật** (`XB:scripts/premium41/uv_skin_art.py:14-127`)
1. Rasterize vị trí 3D vào ảnh UV (`:82-111`). Có kiểm UV chồng lấn.
2. Cộng các vùng Gauss quanh mũi, má, trán, thái dương, miệng, mi, mày, đã chuẩn hoá theo khoảng cách hai mắt.
3. Từ đó suy ra độ nhám: `rough = clip(0,527 − 0,139·mũi − 0,061·trán + 0,037·má …, 0,34, 0,62)` (`:39`).
4. Suy ra màu nền và độ lệch RGB theo vùng (`:40-50`).
5. Lấp viền 8 px.
6. Ghi ORM: R = 255, G = roughness, B = 0.
7. Tạo normal vi mô từ nhiễu Gauss, seed cố định.

**Tangent** (`XB:scripts/premium41/surface_maps.py:32-110`)
- Tính theo diện tích tam giác, rồi Gram-Schmidt.
- Nhân đôi đỉnh nằm trên ranh của chart UV đối gương.
- Chính tác giả ghi rõ cách này "không thay MikkTSpace".

**Tạc mặt tự nhiên** (`XB:scripts/premium41/realism_face.py`)
- Các chuông Gauss biên độ vài mm.
- Tìm khe mở mắt bằng raster độ sâu cộng label liên thông (`:28-76`).
- Cổng an toàn: tỷ lệ diện tích mỗi tam giác ∈ [0,27; 4] và pháp tuyến không đảo chiều (`face_controls.py:138-145`).

**Blender, chỉ chạy được trong Cycles** (`XB:adapters/blender/xce_optics_and_groom.py`)
- SSS weight 0,11, radius (1; 0,46; 0,29), scale 1,3 mm (`:72-83`).
- Giác mạc 2 lớp, IOR 1,376 (`:164-241`).
- Tóc mái siêu nhỏ: tối đa 230 sợi dọc mép mũ da đầu (`:302-362`).
- Lông mày: 48 sợi mỗi bên, bắn tia dán xuống da (`:265-299`).
- Phần này không xuất ra GLB.

**Dữ liệu đầu nữ mật độ cao** (nạp ở `art_master.py:64-67`)
- `XB:recipes/art-masters/female_CC0_artist_L1.npz`: 22.481 đỉnh, 29.230 tam giác.
- `…_L2.npz`: 74.174 đỉnh, 116.044 tam giác.
- Mỗi tệp có UV và 2 mắt riêng (mỗi mắt 578 đỉnh). Đã chuẩn hoá theo chiều cao 1,7 m.
- Nguồn khai trong JSON: Blender Studio Human Base Meshes 1.4.1, giấy phép CC0. [chưa kiểm nguồn thật]

**Các tiện ích khác**
- **Kiểm GLB bằng Khronos glTF-Validator** chạy offline (`XB:scripts/premium41/gltf_validator.py:15-168`):
  - người dùng tự đưa tệp tgz;
  - tệp được ghim kích thước và sha256;
  - chạy bằng `node --permission`, môi trường rỗng, timeout 30 s.
- **`external_asset_policy.py:18-27`**: chỉ nhận ảnh tải tay từ Poly Haven, ambientCG, CGBookcase, ShareTextures; có manifest bắt buộc và kiểm hash.
- Bản thân nhánh ghi trạng thái `ART_REVIEW_REQUIRED`, Windows `NOT_TESTED`.

### 2.5 Kiểm kê tài sản
| Tài sản | Định dạng | Số lượng / dung lượng | Nguồn, giấy phép |
|---|---|---|---|
| Đầu + cổ nữ/nam (main) | `.npz`, 7 khoá | 2 tệp; 174.343 B và 170.073 B | MPFB2 CC0, ghim commit `2323214…`. Texture nền do XCE tô nên là Apache-2.0 (`X:recipes/real-human/manifest.json:3-4`) |
| Đầu nữ L1/L2 (nhánh) | `.npz`, 12 khoá | 631.818 B và 2.253.954 B | Tự khai là Blender Studio CC0 [chưa kiểm] |
| Icon, ảnh README | ico, icns, png, webp | 7 tệp, khoảng 520 KB | của tác giả |
| Ảnh mẫu, fixture CI (nhánh `qa/*`) | zip | 4 tệp, 2,3–5,5 MB | sinh ra, có ghim hash |
| Thân, áo, tóc, animation, texture mắt và tóc | sinh bằng mã lúc chạy | không | Apache-2.0 |

Không có tệp .exe, .dll, .so, .pyd hay model AI nào nằm trong repo. `.gitignore` chặn `*.task`/`*.tflite`. [đọc từ mã]

### 2.6 Cách chạy, test, tài liệu
- **Cách chạy** theo tài liệu [chưa kiểm, không chạy]: Python 3.12 + `requirements`, rồi `xce doctor`, `xce produce`, `xce master3d`, `xce workflow-standard`, `xce review-animation`. Thêm Godot nếu muốn kiểm nhập. Bản cài sẵn dùng launcher trình duyệt cục bộ.
- **Test**: khoảng 2.488 dòng (12 tệp unit/integration với khoảng 60 hàm, cùng 8 tệp regression).
  - `reports/TEST_RESULTS.json` rỗng, thực chất chỉ là đầu vào cho catalog.
  - Tôi không chạy test nên không biết test có qua hay không. [đọc từ mã]
- **Tài liệu**: `docs/v42`, `docs/v43`, viết song ngữ Việt/Anh, có hướng dẫn riêng cho agent AI. Chưa có issue hay PR nào.

### 2.7 Phân phối và bảo mật (tóm tắt ghi chú 6)
**Mạng và tải tệp**
- Không có telemetry. Mọi lệnh `fetch` trong trang web chỉ gọi về máy chủ cục bộ. [đọc từ mã]
- Mọi lần tải (wheel PyPI, Godot 4.7.2, Blender 5.3.1) đều theo một quy trình [đọc từ mã]:
  - ghim URL, kích thước và SHA-256;
  - người dùng đồng ý qua một "kế hoạch" dùng một lần, hết hạn sau 300 s (`X:distribution/vendor_bootstrap.py:169-250`, `tools43.py:148-160`, `public43/factory.py:213-292`);
  - chống path traversal khi giải nén ZIP.
- Không có khoá ghi cứng: grep cả lịch sử cho `sk-`, `ghp_`, `AKIA`, `PRIVATE KEY`… đều ra 0. [đọc từ mã]

**Launcher cục bộ** (`X:distribution/launcher42.py`) [đọc từ mã]
- Nghe ở `127.0.0.1`, cổng ngẫu nhiên (`:374`, đã tự đọc).
- Có token 32 byte trong đường dẫn (`:244`).
- Kiểm Host và Origin (`:288, 336-342`), bắt buộc header `X-XCE`.
- Chỉ phục vụ tệp trong danh sách trắng, có CSP.

**Tự cập nhật** [đọc từ mã]
- Kiểm chữ ký RSA-3072 kỹ (`release_trust.py:42-82`).
- Nhưng đang **bị vô hiệu** vì khoá công khai rỗng: `PUBLISHER_MODULUS = ""` (`X:distribution/updates43.py:28`) và `PUBLISHER_CERT_SHA256 = ""` (`install43.py:22`), cả hai đã tự đọc.

**Cờ vàng**
- Bộ cài chưa ký và chưa thử trên Windows thật (`native: NOT_RUN`).
- Mã băm của Godot và Blender do repo tự ghim, không kiểm Authenticode.
- `tools43.py:74-95` chạy `--version` trên `blender`/`godot` tìm thấy trong PATH.
- `X:adapters/COPYING` là văn bản GPLv3 nằm trong repo Apache, không rõ áp cho phần nào.
- Workflow phát hành chạy khi có sự kiện `on: [create]` với quyền `contents: write`.

### 2.8 Điểm mạnh, điểm yếu, chỗ dở dang
**Điểm mạnh**
- Kỷ luật kiểm tra rất cao: mọi thứ có ngưỡng số, kết quả thì băm, lỗi thì quăng ra chứ không lặng lẽ bỏ qua, có cổng TECH_PASS tách khỏi ART_REVIEW.
- Có bộ kiểm xuyên bằng kết xuất ID.
- Có bộ đo khe hở qua nhiều tư thế.
- Mũ da đầu được cắt sạch.
- Ghi nguồn dữ liệu cẩn thận, có commit ghim và hash.
- An ninh cục bộ tốt.

**Điểm yếu**
- Thân người làm bằng loft nên trông thô.
- Không có morph target, không có VRM.
- Trọng số gán theo chiều cao, tối đa 2 xương.
- Chống xuyên chỉ áp cho váy với chân.
- Tô bóng kiểu Blinn.
- Animation tạo thủ tục, dậm tại chỗ.
- Hằng số ghi cứng theo một đầu mẫu cố định.

**Chỗ dở dang**
- Dòng ảnh mặt thiếu phụ thuộc và thiếu test.
- `TEST_RESULTS` rỗng.
- Bộ cài chưa thử thật.
- Nhánh mới đang chờ duyệt nghệ thuật.
- Tự cập nhật chưa có khoá.

## 3. AST-Public: phần kỹ thuật

### 3.1 Thông tin chung
- **Mục đích**: "AI Shared Toolkit" 1.2.0-preview.2, tự giới thiệu là bộ điều phối luồng việc cho agent AI (xem mục "Thực chất" bên dưới).
  - Nó chạy các công cụ cục bộ, lưu biên bản có SHA-256 và tái dùng kết quả cũ.
  - Có 5 luồng: WF-IMAGE, WF-GLB, WF-CHARACTER, WF-ANIMATION, WF-GAMEPLAY. [đọc từ mã]
- **Tác giả**: BCM98, 36–37 commit (main chỉ 9), 18 nhánh (11 nhánh `qa/*`). Có 6 sao, 3 fork. Không có issue hay PR. Main mới nhất ngày 16/12. [đọc từ mã + GitHub API]
- **Công nghệ**:
  - Python 3.12 + Pillow + psutil.
  - Node ≥ 22 + Three.js r187 (nằm sẵn trong `vendor/three`, giấy phép MIT).
  - Ripgrep 15.2.0, cài tuỳ chọn.
  - 10 thư mục `skills/ast-*` dạng hướng dẫn cho agent.
  - Mã Apache-2.0, mẫu CC0.
- **Thực chất** [đọc từ mã]: là bộ chạy "kiểm tài nguyên cục bộ có biên bản", chưa phải bộ điều phối agent thật.
  - Mã không gọi AI nào: telemetry chỉ là bộ đếm cục bộ `ai_calls: 0` (`A:core/execute.py:189`).
  - Phần "điều phối" chỉ nằm ở tài liệu và quy ước (`A:docs/AI_AGENT_GUIDE.md`, `skills/`).
  - Trong 10 skill thì 5 là `REFERENCE_ONLY`, chỉ có chữ.
- **Bản đồ thư mục** [đọc từ mã]:
  - `A:launcher.py`, `ast.cmd`: điểm vào.
  - `A:core/`, 14 tệp:
    - `base` (đường dẫn an toàn, khoá tệp, giám sát RAM/CPU, chạy tiến trình con với env lọc);
    - `catalog` (5 luồng, đăng ký nguồn có ghim SHA-256);
    - `execute` (lõi job);
    - `cli`, `ui` (Studio);
    - `toolbox`, `tool_provisioning` (cài Node/rg);
    - `updates`, `release_*`, `win_*`, `after_exit` (cập nhật).
  - `A:adapters/nodejs/review.mjs` (121 dòng): bộ kiểm GLB.
  - `registry/`, `skills/`, `docs/`, `ui/`, `packaging/`, `samples/`, `tests/`, `vendor/three/`.

### 3.2 Luồng một job và thuật toán kiểm (main)
**Luồng một job** (`A:core/execute.py`) [đọc từ mã]
1. **Đăng ký nguồn**: `register` băm lại tệp nguồn và so với SHA-256 đã ghim (`A:core/catalog.py:36-52`).
2. **Giữ chỗ**: `reserve` tạo thư mục `workspaces/<agent>/J<14hex>/` cùng `state.json` có `seal = sha256(spec)` (`execute.py:107-116`).
3. **Khoá cache**: `cache_key` là băm của (SHA từng tệp mã liên quan + phiên bản công cụ + SHA nguồn + tham số) (`:26-40`).
4. **Tái dùng**: nếu cache có sẵn và niêm phong đúng thì dùng lại.
5. **Chạy**: nếu phải chạy, kiểm ngân sách RAM/đĩa/CPU trước, rồi chạy Pillow, Node hoặc rg (`:63`).
6. **Biên nhận**: `receipt` băm từng tệp đầu ra (`:71`), sau đó ghi `manifest`.
7. **Kiểm lại**: `validate` băm lại toàn bộ (`:122-131`).

Trạng thái job:
- `REVIEW_REQUIRED`: kỹ thuật đã qua, mỹ thuật cần người duyệt.
- `BLOCKED`, `FAILED`.
- Tối đa 3 lần thử lại.

**Kiểm GLB** (`A:adapters/nodejs/review.mjs`) [đọc từ mã]
- **Cấu trúc tệp**:
  - đúng header, chunk và độ dài;
  - một buffer duy nhất, không có URI ngoài (`:10-15`);
  - texture bị xoá trước khi nạp (`:56-58`).
- **Hình học**: toạ độ hữu hạn, chỉ số trong phạm vi. Tam giác UV suy biến chỉ được đếm (`:69-80`).
- **Skin kiểm trên byte thô**, trước khi Three.js tự chuẩn hoá (`:17-55`):
  - chỉ nhận JOINTS_0/WEIGHTS_0, tức tối đa 4 ảnh hưởng mỗi đỉnh;
  - |tổng trọng số − 1| ≤ 0,012;
  - chỉ số joint phải nhỏ hơn số joint, kể cả khi trọng số bằng 0.
- **Clip**:
  - khoá thời gian tăng dần và hữu hạn;
  - lấy mẫu pose ở t = 0 và t = 0,37 × thời lượng (`:99-118`). Nhánh mới đã thay cách lấy mẫu này (mục 3.3);
  - morph được tính là có đổi khi lệch > 1e-5.
- **Không kiểm**: inverse bind matrix, cây xương, tên xương, pháp tuyến, accessor min/max.

**Bảo mật main** [đọc từ mã]
- **Máy chủ Studio**:
  - nghe ở `127.0.0.1`, cổng ngẫu nhiên (`A:core/ui.py:339`, đã tự đọc);
  - token 32 byte (`:188`);
  - kiểm Host và tiền tố token (`:212-213`);
  - POST phải có Origin + JSON (`:254-261`);
  - CSP `default-src 'none'`.
- **Tải Node/rg**: chỉ sau khi người dùng đồng ý bằng nonce dùng một lần (hạn 300 s); có ghim URL, byte và SHA-256, kiểm PE rồi mới chạy `--version` (`A:core/tool_provisioning.py:34-53, 226-275, 338-416`). Mã không kiểm chữ ký GPG của Node lúc chạy.
- **Tự cập nhật** bị khoá: `PUBLISHER_MODULUS = ""` (`A:core/updates.py:18`), `PUBLISHER_CERT_SHA256 = ""` (`A:core/after_exit.py:18`).
- **Tệp trong repo**:
  - chỉ có `samples/sample.glb` (577.496 B, chậu gốm), `samples/rig.glb` (12.316 B, 3 xương), `sample.png`, cùng `packaging/ast/AST.c` (mã C 27 dòng);
  - `vendor/three` gồm 6 tệp, khớp `three.lock.json`, r187, MIT.
- **Lưu ý nhỏ**:
  - Node chạy không sandbox.
  - Proxy hệ thống bị tắt.
  - [suy đoán] Clone git có `autocrlf` trên Windows có thể làm lệch băm của three.

**Test**: 4 tệp, 51 hàm, khoảng 960 dòng, phần lớn về cập nhật và tải. Không có test riêng cho thuật toán `review.mjs`. [đọc từ mã; không chạy]

**Điểm mạnh và điểm yếu**
- Mạnh: kỷ luật toàn vẹn rất cao (băm mọi thứ, chặn symlink/junction/ADS ở `A:core/base.py:25-35`), cùng bản dựng cài đặt tái lập được.
- Yếu:
  - mã dày đặc, viết một dòng;
  - phạm vi hẹp (5 luồng, danh mục 47 công cụ phần lớn rỗng);
  - không có điều phối đa agent thật;
  - lời quảng cáo "tiết kiệm lượt gọi AI" chưa được đo (tự thừa nhận).

### 3.3 Nhánh `feat/ast-unity-scene-512` (c17778c, chưa gộp main)
Nhánh hơn main 7 commit, sửa 92 tệp (+8.044 / −137 dòng). [đọc từ mã]

**Bản đồ "Lotus 512 m"**
- Đây là cảnh phong cảnh thủ tục "Thung Lũng Đào Nguyên": hồ sen, cầu gỗ, núi, đầm lau, đồi bậc.
- Lưới ngữ nghĩa 64 × 64 ô, mỗi ô 8 m. Bản đồ là JSON `ast.map3d/1` (`AB:core/map3d.py:8-126`), có BFS từ S tới G.
- Địa hình: value-noise + 6 đồi Gauss + đường mòn Catmull-Rom (`AB:ui/map3d/quality-world512.mjs`).
- Cây, nước, VFX, SFX và HUD đều tự sinh, không tải gì về.
- Không xuất GLB.

**Trình xem Three.js** (`AB:ui/map3d/quality-viewer.mjs:75-137`)
- Tone map ACES, đèn hemi + nắng, bóng PCF 2048² với `shadowMap.autoUpdate = false`, sương FogExp2.
- Nước (`quality-water.mjs`): Fresnel Schlick + hấp thụ theo độ sâu + phản chiếu phẳng.
- Bộ đo khung (`quality-metrics.mjs:2-121`): đếm lệnh vẽ và tam giác, đo p50/p90 thời gian CPU gửi lệnh vẽ, rồi tự chọn mức chất lượng.

**Cầu nối Unity**
- Trao đổi qua `manifest.json` + `scene.json` (`ast.unity.scene/2`).
- Importer C# (`AB:unity/Editor/ASTBridgeImporter.cs`) có các lớp bảo vệ:
  - từ chối symlink;
  - kiểm SHA-256;
  - chỉ tạo mới dưới `Assets/ASTBridge/`;
  - không gọi mạng hay Process.
- Unity thật chưa từng được chạy (`NOT_RUN`).

**Kiểm morph và hoạt ảnh GLB** (`AB:adapters/nodejs/review.mjs`, phần diff khoảng 95–217) [đọc từ mã]
- Khoá thời gian phải hữu hạn và tăng nghiêm ngặt.
- Số weights phải khớp số morph target.
- "Có chuyển động thật không" được lấy mẫu đúng tại các khoá: LINEAR thêm điểm giữa; CUBICSPLINE thêm điểm 1/3 và 2/3.
- Với Hermite thì tính cực trị bằng nghiệm đạo hàm.
- Ngưỡng thay đổi ε = 1e-5.

**Bảo mật phần mới**
- Trình xem, bản đồ và Unity không gọi mạng ra ngoài.
- `map3d_server.py` nghe ở 127.0.0.1 và kiểm Host. Nó chỉ nhận GET, có danh sách trắng và kiểm `resolve` + `is_relative_to` (`:70-91`), nhưng **không có token**.
- Bộ tải lại (`core/tool_provisioning.py:340-363`) chỉ thử thêm tối đa 1 lần, chỉ khi lỗi tạm thời, và lần nào cũng kiểm SHA-256.
- Gỡ cài NSIS chỉ xoá đúng danh sách tệp dưới `$INSTDIR`, không xoá đệ quy.

**Liên hệ với nhân vật**: không có. Phần mới không nhắc XCE hay nhân vật nào.

## 4. Hai repo ghép với nhau thế nào

**Chỗ đã thấy trong mã** [đọc từ mã, đã tự đọc lại]
- Bộ cập nhật của XCE biết cả hai sản phẩm: `_REPOS = {"AST": ("BCM98/AST-Public", 1498232762), "XCE": ("BCM98/XCE-Engine-Public", 1498209891)}` (`X:distribution/release_feed.py:15-18`).
  - `release_trust.py:66` và `win_verify.py:123` nhận `product ∈ {"AST","XCE"}`. AST có bản sao tương tự (`A:core/release_feed.py:17`, `A:core/release_trust.py:66`).
  - Tức hai repo **dùng chung một chuỗi tin cậy phát hành**.
  - Tôi đã so trực tiếp 4 tệp `release_feed.py`, `release_trust.py`, `win_verify.py`, `win_gate.py` giữa `A:core/` và `X:distribution/`: **giống hệt từng byte**. Riêng `updates.py` và `tool_provisioning.py` của AST là viết lại cùng ý, không chép nguyên.
- AST theo dõi tiến trình tên `unity`, `node`, `blender`, `xce`, `agy`, `antigravity`, `codex` để báo RAM (`A:core/base.py:73`).
  - Mục đích là giám sát tài nguyên máy, không đọc hay gửi gì.
- CI của XCE lấy Three.js từ `BCM98/AST-Public@2489c613`, rồi đối chiếu hash (ghi chú 6, mục 3).
- Hướng dẫn agent của XCE ghi "Không cài AST vào XCE" (`X:docs/v42/AI_AGENT_GUIDE.md:17`). README hai bên đều nói đây là hai sản phẩm độc lập.

**Không dùng mã của nhau**
- Không có import chéo, không có submodule.
- Phần nhân vật (XCE) và phần bản đồ (AST) không trao đổi tệp với nhau. Bản đồ của AST chỉ có capsule đi thử của Unity.

**Phần trùng nhau** (cùng khuôn, có lẽ cùng agent viết) [suy đoán]
- Launcher cục bộ 127.0.0.1 có token.
- Tải có "kế hoạch + nonce 300 s + ghim SHA-256".
- `release_trust` RSA.
- Three.js r187.
- Kiểm GLB bằng Node.
- Chữ trong giao diện là tiếng Việt, kèm 3 ngôn ngữ.

**Phần bổ sung cho nhau**
- XCE **làm ra** nhân vật GLB.
- AST là **bàn kiểm và điều phối**: soi GLB, kiểm động tác và morph, và ở nhánh mới thì làm bản đồ, VFX, SFX, HUD, cầu sang Unity.
- [suy đoán] Cả hai là hai khúc của một dây chuyền làm game tiên hiệp: XCE sinh nhân vật, AST kiểm rồi đưa nhân vật cùng bản đồ vào Unity. Phần nối hai khúc chưa được viết.

**Nên đọc cái nào trước**: XCE, vì nó chứa toàn bộ phần dựng nhân vật. Với AST chỉ cần đọc bộ kiểm GLB và hoạt ảnh. Phần bản đồ không liên quan tới 3Dfactory.

## 5. Đối chiếu với app 3Dfactory

### 5.1 So nhanh từng mảng
| Mảng | 3Dfactory (CHECKLIST 324/348) | XCE / AST | Kết luận |
|---|---|---|---|
| Thân người, chỉnh dáng | 709 thanh morph; lưới người hoàn chỉnh | Thân loft; vài hệ số; đầu MPFB 8k tam giác | Ta hơn hẳn. Đầu L2 116k tam giác có thể dùng để so chất lượng đầu |
| Xương | 54 xương, kiểu VRM | 20 khớp tên riêng; tier 256 bằng xương neo | Ta hơn |
| Animation | 7 động tác | 4 clip thủ tục, dậm tại chỗ | Ta hơn; chỉ bộ kiểm animation là đáng mượn |
| Quần áo | vừa dáng, bám mặt, chuyển trọng số, XPBD | loft riêng; đẩy váy theo trường thiếu hụt; kiểm ID + độ sâu; test khe > 1 mm qua 5 pose | **Mượn bộ kiểm**, không mượn bộ sửa |
| Tóc | tóc thẻ/sợi, lò xo VRM, G-9 | 11 lọn ống; mũ da đầu cắt theo đường chân tóc; tóc mái siêu nhỏ (Blender) | **Mượn mũ da đầu** |
| Da, ánh sáng | GGX + SSS, mắt khúc xạ, Kajiya-Kay, sheen | Blinn; nhánh mới có bản đồ da vùng + ORM + normal vi mô | **Mượn cách sinh bản đồ da**, không mượn shader |
| Xuất | GLB/VRM 1.0, kiem-vrm, gltf-validator | GLB tự viết, không VRM; bộ kiểm GLB, morph, animation | Mượn vài phép kiểm |

### 5.2 Đào sâu 4 mảng yếu của ta

**a) Đặt tóc lên đầu.** Ta vừa làm G-9 ("chồng theo mắt + chiếu xuyên tâm", bản 1812h).
- XCE không có bộ "đặt mũ tóc mẫu lên đầu bất kỳ". Tóc của họ được dựng thẳng theo xương Head, nên không có bài toán khớp. [đọc từ mã]
- Thứ đáng lấy là **mũ da đầu theo đường chân tóc**, gồm `X:scripts/premium41/realhuman.py:84-93` và `scalp_clip.py:4-48`:
  - Lấy chính lưới đầu nhân vật, cắt theo mức 0 của trường `y − hairline(x, z)`, rồi đẩy ra 1,5 mm và tô màu tóc.
  - Lợi ích: dưới mọi kiểu tóc đều có lớp "nền tóc" bám đúng sọ, nên chỗ tóc thưa hoặc lệch 1–2 mm sẽ không lộ da trắng.
  - Áp cho ta: tham số `eye_y` lấy từ mốc mắt mà G-9 đã dùng. Nên cho đường chân tóc vài tham số (độ cao trán, độ vòng) thay cho hằng số cố định.
  - Công: 1–1,5 ngày, gồm hàm cắt trường vô hướng cho lưới của ta, mũ da đầu và test đỉnh dùng chung ở mép. [suy đoán về công]
- Hàm cắt trường vô hướng này dùng chung được. [suy đoán] Có thể dùng lại để **ẩn thân dưới áo (VAI-4.1)**: thay trường bằng "khoảng cách có dấu từ da tới mặt trong của áo", rồi cắt bỏ phần da nằm sâu dưới áo. Mép cắt vẫn liền nhau.
- Tóc mái siêu nhỏ và lông mày bằng ray cast (`XB:adapters/blender/xce_optics_and_groom.py:265-362`) giúp làm mềm chân tóc.
  - Thuật toán là hình học thuần, port được khoảng 2 ngày, nhưng không giải bài toán đặt tóc cả đầu.
  - Để sau.

**b) Mặc quần áo chống xuyên.** Thuật toán sửa của ta (vừa dáng, bám mặt, XPBD) đã mạnh hơn XCE. Thứ ta thiếu là **thước đo tự động qua nhiều tư thế**.
- **Kiểm khe có dấu qua N khung pose** (`XB:tests/regression/test_identity_body_fit.py:37-85`):
  - Từng đỉnh vải bắn tia vào các tam giác da đã skin, chạy ở 5 khung (đứng, đi ×2, cúi ×2, trong đó một khung cúi sâu thêm 24°).
  - Báo khe nhỏ nhất và số mẫu. Khe dưới 1 mm là trượt.
  - Áp cho ta: BVH + rayon, chạy trên 7 động tác của ta.
  - Công: 1–2 ngày.
- **Kiểm xuyên bằng kết xuất ID + độ sâu** từ 4 hướng, có nắp gấu áo (`X:scripts/audit_robe_walk.py:25-67, 207-274`).
  - Ta có sẵn wgpu nên làm được dạng render offscreen, đếm pixel da đứng trước vải.
  - Đây là thước đo "nhìn thấy được" sát với mắt người hơn khoảng cách hình học.
  - Công: 1–1,5 ngày.
- **Trường thiếu hụt + đẩy có giới hạn** (`X:scripts/premium41/cloth.py:122-212`):
  - Ý hay: lấy cực đại qua mọi khung pose rồi làm mờ, sau đó đẩy một lần.
  - Bản của họ chỉ chạy được với lưới loft có lát và hướng đều. Muốn áp cho áo bất kỳ phải tổng quát hoá bằng SDF hoặc BVH, tốn 3–5 ngày.
  - Nên xem như phương án dự phòng "sửa sau mô phỏng" khi XPBD không đủ, không làm ngay.
- **Cổng an toàn biến dạng** (`XB:scripts/premium41/face_controls.py:138-145`): tỷ lệ diện tích tam giác ∈ [0,27; 4] và pháp tuyến không đảo. Đáng gắn sau mọi bước đẩy vải hay chỉnh morph. Công: 0,5 ngày.
- **Mỏ neo chung cho thân và áo** (`torso_binding`, commit afd4ee4): ta đã chuyển trọng số từ thân sang áo, nên ý này chỉ để đối chiếu.

**c) Ánh sáng, tô bóng da và tóc.** Cả hai repo **không có shader** nào hơn của ta. XCE dùng Blinn; AST là ACES cho phong cảnh. Thứ đáng lấy là dữ liệu và công thức tạo texture:
- **Bản đồ da theo vùng** (`XB:scripts/premium41/uv_skin_art.py:14-127`):
  - Gồm màu theo vùng (má ửng, môi, quanh mắt), độ nhám theo vùng (mũi bóng, má nhám) đóng vào ORM, và normal vi mô.
  - Tất cả sinh tất định, không cần ảnh.
  - Ta có thể chuyển mốc mặt (hai mắt) sang lưới của mình, rasterize vị trí vào UV song song theo ô.
  - Lấp DA-7.1/7.2/7.3 ở mức "có texture có chủ đích" trong lúc chưa có ảnh da thật. Công: 2–3 ngày.
- **Tangent và chart gương** (`XB:scripts/premium41/surface_maps.py:32-110`): ta nên dùng MikkTSpace (crate `mikktspace`) thay vì cách tự chế này. Chỉ mượn ý "nhân đôi đỉnh ở ranh chart gương".
- **Số tham khảo SSS** (`XB:adapters/blender/xce_optics_and_groom.py:72-83`): weight 0,11, radius (1; 0,46; 0,29), scale 1,3 mm. Dùng để so với tham số SSS hiện có của ta.
- Trình xem AST (`AB:ui/map3d/quality-viewer.mjs`) có các mẹo cho chế độ "1 đèn / 2 đèn": chỉ cập nhật bóng khi cần, chỉnh pixel ratio theo mức, và bộ đo khung p50/p90. Chế độ mặc định của ta vẫn giữ ánh sáng Đều.

**d) Xuất GLB/VRM.** Không repo nào xuất VRM hay springBone, nên **XUAT-9.1/9.2 không được lấp**. Các phép kiểm đáng thêm vào `kiem-vrm` của ta:
- **Kiểm animation và morph** (`AB:adapters/nodejs/review.mjs`):
  - khoá tăng nghiêm ngặt và hữu hạn;
  - số weights khớp số morph target;
  - lấy mẫu tại khoá, cộng 1/3 và 2/3 cho CUBICSPLINE (đọc đúng bộ ba in/value/out);
  - cực trị Hermite;
  - ε = 1e-5.
  - Công: 0,5–1 ngày.
- **Kiểm skin trên dữ liệu thô** (`A:adapters/nodejs/review.mjs:17-55`):
  - đọc trọng số đúng như ghi trong tệp, vì trình nạp thường tự chuẩn hoá và che mất lỗi;
  - |tổng − 1| ≤ 0,012;
  - chỉ số joint hợp lệ kể cả khi trọng số bằng 0;
  - từ chối JOINTS_1.
  - Công: 0,5 ngày.
- **Biên nhận + cache theo băm** cho `kiem-vrm` (`A:core/execute.py:26-40, 71-131`):
  - khoá cache gồm băm tệp, băm phiên bản bộ kiểm và tham số;
  - biên nhận băm từng tệp đầu ra, và băm lại khi tái dùng.
  - Lợi ích: nhiều subagent kiểm cùng một tệp không phải chạy lại.
  - Công: 1–2 ngày.
- **Tách trạng thái** "kỹ thuật đã qua" (`technical_status`) với "mỹ thuật cần người duyệt" (`art_status`), kèm quy ước ghi `NOT_RUN` cho phần chưa thử. Gần như không tốn công, hợp với báo cáo QA SHIP / NO-SHIP của dự án.
- **Kiểm đầu GLB**: magic `glTF`, version 2, tổng độ dài khớp kích thước tệp, chunk JSON không vượt tổng, số khớp của skin khớp bộ xương (`X:distribution/studio_jobs42.py:44-80`). Thêm kiểm nhập thật bằng Godot headless: đúng 1 skeleton và mỗi clip phải làm xương xoay đo được (`X:adapters/godot/read_master41.gd`). Công: 0,5 ngày, không cần Godot nếu ta tự kiểm bằng crate `gltf`.
- **Xuất ORM + occlusion + TANGENT** (phần diff `XB:scripts/premium41/mesh.py`): đi kèm mục bản đồ da ở trên. Công: 1 ngày.
- **SHA256SUMS và biên nhận** cho mỗi lần xuất (`X:scripts/premium41/master.py:173-199`): giúp so hai lần xuất có giống nhau không. Đây là phép kiểm tính tái lập. Công: 0,5 ngày.

### 5.3 Bảng đáng mượn, theo thứ tự ưu tiên
| # | Thứ | Chỗ trong repo | Lấp mục | Công |
|---|---|---|---|---|
| 1 | Kiểm khe áo–da có dấu qua nhiều pose, ngưỡng 1 mm | `XB:tests/regression/test_identity_body_fit.py:37-85` | VAI (kiểm chống xuyên) | 1–2 ngày |
| 2 | Mũ da đầu + hàm cắt lưới theo trường vô hướng | `X:scripts/premium41/scalp_clip.py:4-48`, `realhuman.py:84-93` | Tóc (che lộ da), có thể cả VAI-4.1 | 1–1,5 ngày |
| 3 | Bản đồ da theo vùng + ORM + normal vi mô | `XB:scripts/premium41/uv_skin_art.py:14-127` | DA-7.1/7.2/7.3 | 2–3 ngày |
| 4 | Kiểm xuyên bằng kết xuất ID + độ sâu 4 hướng | `X:scripts/audit_robe_walk.py:25-67, 207-274` | VAI (kiểm) | 1–1,5 ngày |
| 5 | Kiểm animation, morph và skin thô trong GLB | `AB:adapters/nodejs/review.mjs`, `A:adapters/nodejs/review.mjs:17-55` | XUAT (kiểm) | 1–1,5 ngày |
| 5b | Biên nhận + cache theo băm cho `kiem-vrm`; tách trạng thái kỹ thuật/mỹ thuật | `A:core/execute.py:26-40, 71-131` | XUAT, quy trình nhiều agent | 1–2 ngày |
| 6 | Cổng an toàn biến dạng (tỷ lệ diện tích, pháp tuyến) | `XB:scripts/premium41/face_controls.py:138-145` | VAI, chỉnh morph | 0,5 ngày |
| 7 | Kiểm đầu GLB + SHA256SUMS + biên nhận xuất | `X:distribution/studio_jobs42.py:44-80`, `X:scripts/premium41/master.py:173-199` | XUAT-9.5 (finalize) | 1 ngày |
| 8 | Texture mống mắt thủ tục | `X:scripts/premium41/ocular.py:20-46` | Mắt (nếu cần biến thể màu) | 1 ngày |
| 9 | Đầu nữ CC0 L2 116k tam giác, dùng làm mẫu so chất lượng | `XB:recipes/art-masters/female_CC0_artist_L2.npz` | Đối chứng chất lượng đầu | 1 ngày (đọc npz bằng `ndarray-npy` + `zip`); phải tự kiểm nguồn Blender Studio trước |
| 10 | Trường thiếu hụt + đẩy có giới hạn, tổng quát hoá bằng SDF/BVH | `X:scripts/premium41/cloth.py:122-212` | VAI (sửa dự phòng) | 3–5 ngày, chưa nên làm |

Theo quy ước của dự án, mọi thay đổi thuật toán phải trình phương án và số liệu trước rồi mới giao agent làm. Bảng này chỉ là danh sách đề cử.

### 5.4 Không nên bắt chước
- **Hình học**:
  - Thân người bằng loft.
  - Trọng số theo chiều cao, tối đa 2 xương.
  - Tier 256 bằng xương neo lấy mẫu điểm xa nhất.
- **Chuyển động**:
  - Gait dậm tại chỗ.
  - Animation sin/cos.
- **Tô bóng**:
  - Shader Blinn-Phong.
  - Tangent tự chế thay cho MikkTSpace.
- **Hằng số ghi cứng** theo một đầu mẫu chuẩn hoá cao 1,7 m. Ta chỉ sửa code theo luật chung.
- **Phụ thuộc ngoài**: Blender cho mắt và tóc mái; Node và Godot để kiểm.
- **Dòng ảnh mặt người**: cắt mặt từ ảnh rồi dán vào nhân vật. Rủi ro quyền hình ảnh, ta không cần.
- **Nhãn dân tộc** ("Mặt nữ châu Á") gắn làm mặc định.
- **Phía AST**: máy chủ không token, mã JS nén một dòng, và bản đồ, VFX, SFX, Unity (ngoài phạm vi).

### 5.5 Rủi ro khi mượn
- **Giấy phép**:
  - Mã của cả hai là Apache-2.0: chép mã thì phải giữ thông báo. Chỉ mượn ý tưởng và hằng số thì nên ghi nguồn.
  - `X:adapters/COPYING` là GPLv3 không rõ phạm vi, nên không chép gì từ `adapters/`.
- **Nguồn dữ liệu**: mẫu đầu L1/L2 chỉ có nguồn do họ tự khai. Muốn dùng thật thì phải tự tải bundle Blender Studio và so mã băm `811f43ac…`. Texture nền của npz main là Apache-2.0, không phải CC0.
- **Độ tin cậy**: repo mới 5 ngày tuổi, nhiều chỗ ghi `NOT_RUN` và `ART_REVIEW_REQUIRED`, và chất lượng thị giác chưa ai xác nhận. Mọi con số hiệu năng hay chất lượng của họ nên coi là chưa kiểm chứng.

## 6. Cờ đỏ và cờ vàng
| Hạng mục | XCE | AST |
|---|---|---|
| MB-Lab | không thấy (grep cả repo và mọi nhánh) | không thấy |
| Tệp của Epic / MetaHuman / Unreal / Daz | không thấy | không thấy ("Unity" chỉ có ở cầu nối) |
| Nhân vật học sinh / vị thành niên | không thấy. Mọi chỗ đều ghi "adult / trưởng thành"; "Scholar" là tên chức danh tu tiên. Grep teen, minor, child, student, học sinh… chỉ ra "child process" | không thấy |
| Mã độc: tải rồi chạy tệp lạ | không. Có tải Godot/Blender/wheel sau khi người dùng đồng ý, ghim SHA-256 | không. Có tải node.exe/ripgrep sau khi đồng ý (nonce), ghim SHA-256 |
| Gửi dữ liệu ra ngoài | không. Không có telemetry | không. AST chỉ đọc RAM/CPU của tiến trình trên máy, không gửi đi |
| Khoá API ghi cứng | không (grep cả lịch sử) | không |
| Tệp thực thi không có mã nguồn | không có trong repo. Bộ cài .exe trên trang Releases chưa ký (không tải) | không có trong repo. Bộ cài .exe chưa ký (không tải) |

**Cờ vàng**
1. Dòng ảnh mặt của profile `female` cũ cắt mảnh mặt từ ảnh nguồn rồi dán vào nhân vật (`X:scripts/reference.py:310-379`). Nhánh mới ghi rõ `photo_reconstruction: false` (`XB:recipes/female-face-ref-01.json:7`).
2. Bộ cài của cả hai repo chưa ký và chưa thử trên máy thật.
3. Khoá cập nhật rỗng, nên cơ chế cập nhật đang tắt.
4. `adapters/COPYING` là GPL.
5. Nguồn MPFB và Blender Studio chỉ do họ tự khai.
6. Nhãn "Mặt nữ châu Á" được dùng làm mặc định.

## 7. Đã tự kiểm, suy đoán, chưa kiểm
- **Agent chính đã tự đọc lại** các điểm sau, tất cả đều khớp ghi chú của subagent:
  - `X:distribution/release_feed.py:15-18`;
  - `X:distribution/launcher42.py:374`;
  - `X:distribution/updates43.py:28`, `install43.py:22`;
  - `X:recipes/real-human/manifest.json:1-12`;
  - `X:docs/v42/AI_AGENT_GUIDE.md:17`;
  - `X:scripts/premium41/scalp_clip.py:1-48`, `realhuman.py:80-98`;
  - `X:scripts/premium41/cloth.py:122-150` cùng các hằng số 4 mm, 0,12 m, 5 vòng, 0,5 mm;
  - `X:scripts/premium41/mesh.py:316-332`;
  - `X:scripts/reference.py` (FaceLandmarker `:133-150`, `face.png` `:358`);
  - `A:core/base.py:70-76`, `A:core/ui.py:188, 212-213, 339` (token, Host, 127.0.0.1), `A:core/execute.py:189` (`ai_calls: 0`);
  - 4 tệp cập nhật giống hệt từng byte giữa hai repo (so bằng `cmp`);
  - `XB:recipes/female-face-ref-01.json:5-8`;
  - số issue, sao, fork qua GitHub API.
- **[suy đoán]**: số ngày công; "do agent AI viết"; hai repo là hai khúc của một dây chuyền game; khả năng dùng hàm cắt trường cho VAI-4.1.
- **[chưa kiểm]**:
  - Chất lượng thị giác thật (không chạy gì).
  - Test có qua không.
  - Nguồn thật của MPFB và Blender Studio.
  - Nội dung bộ cài .exe/.zip (không tải).
  - Một số tệp đọc lướt: `studio/study41.html`, `locales43.json`, `quality-advisor.mjs`, toàn văn `ASTBridgeImporter.cs`.
  - Việc xác minh GPG của Node lúc chạy trong AST.
- **Ghi chú chi tiết** (từng hàm, từng dòng) nằm ở `xuong/ngoai/xce_engine/ghi_chu/`:
  - `1_than_dau_glb.md`
  - `2_quan_ao_toc_to_bong.md`
  - `3_xuong_chuyen_dong.md`
  - `4_loi_python_anh_2d.md`
  - `5_nhanh_moi_nhat.md`
  - `6_phan_phoi_bao_mat.md`
  - `7_ast_main.md`
  - `8_ast_nhanh_moi.md`

## 8. Đã chạy thử (2026-12-19)

Dựng và chạy cả hai repo từ mã nguồn, không sửa mã repo (cây git của cả hai sạch). Chi tiết: `xuong/ngoai/xce_engine/DUNG_THU.md`, `SUA_DE_CHAY.md`, `NGUON.md` (mục "Tải thêm khi dựng thử"), ghi chú `ghi_chu/9_chay_xce.md` và `ghi_chu/10_chay_ast.md`.

**XCE** (Python 3.12.10, venv riêng)
- Test: 179 qua, 3 trượt (lỗi môi trường: Windows không cho tạo symlink, WinError 1314), 36 bỏ qua (5 cần Godot, 28 thiếu gói `cryptography`, còn lại symlink/process group). Chạy kèm `PYTHONPATH=scripts`.
- Sinh nhân vật: 3,4–3,6 s mỗi lượt (4 góc, 256 px); nữ chạy hai lần cho GLB trùng byte (tất định). Bước Godot bị thay bằng vỏ ngoài repo nên `engine.json` ghi "NO-GODOT-STAND-IN".
- GLB mẫu kiểm độc lập: đúng header glTF v2, độ dài khớp, 49 mesh, 1 skin, 4 animation, sha256 khớp ghi chú. Ảnh xem trước có nhân vật người lớn.
- Giao diện: máy chủ chỉ nghe 127.0.0.1, từ lúc mở tới trang 200 khoảng 1 s; trang chủ, Studio, trang xem 3D, tải GLB đều 200, sai token 404; bật hai lần không sinh máy chủ thứ hai; tắt đúng tiến trình.

**AST** (Node 26.13.1 sẵn có, ripgrep 15.2.0 tải)
- Test: 51 chạy, 50 đạt, 1 bỏ qua (chỉ cho Unix); cần `PYTHONUTF8=1`.
- Self-test 5/5 luồng sẵn sàng. 4 job mẫu và 6 job trên GLB của XCE đều REVIEW_REQUIRED, validate đạt, mỗi job khoảng 1,2 s. GLB XCE: 49 mesh, ~105 nghìn tam giác, 20 xương, 4 clip, không cảnh báo.
- Studio: nghe 127.0.0.1, trang chủ 200 sau khoảng 2 s, sai token 404, tự cập nhật khoá. Tắt đúng PID, PID lạ thì không tắt.

**Chưa thấy**: giao diện trong trình duyệt thật, bấm nút trong trang, bấm đúp `.cmd` từ Explorer, nhập Godot, nút "dựng mới" của XCE, các luồng AST chỉ có tài liệu.
