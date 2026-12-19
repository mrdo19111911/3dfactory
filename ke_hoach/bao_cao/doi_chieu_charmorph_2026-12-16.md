# Đối chiếu độ phủ tính năng: app `xuong` so với CharMorph (kể cả tính năng ẩn)

Ngày 2026-12-16. Khảo sát zero-trust theo yêu cầu người dùng: **không tin CHECKLIST.md / biên bản / README**,
mọi kết luận đều đọc từ mã nguồn hai bên, các kết luận "KHÔNG có / chưa nối" được một agent kiểm độc lập
xác minh lại lần hai (8/10 xác nhận đúng, 2 mục đúng kèm lưu ý ghi ở cuối).

- Nguồn CharMorph: `nhan_vat_A/charmorph/tai/CharMorph` (bản 0.4.0, Blender 4.4). Đã đọc toàn bộ file cấp 1,
  `lib/`, `cmedit/`, `data/` (config 5 nhân vật), TODO.md.
- Nguồn xuong: 41 crate trong `xuong/crates/`, dữ liệu `newcharmorph/du_lieu/antonia_e.npz` (đọc bằng numpy).

## 0. Kết luận

**CHƯA cover hết tính năng CharMorph.** CHECKLIST.md ghi 324/324 xong, nhưng checklist là kế hoạch tự đặt,
không phải bản đồ tính năng CharMorph: nhiều tính năng CharMorph (randomize, preset, nhiều nhân vật, meta-morph,
alt topo, toàn bộ cmedit…) **chưa từng có mục trong checklist**. Ngược lại xuong có nhiều thứ CharMorph không có
(xem mục 5). Khoảng trống chia 3 loại:

| Loại | Đếm sơ bộ |
|---|---|
| A. Thiếu hẳn (không có code) | 9 nhóm |
| B. Engine có code + test nhưng CHƯA nối vào GUI, hoặc có cơ chế mà KHÔNG có dữ liệu | 11 nhóm |
| C. Khác công nghệ có chủ đích (không cần làm giống) | 4 nhóm |

## 1. Thiếu hẳn (A)

| # | Tính năng CharMorph | Chi tiết bên CharMorph | Bên xuong |
|---|---|---|---|
| A1 | **Randomize nhân vật** | 4 chế độ (OVR/RL1/RL2/SEG), hàm REG/GAU + sigma, lọc regex incl/excl (regex đặt sẵn theo nhân vật) | Không có `Lenh`, nút hay hàm nào. Đã grep xuong-app + xuong-bang |
| A2 | **Meta-morph** (age/mass/tone) | Mỗi meta kéo nhiều L2 theo cặp hệ số [âm, dương] + kéo cả thuộc tính vật liệu (skin_age…); chế độ relative/absolute | Engine có khái niệm thanh `meta` nhưng dữ liệu Antonia **0 meta**, UI không có |
| A3 | **L1 / kiểu thân** (6–7 chủng tộc, L2+L3 riêng theo L1, màu da theo loại, morphs_meta_fantasy theo loại) | MB-Lab F/M có 6–7 L1; Latin dùng L2 của Asian | Engine có `kieu_ten/nen/bat` nhưng dữ liệu chỉ 1 kiểu `Default`; UI không có chọn kiểu |
| A4 | **Combo morph 2^n** (tên `Nhóm_a-b_min-max` → thanh ảo) | ShapeKeysComboMorpher, get_combo_item_value | Không có; `hinh_tu_thanh` gặp TO_HOP trả lỗi (NGUON-5.2 ghi "TO_HOP → lỗi rõ") |
| A5 | **Xuất/nhập morph** yaml CharMorph + json MB-Lab (2 chiều) | `charmorph.export_yaml/export_json/import` | Không có (dự án `.xuong.json` chỉ lưu tham số nội bộ, không phải định dạng trao đổi) |
| A6 | **Alt topology** (áp morph lên mesh topo khác: `<Custom>`, build K/P, `cm_alt_topo="sk"`, fit qua binding) | morpher_cores.AltTopoMorpher + build_alt_topo | Không có |
| A7 | **Finalize** (áp morph NO/SK/AL, subdivision, corrective smooth + limit vg, nhập biểu cảm + hiệu chỉnh bbox, dọn vertex group) | finalize.py | Không có thao tác riêng; chỉ bake ngầm lưới nghỉ khi xuất |
| A8 | **Kho pose tĩnh** (41 pose MB-Lab, áp lên rig + IK2FK + hạ torso chạm sàn) | pose.py | Không có pose tĩnh nào; chỉ 7 động tác thủ tục. Cơ chế thư viện mẫu quét `dong/*.json` tồn tại nhưng kho trống |
| A9 | **Bộ công cụ soạn nhân vật (cmedit)** — nhóm tính năng ẩn lớn nhất | 14 phương pháp tính VG khớp (NP/NF/NE/NR/RB/RG/XL/BB/CU/NJ/NB/NC/NW…), joints_to_vg, store roll, bbone handles, rigify tweaks YAML, driver export/import, 5 công cụ đối xứng hoá + chuẩn hoá trọng số, xuất morph L1/L2/L3 npy/npz + morphlist json, xuất tóc particle, xuất vertex group, retarget asset, fold_export, file_preperation | Gần như không có. Việc dựng dữ liệu nhân vật làm bằng Python ngoài app (`newcharmorph/nap/*.py`) — tức CHỈ dev dùng được, không phải tính năng app |

## 2. Có code nhưng chưa thành tính năng (B)

Hai dạng: (b1) code + test xong nhưng **không crate nào/không chỗ nào trong GUI gọi**; (b2) cơ chế có nhưng **kho dữ liệu trống**.

| # | Mục | Trạng thái | Bằng chứng |
|---|---|---|---|
| B1 | Nhiều nhân vật + tải/xoá nhân vật (CharMorph: 5 nhân vật, aliases, download manager) | App nạp đúng 1 Antonia (`NGUON_MAC_DINH`); mở GLB/VRM ngoài chỉ để xem/xuất, không morph | `ung_dung_chay.rs`, `ghep/nguon_glb.rs` |
| B2 | Preset nhân vật (CharMorph: >100 preset + mix) | Cơ chế `Lenh::ApMau` + thư viện mẫu có thật, nhưng chỉ nạp khi `--thu-vien`/`XUONG_THU_VIEN` và **không có bộ mẫu nào đi kèm** | `thu_vien.rs`, `ung_dung_thu_vien.rs` |
| B3 | Ẩn thân dưới áo (CharMorph: mask riêng/gộp, ray cast 26 hướng, shrink rìa) | `xuong-vai/mat_na_an.rs` + `kin_nhin.rs` có, **xuong-app không gọi** (app chỉ ẩn đồ lót bị áo che) | grep mat_na_an trong xuong-app = 0 |
| B4 | SpringBone tóc/váy trong VRM xuất ra | `xuong-toc/xuat_lo_xo.rs`, `xuong-vai/vay_lo_xo.rs` có; `them_vrm_mac_dinh` để `lo_xo`/`va_cham` trống → VRM xuất từ app KHÔNG đung đưa | `ghep/xuat.rs:44-48`; grep lo_xo trong xuong-app = 0 |
| B5 | Xương phụ (xoắn/bản lề/khớp cầu, 206 xương) | Chỉ CLI `khung_rs.nguoi` gọi `them_mac_dinh`; GUI chưa nướng (`ghep/da.rs:9` ghi rõ) | kiểm độc lập mục 10 |
| B6 | Nhập BVH + bảng tên Mixamo/CMU/VRoid + bám sàn | `xuong-dong-nhap` đầy đủ + test; hộp "Mở…" không nhận `.bvh` | `ung_dung_mo.rs` |
| B7 | Trộn clip / chuyển tiếp / xếp lớp | `xuong-dong-tron` **mồ côi** (0 crate phụ thuộc) | quét Cargo.toml |
| B8 | Viseme/lipsync (21 âm vị → 15 viseme, đồng phát âm) | `xuong-mat-song` có; app chỉ nối chớp mắt + nhìn theo | `ung_dung_mat_song.rs` |
| B9 | Rig mặt xương (83 xương rigify + 8 vùng + khớp L3 + tách mắt/răng/lưỡi) | 4 crate mặt sâu; `xuong-mat-tach` mồ côi; hệ quả: **jaw* (4) và eyeLook* (8) trong 52 núm ARKit không có hình** ở đường hình nền (nhìn theo vì vậy khó thấy hiệu ứng) | `ghep/mat_nguon.rs:123-131` |
| B10 | Hình sửa theo tư thế (RBF) + nếp nhăn | `xuong-hinh-sua`, `xuong-mat-nep` **mồ côi** | quét Cargo.toml |
| B11 | Kho quần áo (CharMorph: fit asset bất kỳ local/file/thư viện + fold.npz 2 tầng + 3 nguồn trọng số) | `xuong-vai` nạp kho theo thư mục + phân loại mảnh có thật; GUI gắn cứng **2 bộ** (`do_chien`, `bo_cong_so`) trong khi `quan_ao/` có 29 glb; không có "fit từ file ngoài" trong UI | `ghep/vai_that.rs` hằng `BO` |

## 3. Khác công nghệ có chủ đích (C) — không coi là thiếu

| Mục | CharMorph | xuong |
|---|---|---|
| Tóc | Particle hair Blender + scalp + shrinkwrap + refit theo morph; 12 preset màu `hair_colors.yaml` | Tóc thẻ/sợi + xương + lò xo VRM + va chạm; 7 kiểu (2 file + 5 sinh code); đổi màu/kiểu trong UI. Khác nền tảng, chấp nhận |
| Vật liệu | Node Blender, texture set, UDIM, downscale 1K/2K/4K, displacement, chia sẻ NS/TS/MS | Shader wgpu tự viết (da GGX+SSS, mắt khúc xạ, tóc Kajiya-Kay, vải sheen); da chưa có texture ảnh, chỉ màu — **điểm yếu thật so với CharMorph về da nhìn gần** |
| Rig | Sinh Rigify thật + ARP + gaming rig + mixin cơ bắp + bbone + tweaks YAML + sliding joints + drivers + ik_limits | 54 xương cố định, LBS/DQS/CoR + cắt K; không sliding joints/drivers/bbone (không có hệ ràng buộc Blender để mô phỏng) |
| Toonify | Có file nhưng **đã bị tắt** (module comment trong `__init__.py`) — tính năng chết | Không có. Ngang nhau |

## 4. Đã cover (xác nhận có code thật)

- Morph thân: **709 thanh** (CharMorph-Antonia chỉ 261) + nhóm UI tiếng Việt, lọc, min/max/clamp + kéo vượt 2×, reset, thanh gộp L+R, cỡ người.
- Đổi màu da/mắt/môi/móng/mày/tóc trong UI (tương đương panel Materials); bật tắt lông mi; đồ lót mặc định bra+panties (đúng asset CC-BY của Antonia, như cơ chế `underwear` của CharMorph).
- Fitting đồ: vừa dáng, bám mặt, chuyển trọng số, theo thanh trượt, proxy mô phỏng, XPBD + đường nhanh, mảnh ôm/rộng/cứng.
- Mặt: 52 núm ARKit (hiệu lực ~37–40), 12 biểu cảm mẫu, chớp mắt tự động, 18 preset VRM.
- Undo/redo (kéo gộp 1 bước — ngang `UndoHandler` của CharMorph), lưu/mở dự án + nâng phiên bản + tự lưu 60 s.
- Xuất GLB/VRM 1.0 (humanoid/meta/biểu cảm/lookAt/tư thế T)/web + bộ kiểm VRM độc lập + gltf-validator.

## 5. xuong có mà CharMorph không có

Viewer realtime riêng (không cần Blender), 7 động tác thủ tục + dòng thời gian, vật lý tóc + vải chạy live,
chớp mắt/nhìn theo tự động, xuất web + rút gọn, kiểm VRM, gói phát hành Windows, undo theo lệnh, autosave,
kịch bản kiểm UI không cửa sổ, golden so Python.

## 6. Tính năng ẩn CharMorph — bảng tra nhanh

| Tính năng ẩn | xuong |
|---|---|
| cmedit (toàn bộ, mục A9) | ✗ |
| Sliding joints (influence tính bằng biểu thức `calc` theo đỉnh) | ✗ |
| Drivers export/import/clear (json) | ✗ |
| Alt topo (3 biến thể) | ✗ |
| Meta-morph + vật liệu theo meta | ✗ (engine sẵn khái niệm) |
| Adult mode (censor vật liệu `_censor`, tự thêm underwear) | ~ underwear luôn mặc (người dùng đã quyết không làm phần người lớn) |
| Combo morph 2^n | ✗ |
| morphs.json (thứ tự + min/max + separator), pack npz `cnt=-2` separator | ✗ (thanh xếp theo nhóm tsv riêng) |
| fold.npz (binding 2 tầng cho ủng/boot), fitting_subset, bbox.npz hiệu chỉnh | ✗ |
| MB-Lab tương thích (aliases, manuellab_id, preset/pose json, đổi 0..1 ↔ -1..1) | ✗ — và dữ liệu MB-Lab bị cấm dùng (AGPL), đây là ranh giới có chủ đích |
| Mixin rig (ghép armature cơ bắp), ARP handler, gaming rig | ✗ |
| Tweaks YAML (ngôn ngữ chỉnh rig đệ quy 100 cấp) | ✗ |
| on_select tự nhận nhân vật khi click (msgbus) | ✗ (không áp dụng: app 1 nhân vật) |
| Updater GitHub, tải nhân vật từ GitHub, di chuyển data dir | ✗ (không áp dụng cho app độc lập, trừ khi muốn kho nhân vật online) |
| Toonify (đã chết trong CharMorph) | ✗ — ngang nhau |

## 7. Lưu ý độ tin cậy

- "709 thanh, 0 meta, 1 kiểu Default": xác minh 2 lần bằng numpy. Riêng mã `thanh.loai = 0` chưa đối chiếu tên
  enum trong Rust (suy đoán 0 = DON, chưa chứng thực).
- "jaw*/eyeLook* không có hình": chắc chắn ở đường hình nền (`mat_nguon.rs` loại chúng); đường `them_hinh`
  (luồng nền ~10 s) chưa đọc hết — nếu `dung_mat_game` có sinh thì tối đa cũng chỉ thêm ~3 hình (37→40).
- Không chạy app/cargo trong khảo sát này; mọi kết luận là tĩnh từ code.

## 8. Gợi ý ưu tiên nếu muốn thu hẹp khoảng cách (chưa làm gì, chờ người dùng quyết)

1. **Nối cái đã có sẵn** (rẻ nhất, thuần "đấu dây"): springBone vào VRM xuất (B4), ẩn thân dưới áo (B3),
   BVH vào hộp Mở (B6), xương phụ vào GUI (B5), kho 29 bộ đồ thay vì 2 (B11).
2. **Đổ dữ liệu vào cơ chế sẵn có**: bộ preset thân/mặt + vài pose tĩnh cho thư viện mẫu (B2, A8).
3. **Tính năng mới cỡ nhỏ mà CharMorph coi là đặc trưng**: Randomize (A1 — chỉ cần 1 Lenh + 4 chế độ),
   meta-morph age/mass/tone (A2 — cần soạn dữ liệu ánh xạ).
4. **Việc lớn, cân nhắc riêng**: nhiều nhân vật (B1 — Reom CC-BY/Vitruvian CC0 hợp lệ, MB-Lab cấm),
   cmedit/công cụ soạn nhân vật (A9), alt topo (A6), texture da thật (mục 3).
