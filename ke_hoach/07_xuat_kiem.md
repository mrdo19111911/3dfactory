# 07 — XUẤT + KIỂM THỬ + ĐÓNG GÓI (mã XUAT, KIEM)
> **Bản gộp 2026-12-10:** đã sửa theo `KIEN_TRUC.md` (file đó thắng khi khác). Đợt toàn cục + trạng thái: `CHECKLIST.md`. Câu hỏi: `CAU_HOI.md`.

## 1. Mục đích
- XUAT: ghi nhân vật (lưới nhiều phần, UV, ảnh, da K xương/đỉnh bất kỳ, nút gạt thưa, hoạt ảnh) ra GLB, VRM 1.0 thật,
  bản web rút gọn; mỗi định dạng một module sau trait `BoXuat`. Chuyển từ `bo_xuong/xuat_glb.py` + `_glb_*.py`.
- KIEM: hạ tầng chung cho MỌI miền: đáp án golden Python↔Rust, so ảnh chụp, đo hiệu năng, kiểm cỡ file/hàm, một lệnh
  `xuong-kiem cong` chạy mọi cổng đạt/trượt và in bảng; quy trình "agent tác giả + agent kiểm độc lập".
- Đóng gói (mục XUAT-7): vai trò CLI plugin cũ, bản phát hành Windows, hướng dẫn, đề xuất dọn file (xoá = cần phép).
- Dữ liệu vào Rust đã ở hệ glTF (mét, y lên, mặt +z) → bộ xuất KHÔNG đổi trục (khác `_glb_dem.doi_truc` của Python).

## 2. Cây crate/module
```
crates/xuong-glb/          GLB: ghi tầng thấp + ĐỌC ra NhanVat/UV/ảnh/vật liệu (XUAT-8.1/8.2, crate gltf; XEM dùng chung — 00_subchat.md)
  lib.rs kieu.rs gia.rs    pub mod | BoDem, GlbTho, LoiGlb | GLB tam giác 1 accessor
  dem.rs                   gom mảng → bufferView căn 4 byte + accessor (min/max, cấm NaN)
  dong_goi.rs              ghi header + chunk JSON (đệm ' ') + chunk BIN (đệm 0)
  tach.rs                  tách GLB → (JSON, BIN), kiểm magic/độ dài/căn 4
  thua.rs                  accessor sparse: ghi (indices+values) và đọc ra mảng đặc
  (đọc accessor: bộ kiểm dùng crate gltf; PNG ở crate xuong-anh)
crates/xuong-xuat/         trait BoXuat + bộ "glb"
  lib.rs kieu.rs gia.rs    pub mod | BoXuat, GoiXuat, TuyChonXuat, KetQuaXuat, ThongKeXuat, LoiXuat | người giả 4 xương
  cay_nut.rs               nút xương cha–con (chỉ số nút = chỉ số xương), `goc_chung` khi nhiều gốc
  skin.rs                  joints + inverseBind (hàng cuối 0,0,0,1)
  cat_da.rs                đóng gói Da CSR → mảng K cố định (bội 4, u8/u16); cắt dùng `Da::cat_k` của lõi
  phap_tuyen.rs            pháp tuyến đỉnh theo diện tích; đỉnh lẻ → (0,1,0)
  luoi.rs                  POSITION/NORMAL/TEXCOORD_0/TANGENT/indices; nhiều primitive chung một skin
  hinh.rs                  nút gạt: sparse (mặc định) | đặc | bỏ; extras.targetNames
  hoat_anh.rs              kênh TRS tuyệt đối, cùng bán cầu, bỏ kênh đứng yên, trục thời gian chung, kênh weights
  vat_lieu.rs              PBR metallic-roughness + ảnh (baseColor/normal/ORM), sampler, image.mimeType
  bo_glb.rs                ráp các phần, impl BoXuat "glb"
  doi_ten.rs               bảng tên xương VRM → Unity Humanoid (tuỳ chọn), khứ hồi 2 chiều
  dang_ky.rs               KhoBoXuat: tra bộ xuất theo tên/đuôi
  khu_hoi.rs               (dev/test) đọc lại bằng xuong-glb + xuong_kieu::lbs
crates/xuong-vrm/          bộ "vrm" (VRMC_vrm 1.0 + VRMC_springBone 1.0)
  lib.rs kieu.rs gia.rs    | ThemVrm, MetaVrm, BieuCamVrm, ChuoiLoXoVrm | khung giả đủ 55 tên VRM
  humanoid.rs meta.rs bieu_cam.rs lo_xo.rs nhin.rs tu_the_t.rs bo_vrm.rs
crates/xuong-kiem-vrm/     bộ kiểm VRM tự viết theo đặc tả (do agent KHÁC agent viết xuong-vrm)
  lib.rs kieu.rs gia.rs    | MaLoi, LoiVrm{ma, muc, duong_dan, mo_ta} | 7 file mẫu (6 hỏng, 1 đúng)
  qt_gltf.rs qt_humanoid.rs qt_meta.rs qt_bieu_cam.rs qt_lo_xo.rs   mỗi file một nhóm quy tắc
  main.rs                  bin `kiem-vrm <tep> [--json]`, mã thoát = 0 khi 0 lỗi
crates/xuong-xuat-web/     bộ "web": nướng xương mặt → nút gạt, gỡ xương mặt, cắt K=4/8, nén
  lib.rs kieu.rs gia.rs nuong_mat.rs go_xuong_mat.rs rut_khoa.rs anh_nho.rs bo_web.rs
crates/xuong-npz/   thuộc miền LÕI (file 01; 00_subchat.md), KIEN_TRUC #1
crates/xuong-anh/   (KIEM-1.5) lib.rs kieu.rs gia.rs png.rs (crate png) bmp.rs (BMP/PPM) so.rs (so_anh: % điểm lệch, PSNR) mip.rs (mipmap CPU)
crates/xuong-kiem/         bin `xuong-kiem`
  lib.rs kieu.rs gia.rs    | Mang, Nguong, KetQuaSo, CaDapAn, Cong, KetQuaCong, SoAnh, BaiDo
  dap_an.rs                báo đáp án cũ: so sha256 trong `_mo_ta` của `xuong/vang/**.npz` với file Python hiện tại
  chup.rs                  gọi xuong-xem.exe (biến môi trường) để chụp ảnh một GLB
  do.rs                    đo hiệu năng: khởi động 1 + N lần, trung vị/p90, so mốc
  co_file.rs               đếm dòng file, độ dài hàm, lib.rs chỉ `pub mod`, crate có kieu.rs + gia.rs
  cong.rs bang.rs          đọc kiem/cong/*.toml, chạy có hạn giờ, đọc `DO ten=so`; in bảng + JSON
  bien_ban.rs main.rs      tổng hợp biên bản kiểm; lệnh con cong|so|anh|chup|do|co|bien-ban
xuong/kiem/  anh_chuan/<mien>/  anh_moi/  cong/<mien>.toml  do/  bien_ban/<ID>.toml
xuong/vang_py/sinh_xuat.py → xuong/vang/xuat/ (golden, định dạng của 01)
xuong/phat_hanh/dong_goi.ps1   xuong/HUONG_DAN.md   xuong/HUONG_DAN_XUAT.md   xuong/kiem/de_xuat_xoa.tsv
```

## 3. Interface (Rust)
```rust
// xuong-xuat/src/kieu.rs   (NhanVat, ChuyenDong, VatLieu, Anh, BieuCamXuong lấy từ xuong-kieu)
pub struct GoiXuat<'a> {
    pub ten: &'a str, pub nhan_vat: &'a NhanVat, pub chuyen_dong: &'a [ChuyenDong],
    pub vat_lieu: &'a [VatLieu], pub anh: &'a [Anh],            // Anh = byte PNG/JPEG sẵn hoặc RGBA8 thô
    pub vrm: Option<&'a ThemVrm>, pub bieu_cam: Option<&'a dyn BieuCamXuong>,  // chỉ "vrm" / "web" dùng
}
pub enum CachGhiHinh { Thua, Dac, Bo }
pub enum BangTen { Vrm, Unity }
pub struct TuyChonXuat { pub so_xuong_moi_dinh: u8 /*0 = đủ dùng*/, pub hinh: CachGhiHinh,
                         pub bang_ten: BangTen, pub anh_canh_toi_da: u32 }
pub struct ThongKeXuat { pub so_nut: u32, pub so_xuong: u32, pub so_dinh: u32, pub so_tam: u32, pub so_hinh: u32,
    pub so_hoat_anh: u32, pub so_khung: u32, pub co_tep: u64, pub trong_so_cat_lon_nhat: f32,
    pub kieu_khop: KieuKhop /*U8|U16*/, pub bo_qua: Vec<String>, pub mili_giay: f64 }
pub struct KetQuaXuat { pub byte: Vec<u8>, pub thong_ke: ThongKeXuat, pub canh_bao: Vec<String> }
pub enum LoiXuat { DauVaoSai(String), ThieuXuongVrm(Vec<String>), QuaGioiHan(String) }
pub trait BoXuat: Send + Sync {          // hàm thuần: không ghi đĩa; người gọi tự ghi `byte`
    fn ten(&self) -> &'static str;       // "glb" | "vrm" | "web"
    fn duoi(&self) -> &'static str;      // "glb" | "vrm"
    fn xuat(&self, goi: &GoiXuat, tc: &TuyChonXuat) -> Result<KetQuaXuat, LoiXuat>;
}
// xuong-glb/src/kieu.rs
pub struct BoDem { .. }   // them_f32/u8/u16/u32(du, KieuPhan, Option<Dich>, min_max) -> u32; them_thua(..) -> u32;
                          // them_anh(byte, mime) -> u32 (bufferView); dong_goi(self, json: Value) -> Vec<u8>
pub struct GlbTho { pub json: serde_json::Value, pub bin: Vec<u8> }
pub fn tach(byte: &[u8]) -> Result<GlbTho, LoiGlb>;
// xuong-kiem/src/kieu.rs
pub struct Nguong { pub tuyet_doi: f64, pub tuong_doi: f64 }                              // dùng xuong_vang
pub struct KetQuaSo { pub lech_max: f64, pub rms: f64, pub vi_tri: Vec<usize>, pub dat: bool } // dùng xuong_vang
pub fn so_mang(a: &Mang, b: &Mang, n: Nguong) -> KetQuaSo;                                   // dùng xuong_vang
pub struct CaDapAn { pub mien: String, pub ten: String, pub vao: BTreeMap<String, Mang>,   // dùng xuong_vang
                     pub ra: BTreeMap<String, Mang>, pub meta: MetaDapAn }
pub struct Cong { pub id: String, pub mo_ta: String, pub lenh: Vec<String>, pub doc: CachDoc, pub qua_gio_giay: u32 }
pub enum CachDoc { MaThoat, DoSo { ten: String, toi_da: Option<f64>, toi_thieu: Option<f64> } }
pub struct KetQuaCong { pub id: String, pub trang_thai: TrangThai /*Dat|Truot|BoQua|LoiChay*/,
                        pub do_duoc: Option<f64>, pub nguong: String, pub giay: f64 }
pub struct SoAnh { pub ti_le_lech: f64, pub psnr_db: f64 }   // dùng xuong_anh::SoAnh (ngưỡng mặc định kênh 8/255, KIEN_TRUC #8)
```
Dữ liệu giả: `xuong-xuat::gia` = người 4 xương (giống `bo_xuong/gia.py`) + 1 nút gạt thưa + 16 khung + ảnh 4×4;
`BoXuatGia` trả byte cố định. `xuong-kiem::gia` = 2 ca đáp án trong bộ nhớ + 4 cổng giả (3 đạt, 1 trượt).
`xuong-kiem-vrm::gia` = 7 GLB nhỏ dựng trong code. Mọi crate chạy/test riêng được trước khi miền khác xong.

Định dạng golden theo 01 (KIEN_TRUC #5): `xuong/vang/<mien>/<ca>.npz` (khoá `vao.*`, `ra.*`, `_mo_ta` JSON có sha256
nguồn), sinh bằng `xuong/vang_py/sinh_<mien>.py` dùng `chung.py`; GLB Python lớn để cạnh: `xuong/vang/xuat/<ca>.glb`.
So mảng bằng `xuong_vang` (Nguong, KetQua). Python đổi sang glTF trước khi ghi.
Cổng: `xuong/kiem/cong/<mien>.toml`, mỗi `[[cong]]` có id (= ID checklist), mo_ta, lenh, doc ("ma_thoat" hoặc
"DO <ten>"), toi_da/toi_thieu, qua_gio_giay. Lệnh in dòng `DO <ten>=<số>` để báo số đo.

## 4. Phụ thuộc
- Vào: LOI (`xuong-kieu`: NhanVat, BoKhung, Da CSR, HinhThua, ChuyenDong, TuThe, lbs, cuc_bo, the_gioi, ten_vrm),
  DA (UV, ảnh da), MAT (ARKit 52 thưa, xương mặt, tư thế từng biểu cảm), TOC/VAI (chuỗi lò xo, va chạm),
  XEM (`xuong-xem.exe` chụp theo biến môi trường), GD (crate ứng dụng nối mọi thứ).
- Ra: mọi miền dùng `xuong-kiem` (golden, so, cổng) và `xuong-npz`; GD dùng `KhoBoXuat`; XEM đọc GLB do XUAT ghi.

## 5. Checklist
ID | việc | tiêu chuẩn pass | file sở hữu | phụ thuộc | cỡ | trạng thái
---|---|---|---|---|---|---
XUAT-1.1 | khung crate xuong-glb | `cargo test -p xuong-glb` qua; gia ghi GLB mà `gltf::Gltf::from_slice` đọc Ok | xuong-glb/{Cargo.toml,lib,kieu,gia}.rs | — | S | chưa
XUAT-1.2 | BoDem | mọi byteOffset %4=0; NaN/inf → Err; min/max khớp chính xác; 5 kiểu thành phần | dem.rs | 1.1 | S | chưa
XUAT-1.3 | đóng gói GLB | header.length = cỡ file; JSON/BIN căn 4; crate gltf đọc 3 file giả Ok | dong_goi.rs | 1.2 | S | chưa
XUAT-1.4 | tach.rs: GLB → (JSON, BIN), kiểm magic/độ dài/căn 4 | tách 3 GLB Python (golden xuat) ra JSON parse được + BIN đúng độ dài; GLB hỏng → LoiGlb rõ | tach.rs | 1.1, KIEM-2.2 | S | chưa
XUAT-1.5 | accessor sparse | 1000 mảng ngẫu nhiên khứ hồi khớp tuyệt đối; gltf crate đọc ra mảng đặc giống hệt; cỡ ≤ n_khác0×16+64 B | thua.rs | 1.2 | S | chưa
XUAT-1.6 | ~~PNG lưu thô~~ ĐÃ GỘP → KIEM-1.5 (xuong-anh dùng crate png) | crc32("123456789")=0xCBF43926; adler32("Wikipedia")=0x11E60398; `zlib.decompress` Python khứ hồi ảnh 2048² khớp byte | png.rs | 1.1 | S | bỏ
XUAT-2.1 | khung crate xuong-xuat + gia | `cargo test -p xuong-xuat` qua với BoXuatGia; gia hợp lệ theo `NhanVat::kiem` | xuong-xuat/{Cargo.toml,lib,kieu,gia}.rs | LOI-1.1 | S | chưa
XUAT-2.2 | cây nút | 8 ca golden: tên + children + scene giống hệt Python; TRS lệch ≤1e-6 | cay_nut.rs | 2.1, KIEM-2.2 | S | chưa
XUAT-2.3 | skin | IBM lệch golden ≤1e-6; hàng cuối đúng (0,0,0,1) | skin.rs | 2.1 | S | chưa
XUAT-2.4 | đóng gói Da CSR → K cố định (bội 4, 4..64; u8/u16); cắt dùng Da::cat_k của lõi | chỉ số khớp golden 100%; trọng số ≤1e-7; phần cắt ≤1e-9; Σw = 1 ± 1e-5; ô 0 → khớp 0; >255 xương → u16 | cat_da.rs | 2.1, KIEM-2.2, LOI-1.4 | M | chưa
XUAT-2.5 | pháp tuyến | lệch golden ≤1e-6; ‖n‖=1±1e-5 | phap_tuyen.rs | 2.1 | S | chưa
XUAT-2.6 | lưới nhiều primitive | 3 primitive (thân/tóc/áo) chung skin: gltf crate đọc đủ; chỉ số u16 khi N<65536; TEXCOORD_0 lệch 0 | luoi.rs | 2.4, 2.5, 1.3 | M | chưa
XUAT-2.7 | nút gạt thưa | dựng đặc lại lệch golden ≤1e-7 m; cỡ phần nút gạt ≤1,1×Σ(đỉnh khác 0)×16 B; chế độ Dac khớp Python | hinh.rs | 1.5, 2.1 | S | chưa
XUAT-2.8 | hoạt ảnh | số kênh xoay/tịnh tiến/hình mỗi animation = golden; giá trị ≤1e-6; q_f·q_{f−1} ≥ 0 mọi f; 1 trục thời gian/animation | hoat_anh.rs | 2.1, KIEM-2.2 | M | chưa
XUAT-2.9 | vật liệu + ảnh | gltf crate đọc ra ảnh đúng từng byte; không vật liệu → "da" (0.80,0.62,0.52,1) | vat_lieu.rs | KIEM-1.5, 2.1 | S | chưa
XUAT-2.10 | khứ hồi: đọc lại bằng xuong-glb + gắn da xuong_kieu::lbs | dựng lại GLB Python golden khớp lưới golden ≤0,01 mm mọi khung | khu_hoi.rs | XUAT-8.1, KIEM-2.2 | M | chưa
XUAT-2.11 | bộ "glb" | khứ hồi ≤0,05 mm mọi khung, 8 ca ngẫu nhiên + người thật; thống kê trùng Python (trừ co_tep); Python `doc_glb` đọc được bản Dac; người thật 36k đỉnh ghi ≤300 ms | bo_glb.rs | 2.2–2.10 | M | chưa
XUAT-2.12 | kho bộ xuất | tìm theo tên/đuôi đúng; trùng tên → Err | dang_ky.rs | 2.1 | S | chưa
XUAT-2.13 | đổi tên xương | 55 tên VRM có đích Unity; khứ hồi 2 chiều = đồng nhất | doi_ten.rs | 2.1, LOI-1.8 (bảng TenVrm ở lõi) | S | chưa
XUAT-3.1 | khung crate xuong-vrm | test qua với khung giả 55 xương | xuong-vrm/{Cargo.toml,lib,kieu,gia}.rs | 2.1 | S | chưa
XUAT-3.2 | humanoid | dict trùng `_glb_vrm.vrm_mo_rong` golden; thiếu bắt buộc → Err nêu đủ tên | humanoid.rs | 3.1 | S | chưa
XUAT-3.3 | meta | kiem-vrm nhóm meta 0 lỗi; enum ∈ tập đặc tả; mặc định bảo thủ (chỉ tác giả, phi thương mại) | meta.rs | 3.1 | S | chưa
XUAT-3.4 | expressions | 18 preset VRM có ≥1 bind; 52 ARKit trong custom; kiem-vrm nhóm biểu cảm 0 lỗi | bieu_cam.rs | XUAT-3.1 (test bằng gia; bảng thật từ MAT-7.4 do app truyền vào) | M | chưa
XUAT-3.5 | spring bone (chỉ VRM 1.0) | số chuỗi/collider = đầu vào; kiem-vrm nhóm lò xo 0 lỗi | lo_xo.rs | XUAT-3.1, LOI-1.8 (kiểu lò xo ở lõi) | M | chưa
XUAT-3.6 | lookAt + firstPerson | kiem-vrm 0 lỗi; lookAt kiểu bone khi có leftEye/rightEye | nhin.rs | 3.1 | S | chưa
XUAT-3.7 | dựng lại tư thế T | cánh tay lệch ngang ≤3°, mặt hướng +Z ±2°; lưới T = LBS ≤0,05 mm; hoạt ảnh sau rebind vẫn khứ hồi ≤0,05 mm | tu_the_t.rs | 3.1 | L | chưa
XUAT-3.8 | bộ "vrm" | kiem-vrm 0 lỗi trên người thật + 3 ca giả; khứ hồi GLB đạt; ghi ≤400 ms | bo_vrm.rs | 3.2–3.7, 2.11, XUAT-4.6 | M | chưa
XUAT-4.1 | khung crate xuong-kiem-vrm + 7 mẫu | 6 mẫu hỏng mỗi cái đúng 1 mã lỗi; mẫu đúng 0 lỗi; mẫu viết bằng JSON + byte tay, KHÔNG dùng xuong-glb (độc lập bộ ghi) | xuong-kiem-vrm/{Cargo.toml,lib,kieu,gia}.rs | LOI-0.1 | S | chưa
XUAT-4.2 | quy tắc glTF lõi | accessor trong buffer, căn, joints < số joints, Σweights=1±2e-3, cây nút không vòng, input thời gian tăng | qt_gltf.rs | 4.1 | M | chưa
XUAT-4.3 | quy tắc humanoid | 15 bắt buộc; không trùng node; phân cấp cha–con theo bảng đặc tả; tư thế T; hướng +Z | qt_humanoid.rs | 4.1 | M | chưa
XUAT-4.4 | quy tắc meta + biểu cảm | trường bắt buộc; enum hợp lệ; bind trỏ mesh/target có thật; weight ∈ [0,1] | qt_meta.rs, qt_bieu_cam.rs | 4.1 | S | chưa
XUAT-4.5 | quy tắc lò xo | joints là node; hitRadius ≥0; colliderGroups chỉ số hợp lệ; một node không ở 2 chuỗi | qt_lo_xo.rs | 4.1 | S | chưa
XUAT-4.6 | bin kiem-vrm | 7 mẫu đúng kỳ vọng; người thật ≤0,5 s; `--json` parse được | main.rs | 4.2–4.5 | S | chưa
XUAT-5.1 | khung crate xuong-xuat-web | test qua với gia (đầu 6 xương mặt, 3 biểu cảm) | xuong-xuat-web/{Cargo.toml,lib,kieu,gia}.rs | 2.1 | S | chưa
XUAT-5.2 | nướng xương mặt → nút gạt | nút gạt w=1 vs lưới đủ xương ở tư thế đó ≤0,1 mm; tổ hợp 2 biểu cảm ≤1 mm; bỏ |Δ|<1e-5 m | nuong_mat.rs | XUAT-5.1, LOI-1.8 (trait BieuCamXuong ở lõi; test bằng gia) | M | chưa
XUAT-5.3 | gỡ xương mặt | trọng số dồn về tổ tiên còn giữ; tư thế nghỉ lệch 0; số xương ≤ thân+phụ+4 | go_xuong_mat.rs | 5.1 | S | chưa
XUAT-5.4 | rút khoá + thu ảnh | bỏ khoá nằm trên nội suy (≤0,1° và ≤0,1 mm); lệch lưới mọi khung ≤0,5 mm; ảnh ≤2048 cạnh | rut_khoa.rs, anh_nho.rs | 5.1 | M | chưa
XUAT-5.5 | bộ "web" | K=8 phần cắt = 0 với người hiện tại; K=4 báo số và cảnh báo khi >5%; cỡ ≤6 MB không ảnh, ≤15 MB có ảnh 2048; mở ở `viewer/xem_song.html` (K=4) và `xem_song_b.html` (K=8) 0 lỗi console; ≤1,5 s | bo_web.rs | 5.2–5.4, 2.11 | M | chưa
XUAT-6.1 | ghi chú Blender/Unity/Unreal | mỗi động cơ ≤10 bước + bảng trục/tỉ lệ/tên xương; ≤150 dòng | HUONG_DAN_XUAT.md | 2.11, 3.8 | S | chưa
XUAT-6.2 | kiểm nhập Blender | `blender -b --python kiem/blender_nhap.py -- <glb>`: cao lệch ≤1 mm, số xương/shape key/action = thống kê xuất | kiem/blender_nhap.py | 2.11 | S | chưa
XUAT-7.1 | vai trò CLI cũ (bảng mục 7) (đổi luồng nguoi_khung.toml làm ở GD-9.2) | GD xác nhận; plugin `khung` (Python) chạy song song `khung_rs` tới khi mọi cổng golden đạt | (chỉ tài liệu này) | — | S | chưa
XUAT-7.2 | gói phát hành Windows | `dong_goi.ps1` ra `phat_hanh/xuong-<ver>-win64.zip` ≤60 MB; giải nén vào thư mục sạch, PATH không Python/cargo: luồng người ra GLB + kiem-vrm 0 lỗi; mỗi exe khởi động ≤1 s | phat_hanh/dong_goi.ps1 | XUAT-2.11, XUAT-3.8, XUAT-5.5, GD-8.1 | M | chưa
XUAT-7.3 | hướng dẫn | ≤200 dòng; agent mới chỉ đọc nó làm được 5 việc: dựng, xem, xuất glb/vrm/web, kiểm | HUONG_DAN.md | 7.2 | S | chưa
XUAT-7.4 | đề xuất dọn | bảng tsv (đường dẫn, lý do, thay bằng, cỡ, điều kiện); MỌI dòng ghi "cần người dùng cho phép"; không tự xoá/di chuyển | kiem/de_xuat_xoa.tsv | 7.2 | S | chưa
XUAT-8.1 | đọc GLB → NhanVat trong xuong-glb (port `xuong-xem/src/doc/` + `tests/doc.rs`; thay XEM-1.3) | test doc cũ qua (chỉ đổi use); người thật: số đỉnh/tam/xương bằng, tổng trọng số lệch < 1e-6 so với bản cũ | xuong-glb/src/doc/{mo,xuong,luoi,hoat}.rs, tests/doc.rs | XUAT-1.1, LOI-1.1 | M | chưa
XUAT-8.2 | đọc UV0 + ảnh nhúng + vật liệu PBR (thay XEM-3.1) | GLB tự dựng có UV + PNG 4×4: UV, điểm ảnh, baseColorFactor đọc đúng 100 % | xuong-glb/src/doc/{uv,anh,vat_lieu}.rs | XUAT-8.1 | M | chưa
KIEM-1.1 | ~~crate xuong-npz~~ ĐÃ GỘP → NGUON-1.1/1.2 | đọc 12 npy numpy sinh (f4,f8,i4,i8,u1,u2,u4,bool, 0-d, rỗng) khớp bit; npz nén + không nén; Fortran-order → Err | xuong-npz/* | — | S | bỏ
KIEM-1.2 | khung crate xuong-kiem + gia | `cargo test -p xuong-kiem` qua | xuong-kiem/{Cargo.toml,lib,kieu,gia}.rs | LOI-0.1 | S | chưa
KIEM-1.3 | ~~so mảng~~ ĐÃ GỘP → LOI-3.1 | 10 test đơn vị: NaN = trượt; ngưỡng biên; vị trí lệch nhất đúng; nguyên so chính xác | so.rs | 1.2 | S | bỏ
KIEM-1.4 | báo đáp án cũ (`xuong-kiem vang-cu`) | sửa 1 byte file Python nguồn → liệt kê đúng các ca bị ảnh hưởng; không đổi → 0 ca | dap_an.rs | KIEM-1.2, LOI-3.1 | S | chưa
KIEM-1.5 | crate xuong-anh: PNG (crate png)/BMP/PPM đọc–ghi, so_anh, mipmap (gộp XEM-2.2, thay XUAT-1.6) | ảnh giống hệt: 0 %, PSNR ∞; lệch 1 px: 1/(W·H); đổi 1 % điểm → 1,00 % ± 0,01; ghi→đọc PNG/BMP trùng từng byte điểm ảnh; mip cuối = trung bình ± 1/255 | xuong-anh/** | LOI-1.1, LOI-0.1 | M | chưa
KIEM-1.6 | chụp ảnh qua xuong-xem | chụp 2 lần cùng GLB: ≤0,1% px lệch, PSNR ≥40 dB; ≤10 s/ảnh | chup.rs | KIEM-1.5, XEM-1.1 | S | chưa
KIEM-1.7 | đo hiệu năng | trung vị/p90 trên N lần; ghi JSON; trượt khi trung vị >1,2× mốc | do.rs | 1.2 | S | chưa
KIEM-1.8 | kiểm cỡ file/hàm | 6 file giả (đúng/sai) báo đúng; quét `xuong/crates` ≤2 s; >300 dòng hoặc hàm >100 = trượt, >200 = cảnh báo; lib.rs chỉ `pub mod`/`pub use`/`//!` | co_file.rs | 1.2 | M | chưa
KIEM-1.9 | chạy cổng + bảng | 4 cổng giả: in 3 ĐẠT 1 TRƯỢT, mã thoát 1; hết giờ → LoiChay; JSON kết quả | cong.rs, bang.rs | 1.2 | M | chưa
KIEM-1.10 | biên bản + bin | `xuong-kiem bien-ban` liệt kê ID xong/đang/chưa từ `kiem/bien_ban/*.toml` | bien_ban.rs, main.rs | 1.3–1.9 | S | chưa
KIEM-2.1 | ~~sinh golden chung (Python)~~ ĐÃ GỘP → LOI-3.2 | chạy 2 lần cùng hạt → mảng trùng bit; meta có sha256 mọi file nguồn | kiem/sinh/_chung.py | — | S | bỏ
KIEM-2.2 | golden của XUAT | 8 ca `_glb_thu` (gốc 1/3, K 4/8/12, lật dấu) + gia + người thật K=8; ra = GLB Python + lưới dựng lại mọi khung + thống kê; tổng ≤200 MB; sinh ≤5 phút | `xuong/vang_py/sinh_xuat.py`, `xuong/vang/xuat/` | LOI-3.2, GHEP-0.3 | M | chưa
KIEM-3.1 | ảnh chuẩn | 4 ca (giả, người nghỉ, đi bộ t=0,5 s, mặt cười) × 3 góc, 512²; người dùng duyệt lần đầu; cổng: ≤0,5% px lệch, PSNR ≥35 dB | `xuong/kiem/anh_chuan/kiem/` | 1.6, 2.11 | S | chưa
KIEM-3.2 | mốc hiệu năng XUAT | ghi mốc glb/vrm/web trên người thật; cổng = mục 2.11/3.8/5.5 | kiem/do/xuat.toml, kiem/do/moc.json | 1.7, 2.11 | S | chưa
KIEM-4.1 | cổng của XUAT + KIEM | mọi mục XUAT/KIEM có ≥1 cổng; `xuong-kiem cong --mien xuat` chạy ≤10 phút | kiem/cong/xuat.toml, kiem/cong/kiem.toml | 1.9 | S | chưa
KIEM-4.2 | cổng toàn dự án | `xuong-kiem cong` chạy cổng của 11 miền ≤15 phút, in bảng ID/miền/đo/ngưỡng/kết quả/giây; mục "xong" phải 100% ĐẠT | (đọc kiem/cong/*.toml của mọi miền) | KIEM-4.1, LOI-99.1, DA-99.1, DONG-99.1, MAT-99.1, TOC-99.1, XEM-99.1 và mục cuối mọi miền (xem CHECKLIST.md) | S | chưa
KIEM-5.1 | quy trình tác giả + kiểm | `kiem/QUY_TRINH.md` ≤80 dòng + `bien_ban/_mau.toml`; chạy thử trọn trên XUAT-1.2 ra 1 biên bản | kiem/QUY_TRINH.md, kiem/bien_ban/_mau.toml | 1.10 | S | chưa

Quy trình tác giả + kiểm (KIEM-5.1): agent tác giả chỉ sửa file sở hữu của mục, xong thì chạy cổng của mục. Agent kiểm là
agent MỚI, chỉ nhận ID + tiêu chuẩn pass + danh sách file (không nhận tóm tắt của tác giả), không sửa code; chạy
`xuong-kiem cong --muc <ID>` và `xuong-kiem co`, đọc code đối chiếu quy ước, ghi `kiem/bien_ban/<ID>.toml`
(ket_luan dat|truot, so_do, ly_do, ngay). Mục chỉ được đánh "xong" khi biên bản "dat". Trượt → trả danh sách lỗi cho tác giả.
Bộ kiểm VRM (XUAT-4.x) phải do agent KHÁC agent viết XUAT-3.x, chỉ đọc đặc tả VRM 1.0, không đọc code xuong-vrm.
Quy trình áp cho MỌI miền: xem KIEN_TRUC §7.

## 6. Đợt song song (tối đa 8 agent cùng lúc)
Đợt toàn cục ở `CHECKLIST.md`; phần dưới chỉ để tham khảo.
- Đợt 0 (chỉ cần stub `xuong-kieu`): XUAT-1.1, 2.1, 3.1, 4.1, 5.1; KIEM-1.1, 1.2, 2.1 → 8 agent.
- Đợt 1: XUAT-1.2, 1.5, 1.6, 2.3, 2.5, 2.12, 2.13, 4.2–4.5 (một agent một file); KIEM-1.3, 1.5, 1.7, 1.8, 1.9, 2.2 → chạy theo lượt 8.
- Đợt 2: XUAT-1.3, 1.4, 2.2, 2.4, 2.7, 2.8, 2.9, 3.2–3.6, 5.2–5.4; KIEM-1.4, 1.6 → lượt 8.
- Đợt 3: XUAT-2.6, 2.10, 2.11, 3.7, 4.6; KIEM-1.10, 4.1 → 7 agent.
- Đợt 4: XUAT-3.8, 5.5, 6.1, 6.2; KIEM-3.1, 3.2, 5.1 → 7 agent. Đợt 5: XUAT-7.x, KIEM-4.2 (cần mọi miền).
- Mỗi mục có một agent kiểm độc lập chạy ngay sau tác giả (không tính vào trần 8 của tác giả nếu máy đủ RAM).
- Chỉ MỘT agent chạy `cargo build/test` toàn workspace một lúc; các agent khác chỉ `cargo test -p <crate mình>`.

## 7. Yêu cầu gửi miền khác
- Đã xử lý ở KIEN_TRUC: NhomLuoi (nhiều phần lưới), MoTaVatLieu, Anh, kiểu lò xo/va chạm, trait BieuCamXuong, TenVrm
  ở lõi (§6); xuong-npz do NGUON sở hữu; golden theo định dạng 01; biến môi trường chụp chung (#9), XEM-1.1 thêm.
- LOI: trong `xuong-kieu` có `NhanVat` nhiều phần lưới (mỗi phần: tam giác, UV tuỳ có, chỉ số vật liệu), `Da` CSR,
  `HinhThua`, `ChuyenDong`, `TuThe`, `lbs()`, `cuc_bo()` (TRS cục bộ mỗi khung), `the_gioi()`, `ten_vrm`; thêm
  `VatLieu`, `Anh {Ma(byte,mime) | Tho(rong,cao,rgba)}`, `ChuoiLoXo`, `VaCham`, trait `BieuCamXuong` (tên, tư thế
  xương mặt của từng biểu cảm, danh sách xương mặt). Bảng 55 tên VRM đặt ở `xuong-kieu` để XUAT và NGUON dùng chung.
- NGUON: dùng `xuong-npz` (KIEM-1.1) thay vì tự viết bộ đọc npz; golden của NGUON ghi theo định dạng mục 3.
- MAT: bảng tổ hợp ARKit → 18 preset VRM (aa/ih/ou/ee/oh, blink…); tư thế xương mặt cho mỗi trong 52 biểu cảm.
- TOC, VAI: xuất chuỗi lò xo + va chạm dạng `ChuoiLoXo`/`VaCham` (tham số theo VRMC_springBone 1.0).
- XEM: biến môi trường `XUONG_XEM_GOC=truoc|ben|sau`, `XUONG_XEM_CO=512x512`, `XUONG_XEM_THOI_GIAN=<giây>`,
  `XUONG_XEM_AN_BANG=1` (chụp không có bảng egui), nền màu cố định — để ảnh chụp lặp lại được.
- GD: lệnh `xuong xuat --dang glb|vrm|web <vao> <ra>` và `xuong kiem` (gọi `xuong-kiem`); plugin Rust nội bộ
  `xuat.*` + `khung_rs.nguoi` cài trait `Plugin` trong crate ứng dụng; thêm crate mới vào `members` của workspace.
- MỌI miền: mỗi mục checklist có cổng trong `kiem/cong/<mien>.toml` (file của miền đó), golden trong
  `xuong/vang/<mien>/`, script sinh `xuong/vang_py/sinh_<mien>.py` (dùng `chung.py`); lệnh đo in `DO <ten>=<số>`.

Vai trò CLI plugin cũ sau khi gộp:
| phần | quyết định đề xuất |
|---|---|
| `xuong-loi` (trait Plugin, KhoPlugin, Luong) | GIỮ — khung luồng TOML vẫn dùng cho máy ngoài |
| `xuong-tien-trinh`, `xuong-luong` | GIỮ — chạy sculta/jolteon/hullyeah/bonedry |
| `xuong-cli` | GIỮ, GD thêm `xuat`, `kiem` |
| plugin `khung` (Python `bo_xuong.ghep`) | GIỮ làm đáp án tới khi mọi golden đạt; sau đó đề xuất bỏ khỏi luồng mặc định (cần phép) |
| plugin `humancreator` | GIỮ (NGUON có thể còn gọi) |
| `luong/nguoi_khung.toml` | CHUYỂN `dung = "khung_rs.nguoi"`; bước `jolteon.render` thay bằng chụp xuong-xem (KIEM-1.6) |

## 8. Crate ngoài, rủi ro, câu hỏi mở
- Crate: `zip` (đã được phép, cho xuong-npz); `gltf` (đã được phép cho xuong-xem; dùng lại làm dev-dependency
  ở xuong-xuat/xuong-kiem-vrm để đọc độc lập); `serde_json`, `toml` (đã có trong workspace).
- flate2: KHÔNG cần xin riêng — crate `png` (đã có trong Cargo.lock) tự nén. Tuỳ chọn, cần phép tải: Khronos glTF-Validator và
  vrm-validator (npm) để đối chiếu bộ kiểm tự viết.
- Rủi ro: (1) tư thế nghỉ hiện hạ tay 50° (`ha_tay_do`) — VRM đòi chữ T nên XUAT-3.7 phải dựng lại bind, dễ lệch
  hoạt ảnh; (2) ảnh chụp phụ thuộc GPU/driver → ảnh chuẩn chỉ so trên cùng máy; (3) sparse accessor: three.js và
  Babylon đọc được, Unreal Interchange chưa rõ → giữ tuỳ chọn Dac; (4) bộ kiểm VRM tự viết có thể hiểu sai đặc tả
  giống bộ ghi → bắt buộc 2 agent khác nhau + đối chiếu validator chính thức nếu được phép; (5) Python `doc_glb`
  không đọc sparse → so chéo dùng chế độ Dac; (6) exe cần CRT MSVC → đề xuất `crt-static` trong cấu hình build.
- Câu hỏi mở: giấy phép/meta VRM mặc định (tác giả, quyền dùng)? Bản phát hành có kèm dữ liệu nhân vật newcharmorph
  không (giấy phép dữ liệu)? Máy có Unity/Unreal để kiểm thật không (hiện chỉ kiểm thật được Blender)? Bản Unreal có
  cần đổi tên xương sang kiểu khác không (mặc định giữ tên VRM, không dùng gì của Epic)? Ngưỡng cỡ web 6/15 MB có hợp?
  Dọn Python: người dùng đã chốt giữ `bo_xuong` làm đáp án — chỉ đề xuất dọn `plugins/khung/chay.py`,
  `crates/xuong-xem/src/main.rs.cho`, nháp scratchpad; tất cả cần người dùng cho phép.
- Câu hỏi mở đã gom vào `CAU_HOI.md`.
