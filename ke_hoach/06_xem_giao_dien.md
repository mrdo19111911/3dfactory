# 06 — XEM + GIAO DIỆN (mã XEM, GD)
> **Bản gộp 2026-12-10:** đã sửa theo `KIEN_TRUC.md` (file đó thắng khi khác). Đợt toàn cục + trạng thái: `CHECKLIST.md`. Câu hỏi: `CAU_HOI.md`.

## 1. Mục đích
- **XEM**: vẽ người mức phim trong cửa sổ và ngoài màn hình (chụp, quay): vật liệu da/tóc/vải/mắt, đèn, bóng, nền;
  chọn và xoay xương bằng chuột; gắn da nhanh với lưới lớn. Bộ vẽ KHÔNG biết nhân vật là gì — chỉ nhận lưới + vật liệu.
- **GD**: crate ứng dụng là nơi DUY NHẤT ghép mọi miền: màn hình tạo nhân vật, bảng chuyển động + dòng thời gian,
  mô hình trạng thái + lệnh (hoàn tác/làm lại), lưu/mở dự án, thư viện mẫu, lỗi không sập, tính lại theo tầng.

### Hiện trạng đã đọc (`crates/xuong-xem/src`, 4 271 dòng kể test) — các mục "xong" ở bảng 5 dựa trên đây
| Phần | Đã có |
|---|---|
| `doc/` | GLB → `NhanVat`: gộp mọi lưới, da CSR từ MỌI bộ JOINTS_n/WEIGHTS_n, nút gạt thưa + tên (`extras.targetNames`), hoạt ảnh lấy mẫu đều; kiểm accessor tràn. CHƯA đọc UV, ảnh, vật liệu; chỉ skin đầu tiên |
| `da.rs` | Gắn da CPU một luồng: nút gạt → trộn ma trận 3×4 → pháp tuyến mượt; không cấp phát mỗi khung. Người thật 36 030 đỉnh/110 xương ≈ 0,9 ms |
| `hoat.rs` | Lấy mẫu hoạt ảnh lặp kín, slerp đường ngắn |
| `ve/` | winit 0.30 + wgpu 30 (MSAA 4, Depth32): máy quay quỹ đạo (có test), 1 shader da màu đặc + 2 đèn + trời, khung dây, sàn lưới, đoạn xương xuyên da, vùng 3D trừ bảng, chụp BMP/PPM, `XUONG_XEM_THOAT_SAU/CHUP/KHONG_VSYNC` |
| `bang/` | egui 0.38: Thông tin, Góc nhìn, Chuyển động, Nút gạt (lọc, tự tay), cây Xương + xoay tay bằng 3 thanh; phông máy có dấu. Bảng SỬA THẲNG `TrangThai` (chưa có lệnh/hoàn tác) |
| `ung_dung*.rs` | Ghép + nạp lại nóng theo (giờ sửa, cỡ), file hỏng giữ bản cũ, bỏ gắn da khi tư thế không đổi |
| test | `tests/{da,doc,bang,ung_dung}.rs` + `ve/may_quay_thu.rs` + `chup` (41 `#[test]`); bảng đã chạy KHÔNG cửa sổ bằng `egui::RawInput`; `examples/thu_ve.rs` thử riêng bộ vẽ |
| Chưa có | UV/ảnh/vật liệu, bóng đổ, tóc/vải/mắt, chọn xương bằng chuột, gizmo, PNG, quay dãy ảnh, đa luồng/GPU, lệnh + hoàn tác, lưu dự án, chạy ngoài màn hình (offscreen) |

## 2. Cây crate/module (mỗi file < 200 dòng; `lib.rs` chỉ `pub mod`)
```
xuong-gan-da/   ĐÃ BỎ (KIEN_TRUC #2): CPU → xuong-da (DA-1.2, DA-1.9); GPU → xuong-ve/src/gpu_da/ (XEM-8.3); hoat.rs → xuong_kieu::doi_hoat
xuong-doc-glb/  ĐÃ BỎ (00_subchat.md): đọc GLB → NhanVat/UV/ảnh/vật liệu nằm trong xuong-glb (miền XUẤT, XUAT-8.1/8.2);
                XEM dùng xuong-glb; xuong-xem/src/doc giữ nguyên tới khi xuong-glb đọc tương đương
xuong-ve/       (XEM) bộ vẽ tổng quát: chỉ biết lưới, vật liệu, đèn, máy quay, đoạn thẳng
  kieu.rs     Canh, VatVe, LuoiVe, VatLieu*, Den, Nen, AnhRgba8 (từ xuong-kieu), Tia, trait UngDung, trait BoVe
  gia.rs      cảnh giả: ống nhấp nhô + khối cầu da + dải tóc + tấm vải + mắt cầu
  thiet_bi.rs cua_so.rs vong.rs giao_dien.rs may_quay.rs duong.rs ong_dan.rs   (từ ve/ cũ)
  ngoai_man.rs vẽ không cửa sổ (texture đích, cỡ tuỳ ý)       kho_luoi.rs  bộ đệm theo IdLuoi, ghi phần đổi
  kho_anh.rs  tải ảnh + mipmap CPU            tiep_tuyen.rs tiếp tuyến theo UV (thuần CPU)
  vl_da.rs + da.wgsl     vl_toc.rs + toc.wgsl     vl_vai.rs + vai.wgsl     vl_mat.rs + mat.wgsl
  den.rs  hằng đèn + ánh trời     bong.rs  bản đồ bóng đèn chính     nen.rs  nền dải màu/sàn/bóng tiếp xúc
  tong_mau.rs ACES + sRGB          chon.rs  tia từ chuột, đoạn gần nhất, tia–tam giác (thuần toán)
  gizmo.rs  vẽ 3 vòng + toán kéo vòng → góc       chup.rs  BMP/PPM (PNG qua xuong-anh)     quay.rs  dãy ảnh dt cố định
  chup_lon.rs  chụp PNG cỡ tuỳ ý (XEM-7.1)        toc_the.rs  tóc thẻ (XEM-5.2)
  gpu_da/ (feature "gpu") ong.rs, gan.wgsl, doc_ve.rs (XEM-8.3)
  (so ảnh ở crate xuong-anh, KIEM-1.5)            do.rs  bộ đo khung/giây, ms từng giai đoạn
xuong-bang/     (GD) các bảng egui; chỉ ĐỌC dữ liệu xem, chỉ PHÁT `Lenh`; không wgpu
  kieu.rs     Lenh, cac Xem* (dữ liệu chỉ đọc của từng bảng), trait Bang
  gia.rs      dữ liệu giả cho MỌI bảng      phong.rs  (từ bang/phong.rs)
  thong_tin.rs goc_nhin.rs nut_gat.rs cay_xuong.rs   (từ bang/muc_*.rs, đổi sang phát Lenh)
  tao_than.rs  tao_mat.rs  chon_toc.rs  chon_do.rs  chuyen_dong.rs  dong_thoi_gian.rs  thu_vien.rs  bao_loi.rs
  bo_cuc.rs   ghép các bảng thành dải trái/phải/dưới + thẻ (tab)
  examples/bang.rs  `cargo run -p xuong-bang --example bang -- <ten_bang>` mở MỘT bảng với dữ liệu giả
xuong-app/      (GD) nơi DUY NHẤT phụ thuộc mọi miền; bin `xuong-xem` (giữ tên cho `xuong --cua-so`)
  main.rs     chỉ đọc đối số + gọi ung_dung::chay     kieu.rs  DuAn, TangId, KetQuaTang, LoiApp
  gia.rs      các tầng giả (mỗi tầng ngủ k ms, đếm lần tính)
  du_an.rs    DuAn (toàn tham số, KHÔNG chứa lưới)     lenh.rs  ap(&mut DuAn, Lenh) -> Lenh đảo
  lich_su.rs  hoàn tác/làm lại, gộp một lần kéo         tang.rs  đồ thị tầng + cờ bẩn
  tho.rs      luồng nền tính tầng, huỷ theo thế hệ
  ghep/mod.rs (GD-1.0 khai) + ghep/{than,da,mat,toc_vai,dong}.rs (GD-7.1, 7.3–7.6)  gọi trait các miền → KetQuaTang
  canh.rs     KetQuaTang → xuong_ve::Canh                tep.rs   lưu/mở `.xuong.json`, ghi an toàn
  nang_cap.rs nâng phiên bản (GD-4.2)                   tu_luu.rs tự lưu (GD-4.2)
  thu_vien.rs quét thư mục mẫu                          loi.rs   catch_unwind quanh tầng, nhật ký lỗi
  chon.rs     chuột → xương (dùng xuong_ve::chon)        nap_lai.rs  dò file GLB đổi (từ ung_dung_nap.rs)
  ung_dung.rs impl xuong_ve::UngDung                    tre.rs   đo ms từ Lenh tới khung hiện
```
Crate cũ `xuong-xem`: bỏ khỏi `members` sau khi tách xong; XOÁ thư mục chỉ khi người dùng đồng ý.

## 3. Interface chính
```rust
// xuong-ve::kieu
pub type IdLuoi = u32; pub type IdAnh = u32;
pub struct AnhRgba8 { pub rong: u32, pub cao: u32, pub dl: Vec<u8>, pub srgb: bool } // (định nghĩa ở xuong-kieu, xuong-ve pub use)
pub struct LuoiVe { pub vi_tri: Vec<Vec3>, pub phap: Vec<Vec3>, pub uv: Option<Vec<Vec2>>,
                    pub tam: Vec<[u32; 3]>, pub dong: bool /* đỉnh đổi mỗi khung */ }
pub enum VatLieu { Don([f32; 3]), Da(VlDa), Toc(VlToc), Vai(VlVai), Mat(VlMat) }
pub struct VlDa  { pub mau: Option<IdAnh>, pub mau_goc: [f32;3], pub phap: Option<IdAnh>, pub nham: f32,
                   pub tan_xa: [f32;3] /* màu dưới da */, pub ban_kinh_tan_xa: f32 /* m */ }
pub struct VlToc { pub mau: [f32;3], pub anh_alpha: Option<IdAnh>, pub lech_bong: [f32;2], pub nham: f32 }
pub struct VlVai { pub mau: Option<IdAnh>, pub mau_goc: [f32;3], pub phap: Option<IdAnh>, pub bong_mo: f32 /* sheen */ }
pub struct VlMat { pub mong: Option<IdAnh>, pub chiet_suat: f32, pub sau_mong: f32 }
pub struct VatVe { pub luoi: IdLuoi, pub vat_lieu: VatLieu, pub hien: bool, pub ma_chon: u32 }
pub struct Den { pub huong: Vec3, pub mau: [f32;3], pub cuong_do: f32, pub bong: bool }
pub enum Nen { DaiMau([f32;3],[f32;3]), Phang([f32;3]) }
pub struct Canh<'a> { pub vat: &'a [VatVe], pub den: &'a [Den], pub nen: Nen, pub san: bool,
                      pub doan: &'a [Doan], pub gizmo: Option<Mat4>, pub khung_day: bool,
                      pub lenh_cam: Option<LenhCam>, pub hop: (Vec3, Vec3) }
pub trait BoVe {                                   // cài 2 lần: trong cửa sổ và ngoài màn hình (cùng mã)
    fn tai_luoi(&mut self, l: &LuoiVe) -> IdLuoi;
    fn ghi_dinh(&mut self, id: IdLuoi, dau: u32, vi_tri: &[Vec3], phap: &[Vec3]); // chỉ đoạn đổi
    fn tai_anh(&mut self, a: &AnhRgba8) -> IdAnh;
    fn bo(&mut self, id: IdLuoi);
}
pub trait UngDung { fn giao_dien(&mut self, ctx: &egui::Context);
    fn khung(&mut self, dt: f32, bv: &mut dyn BoVe) -> Canh<'_>; fn tieu_de(&self) -> String;
    fn chuot(&mut self, _t: Tia, _su_kien: SuKienChuot) -> bool { false } } // true = đã dùng, máy quay bỏ qua
pub fn chay(u: Box<dyn UngDung>) -> Result<(), String>;
pub fn ve_ngoai(u: &mut dyn UngDung, rong: u32, cao: u32, may: &MayQuay, dt: f32) -> Result<AnhRgba8, String>;
// xuong-ve::chon / gizmo / so_anh (thuần toán, test không GPU)
pub fn tia(may: &MayQuay, px: Vec2, vung: [u32;4]) -> Tia;
pub fn doan_gan_nhat(t: &Tia, doan: &[Doan], nguong_px: f32, may: &MayQuay, vung: [u32;4]) -> Option<usize>;
pub fn tia_tam_giac(t: &Tia, dinh: &[Vec3], tam: &[[u32;3]]) -> Option<(usize, f32)>;
pub fn keo_vong(t0: &Tia, t1: &Tia, tam: Vec3, truc: Vec3) -> f32; // góc rad
pub struct SoAnh { pub phan_tram_lech: f32, pub psnr: f32 }                       // → xuong_anh::so_anh (KIEM-1.5)
pub fn so_anh(a: &AnhRgba8, b: &AnhRgba8, nguong_kenh: u8) -> Result<SoAnh, String>; // → xuong_anh::so_anh (KIEM-1.5)
// xuong-gan-da  → trait GanDa ở xuong-kieu, cài ở xuong-da; GanDaGpu ở xuong-ve::gpu_da
pub fn gan_da(nv: &NhanVat, tt: &TuThe, cfg: &CauHinhGan, bd: &mut BoDem, ra: &mut LuoiRa); // tự chọn 1/n luồng
#[cfg(feature="gpu")] pub struct GanDaGpu; impl GanDaGpu { pub fn moi(may:&wgpu::Device, nv:&NhanVat)->Self;
    pub fn gan(&mut self, hang:&wgpu::Queue, tt:&TuThe) -> &wgpu::Buffer /* vi_tri+phap, BoVe dùng thẳng */ }
// xuong-glb
pub fn doc_glb(tep: &Path) -> Result<TepDoc, String>; // TepDoc { nv: NhanVat, uv, anh: Vec<AnhRgba8>, vat_lieu: Vec<MoTaVatLieu> }
// xuong-bang::kieu
pub enum Lenh { DatThanh { tang: TangId, ten: String, cu: f32, moi: f32 }, ChonToc { cu: Option<String>, moi: Option<String> },
    MacDo { id: String, mac: bool }, ChonClip { cu: Option<String>, moi: Option<String> }, DatGiay(f32), Phat(bool),
    XoayXuong { xuong: String, cu: Quat, moi: Quat }, DatNutGat { ten: String, cu: Option<f32>, moi: Option<f32> },
    ApMau { cu: Box<DuAnTomTat>, moi: Box<DuAnTomTat> } /* DuAnTomTat định nghĩa ở xuong-bang::kieu */, Xem(LenhXem) /* góc nhìn, khung dây: không vào lịch sử */,
    BatDauKeo, KetThucKeo /* gộp các lệnh giữa hai mốc thành 1 bước */ }
pub trait Bang { type Xem; fn ten(&self) -> &'static str; fn ve(&mut self, ui: &mut egui::Ui, xem: &Self::Xem, ra: &mut Vec<Lenh>); }
// xuong-app
pub struct DuAn { pub phien_ban: u32, pub than: BTreeMap<String,f32>, pub mat: BTreeMap<String,f32>, pub toc: Option<String>,
    pub do: BTreeSet<String>, pub clip: Option<String>, pub giay: f32, pub xoay_tay: BTreeMap<String,Quat>,
    pub nut_gat_tay: BTreeMap<String,f32>, pub may_quay: Option<[f32;6]> }            // PartialEq, so bằng nhau
pub enum TangId { Than, Xuong, Da, Mat, Toc, Vai, Dong, GanDa, Ve }
pub struct LichSu { lui: Vec<Vec<Lenh>>, toi: Vec<Vec<Lenh>> } // hoan_tac(&mut DuAn) / lam_lai(&mut DuAn)
```
Dữ liệu giả: `xuong_ve::gia::canh_gia()` (5 vật đủ 5 loại vật liệu, 1 đèn có bóng), `xuong_gan_da::gia::tay_gia(vong, tang)`
(tay 3 xương cũ + bản 500k đỉnh để đo), `xuong_bang::gia::*` (60 thanh thân, 52 núm mặt, 8 kiểu tóc, 12 món đồ, 5 clip),
`xuong_app::gia::tang_gia(ms)` (tầng ngủ `ms`, trả lưới ống, đếm lần gọi).

## 4. Phụ thuộc vào / ra
- Vào: `xuong-kieu` (LOI) cho mọi crate; `xuong-app` gọi TRAIT của NGUON, DA, MAT, TOC, VAI, DONG, XUAT (không gọi phần cài đặt
  trực tiếp ngoài `ghep.rs`). `xuong-ve`, `xuong-bang` KHÔNG phụ thuộc miền nào ngoài LOI.
- Ra: `xuong-anh::so_anh` (KIEM sở hữu) + `ve_ngoai` cho KIEM (ảnh chuẩn); `xuong-glb` cho KIEM/XUAT (đọc lại GLB vừa xuất);
  bin `xuong-xem` cho `xuong-cli --cua-so` (giữ tên, giữ đối số `xuong-xem <file.glb>`).

## 5. Checklist
ID | việc | tiêu chuẩn pass | file sở hữu | phụ thuộc | cỡ | trạng thái
---|---|---|---|---|---|---
XEM-0.1 | Đọc GLB → NhanVat (da CSR không giới hạn, nút gạt, hoạt ảnh) | `cargo test -p xuong-xem --test doc` qua; người thật 36 030 đỉnh/110 xương | `xuong-xem/src/doc/*` | — | M | xong
XEM-0.2 | Gắn da CPU + lấy mẫu hoạt ảnh | `--test da` qua (12 xương/đỉnh, lệch cỡ không panic); ≈0,9 ms/khung người thật | `da.rs`, `hoat.rs` | — | M | xong
XEM-0.3 | Cửa sổ, máy quay, vẽ màu đặc, khung dây, xương, sàn, chụp BMP/PPM | test máy quay + bmp qua; chụp được qua `XUONG_XEM_CHUP` | `ve/*` | — | L | xong
XEM-1.0 | Khung crate xuong-ve (đọc GLB thuộc xuong-glb): Cargo.toml, lib.rs, kieu.rs (mục 3), gia.rs | `cargo check --workspace` 0 lỗi; mỗi `gia` chạy test rỗng qua | `xuong-ve/{Cargo.toml,src/lib.rs,src/kieu.rs,src/gia.rs}` | LOI-1.1, LOI-0.1 | S | chưa
XEM-1.1 | Chế độ tất định trong crate cũ: `XUONG_XEM_DT=1/60` + `XUONG_XEM_GIAY=<t>`; chụp 4 ảnh chuẩn (giả, người thật × trước/bên) + biến môi trường chụp chung: XUONG_XEM_GOC=truoc\|ben\|sau, XUONG_XEM_CO=WxH, XUONG_XEM_AN_BANG=1 (dùng cho KIEM-1.6) | chụp 2 lần cùng lệnh → `so_anh` lệch 0,00 % | `xuong-xem/src/ve/vong.rs`, `xuong-xem/src/ung_dung.rs`, `xuong/kiem/anh_chuan/xem/xem_*.bmp` | — | S | chưa
XEM-1.2 | ~~Chuyển `da.rs`, `hoat.rs` + `tests/da.rs` sang `xuong-gan-da` (chia file như mục 2)~~ ĐÃ GỘP → DA-1.2 | test cũ qua nguyên văn (chỉ đổi `use`); kết quả đỉnh khớp bản cũ từng bit | `xuong-gan-da/src/*` trừ `gpu/`, `song_song.rs` | XEM-1.0 | M | bỏ
XEM-1.3 | ~~Chuyển `doc/` + `tests/doc.rs` sang `xuong-doc-glb`~~ ĐÃ CHUYỂN → XUAT-8.1 (xuong-glb, 00_subchat.md) | test cũ qua; `NhanVat` người thật trùng bản cũ (số đỉnh, tam, xương, tổng trọng số lệch < 1e-6) | `xuong-doc-glb/src/{mo,xuong,luoi,hoat}.rs`, `tests/` | XEM-1.0 | M | bỏ
XEM-1.4 | Chuyển `ve/` sang `xuong-ve`, `KhungHinh` → `Canh` + `BoVe` (nhiều vật) | `examples/thu_ve` chạy; 4 ảnh XEM-1.1 chụp lại lệch ≤ 0,1 % điểm (ngưỡng kênh 2/255) | `xuong-ve/src/{thiet_bi,cua_so,vong,giao_dien,may_quay,duong,ong_dan,kho_luoi,chup}.rs` | XEM-1.0 | L | chưa
XEM-2.1 | Vẽ ngoài màn hình `ve_ngoai` (không cửa sổ) | test `ve_ngoai(canh_gia, 640×400)` 2 lần lệch 0 %; ảnh cùng cảnh trong cửa sổ vs ngoài màn hình lệch ≤ 0,1 % | `xuong-ve/src/ngoai_man.rs` | XEM-1.4 | M | chưa
XEM-2.2 | ~~`so_anh` + ghi PNG~~ ĐÃ GỘP → KIEM-1.5 (crate xuong-anh) | test: ảnh giống → 0 %, PSNR = ∞; đổi 1 % điểm → báo 1,00 % ± 0,01; PNG đọc lại trùng từng byte | `xuong-ve/src/so_anh.rs`, `chup.rs` (phần PNG) | XEM-1.0 | S | bỏ
XEM-2.3 | Kho ảnh: tải RGBA8/sRGB, mipmap CPU | ảnh 4096² tải ≤ 150 ms; mip cuối 1×1 = trung bình ảnh ± 1/255 | `xuong-ve/src/kho_anh.rs` | XEM-1.4, KIEM-1.5 | S | chưa
XEM-3.1 | ~~Đọc UV0 + ảnh nhúng + vật liệu PBR từ GLB~~ ĐÃ CHUYỂN → XUAT-8.2 | GLB tự dựng có UV + PNG 4×4: UV, điểm ảnh, baseColorFactor đọc đúng 100 % | `xuong-doc-glb/src/{uv,anh,vat_lieu}.rs` | XEM-1.3 | M | bỏ
XEM-3.2 | Tiếp tuyến theo UV (kiểu MikkTSpace, tự viết) | trên cầu UV: ⟂ pháp tuyến (|dot| < 1e-4), lệch hướng ∂p/∂u ≤ 2°; so tiếp tuyến Blender xuất của 1 lưới mẫu: 95 % đỉnh lệch ≤ 5° | `xuong-ve/src/tiep_tuyen.rs` | XEM-1.0 | M | chưa
XEM-3.3 | Shader da: ảnh màu + ảnh pháp tuyến + tán xạ dưới da xấp xỉ (bảng tiền tích phân theo độ cong + bọc sáng) | ảnh chuẩn `da_cau.png` (cầu da, đèn bên) lệch ≤ 0,5 % điểm (kênh 8/255); dải sáng–tối: vùng chuyển có kênh R > G > B ở ≥ 90 % điểm; tắt tán xạ → ảnh khác ≥ 5 % | `xuong-ve/src/{vl_da.rs,da.wgsl}` | XEM-2.1, 2.3, 3.2 | L | chưa
XEM-4.1 | Đèn nhiều nguồn + ánh trời 2 bán cầu + tông ACES + sRGB đúng | ảnh chuẩn `den_3.png` lệch ≤ 0,5 %; ô xám 18 % dưới đèn 1,0 ra 118 ± 3 | `xuong-ve/src/{den,tong_mau}.rs` | XEM-2.1 | M | chưa
XEM-4.2 | Bóng đổ đèn chính (bản đồ bóng 2048², lọc PCF 3×3) | cảnh giả: điểm dưới khối cầu trên sàn tối hơn điểm ngoài ≥ 40 %; không sọc (ảnh chuẩn lệch ≤ 0,5 %); tốn ≤ 1,5 ms/khung | `xuong-ve/src/{bong.rs,bong.wgsl}` | XEM-4.1 | M | chưa
XEM-4.3 | Nền dải màu, sàn, bóng tiếp xúc mềm | ảnh chuẩn `nen.png` lệch ≤ 0,5 %; tắt sàn → không còn điểm sàn (0 điểm màu sàn) | `xuong-ve/src/nen.rs` | XEM-4.1 | S | chưa
XEM-5.1 | (TUỲ CHỌN — chỉ khi TOC có nguồn tóc sợi) Tóc dạng sợi: dải quay mặt về máy, sáng Kajiya-Kay 2 vệt, alpha-to-coverage | 100k sợi × 16 điểm ≥ 60 khung/giây 1280×800; ảnh chuẩn `toc_soi.png` lệch ≤ 1 % | `xuong-ve/src/{vl_toc.rs,toc.wgsl}` | XEM-4.1 | L | chưa
XEM-5.2 | Tóc dạng thẻ (lưới + ảnh alpha), sắp thứ tự | ảnh chuẩn `toc_the.png` lệch ≤ 1 %; xoay 360° không nhấp nháy (36 ảnh, ảnh kề lệch ≤ 3 %) | `xuong-ve/src/toc_the.rs` | XEM-4.1 | M | chưa
XEM-5.3 | Vải: hai mặt, vệt bóng mờ (sheen), ảnh pháp tuyến vải | ảnh chuẩn `vai.png` lệch ≤ 0,5 %; mặt trong pháp tuyến lật đúng (không đen: ≥ 99 % điểm sáng > 10/255) | `xuong-ve/src/{vl_vai.rs,vai.wgsl}` | XEM-4.1, 3.2 | M | chưa
XEM-5.4 | Mắt: giác mạc trong suốt khúc xạ mống, đốm sáng, vẽ sau vật đục | ảnh chuẩn `mat.png` lệch ≤ 0,5 %; mống lệch theo góc nhìn 30°: dời ≥ 2 px ở 512² | `xuong-ve/src/{vl_mat.rs,mat.wgsl}` | XEM-4.1 | M | chưa
XEM-6.1 | Tia từ chuột, đoạn gần nhất theo px, tia–tam giác | test thuần: điểm giữa màn hình ra tia trùng hướng máy (lệch < 1e-5); chọn đúng 100/100 đoạn ngẫu nhiên | `xuong-ve/src/chon.rs` | XEM-1.0 | S | chưa
XEM-6.2 | Gizmo xoay: vẽ 3 vòng + toán kéo vòng → góc | kéo cung 90° trên vòng → góc 90° ± 0,5°; vẽ đè ảnh chuẩn `gizmo.png` lệch ≤ 0,5 % | `xuong-ve/src/gizmo.rs` | XEM-6.1, 1.4 | M | chưa
XEM-7.1 | Chụp PNG cỡ tuỳ ý (tới 3840×2160) ngoài màn hình, `XUONG_XEM_CHUP=*.png` | ảnh 4K đúng cỡ, ≤ 1 s; trùng `ve_ngoai` cùng cỡ 0 % | `xuong-ve/src/chup_lon.rs` | XEM-2.1, KIEM-1.5 | S | chưa
XEM-7.2 | Quay dãy ảnh dt cố định `anh_00001.png…` (`XUONG_XEM_QUAY=<thư mục>;<fps>;<giây>`) | 2 s × 30 fps = đúng 60 file; ảnh k trùng chụp đơn ở t = k/30 (lệch 0 %) | `xuong-ve/src/quay.rs` | XEM-7.1 | S | chưa
XEM-7.3 | Ghép video bằng ffmpeg NGOÀI (nếu có trên máy) qua plugin `plugins/ffmpeg/plugin.toml` | 60 ảnh → mp4 60 khung (`ffprobe` đếm); không có ffmpeg → báo rõ, dãy ảnh vẫn còn | `plugins/ffmpeg/plugin.toml` | XEM-7.2 | S | chưa
XEM-8.1 | Bộ đo: khung/giây, ms gắn da / ghi GPU / vẽ; dòng tóm tắt lúc thoát | dòng log có đủ 4 số; sai lệch giữa 2 lần chạy 10 s ≤ 10 % | `xuong-ve/src/do.rs` | XEM-1.4 | S | chưa
XEM-8.2 | ~~Gắn da đa luồng (std::thread::scope, khối 4 096 đỉnh) + pháp tuyến gather~~ ĐÃ CHUYỂN → DA-1.9 | kết quả trùng 1 luồng từng bit; 500k đỉnh/8 luồng ≤ 4 ms; 36k đỉnh không chậm hơn bản 1 luồng (ngưỡng tự chọn) | `xuong-gan-da/src/{song_song,phap}.rs` | XEM-1.2 | M | bỏ
XEM-8.3 | Gắn da GPU compute (feature "gpu") cho lưới > 300k đỉnh | lệch `xuong_kieu::lbs` ≤ 1e-5 m mọi đỉnh; 1M đỉnh ≤ 1,5 ms GPU; BoVe vẽ thẳng bộ đệm (0 lần chép về CPU) | `xuong-ve/src/gpu_da/*` | DA-1.2, XEM-1.4 | L | chưa
XEM-8.4 | Chỉ ghi lên GPU đoạn đỉnh đổi (mặt đổi → chỉ ghi vùng đầu) | đếm byte ghi: kéo núm mặt ghi ≤ 15 % bộ đệm người; người thật đủ vật liệu ≥ 60 khung/giây vsync, ≥ 120 không vsync | `xuong-ve/src/kho_luoi.rs` | XEM-1.4 | S | chưa
GD-0.1 | Bảng egui 5 mục + phông có dấu + chạy bảng không cửa sổ | `--test bang` qua | `xuong-xem/src/bang/*` | — | M | xong
GD-0.2 | Nạp lại nóng, file hỏng giữ bản cũ | `--test ung_dung` qua | `ung_dung*.rs` | — | M | xong
GD-1.0 | Khung `xuong-bang` + `xuong-app`: kieu.rs (Lenh, Bang, DuAn, TangId), gia.rs; tạo `src/ghep/mod.rs` khai 5 module ghép | `cargo check` 0 lỗi; `example bang -- tao_than` mở được với dữ liệu giả | `xuong-bang/{Cargo.toml,src/lib.rs,kieu.rs,gia.rs}`, `xuong-app/{Cargo.toml,src/lib.rs,kieu.rs,gia.rs,main.rs}` | LOI-1.1, LOI-0.1 | S | chưa
GD-1.1 | `DuAn` + `ap(lenh) → lenh đảo` | 10 000 lệnh ngẫu nhiên (hạt cố định): áp rồi áp đảo ngược thứ tự → `DuAn` == ban đầu (PartialEq) | `xuong-app/src/{du_an,lenh}.rs` | GD-1.0 | M | chưa
GD-1.2 | Lịch sử hoàn tác/làm lại, gộp một lần kéo, giới hạn 500 bước | N = 1..200 bước: hoàn tác N → trạng thái == trạng thái trước N bước; làm lại N → == cuối; 1 lần kéo 300 lệnh = 1 bước | `xuong-app/src/lich_su.rs` | GD-1.1 | S | chưa
GD-2.1 | Đồ thị tầng + cờ bẩn (Than→Xuong→Da→{Mat,Toc,Vai}→Dong→GanDa→Ve) | tầng giả đếm lần: đổi núm mặt → Than/Xuong/Da = 0 lần, Mat = 1; đổi tóc → chỉ Toc + Ve; đổi thanh thân → mọi tầng 1 lần | `xuong-app/src/tang.rs` | GD-1.0 | M | chưa
GD-2.2 | Luồng nền tính tầng, huỷ theo thế hệ khi kéo tiếp; UI không chờ | tầng giả 200 ms, kéo 60 lệnh/s: khung UI ≤ 20 ms (p99); chỉ kết quả thế hệ cuối được hiện | `xuong-app/src/tho.rs` | GD-2.1 | M | chưa
GD-2.3 | Đo trễ thanh trượt → hình đổi (`tre.rs`, ghi log) | người thật, p95 trên 100 lần kéo tự động: núm mặt ≤ 33 ms; đổi tóc ≤ 100 ms; kéo thanh thân: lưới đổi ≤ 50 ms (lưới nghỉ + LBS khung cũ), khung xương + CoR xong ≤ 3,5 s sau khi thả (luồng nền, KIEN_TRUC #25) | `xuong-app/src/tre.rs` | GD-2.2, GD-7.1, GD-7.3, GD-7.4 | S | chưa
GD-3.1 | Bảng chuyển 4 mục cũ sang `Bang` phát `Lenh` | test bảng cũ viết lại theo Lenh qua; bấm "Về 0" phát đúng 1 `XoayXuong` | `xuong-bang/src/{thong_tin,goc_nhin,nut_gat,cay_xuong,phong}.rs` | GD-1.0 | M | chưa
GD-3.2 | Bảng tạo thân: nhóm, lọc, thanh, "về mặc định" từng nhóm | RawInput kéo thanh "Chiều cao" → phát BatDauKeo, ≥1 DatThanh, KetThucKeo; 60 thanh vẽ ≤ 2 ms | `xuong-bang/src/tao_than.rs` | GD-1.0 | S | chưa
GD-3.3 | Bảng mặt: 52 núm ARKit + thanh hình mặt theo vùng | như 3.2; lọc "jaw" chỉ còn hàng chứa "jaw" | `xuong-bang/src/tao_mat.rs` | GD-1.0 | S | chưa
GD-3.4 | Chọn tóc (lưới ảnh nhỏ) và chọn đồ (theo lớp, báo xung đột) | bấm ô 3 → `ChonToc` đúng id; mặc 2 món cùng lớp → hiện cảnh báo, không phát lệnh | `xuong-bang/src/{chon_toc,chon_do}.rs` | GD-1.0 | M | chưa
GD-3.5 | Bảng chuyển động + dòng thời gian (thanh giờ, khung khoá, vùng lặp, phóng) | RawInput kéo đầu đọc tới 50 % → `DatGiay(dai/2 ± 1 khung)`; Space → `Phat` | `xuong-bang/src/{chuyen_dong,dong_thoi_gian}.rs` | GD-1.0 | M | chưa
GD-3.6 | Bố cục chung (dải trái thẻ Tạo/Chuyển động/Xương, dải dưới dòng thời gian) + bảng lỗi | mọi bảng vẽ 1 khung không panic với dữ liệu rỗng và dữ liệu giả; vùng 3D còn ≥ 50 % cửa sổ 1280×800 | `xuong-bang/src/{bo_cuc,bao_loi}.rs` | GD-3.1..3.5 | S | chưa
GD-4.1 | Lưu/mở `.xuong.json` (serde_json): chỉ tham số + tên mẫu + băm nguồn; ghi tệp tạm rồi đổi tên | lưu→mở → `DuAn` ==; tệp hỏng/thiếu khoá → lỗi rõ, app giữ dự án cũ; tắt ngang khi ghi không hỏng tệp cũ | `xuong-app/src/tep.rs` | GD-1.1 | S | chưa
GD-4.2 | Nâng phiên bản + tự lưu 60 s vào `~/.xuong/tu_luu/` | tệp phiên bản 1 mẫu mở được ở phiên bản 2; tự lưu đúng 1 tệp/60 s ± 1 s | `xuong-app/src/{nang_cap,tu_luu}.rs` | GD-4.1 | S | chưa
GD-5.1 | Thư viện mẫu: `thu_vien/{than,mat,toc,do,dong}/*.json` + ảnh nhỏ chụp bằng `ve_ngoai` | quét 100 mẫu ≤ 50 ms; mẫu hỏng bị bỏ + ghi nhật ký; áp mẫu = 1 bước hoàn tác | `xuong-app/src/thu_vien.rs`, `xuong-bang/src/thu_vien.rs` | GD-4.1, XEM-2.1 | M | chưa
GD-6.1 | Không sập: `catch_unwind` quanh từng tầng, lỗi → giữ kết quả cũ + bảng lỗi; hook panic ghi `xuong.log` | tầng giả panic 100 lần liên tiếp: app vẫn chạy, 100 dòng nhật ký, khung UI vẫn ≤ 20 ms | `xuong-app/src/loi.rs` | GD-2.2 | S | chưa
GD-7.1 | Ghép tầng thân + khung (NGUON) + canh.rs: KetQuaTang → Canh | người thật mở từ mẫu mặc định ≤ 3 s; ảnh chuẩn `app_mac_dinh.png` lệch ≤ 0,5 % | `xuong-app/src/{ghep/than.rs,canh.rs}` | GD-2.1, XEM-3.3, NGUON-3.4, NGUON-4.5 | M | chưa
GD-7.2 | Chọn xương bằng chuột + gizmo trong app; xem GLB như cũ (`xuong-xem a.glb`, nạp lại nóng) | bấm trúng đoạn xương → chọn đúng tên 20/20 vị trí thử; kéo gizmo = 1 bước hoàn tác; `--test ung_dung` cũ qua | `xuong-app/src/{chon,nap_lai,ung_dung}.rs` | XEM-6.2, GD-1.2, XUAT-8.1 | M | chưa
GD-7.3 | Ghép tầng da (GanDa: CoR/LBS + xương phụ nướng) | khuỷu 120° người thật: ảnh chuẩn lệch ≤ 0,5 %; đổi cách gắn = 1 lệnh; tính lại nền không chặn UI (khung ≤ 20 ms) | `xuong-app/src/ghep/da.rs` | GD-7.1, DA-1.6, DA-2.7 | M | chưa
GD-7.4 | Ghép tầng mặt (52 núm, nhìn theo, chớp) | 52 núm hiện trong bảng; kéo núm ≤ 33 ms; ảnh chuẩn mặt cười lệch ≤ 0,5 % | `xuong-app/src/ghep/mat.rs` | GD-7.1, GD-3.3, MAT-7.1 | M | chưa
GD-7.5 | Ghép tầng tóc + vải | đổi tóc ≤ 100 ms; mặc 1 bộ từ kho: 0 đỉnh xuyên thân hiển thị (đo bằng VAI-2.8); bật/tắt mô phỏng = 1 lệnh | `xuong-app/src/ghep/toc_vai.rs` | GD-7.1, GD-3.4, TOC-3.8, VAI-3.5 | M | chưa
GD-7.6 | Ghép động tác + nút xuất | chọn clip: tư thế = DONG lấy mẫu ≤ 1e-6; xuất glb/vrm từ app: kiem-vrm 0 lỗi | `xuong-app/src/ghep/dong.rs` | GD-7.1, GD-3.5, DONG-4.5, DONG-5.5, XUAT-3.8 | M | chưa
GD-8.1 | Kịch bản tổng không cửa sổ: mở mẫu → kéo 3 thanh → đổi tóc → hoàn tác 3 → lưu → mở lại → chụp | `DuAn` cuối == mong đợi; ảnh lệch ảnh chuẩn ≤ 0,5 %; chạy ≤ 20 s | `xuong-app/tests/kich_ban.rs` | GD-7.1, GD-7.5, GD-4.1 | M | chưa
GD-9.1 | Lệnh CLI `xuong xuat --dang glb\|vrm\|web <vao> <ra>` và `xuong kiem …` (gọi xuong-kiem); khai sẵn mod khung_rs | người giả → GLB mà crate gltf đọc được; `xuong kiem cong --muc LOI-1.1` chạy; lệnh cũ của CLI vẫn qua test | `xuong-cli/src/{main.rs,lenh_xuat.rs,lenh_kiem.rs}` | XUAT-2.12, KIEM-1.9 | M | chưa
GD-9.2 | Plugin nội bộ khung_rs.nguoi (cài trait Plugin của xuong-loi, gọi xuong-nguon + xuong-xuat) + đổi `xuong/luong/nguoi_khung.toml` sang `khung_rs.nguoi` | chạy luồng nguoi_khung ra GLB, kiem-vrm 0 lỗi trên bản vrm; plugin Python `khung` vẫn chạy được song song | `xuong-cli/src/khung_rs.rs`, `xuong/luong/nguoi_khung.toml` | GD-9.1, NGUON-4.5, XUAT-2.11 | M | chưa
XEM-99.1 | File cổng xem.toml + gd.toml | mỗi mục XEM/GD có ≥ 1 [[cong]] (id = ID mục); xuong-kiem cong --mien xem và --mien gd chạy hết | `xuong/kiem/cong/{xem,gd}.toml` | KIEM-1.9 | S | chưa

Lệnh chạy pass mặc định: `cargo test -p <crate>`; ảnh chuẩn ở `xuong/kiem/anh_chuan/<mien>/`, ảnh mới ở `xuong/kiem/anh_moi/`
(ngưỡng kênh 8/255 trừ khi ghi khác). Số đo tốc độ đo trên máy người dùng, `--release`, cửa sổ 1280×800, `XUONG_XEM_KHONG_VSYNC=1`
khi đo trần. Test cần GPU tự bỏ qua (in "BỎ QUA: không có GPU") nếu không lấy được adapter — không tính là qua.

## 6. Đợt song song (XEM + GD, tối đa 8 agent cùng lúc)
Đợt toàn cục ở `CHECKLIST.md`; phần dưới chỉ để tham khảo.
- Đợt 0 (1 agent / agent chính): XEM-1.0, GD-1.0 (chỉ khung + interface + giả). Song song XEM-1.1 (crate cũ, file khác).
- Đợt 1 (8): XEM-1.2, 1.3, 1.4, 2.2, 3.2, 6.1 · GD-1.1, 2.1. (Không file chung.)
- Đợt 2 (8): XEM-2.1, 2.3, 3.1, 8.2 · GD-1.2, 2.2, 3.1, 3.2 → rồi GD-3.3, 3.4, 3.5, 4.1 khi có chỗ.
- Đợt 3 (8): XEM-3.3, 4.1, 6.2, 7.1, 8.1, 8.4 · GD-4.2, 6.1.
- Đợt 4 (7): XEM-4.2, 4.3, 5.1, 5.3, 5.4, 7.2, 8.3 · GD-3.6.
- Đợt 5: XEM-5.2, 7.3 · GD-5.1, 7.1 (khi trait các miền có) → GD-7.2, 2.3 → GD-8.1.
- Các mục `xuong-bang` (GD-3.x) mỗi mục một file riêng nên chạy song song hết với nhau.

## 7. Yêu cầu gửi miền khác
- Đã xử lý ở KIEN_TRUC: kiểu lõi chuyển từ xem (§6), NhomLuoi/MoTaVatLieu/AnhRgba8 ở lõi, LenhCam/Doan ở lại xuong-ve; so ảnh = xuong-anh; TOC chưa có tóc sợi → XEM-5.1 tuỳ chọn; ảnh chuẩn ở xuong/kiem/anh_chuan/.
- **LOI**: chuyển nguyên `Trs, Xuong, Da (CSR), Hinh, KenhXuong, HoatAnh, TuThe, NhanVat, LenhCam, Doan` từ
  `xuong-xem/src/kieu.rs` sang `xuong-kieu` (giữ tên + ngữ nghĩa: cha trước con, trọng số tổng 1, hoạt ảnh lấy mẫu đều);
  thêm `uv: Option<Vec<Vec2>>`, `NhomLuoi { tam: Range<u32>, vat_lieu: u32, loai: LoaiBe /* Da, Mat, Toc, Vai, Rang… */ }`,
  `MoTaVatLieu` (thuần dữ liệu, không GPU), `AnhRgba8`; `derive(PartialEq, serde)` cho kiểu tham số.
- **NGUON**: danh sách thanh thân dạng dữ liệu (tên, nhóm, min, max, mặc định); với mỗi thanh: delta thưa đỉnh và cờ "đổi xương"
  để app biết tầng nào bẩn. Hàm thân ≤ 100 ms cho 1 thanh đổi.
- **MAT**: tên 52 núm ARKit + thanh hình mặt; tập chỉ số đỉnh vùng đầu (để chỉ ghi lại phần đó, XEM-8.4); mặt tính ≤ 20 ms.
- **TOC**: xuất `SoiToc { diem: Vec<Vec3>, dau_soi: Vec<u32>, ban_kinh: Vec<f32> }` và/hoặc thẻ (lưới + ảnh alpha) + `VlToc`;
  danh mục kiểu tóc có id ổn định + ảnh nhỏ.
- **VAI**: mỗi món đồ: id ổn định, lớp (trong/ngoài/giày/phụ kiện), lưới + UV + `VlVai`; báo xung đột lớp; bước mô phỏng theo khung.
- **DONG**: danh sách clip (tên, dài) + `lay_mau(clip, giay) -> TuThe`; khi có, `xuong-gan-da::hoat` bị bỏ.
- **DA**: trọng số CSR tổng = 1 ± 1e-6, chỉ số xương < số xương (XEM không sửa dữ liệu, chỉ bỏ qua chỗ sai).
- **XUAT**: hàm xuất nhận kết quả tầng của app (không đọc trạng thái UI); GLB xuất phải đọc lại được bằng `xuong-glb` kể cả UV/ảnh.
- **KIEM**: dùng chung `xuong_ve::so_anh` + `ve_ngoai` cho ảnh chuẩn; chốt thư mục `xuong/kiem/anh_chuan/<mien>/` + `xuong/kiem/anh_moi/`.

## 8. Crate ngoài, rủi ro, câu hỏi mở
Crate xin phép (3 cái đầu ĐÃ nằm trong Cargo.lock qua `gltf`, không tải thêm, chỉ cần khai báo trực tiếp):
- `serde` + `serde_json` — lưu/mở dự án, thư viện mẫu. `png` (đã có trong Cargo.lock), dùng qua xuong-anh — ghi/đọc PNG cho chụp, quay, ảnh chuẩn, ảnh da.
- Không xin: `rayon` (dùng `std::thread::scope`), `mikktspace` (tự viết tiếp tuyến), `egui_kittest` (dùng `RawInput` như test cũ),
  `egui_dock` (bố cục bằng Panel + thẻ). Crate mã hoá video (openh264/rav1e…) KHÔNG cần nếu dùng ffmpeg ngoài (XEM-7.3).
Rủi ro:
- Ảnh chuẩn phụ thuộc card/driver: ảnh chuẩn gắn với máy người dùng; đổi card → chụp lại có duyệt bằng mắt.
- Tán xạ dưới da / tóc Marschner thật quá nặng cho thời gian thực → chọn bản xấp xỉ; "mức phim" cuối cùng có thể cần
  đường vẽ ngoại tuyến (Blender) — ngoài phạm vi miền này.
- egui 0.38 đổi API so với tài liệu cũ (`Panel::left`, `root_ui`) — bám mã đã chạy trong `bang/`.
- Tách crate làm vỡ `xuong-cli --cua-so` nếu đổi tên bin → giữ bin `xuong-xem`.
Câu hỏi mở:
1. Cho phép khai báo `serde`, `serde_json`, `png` (đã có trong Cargo.lock)? → ĐÃ CHỐT: được (có trong Cargo.lock). 2. Máy có ffmpeg không; có cần video trong app hay dãy ảnh là đủ?
3. Ngưỡng tốc độ (60 khung/giây, trễ 33/100/150 ms) có đúng mong muốn? Card đồ hoạ đo chuẩn là card nào?
4. Đồng ý xoá crate `xuong-xem` cũ sau khi tách và mọi test qua?
Câu hỏi 2–4 đã gom vào `CAU_HOI.md`.
