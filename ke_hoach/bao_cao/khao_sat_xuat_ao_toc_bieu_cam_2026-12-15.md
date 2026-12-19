# Khảo sát + chữ ký: áo, tóc, biểu cảm trong file xuất GLB/VRM (miền Xuất, 2026-12-15)

Chỉ đọc mã, chưa sửa gì, không chạy cargo. Phạm vi: Antonia + 3 bộ `vay_xanh_mu`, `do_chien`, `bo_cong_so` + tóc đã chốt
(`NGUON_TOC_DA_CHOT`). Nháp chữ ký: `C:\Users\Ryzen\AppData\Local\Temp\claude\s\607002077361\scratchpad\refactor_xk_1214\ao_toc_bc\chu_ky.rs`.

## 1. BẢNG CHỮ KÝ CÔNG KHAI (gửi miền Xem — dán được)

Đơn vị/trục như `xuong-kieu` (`crates/xuong-kieu/src/kieu.rs:3-5`): mét, +Y lên, nhân vật nhìn +Z, +X = bên trái nhân vật.
Lưới phụ ở **tư thế nghỉ** của chính thân được xuất (`NhanVat::dinh`), da theo **khung của thân đó**.

```rust
// xuong-xuat/src/kieu.rs — THÊM (kiểu sẵn có: Vec3, Vec2, Da, MoTaVatLieu của xuong_kieu::kieu)
/// Một lưới phụ (áo hoặc tóc) ở tư thế NGHỈ của thân, hệ glTF; da theo xương của KHUNG THÂN.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LuoiPhu {
    pub ten: String,
    pub dinh: Vec<Vec3>,
    /// Chỉ số CỤC BỘ (0..dinh.len()), ngược chiều kim đồng hồ nhìn từ ngoài.
    pub tam: Vec<[u32; 3]>,
    pub uv: Option<Vec<Vec2>>,
    /// CSR, số đỉnh = dinh.len(), chỉ số xương < nv.khung.so_xuong(), mỗi hàng Σw = 1 (hàng rỗng = LỖI).
    pub da: Da,
    /// Vật liệu riêng của lưới này; anh_* (nếu có) trỏ vào GoiXuat::anh.
    pub vat_lieu: MoTaVatLieu,
}

// xuong-xuat/src/phu.rs — MỚI
/// Gộp thân + lưới phụ thành MỘT NhanVat dùng chung skin. Đỉnh thân giữ chỉ số 0..N (nút gạt biểu cảm vẫn đúng);
/// đỉnh phụ nối sau; mỗi lưới phụ = một NhomLuoi (một primitive glTF, loai = vat_lieu.loai). `vat_lieu` = vật liệu
/// của thân (rỗng = mặc định "da"). Trả (nhân vật đã gộp, vật liệu để đặt vào GoiXuat::vat_lieu).
/// Lỗi `LoiXuat::DauVaoSai`: da/uv sai số đỉnh, tam trỏ ngoài, xương ngoài khung, hàng da rỗng/Σw≠1, NaN.
pub fn gop_phu(nv: &NhanVat, vat_lieu: &[MoTaVatLieu], phu: &[LuoiPhu]) -> Result<(NhanVat, Vec<MoTaVatLieu>), LoiXuat>;
/// Dữ liệu giả: 1 "áo" + 1 "tóc" (cứng theo một xương) trên `nv` — để miền khác chạy ngay.
pub fn phu_gia(nv: &NhanVat) -> Vec<LuoiPhu>;

// xuong-vrm/src/bieu_cam_arkit.rs — MỚI
/// Biểu cảm VRM 1.0 từ các nút gạt tên ARKit có trong `hinh`: preset (bảng mục 3b) + mỗi ARKit có sẵn một custom
/// 1:1. Bind trỏ tên không có → bỏ bind; preset không còn bind → bỏ preset. Không lỗi.
pub fn tu_arkit(hinh: &[Hinh]) -> Vec<BieuCamVrm>;
```

Cách gọi (trong `xuong-app`, thay `vat_lieu: &[]`/`ThemVrm` rỗng ở `ghep/xuat.rs:59-67`):

```rust
let (nv2, vl) = xuong_xuat::phu::gop_phu(&nv, &[], &phu)?;           // phu: Vec<LuoiPhu> của áo + tóc
let mut them = them_vrm_mac_dinh(&nv2);
them.bieu_cam = xuong_vrm::bieu_cam_arkit::tu_arkit(&nv2.hinh);       // nv.hinh đã có ARKit (mat_nguon::boc)
let goi = GoiXuat { ten: &nv2.ten, nhan_vat: &nv2, chuyen_dong: cd, vat_lieu: &vl, anh: &[],
                    vrm: Some(&them), bieu_cam: None };
let kq = bo.xuat(&goi, &TuyChonXuat::default())?;                     // bo = BoXuatGlb hoặc BoXuatVrm, KHÔNG đổi
// Da cho lưới phụ (app tự làm, dùng hàm sẵn của VAI):
//   áo:  xuong_vai::chuyen_trong_so::thu_chuyen_trong_so(&manh, &than)?.da   (từng mảnh, rồi nối)
//   tóc: xuong_vai::chuyen_trong_so::da_mot_xuong(n, nv.khung.vrm_xuong(TenVrm::Head)? as u32)
```

Không đổi chữ ký cũ nào: `BoXuat::xuat`, `GoiXuat`, `ThemVrm`, `BieuCamVrm`, `rap_glb` giữ nguyên.

## 2. Hiện trạng: ĐÃ CÓ / THIẾU

| Mảnh | ĐÃ CÓ (file:dòng) | THIẾU |
|---|---|---|
| API xuất | `xuong-xuat/src/kieu.rs:16` `GoiXuat` (nhân vật, chuyển động, vật liệu, ảnh, vrm); `:168` trait `BoXuat`; `bo_glb.rs:35` `BoXuatGlb::xuat`; `xuong-vrm/src/bo_vrm.rs:46` `BoXuatVrm::xuat` | không có chỗ cho lưới thứ hai |
| Ghi GLB | `xuong-xuat/src/rap.rs:17` `PhanGlb` (một mesh, một skin), `:111` `rap_phan`, `:165` `rap_glb`; nhiều primitive từ `NhanVat::nhom` (`luoi.rs:56-63`), mọi primitive mang đủ `targets` (`luoi_ghi.rs:114-122`), u16/u32 tự chọn | — (đủ cho cách gộp; XUAT-2.6 vốn định "3 primitive thân/tóc/áo chung skin", `07_xuat_kiem.md:128`) |
| Morph target | `xuong-kieu/src/luoi.rs:14` `Hinh` (thưa, delta m, cộng trước da), `NhanVat::hinh`; `xuong-xuat/src/hinh.rs` ghi sparse/dense + `extras.targetNames` | — |
| Biểu cảm (dữ liệu) | `xuong-app/src/ghep/mat_nguon.rs:33-66` `BocMat::them_hinh`: mỗi núm ARKit có công thức → một `Hinh` tên ARKit trên lưới nghỉ; nối ở `ghep/mod.rs:76-79`. Antonia: ≥30 (test `xuong-app/tests/ghep_mat_nguon.rs:72-99`); theo bảng `xuong-mat/src/cong_thuc.rs:17-55` có 37/52 | 15 núm chưa có công thức: cheekPuff, mouthClose, mouthFunnel, mouthLeft/Right, mouthRollLower/Upper, mouthShrugLower/Upper, mouthDimple L/R, mouthPress L/R, mouthStretch L/R |
| Biểu cảm → GLB | Có sẵn: `nhan_vat_hien_tai` (`ung_dung_ghep.rs:66`) là nhân vật từ máy đã bọc → GLB ĐÃ có morph ARKit khi nguồn có dữ liệu mặt | (cần xác nhận bằng test thật) |
| Biểu cảm → VRM | `xuong-vrm/src/bieu_cam.rs:26` `bieu_cam_json` (bind theo TÊN, node = nút lưới, kiểm preset/trùng/trọng số); `bo_vrm.rs:66-72,127` | app gửi `ThemVrm` mặc định `bieu_cam` RỖNG (`ghep/xuat.rs:43-46`) → `expressions` rỗng. Thiếu bảng ARKit → preset |
| Phiên bản VRM | **VRM 1.0** (`VRMC_vrm` + `VRMC_springBone`, `specVersion` "1.0", `xuong-vrm/src/kieu.rs` hằng `PHIEN_BAN_DAC_TA`); không ghi 0.x | giữ nguyên 1.0 |
| T-pose VRM | `tu_the_t_luoi.rs:1-27`: KHÔNG nướng lại lưới, giữ đỉnh/delta/da, đổi khung + giữ IBM → lưới gộp vẫn đúng | — |
| Da 4 xương VRM | `bo_vrm.rs:56-62` `cat_da_vrm` (chỉ dựa da + khung) | — (áo ≤8 xương sẽ bị cắt về 4, có cảnh báo) |
| kiem-vrm | `xuong-kiem-vrm/src/chay.rs:12` `kiem_byte`; `qt_bieu_cam.rs:5-16`: tên preset ∈ 18, custom không trùng preset, node có mesh, index < số target của MỌI primitive, weight ∈ [0,1]; `qt_gltf/da_cay.rs:9`: JOINTS < số joints, Σ WEIGHTS = 1 mọi đỉnh. KHÔNG đòi preset nào bắt buộc | — |
| Lưới áo | `xuong-app/src/ghep/vai_that.rs:82-109` `KhoVaiThat::mac` (3 bộ, `phan_loai_bo` → `loc_manh_hong` → `vua_dang_do`, gộp mảnh `:58-80`) → `LuoiVe` (chỉ đỉnh/pháp/uv/tam, **không da, không vật liệu**) | da áo; vật liệu/màu áo |
| Trọng số áo | `xuong-vai/src/chuyen_trong_so.rs:158` `thu_chuyen_trong_so(&Manh, &ThanMac) -> KetQuaChuyen{da}` (≤8 xương, Σw=1, làm sạch) | app chưa gọi |
| Lưới tóc | `xuong-app/src/ghep/toc_that.rs:59-76` `KhoTocThat::dung`: đọc GLB, `can_vao_than` → `LuoiVe` tĩnh, không uv | da tóc |
| Trọng số tóc | `xuong-toc/src/da_toc.rs:23` `da_toc` (theo chuỗi xương TÓC — cần thêm xương tóc vào khung); `xuong-vai/src/chuyen_trong_so.rs:183` `da_mot_xuong` | app chưa gọi |
| Đường app → xuất | `ghep/xuat.rs:54-71` `xuat_byte_voi` (vat_lieu `&[]`, `bieu_cam: None`); `xuat_moi.rs:13`, `ung_dung_xuat.rs:64`, `ung_dung_xuat_nen.rs:65`, `xuat_cli.rs:81` | không đọc kết quả tầng Toc/Vai khi xuất |
| Golden | `vang/xuat/*` (11 ca, gồm nguoi_k8, nguoi_phu) dùng các đường cũ | không đụng |

## 3. Quyết định + lý do

### (a) Áo + tóc: GỘP vào lưới thân, chung skin (JOINTS_0/WEIGHTS_0), mỗi món một primitive
- **Ít code nhất:** bộ ghi đã xuất nhiều primitive chung thuộc tính đỉnh + một skin. Chỉ cần một hàm thuần `gop_phu` (~80 dòng) nối
  đỉnh/tam/uv/da/nhóm/vật liệu. KHÔNG sửa `rap.rs`, `bo_glb.rs`, `bo_vrm.rs`, `kiem-vrm`.
- **Đúng chuẩn:** glTF cho phép nhiều primitive chung skin; VRM 1.0 không bắt mỗi món một mesh. `kiem-vrm` đòi Σw = 1 mọi đỉnh
  → đỉnh phụ BẮT BUỘC có da (đỉnh "tĩnh" với hàng da rỗng sẽ trượt `qt_gltf`).
- **Đã loại: đỉnh tĩnh (mesh không skin, nút con của Head/Chest).** Phải sửa `rap_phan` cho nhiều mesh/nút, tính ma trận cục bộ;
  áo không theo tay/chân khi chạy hoạt ảnh → hỏng ngay ở mọi clip. Nhiều code hơn và sai hơn.
- **Nguồn da:** áo dùng `thu_chuyen_trong_so` của VAI (đã có, đã kiểm VAI-2.4). Tóc: **cứng theo xương Head**
  (`da_mot_xuong`) — đơn giản nhất. Hậu quả: tóc không đung đưa (không lò xo); khi cúi/quay đầu thì tóc đi theo đầu, đúng; tóc
  dài chạm vai có thể xuyên vai khi giơ tay. Tóc có xương + lò xo (`da_toc` + chuỗi xương + `VRMC_springBone`) là bước sau, cần
  thêm xương vào khung (đổi khung thân) — không làm đợt này.
- **Hệ quả kèm:** VRM cắt da áo về 4 xương (có cảnh báo, như thân); firstPerson không ghi (giữ như cũ) — runtime dùng "auto",
  tóc gắn 100 % Head sẽ tự bị ẩn ở góc nhìn thứ nhất; nút gạt mặt không kéo theo tóc mái (chấp nhận).
- **Tư thế:** áo/tóc lấy ở tư thế NGHỈ (như app đang vẽ); mô phỏng vải không xuất.

### (b) Biểu cảm: morph target trên mesh duy nhất + `VRMC_vrm.expressions` (VRM 1.0)
- GLB: giữ nguyên — các `Hinh` ARKit đã nằm trong `NhanVat::hinh` → `targets` + `extras.targetNames` + `weights`. Không code.
- VRM: chỉ thiếu DANH SÁCH `BieuCamVrm`. Thêm `tu_arkit` (bảng hằng ~30 dòng + một hàm) ở `xuong-vrm`; `bieu_cam_json` sẵn có
  đổi tên → index và node. Bind theo tên nên chỉ số đỉnh/target sau gộp không ảnh hưởng.
- Bảng ánh xạ (L/R = cả Left và Right; trọng số trong ngoặc; tên thiếu ở Antonia ghi *nghiêng* → bỏ bind):

| Preset VRM 1.0 | Bind ARKit |
|---|---|
| happy | mouthSmile L/R (1), cheekSquint L/R (0,5), eyeSquint L/R (0,3) |
| angry | browDown L/R (1), mouthFrown L/R (0,5), noseSneer L/R (0,3) |
| sad | browInnerUp (1), mouthFrown L/R (0,7) |
| relaxed | mouthSmile L/R (0,4), eyeSquint L/R (0,3) |
| surprised | browInnerUp (1), browOuterUp L/R (1), eyeWide L/R (1), jawOpen (0,4) |
| aa | jawOpen (1) |
| ih | jawOpen (0,2), mouthSmile L/R (0,5), *mouthStretch L/R* |
| ou | mouthPucker (1), jawOpen (0,2), *mouthFunnel* |
| ee | jawOpen (0,1), mouthSmile L/R (0,6), *mouthStretch L/R* |
| oh | jawOpen (0,5), mouthPucker (0,5), *mouthFunnel* |
| blink | eyeBlink L/R (1) |
| blinkLeft / blinkRight | eyeBlinkLeft (1) / eyeBlinkRight (1) |
| lookUp / lookDown | eyeLookUp L/R (1) / eyeLookDown L/R (1) |
| lookLeft / lookRight | eyeLookOutLeft + eyeLookInRight (1) / eyeLookInLeft + eyeLookOutRight (1) |
| neutral | không bind → bỏ (không bắt buộc) |

  Custom: mỗi tên ARKit có trong `hinh` → custom cùng tên, bind 1:1 (Antonia: 37). Mọi `override*` = "none", `isBinary` = false.
  Ghi chú: Antonia có xương eye.L/R → `lookAt.type = bone` (`nhin.rs:61-72`); look* preset vẫn hợp lệ, runtime kiểu xương không lái chúng.

## 4. Kế hoạch code (một lượt code, một lượt test)

| File | Việc | Ước dòng |
|---|---|---|
| `xuong-xuat/src/kieu.rs` (174 → ~190) | thêm `LuoiPhu` | +16 |
| `xuong-xuat/src/phu.rs` (mới) | `gop_phu` (≤60 dòng/hàm: kiểm, nối đỉnh/tam/uv/phap/da, nhóm = `nv.nhom_hieu_luc()` của thân + 1 nhóm/món, vật liệu = thân (rỗng → `vat_lieu::mac_dinh()`) + món) + `phu_gia` | ~110 |
| `xuong-xuat/src/lib.rs` | `pub mod phu;` | +1 |
| `xuong-vrm/src/bieu_cam_arkit.rs` (mới) | bảng hằng + `tu_arkit` | ~80 |
| `xuong-vrm/src/lib.rs` | `pub mod bieu_cam_arkit;` | +1 |
| `xuong-xuat/tests/gop_phu.rs` (mới) | xem dưới | ~130 |
| `xuong-vrm/tests/vrm_ao_toc_bieu_cam.rs` (mới) | xem dưới | ~120 |

Chi tiết `gop_phu`: `uv` = Some nếu thân hoặc món nào có uv (thiếu → (0,0)); `phap` = Some chỉ khi thân có (món thiếu →
`lbs::phap_tuyen`); `hinh` chép nguyên (chỉ số < N thân); `ghi_chu`, `khung` chép nguyên; cuối cùng `NhanVat::kiem()`.
`phu` rỗng + `vat_lieu` rỗng → trả nguyên `nv` (nhom/vật liệu như cũ) → byte GLB trùng đường cũ.

Test MỚI (không đổi golden/ngưỡng/cổng cũ):
1. `xuong-xuat/tests/gop_phu.rs`:
   - `phu_rong_trung_byte`: `gop_phu(nv, &[], &[])` rồi `BoXuatGlb` → byte trùng xuất thẳng `nv`.
   - `gop_doc_lai`: `nhan_vat_gia` + `phu_gia` → GLB; đọc lại bằng `xuong_glb::kieu::doc` (số đỉnh = thân + phụ, đỉnh lệch ≤1e-6,
     số nút gạt và độ dịch giữ nguyên ≤1e-6) và crate `gltf` (số primitive = 1 + số món, mọi primitive có đủ targets, Σw = 1).
   - `loi_dau_vao`: da sai số đỉnh / tam trỏ ngoài / xương ngoài khung / hàng da rỗng → `DauVaoSai`, không panic.
2. `xuong-vrm/tests/vrm_ao_toc_bieu_cam.rs`:
   - `tu_arkit_bang`: 37 tên Antonia → 17 preset (18 trừ neutral), 37 custom; tên thiếu → không bind; rỗng → rỗng.
   - `vrm_day_du_khong_loi`: `gia::nhan_vat_a()` + vài `Hinh` tên ARKit giả + `phu_gia` → `BoXuatVrm` → `kiem_byte` 0 mục
     `Muc::Loi`; JSON có `expressions.preset.blink/aa/happy`, bind index < số target.
   - `#[ignore]` thật (cần `SP4_GOC`): Antonia + 3 bộ + 1 tóc → GLB và VRM, kiem-vrm 0 lỗi. Đặt ở `xuong-app/tests/` (chỉ crate
     app có đủ VAI + NGUON) — xin miền Xem cho thêm tệp mới này, hoặc Xem viết.

Rủi ro: (1) golden — chỉ thêm hàm mới, đường cũ không đổi, có test byte trùng; (2) cỡ/thời gian ghi tăng theo số đỉnh áo/tóc (tóc
zHairezt có thể >100k đỉnh) — cổng ghi_ms cũ đo `nguoi_k8` không đổi, đường mới chưa có ngưỡng; (3) áo ≤8 xương bị cắt 4 ở VRM;
(4) xuyên áo/thân lúc chuyển động do LBS — ngoài phạm vi Xuất; (5) `xuong-xuat-web` với lưới gộp chưa kiểm (ngoài yêu cầu).

## 5. Việc của miền khác
- **Tóc–vải (VAI/TOC, hoặc Xem làm trong `ghep/`):** cho ra `LuoiPhu` (hoặc lưới + `Da`) cho 3 bộ: trong `vai_that.rs` sau
  `vua_dang_do`, gọi `thu_chuyen_trong_so` từng mảnh rồi nối da theo đúng thứ tự `gop` (`:58-80`); nhớ theo (id, thân) như
  lưới. Vật liệu: lấy `bo.vat_lieu`/màu gốc nếu có, không thì màu đơn. Tóc: `da_mot_xuong(n, Head)` + màu tóc đơn.
- **Mặt:** không cần việc mới cho đợt này (ARKit `Hinh` đã có). Nếu muốn ih/ee/ou/oh đúng hơn: công thức cho mouthStretch L/R,
  mouthFunnel (+13 núm còn lại).
- **Xem (app):** hàm xuất mới (vd `xuat_byte_day_du`) đọc lưới Toc/Vai của dự án hiện tại, gọi `gop_phu` + `tu_arkit` như mục 1;
  nối vào nút xuất (`ung_dung_xuat.rs:64`, `ung_dung_xuat_nen.rs:65`) và CLI (`xuat_cli.rs:81`); giữ hàm cũ. Thêm test thật
  `#[ignore]` nêu trên.

## 6. Câu hỏi cần người dùng quyết
1. Tóc cứng theo đầu (không đung đưa) cho đợt này có chấp nhận không? (Có xương tóc + lò xo = đổi khung thân, việc lớn hơn.)
2. Áo/tóc xuất ở tư thế nghỉ, chạy hoạt ảnh bằng trọng số chuyển từ thân (không mô phỏng vải) — có thể xuyên ở tư thế mạnh. Chấp nhận?
3. Meta VRM: thêm ghi công tóc zHairezt (CC-BY-4.0) và nguồn 3 bộ quần áo vào `references`/`thirdPartyLicenses`? (nối với
   `cau_hoi_meta_vrm.md`).
4. Có thêm 2 cổng MỚI vào `kiem/cong/xuat.toml` (vd XUAT-2.14 gộp phụ, XUAT-3.9 VRM áo+tóc+biểu cảm) và mục mới trong
   `07_xuat_kiem.md` không? (Không sửa cổng cũ.)
5. Trọng số preset (bảng 3b) là đề xuất; giữ hay chỉnh?
