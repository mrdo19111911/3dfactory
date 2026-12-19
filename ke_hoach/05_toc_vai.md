# 05 — TÓC + QUẦN ÁO (mã TOC, VAI)
> **Bản gộp 2026-12-10:** đã sửa theo `KIEN_TRUC.md` (file đó thắng khi khác). Đợt toàn cục + trạng thái: `CHECKLIST.md`. Câu hỏi: `CAU_HOI.md`.

## 1. Mục đích
- TÓC: biến một lưới tóc thành chuỗi xương tóc có da, lắc kiểu lò xo đúng công thức VRM spring bone,
  không xuyên đầu/cổ/vai (va chạm cầu/viên nang suy từ khung xương), xuất được VRMC_springBone.
- QUẦN ÁO: nạp bộ đồ từ kho `quan_ao/` (27 bộ GLB đã tách), vừa vào dáng người, áo ôm đi theo da
  (chuyển trọng số + chống lộ da + bám thanh trượt), váy/áo rộng mô phỏng vải XPBD ghim vào thân.
- Ba bộ mô phỏng (va chạm, lò xo, PBD) là crate thuần toán, test trên dữ liệu giả (dải vải, chuỗi hạt).
- Mọi mô phỏng chạy bước thời gian cố định → cùng đầu vào cho kết quả giống từng bit.

## 2. Cây crate/module (mỗi crate: `lib.rs` chỉ `pub mod`; `kieu.rs` interface; `gia.rs` dữ liệu giả)
```
crates/xuong-va-cham/src/   (thuần toán, dùng chung tóc + vải)
  kieu.rs        Cau, VienNang, BoVaCham, VaChamTheGioi, trait TruongKc (Cau, VienNang, HinhVaCham, BoVaCham là kiểu của xuong-kieu, ở đây chỉ pub use + VaChamTheGioi, trait TruongKc)
  gia.rs         1 cầu, 1 viên nang, thân trụ giả 2k đỉnh (3 xương), xorshift seed cố định
  cau.rs         đẩy điểm (bán kính r_hat) ra khỏi cầu
  vien_nang.rs   đẩy điểm ra khỏi viên nang (đoạn + bán kính)
  the_gioi.rs    đổi hình va chạm cục bộ xương → thế giới theo ma trận xương mỗi khung; day_ra / day_ra_dem
  luoi_bam.rs    lưới băm đều cho tam giác (không crate ngoài)
  cay_bao.rs     cây hộp bao (pub(crate)) — cấu trúc tăng tốc hiện dùng cho kc_luoi
  tam_giac.rs    điểm gần nhất trên tam giác
  vet_can.rs     kc vét cạn (đối chiếu trong test)
  han_dinh.rs    hàn đỉnh trùng vị trí (dung sai), bỏ tam giác suy biến
  kiem_luoi.rs   kiểm lưới kín/đa tạp/hướng nhất quán → BaoCaoLuoi, LoiLuoi
  kc_luoi.rs     khoảng cách CÓ DẤU tới lưới kín (điểm gần nhất + pseudo-normal) — impl TruongKc; KcLuoi::moi_kiem
  suy_khung.rs   suy viên nang/cầu từ khung + da thân (đầu, cổ, ngực, vai, tay, hông, đùi, cẳng)
crates/xuong-lo-xo/src/     (spring bone VRM, thuần toán)
  kieu.rs        KhopLoXo, ChuoiLoXo, TrangThaiLoXo, DongHo (KhopLoXo, ChuoiLoXo từ xuong-kieu; ở đây TrangThaiLoXo, DongHo)
  gia.rs         chuỗi 10 hạt dài 5 cm, gốc chuyển động sin/rung
  verlet.rs      một bước tích phân theo công thức VRM 1.0
  do_dai.rs      kéo đốt về đúng độ dài nghỉ
  va_cham_khop.rs  khớp bán kính hitRadius vs VaChamTheGioi (gọi xuong-va-cham)
  xoay.rs        hướng mới → quaternion cục bộ (xoay ngắn nhất, không xoắn)
  dong_ho.rs     tích dt thực → số bước cố định 1/60 s
  buoc.rs        ghép: cập nhật cả cây chuỗi theo thứ tự cha→con
crates/xuong-toc/src/
  kieu.rs        LuoiToc, CumToc, CauHinhToc, KetQuaToc
  gia.rs         30 dải băng tóc mọc từ bán cầu đầu r=9 cm
  nguon_toc.rs   nạp lưới tóc (NhanVat do xuong-glb của XUAT đọc) + căn vào đầu thân đích theo hộp bao đầu/mốc
  chan_toc.rs    tìm chân tóc + độ sâu geodesic (Dijkstra trên cạnh)
  do_sau_soi.rs  (nội bộ, phần của chan_toc) độ sâu dọc sợi: trường hướng sợi + vận chuyển ngược dòng
  cum_soi.rs     chia cụm: thành phần liên thông + k-means seed cố định
  cum_kmeans.rs  (nội bộ, phần của cum_soi) k-means tất định
  cum_tach.rs    (nội bộ, phần của cum_soi) tách một thành phần thành nhiều cụm
  dung_toc.rs    hàm ghép dung_toc
  dung_chuoi.rs  mỗi cụm → chuỗi N đốt, tên `toc_<cum>_<k>`, cha = Head
  da_toc.rs      trọng số tóc theo độ sâu (≤2 đốt + Head ở chân), làm trơn
  va_cham_toc.rs chọn collider Head/Neck/UpperChest/Shoulder/UpperArm + tham số lò xo theo độ sâu
  xuat_lo_xo.rs  KetQuaToc → kiểu lò xo/va chạm của lõi (chỉ VRM 1.0; XUAT-3.5 ghi JSON)
crates/xuong-pbd/src/       (vải XPBD, thuần toán)
  kieu.rs        Vai, RangBuocKeo, RangBuocUon, Ghim, ThamSoVai, SoDoVai
  gia.rs         dải 20×20 cm (21×21 đỉnh), chuỗi hạt, tấm gập 90°
  dung.rs        tam giác → cạnh (kéo) + cặp tam giác kề (uốn) + khối lượng theo diện tích
  tich_phan.rs   dự đoán vị trí, trọng lực, tắt dần, cập nhật vận tốc
  keo.rs         ràng buộc khoảng cách XPBD (có lambda, compliance)
  uon.rs         ràng buộc góc nhị diện XPBD (Müller 2007), an toàn với tam giác suy biến
  ghim.rs        ghim cứng/mềm vào điểm đích (điểm đích đi theo da thân)
  va_cham_vai.rs đỉnh dày `day` vs TruongKc / VaChamTheGioi, ma sát đơn giản
  so_do.rs       độ giãn %, động năng, thế năng, kiểm NaN (tên `so_do` vì `do` là từ khoá Rust)
  buoc.rs        ghép: buoc_con × vong, Gauss–Seidel thứ tự cố định
crates/xuong-vai/src/
  kieu.rs        Manh, LoaiManh, BoDo, trait KhoDo, trait DocGlb, MucKho, ThanMac (= ThanToc), AnhXaBam, SoDoXuyen, LopDo (Trong, Ngoai, Giay, PhuKien) trong Manh
  gia.rs         thân trụ giả + áo trụ (r+5 mm) + váy nón + kho giả 2 bộ
  nap_kho.rs     KhoDo đọc `quan_ao/_ket_qua.json` (serde_json) + GLB qua trait DocGlb (không phụ thuộc xuong-glb; ứng dụng cài trait bằng xuong-glb của XUAT)
  phan_loai_manh.rs  Om / Rong / Cung (giày, kính, khuyên → gắn 1 xương); file ghi đè tay
  vua_dang.rs    căn bộ đồ vào thân đích: hộp bao → mốc mặt cắt → co/nở theo pháp tuyến + Laplacian
  chuyen_trong_so.rs  chuyển da thân → áo (khớp tốt nhận trực tiếp, còn lại nội suy Laplacian)
  bam_truot.rs   ánh xạ bám (tam giác thân, bary, độ cao) + áp lại sau thanh trượt thân
  mat_na_an.rs   chống lộ da (a): tam giác thân bị áo ôm che → ẩn
  day_ao.rs      chống lộ da (b): đẩy đỉnh áo ra ngoài thân ≥ offset
  do_xuyen.rs    số đỉnh xuyên, xuyên max mm, số tam giác da lộ
  ghim_than.rs   chọn đỉnh ghim của mảnh rộng (eo, vai) + điểm đích theo da
  proxy.rs       lưới proxy ≤5k đỉnh để mô phỏng; lưới đẹp bám proxy (dùng bam_truot)
  vai_rong.rs    ghép PBD + ghim + va chạm thân cho mảnh rộng
  vay_lo_xo.rs   khi xuất VRM: mảnh rộng → 12–16 chuỗi xương lò xo (dùng lại xuong-toc)
```
Test mỗi mục nằm ở `crates/<crate>/tests/<module>.rs`, cùng chủ với module.

## 3. Interface chính (glam qua `xuong-kieu`; hệ trục glTF, mét)
```rust
// Các struct Cau/VienNang/HinhVaCham/BoVaCham/KhopLoXo/ChuoiLoXo dưới đây nằm ở xuong-kieu (LOI-1.8, KIEN_TRUC #20); crate TOC chỉ pub use.
// xuong-va-cham
pub struct Cau { pub xuong: u32, pub tam: Vec3, pub r: f32 }              // tâm trong hệ xương
pub struct VienNang { pub xuong: u32, pub a: Vec3, pub b: Vec3, pub r: f32 }
pub enum HinhVaCham { Cau(Cau), VienNang(VienNang) }
pub struct BoVaCham { pub hinh: Vec<HinhVaCham>, pub nhom: Vec<(String, Vec<u32>)> }
pub struct VaChamTheGioi { pub hinh: Vec<HinhVaCham>, pub nhom: Vec<Vec<u32>> } // đã nhân ma trận; nhom cùng thứ tự BoVaCham::nhom
pub trait TruongKc { fn kc(&self, p: Vec3) -> (f32, Vec3); }                // (kc có dấu, âm = trong; pháp tuyến đơn vị hướng ra)
pub const KC_XA: f32 = f32::MAX;                                            // không có gì để đo
pub fn ra_the_gioi(bo: &BoVaCham, mt: &[Mat4]) -> VaChamTheGioi;
pub fn day_ra(p: Vec3, r_hat: f32, vc: &VaChamTheGioi, nhom: &[u32]) -> Vec3; // lặp lượt, có trần SO_LUOT_DAY_TOI_DA
pub fn day_ra_dem(p: Vec3, r_hat: f32, vc: &VaChamTheGioi, nhom: &[u32]) -> (Vec3, u32, bool); // (điểm, số lượt có đẩy, còn trong)
pub fn suy_tu_khung(khung: &BoKhung, mt: &[Mat4], dinh: &[Vec3], da: &Da, xuong_can: &[&str]) -> BoVaCham;
impl KcLuoi { pub fn moi(dinh: &[Vec3], tam: &[[u32; 3]]) -> KcLuoi;     // không kiểm lưới
              pub fn moi_kiem(dinh: &[Vec3], tam: &[[u32; 3]], dung_sai_han: f32) -> Result<KcLuoi, LoiLuoi>; } // hàn đỉnh, lưới hở → Err (không vá)
// xuong-lo-xo  (tham số đúng nghĩa VRMC_springBone joint)
pub struct KhopLoXo { pub xuong: usize, pub r_cham: f32, pub cung: f32, pub luc_trong: f32,
                      pub huong_trong: Vec3, pub can: f32 }                 // hitRadius, stiffness, gravityPower, gravityDir, dragForce
pub struct ChuoiLoXo { pub khop: Vec<KhopLoXo>, pub nhom_va_cham: Vec<u32>, pub tam: Option<usize> }
pub struct NghiKhop { pub xuong: usize, pub cha: Option<usize>, pub cb: Trs, pub truc: Vec3, pub l0: f32 }
pub struct TrangThaiLoXo { pub hien: Vec<Vec3>, pub truoc: Vec<Vec3>, pub nghi: Vec<NghiKhop> }
pub struct DongHo { pub dt: f32, pub(crate) du: f64 }  impl DongHo { pub fn moi(dt: f32) -> DongHo; pub fn so_buoc(&mut self, dt_that: f32) -> u32 }
pub const DT_CHUAN: f32 = 1.0 / 60.0;
pub enum LoiLoXo { ViTriKhongHuuHan, DoDaiSai }
pub fn khoi_tao(c: &[ChuoiLoXo], khung: &BoKhung, mt: &[Mat4]) -> Vec<TrangThaiLoXo>;
pub fn buoc(c: &[ChuoiLoXo], tt: &mut [TrangThaiLoXo], khung: &BoKhung, tu_the: &mut TuThe,
            mt: &mut [Mat4], vc: &VaChamTheGioi, dt: f32);                  // ghi xoay cục bộ vào tu_the + cập nhật mt[xương chuỗi]
// Lò xo (và vải) mô phỏng trong hệ CỤC BỘ nhân vật, gốc tại hông (giữ |x| ≲ 2 m cho f32).
// xuong-pbd
pub struct Vai { pub x: Vec<Vec3>, pub v: Vec<Vec3>, pub w: Vec<f32> }       // w = 1/khối lượng, 0 = cố định
pub struct RangBuocKeo { pub a: u32, pub b: u32, pub l0: f32, pub mem: f32 }  // mem = compliance
pub struct RangBuocUon { pub p: [u32; 4], pub goc0: f32, pub mem: f32 }    // goc0 CÓ DẤU, phẳng = 0
// Quy ước góc nhị diện CÓ DẤU (đầu xuong-pbd/src/kieu.rs): p = [a, b, c, d], cạnh chung a–b; tam giác 1 = (a, b, c),
// tam giác 2 = (b, a, d); N1 = (b−a)×(c−a), N2 = (d−a)×(b−a), ê = (b−a)/|b−a|; φ = atan2((N2×N1)·ê, N1·N2) ∈ (−π, π].
// Phẳng = 0; φ > 0 khi d nằm về phía N1; gập vuông = ±π/2; gập kín = ±π. C = bọc(φ − goc0) về (−π, π].
pub struct Ghim { pub dinh: u32, pub dich: Vec3, pub mem: f32 }
pub struct ThamSoVai { pub buoc_con: u32, pub vong: u32, pub trong_luc: Vec3, pub tat_dan: f32, pub day: f32,
                       pub ma_sat: f32 }                                      // mặc định MA_SAT = 0.3
pub struct SoDoVai { pub gian_max: f32, pub gian_tb: f32, pub dong_nang: f64, pub the_nang: f64, pub nan: bool,
                     pub bo_qua: DemBoQua }
pub struct DemBoQua { pub keo: u64, pub uon: u64, pub ghim: u64, pub va_cham: u64 } // ràng buộc bỏ qua vì suy biến (hàm giải trả false)
pub fn dung(dinh: &[Vec3], tam: &[[u32; 3]], mat_do_kg_m2: f32) -> (Vai, Vec<RangBuocKeo>, Vec<RangBuocUon>);
pub fn buoc(v: &mut Vai, k: &[RangBuocKeo], u: &[RangBuocUon], g: &[Ghim],
            vc: &dyn TruongKc, ts: &ThamSoVai, dt: f32);
// xuong-toc
pub struct LuoiToc { pub dinh: Vec<Vec3>, pub tam: Vec<[u32; 3]>, pub vat_lieu: Vec<u32> }
pub struct ThamSoLoXoToc { pub cung: [f32; 2], pub can: [f32; 2], pub luc_trong: [f32; 2], pub r_cham: [f32; 2],
                           pub huong_trong: Vec3 }                         // [gốc, ngọn], nội suy theo độ sâu
pub struct CauHinhToc { pub so_cum: u32, pub so_dot: u32, pub nguong_chan: f32, pub seed: u64, pub lo_xo: ThamSoLoXoToc }
pub struct ThanToc<'a> { pub dinh: &'a [Vec3], pub tam: &'a [[u32; 3]], pub khung: &'a BoKhung,
                         pub da: &'a Da, pub moc: &'a [(String, Vec3)] }
pub struct KetQuaToc { pub xuong_moi: Vec<Xuong>, pub da: Da, pub chuoi: Vec<ChuoiLoXo>, pub va_cham: BoVaCham }
pub struct XuatLoXo { pub khung: BoKhung, pub chuoi: Vec<ChuoiLoXo>, pub va_cham: BoVaCham }
pub fn dung_toc(t: &LuoiToc, than: &ThanToc, ch: &CauHinhToc) -> KetQuaToc;
// xuong-vai
pub enum LoaiManh { Om, Rong, Cung }
pub enum LopDo { Trong, Ngoai, Giay, PhuKien }
pub struct Manh { pub ten: String, pub dinh: Vec<Vec3>, pub tam: Vec<[u32; 3]>, pub uv: Vec<Vec2>,
                  pub vat_lieu: Option<u32>, pub loai: LoaiManh, pub lop: LopDo, pub da: Option<Da> }
pub struct BoDo { pub ten: String, pub nguon: String, pub manh: Vec<Manh>,
                  pub vat_lieu: Vec<MoTaVatLieu>, pub anh: Vec<Anh> }
pub trait KhoDo { fn liet_ke(&self) -> Vec<String>; fn nap(&self, ten: &str) -> Result<BoDo, String>; }
pub trait DocGlb { fn doc(&self, duong: &Path) -> Result<BoDo, String>; } // ứng dụng cài bằng xuong-glb (XUAT-8.x)
pub use xuong_toc::kieu::ThanToc as ThanMac;                                 // một kiểu thân chung cho tóc và áo
pub struct AnhXaBam { pub tam_than: Vec<u32>, pub bary: Vec<Vec3>, pub cao: Vec<f32> }
pub struct SoDoXuyen { pub so_dinh_xuyen: u32, pub xuyen_max_mm: f32, pub so_tam_da_lo: u32 }
pub fn vua_dang(bo: &BoDo, than: &ThanMac) -> BoDo;
pub fn chuyen_trong_so(m: &Manh, than: &ThanMac) -> Da;
pub fn bam(m: &Manh, than: &ThanMac) -> AnhXaBam;
pub fn ap_bam(ax: &AnhXaBam, dinh_than_moi: &[Vec3], tam_than: &[[u32; 3]]) -> Vec<Vec3>;
pub fn mat_na_an(than: &ThanMac, manh_om: &[&Manh]) -> Vec<bool>;           // mỗi tam giác thân
pub fn day_ao(dinh_ao: &mut [Vec3], than_kc: &dyn TruongKc, offset: f32);
pub fn do_xuyen(dinh_ao: &[Vec3], than_kc: &dyn TruongKc, an: &[bool]) -> SoDoXuyen;
```
Dữ liệu giả đủ để mọi crate chạy test không cần nhân vật thật; thân giả = trụ ghép 3 xương (hông, ngực, đầu).

## 4. Phụ thuộc vào/ra
- Vào: `xuong-kieu` (LOI: Vec3/Quat/Mat4, Xuong, Da CSR, Hinh, TuThe, ma trận thế giới, gắn da);
  đọc GLB = crate `xuong-glb` của XUAT (XUAT-8.x; `xuong-vai` chỉ gọi qua trait `DocGlb`); mốc thân của DA/NGUON; tư thế thử của DONG.
- Nội bộ: va-cham ← lo-xo, pbd; lo-xo ← toc; toc + pbd + va-cham ← vai. Không ai phụ thuộc vai/toc.
- Ra: KetQuaToc, BoDo đã có da, mặt nạ ẩn → crate ứng dụng; dữ liệu springBone → XUAT; collider + màu xuyên → XEM.

## 5. Checklist (cỡ S < 150 dòng, M < 300, L ≤ 600; mọi mục trạng thái `chưa`)
Đo chung: "lặp lại" = chạy 2 lần, băm FNV các bit f32 kết quả bằng nhau; "6 tư thế" = bộ tư thế thử của DONG
(A, T, giơ tay 160°, squat, ngồi, cúi 40°+quay đầu 70°); ms đo bản release, 1 luồng, `cargo bench`/`--release` test.

| ID | việc | tiêu chuẩn pass | file sở hữu | phụ thuộc | cỡ | trạng thái |
|---|---|---|---|---|---|---|
| TOC-0.1 | Interface + giả xuong-va-cham | `cargo test -p xuong-va-cham` xanh; mọi file < 200 dòng | va-cham: Cargo.toml, lib.rs, kieu.rs, gia.rs | LOI-1.1, LOI-1.8 | S | chưa |
| TOC-0.2 | Interface + giả xuong-lo-xo | `cargo test -p xuong-lo-xo` xanh (test gia dựng chuỗi 10 hạt) | lo-xo: Cargo.toml, lib.rs, kieu.rs, gia.rs | TOC-0.1 | S | chưa |
| TOC-0.3 | Interface + giả xuong-toc | test gia: 30 dải, mỗi dải ≥ 8 đỉnh, chân cách mặt cầu < 1 mm | toc: Cargo.toml, lib.rs, kieu.rs, gia.rs | TOC-0.2 | S | chưa |
| TOC-1.1 | Đẩy khỏi cầu | 10⁵ điểm seed cố định: sau đẩy \|p−c\| ≥ r+r_hat−1e-6; điểm ngoài không đổi bit | cau.rs, tests/cau.rs | TOC-0.1 | S | chưa |
| TOC-1.2 | Đẩy khỏi viên nang | như 1.1, gồm 2 đầu mút và viên nang suy biến a=b | vien_nang.rs, tests/vien_nang.rs | TOC-0.1 | S | chưa |
| TOC-1.3 | Cục bộ → thế giới | lệch so với nhân ma trận tay < 1e-6 m; r nhân đúng tỉ lệ xương | the_gioi.rs, tests/the_gioi.rs | TOC-0.1 | S | chưa |
| TOC-1.4 | Lưới băm + kc có dấu | 10⁴ điểm: lệch so với vét cạn < 1e-5 m, dấu đúng 100%; cầu lưới 2k đỉnh vs giải tích < 1 mm; thân 20k tam giác nhanh ≥ 20× vét cạn . Tốc độ đo HAI tầng, cả hai ≥ 20× vét cạn: (a) điểm gần mặt lưới; (b) điểm sâu trong / xa ngoài. Cấu trúc tăng tốc hiện là cây hộp bao (`cay_bao.rs`). `KcLuoi::moi_kiem` hàn đỉnh theo vị trí rồi kiểm; lưới hở → trả `Err(LoiLuoi)` (không vá lỗ) | luoi_bam.rs, cay_bao.rs, tam_giac.rs, vet_can.rs, han_dinh.rs, kiem_luoi.rs, kc_luoi.rs, tests/kc_luoi.rs | TOC-0.1 | M | chưa |
| TOC-1.5 | Suy collider từ khung | thân trụ giả r=0.10: r suy 0.100±0.002; thân A: viên nang bao ≥ 90% đỉnh của xương trong r+5 mm, không lồi ra ngoài da > 10 mm | suy_khung.rs, tests/suy_khung.rs | TOC-1.2, TOC-1.3 | M | chưa |
| TOC-2.1 | Bước Verlet VRM | 1 bước khớp tính tay < 1e-6; chỉ trọng lực + drag: rủ thẳng (lệch < 1°) sau 300 bước; chỉ stiffness, lệch 45°: về hướng nghỉ < 0.5° sau 300 bước | verlet.rs, tests/verlet.rs | TOC-0.2 | S | chưa |
| TOC-2.2 | Giữ độ dài đốt | sau mọi bước \|đốt−l0\|/l0 < 1e-5 | do_dai.rs, tests/do_dai.rs | TOC-0.2 | S | chưa |
| TOC-2.3 | Hướng → quaternion | áp lại quaternion vào khung: hướng lệch < 1e-5 rad; xoắn quanh trục xương = 0 ± 1e-5 | xoay.rs, tests/xoay.rs | TOC-0.2 | S | chưa |
| TOC-2.4 | Va chạm khớp | gốc lắc biên 0.2 m quanh cầu, 600 bước: 0 hạt có kc < r+hitRadius−1e-5 | va_cham_khop.rs, tests/va_cham_khop.rs | TOC-1.1, TOC-1.2 | S | chưa |
| TOC-2.5 | Đồng hồ dt cố định | tổng 1 s chạy ở 30/60/144 fps thật cho đúng 60 bước; dư thời gian giữ sang khung sau | dong_ho.rs, tests/dong_ho.rs | TOC-0.2 | S | chưa |
| TOC-2.6 | Ghép bước lò xo | 10⁴ bước gốc rung 10 Hz biên 0.2 m: không NaN, vận tốc hạt < 50 m/s; lặp lại bit; 30 fps vs 60 fps cùng trạng thái bit | buoc.rs, tests/buoc.rs | TOC-2.1–2.5 | M | chưa |
| TOC-2.7 | Đối chiếu + tốc độ | lệch so với golden tham chiếu (công thức three-vrm, sinh bởi `xuong/vang_py/sinh_toc.py` numpy, golden `xuong/vang/toc/lo_xo.npz`) < 1e-4 m sau 300 bước; 40 chuỗi×8 khớp×12 collider < 0.2 ms/khung. **Chữ sửa 2026-12-12** (người dùng quyết): assert thời gian lấy LƯỢT NHANH NHẤT trong 5 lượt (cũ: một lượt / trung vị 5 lượt), ngưỡng 0,2 ms giữ nguyên | tests/doi_chieu.rs, benches/lo_xo.rs, `xuong/vang_py/sinh_toc.py` (+ golden `xuong/vang/toc/lo_xo.npz`) | TOC-2.6 | M | chưa |
| TOC-3.1 | Nạp + căn tóc | gia xoay+dời biết trước: phục hồi lệch < 1 mm; tóc thật sau căn + đẩy ra khỏi da (căn khớp vào đầu thật trước): kc có dấu tới da đầu ≥ 0 ở 99.5% đỉnh, min ≥ −2 mm, và ≤ 2% đỉnh bị bước đẩy dời > 10 mm (chữ sửa 2026-12-11, người dùng: "theo đề nghị của bạn cả các câu"). Nguồn tóc đã chốt = đúng 2 file chỉ đọc `models/white_hair_arraged_to_one_side_with_bones.glb` và `models/voluminous_long_ponytail_with_bones.glb` (CC-BY-4.0, tác giả zHairezt — phải ghi công); đơn vị trong file không tin được nên căn theo hộp bao đầu; chưa mở rộng sang tóc trong GLB nhân vật | nguon_toc.rs, tests/nguon_toc.rs | TOC-0.3, TOC-1.4, XUAT-8.1 (xuong-glb) | M | chưa |
| TOC-3.2 | Chân tóc + độ sâu | gia: độ sâu tăng đơn điệu dọc dải, lệch so với dài thật < 2% | chan_toc.rs, tests/chan_toc.rs | TOC-0.3 | S | chưa |
| TOC-3.3 | Chia cụm | gia 30 dải → 30 cụm đúng 100%; lặp lại bit; 50k đỉnh < 200 ms | cum_soi.rs, tests/cum_soi.rs | TOC-3.2 | M | chưa |
| TOC-3.4 | Dựng chuỗi xương | mỗi chuỗi nằm trong hộp bao cụm; độ dài đốt đều ±10%; khung xếp cha trước con | dung_chuoi.rs, tests/dung_chuoi.rs | TOC-3.3 | S | chưa |
| TOC-3.5 | Da tóc | tổng trọng số 1±1e-5; ≤ 3 xương/đỉnh; tư thế nghỉ: lưới gắn da lệch gốc < 1e-6 m | da_toc.rs, tests/da_toc.rs | TOC-3.4 | S | chưa |
| TOC-3.6 | Collider + tham số tóc | 6 tư thế, lắng 120 bước: 0 đỉnh tóc xuyên đầu/cổ/vai > 3 mm, chấm theo đường trong app (lò xo + bước đẩy đỉnh; bước đẩy < 1 ms/khung và phép đo độc lập với trường dùng để đẩy); đường xuất VRM (chỉ lò xo) ghi tồn (chữ sửa 2026-12-11, người dùng: "theo đề nghị của bạn cả các câu") | va_cham_toc.rs, tests/va_cham_toc.rs | TOC-1.5, TOC-2.6, TOC-3.5, DA-3.13 (dev-dep xuong-do-da::tu_the_chuan::bo_6_toc) | M | chưa |
| TOC-3.7 | Dữ liệu springBone: KetQuaToc → ChuoiLoXo/BoVaCham của lõi (chỉ VRM 1.0, bỏ 0.x) | mọi joint/collider trỏ đúng xương; khứ hồi kiểu lõi bằng nhau; tham số trong miền giá trị VRMC_springBone 1.0 | xuat_lo_xo.rs, tests/xuat_lo_xo.rs | TOC-3.6, LOI-1.8 | M | chưa |
| TOC-3.8 | Đầu-cuối tóc | gia + 1 tóc thật: `dung_toc` < 2 s; mô phỏng < 0.3 ms/khung (**chữ sửa 2026-12-12**, người dùng quyết: assert lấy LƯỢT NHANH NHẤT trong 5 lượt, cũ: trung vị 5 lượt; ngưỡng 0,3 ms giữ); ảnh trước/sau 3 tư thế lưu `_thu/toc/` | tests/dau_cuoi.rs | TOC-3.1–3.7 | M | chưa |
| VAI-0.1 | Interface + giả xuong-pbd | `cargo test -p xuong-pbd` xanh | pbd: Cargo.toml, lib.rs, kieu.rs, gia.rs | TOC-0.1 | S | chưa |
| VAI-0.2 | Interface + giả xuong-vai + LopDo | `cargo test -p xuong-vai` xanh; kho giả liệt kê 2 bộ | vai: Cargo.toml, lib.rs, kieu.rs, gia.rs | TOC-0.3, VAI-0.1 | S | chưa |
| VAI-1.1 | Dựng ràng buộc | dải 21×21: 1240 cạnh, 1160 cặp uốn; tổng khối lượng = diện tích×mật độ ±1e-6 | dung.rs, tests/dung.rs | VAI-0.1 | S | chưa |
| VAI-1.2 | Tích phân | rơi tự do khớp NGHIỆM RỜI RẠC của sơ đồ Euler bán ẩn < 1e-6 m sau 60 bước, với toạ độ ≤ ~1–2 m (giới hạn làm tròn f32; mô phỏng chạy trong hệ cục bộ nhân vật, gốc tại hông); w=0 không di chuyển | tich_phan.rs, tests/tich_phan.rs | VAI-0.1 | S | chưa |
| VAI-1.3 | Ràng buộc kéo | mem=0: 2 hạt về l0 trong 1 vòng (<1e-6); mem>0 khớp nghiệm đóng XPBD < 1e-6 | keo.rs, tests/keo.rs | VAI-0.1 | S | chưa |
| VAI-1.4 | Ràng buộc uốn | tấm gập 90°, mem=0: về phẳng < 1° sau 50 vòng; tam giác diện tích 0 không ra NaN | uon.rs, tests/uon.rs | VAI-0.1 | M | chưa |
| VAI-1.5 | Ghim | ghim cứng lệch đích = 0; ghim mềm khớp nghiệm XPBD < 1e-6 | ghim.rs, tests/ghim.rs | VAI-0.1 | S | chưa |
| VAI-1.6 | Va chạm vải | tấm rơi lên cầu/viên nang, 600 bước: 0 đỉnh có kc < day−1 mm ở mọi bước | va_cham_vai.rs, tests/va_cham_vai.rs | TOC-1.1, TOC-1.2, VAI-0.1 | S | chưa |
| VAI-1.7 | Số đo vải | giãn/năng lượng trên dải biết trước đúng tuyệt đối (< 1e-9); phát hiện NaN | so_do.rs, tests/so_do.rs | VAI-0.1 | S | chưa |
| VAI-1.8 | Ghép bước XPBD | dải ghim 2 góc, 600 bước: giãn max < 3%, tb < 0.5%; E(t) ≤ E(0)+1%; 10⁴ bước không NaN; lặp lại bit | buoc.rs, tests/buoc.rs | VAI-1.1–1.7 | M | chưa |
| VAI-1.9 | Tốc độ vải | lưới 5k đỉnh, cấu hình mặc định < 8 ms/khung ở 4 luồng; giữ nguyên đích giãn VAI-1.8 và ca va chạm cầu (chữ sửa 2026-12-11, người dùng: "theo đề nghị của bạn cả các câu") | benches/pbd.rs | VAI-1.8 | S | chưa |
| VAI-2.1 | Nạp kho | liệt kê đúng mọi bộ còn lại sau khi loại theo quy tắc cứng trong `_ket_qua.json` (bỏ `_bo_di`) (chữ sửa 2026-12-11, người dùng: "theo đề nghị của bạn cả các câu"); số mảnh, số tam giác khớp json 100% | nap_kho.rs, tests/nap_kho.rs | VAI-0.2, XUAT-8.1 | M | chưa |
| VAI-2.2 | Phân loại mảnh | khớp bảng tay do người duyệt ≥ 90% mảnh; ghi đè tay `phan_loai_manh.json` thắng luật | phan_loai_manh.rs, tests/phan_loai_manh.rs, `phan_loai_manh.json` | VAI-2.1, TOC-1.4 | S | chưa |
| VAI-2.3 | Vừa dáng | gia: áo trụ to 1.3× → kc tới thân 5±1 mm; thật: ≥ 81% số bộ còn lại sau khi loại theo quy tắc cứng (gốc 22/27) xuyên max ≤ 2 mm ở tư thế nghỉ; bảng `_thu/vua/bang.csv` + ảnh 2 góc mỗi bộ | vua_dang.rs, tests/vua_dang.rs | VAI-2.2, NGUON-7.2 | L | chưa |
| VAI-2.4 | Chuyển trọng số | tổng 1±1e-5; gia: thân trụ tổng cong 90° chia cho ≥ 2 khớp (ca chuẩn 3 xương, 45°+45°) → kc áo–thân giữ 5±1.5 mm ở ≥ 95% đỉnh; một khớp 90° → không kém mức trọng số giải tích lý tưởng quá 3 điểm % (chữ sửa 2026-12-10, người dùng chấp nhận: "okie, accepted, please keep going"); 20k đỉnh < 1 s | chuyen_trong_so.rs, tests/chuyen_trong_so.rs | VAI-0.2, TOC-1.4 | M | chưa |
| VAI-2.5 | Bám thanh trượt | 10 thanh trượt thân ±1: kc trung vị áo–thân đổi < 1 mm; 0 đỉnh xuyên > 1 mm; áp 20k đỉnh < 2 ms | bam_truot.rs, tests/bam_truot.rs | VAI-0.2, TOC-1.4 | M | chưa |
| VAI-2.6 | Mặt nạ ẩn thân | gia: đúng tập tam giác giả định 100%; thật 6 tư thế: pixel da trong vùng thấy mặt ngoài áo < 0.05% VÀ 0 điểm ảnh thủng thân (chữ sửa 2026-12-11, người dùng: "theo đề nghị của bạn cả các câu"). **Chữ sửa 2026-12-12** (điều phối duyệt, cần người dùng biết): "0 điểm ảnh thủng thân" (đếm thô) → "0 px thủng DO MẶT NẠ" = tập điểm ảnh thủng khi có mặt nạ trừ tập thủng ở cùng toạ độ khi KHÔNG ẩn gì, so theo tập điểm ảnh, ngưỡng 0; số thô/nền ghi kèm. Da lộ < 0.05% giữ nguyên (ảnh mặt nạ màu do XEM chụp) | mat_na_an.rs, tests/mat_na_an.rs | VAI-2.4 | M | chưa |
| VAI-2.7 | Đẩy áo ra | 6 tư thế: 0 đỉnh áo xuyên thân hiển thị; xuyên max (vùng thân ẩn) ≤ 5 mm; 20k đỉnh < 1 ms/khung | day_ao.rs, tests/day_ao.rs | VAI-2.4, TOC-1.4 | M | chưa |
| VAI-2.8 | Đo xuyên | gia có số xuyên biết trước: đếm đúng tuyệt đối, xuyên max lệch < 0.01 mm | do_xuyen.rs, tests/do_xuyen.rs | TOC-1.4 | S | chưa |
| VAI-3.1 | Ghim vào thân | váy giả ghim eo: thân xoay 90° → đỉnh ghim lệch đích 0; số đỉnh ghim ≥ 1 vòng kín | ghim_than.rs, tests/ghim_than.rs | VAI-2.4 | S | chưa |
| VAI-3.2 | Lưới proxy | proxy ≤ 5k đỉnh; lưới đẹp bám proxy lệch nghỉ < 1 mm; bộ 531k tam giác dựng < 5 s | proxy.rs, tests/proxy.rs | VAI-2.5 | M | chưa |
| VAI-3.3 | Mô phỏng mảnh rộng | váy nón trên thân giả đi bộ 10 s: 0 đỉnh xuyên viên nang > 1 mm; giãn max < 5% (**chữ sửa 2026-12-12**, điều phối siết: chấm trên mảnh rộng = max(lưới proxy, lưới HIỂN THỊ sau bước đẩy cuối `day_dep`); xuyên đo trên lưới hiển thị; ngưỡng giữ); không NaN; lặp lại bit; lắng 120 bước xong vận tốc < 1 mm/khung | vai_rong.rs, tests/vai_rong.rs | VAI-1.8, VAI-3.1, VAI-3.2, TOC-1.5 | M | chưa |
| VAI-3.4 | Váy → lò xo VRM | 12–16 chuỗi; tổng trọng số 1±1e-5; 6 tư thế: 0 đỉnh váy xuyên đùi > 5 mm | vay_lo_xo.rs, tests/vay_lo_xo.rs | VAI-3.3, TOC-3.4, TOC-3.5 | M | chưa |
| VAI-3.5 | Đầu-cuối 3 bộ thật | gloria, tifa sườn xám, capheny kimono trên thân A (**cũ → mới 2026-12-12**, người dùng bảo giảm số bộ test ("tôi không cần test nhiều quần áo như thế"); 3 bộ cụ thể do miền đề xuất, điều phối duyệt ; người dùng xác nhận 2026-12-12 nguyên văn "Đồng ý 3 bộ" → cổng `kiem/cong/vai.toml` chấm `ba_bo`, `dau_cuoi`/`toan_kho` là test tham khảo: test thật chạy trên 3 bộ CỐ ĐỊNH `vay_xanh_mu`, `do_chien`, `bo_cong_so` — `tests/ba_bo.rs`, cùng đường ống và ngưỡng; `dau_cuoi.rs` (3 bộ cũ) vẫn còn, cổng hiện vẫn chạy file này): bảng số đỉnh xuyên, xuyên max mm, giãn %, ms/khung, lặp lại bit → `_thu/vai/bang.csv` (3 bộ cố định: `_thu/vai/ba_bo.csv`). Ngưỡng mỗi bộ: 0 đỉnh xuyên lưới hiển thị, xuyên max ≤ 5 mm, giãn ≤ 5% — mảnh ÔM chấm "giãn vượt thân" (tỉ số dài cạnh áo ÷ tỉ số giãn da thân cùng chỗ, cùng hướng − 1; p99 VÀ max ≤ 5%, cạnh ≥ 1 mm; cũ: giãn thô), mảnh RỘNG chấm giãn thô = max(proxy, lưới hiển thị sau bước đẩy cuối) (điều phối duyệt 2026-12-12; lý do: da thân A tự giãn 43–438% theo tư thế). **Kiểm đầu vào (mới, điều phối 2026-12-12):** mảnh ÔM lệch cứng do tệp (trung vị VÀ p10 khoảng cách tới thân > 5 cm) → báo tên + khoảng cách, KHÔNG mô phỏng, không tính vào xuyên/giãn. Mảnh loại Cung chưa được mô phỏng/đo (ghi tồn). Test `#[ignore]` thiếu thân A/kho thì THẤT BẠI, không xanh giả | tests/dau_cuoi.rs, tests/ba_bo.rs | VAI-2.1–3.4 | M | chưa |
| VAI-3.6 | Đo toàn kho | mọi bộ còn lại sau khi loại theo quy tắc cứng × 6 tư thế: ≥ 81% số bộ (gốc 22/27) đạt (**cũ → mới 2026-12-12**, người dùng bảo giảm số bộ test; 3 bộ cụ thể do miền đề xuất, điều phối duyệt ; người dùng xác nhận 2026-12-12 nguyên văn "Đồng ý 3 bộ" → cổng `kiem/cong/vai.toml` chấm `ba_bo`, `dau_cuoi`/`toan_kho` là test tham khảo: test thật trên 3 bộ cố định `vay_xanh_mu`, `do_chien`, `bo_cong_so` (`tests/ba_bo.rs`, đạt = cả 3 bộ) thay cho toàn kho; `toan_kho.rs` còn lại để tham khảo; cách chấm ôm/rộng như dòng VAI-3.5): 0 đỉnh xuyên thân hiển thị, xuyên max ≤ 5 mm, giãn ≤ 5%; bộ trượt ghi lý do | tests/toan_kho.rs | VAI-3.5 | M | chưa |
| TOC-99.1 | File cổng toc.toml + vai.toml | mỗi mục TOC/VAI có ≥ 1 [[cong]] (id = ID mục); xuong-kiem cong --mien toc và --mien vai chạy hết, in bảng | xuong/kiem/cong/{toc,vai}.toml | KIEM-1.9 | S | chưa |

(Đường dẫn ngắn: `cau.rs` = `crates/xuong-va-cham/src/cau.rs`; tiền tố crate suy theo ID: TOC-1.x → va-cham,
TOC-2.x → lo-xo, TOC-3.x → toc, VAI-1.x → pbd, VAI-2/3.x → vai. `_thu/` = `xuong/_thu/`.)

## 6. Đợt song song (tối đa 10 agent cùng lúc)
Đợt toàn cục ở `CHECKLIST.md`; phần dưới chỉ để tham khảo.
- Đợt A (tuần tự, 1 agent): TOC-0.1 → TOC-0.2, VAI-0.1 → TOC-0.3 → VAI-0.2 (chỉ interface + giả).
- Đợt B (10 agent): TOC-1.1, 1.2, 1.3, 1.4, 2.1, 2.2, 2.3, 2.5, 3.2, VAI-1.1; tiếp ngay khi rảnh: VAI-1.2–1.5, 1.7.
- Đợt C (8 agent): TOC-1.5, 2.4, 3.3, VAI-1.6, 2.4, 2.5, 2.8, 2.1.
- Đợt D (7 agent): TOC-2.6, 3.4, 3.1, VAI-1.8, 2.2, 2.7, 3.2.
- Đợt E (6 agent): TOC-2.7, 3.5, VAI-1.9, 2.6, 2.3, 3.1.
- Đợt F (4 agent): TOC-3.6, VAI-3.3 → rồi TOC-3.7, VAI-3.4.
- Đợt G (2 agent): TOC-3.8, VAI-3.5 → VAI-3.6.
Không hai mục cùng sửa một file: mỗi mục sở hữu module + test riêng; `lib.rs` viết đủ `pub mod` ngay ở đợt A.

## 7. Yêu cầu gửi miền khác
- Đã xử lý ở KIEN_TRUC: kiểu lò xo/va chạm, TenVrm, bam_f32 ở lõi; gan_da = xuong_kieu::lbs/trait GanDa; đọc GLB = xuong-glb (XUAT-8.1); mốc thân = NGUON-7.2; 6 tư thế = DA-3.13; XUAT chỉ VRM 1.0 (bỏ 0.x).
- LOI: re-export glam; `Xuong`, `Da` (CSR), `Hinh`, `TuThe`; `the_gioi(khung, tu_the) -> Vec<Mat4>`;
  `gan_da(dinh, da, mt) -> Vec<Vec3>`; enum tên xương VRM (Head, Neck, UpperChest, LeftShoulder…);
  hàm băm bit `bam_f32(&[f32]) -> u64` dùng chung cho test lặp lại.
- XUAT (thay NGUON): `xuong-glb` cài trait `DocGlb` → lưới + tên mảnh + vật liệu + ảnh, hệ glTF
  (kho `quan_ao/` xuất từ Blender: chân y=0, cao 1.7 m); `_ket_qua.json` do `nap_kho` tự đọc bằng serde_json.
  Chi tiết: `yeu_cau/vai_gui_xuat.md`.
- DA/NGUON: mốc thân có tên: đỉnh đầu, 2 tai, gáy, 2 vai, ngực, eo, hông, 2 gối, 2 mắt cá.
- DONG: 6 tư thế thử nêu ở mục 5 + chu kỳ đi bộ 1 s lặp kín, dạng `TuThe` theo khung VRM.
- XEM: vẽ collider dạng khung dây, tô đỏ đỉnh xuyên, nút bật/tắt mô phỏng, chụp ảnh mặt nạ màu da/áo.
- GD: chọn bộ đồ từ kho, thanh tham số lò xo (stiffness, drag, gravity) và vải (compliance, vòng lặp).
- XUAT: ghi VRMC_springBone 1.0 + VRM 0.x secondaryAnimation từ `xuat_lo_xo`; da áo cắt còn 4 xương/đỉnh;
  thân xuất tách phần hiện/phần ẩn theo `mat_na_an` (không đổi topology lưới gốc trong app).
- KIEM: gộp `_thu/vua/bang.csv`, `_thu/vai/bang.csv` vào báo cáo SHIP / SHIP WITH NOTES / NO-SHIP.

## 8. Crate ngoài, rủi ro, câu hỏi mở
Crate ngoài: không cần thêm (glam qua LOI; lưới băm, k-means, Dijkstra, xorshift tự viết). serde_json đã có trong Cargo.lock, được dùng.
Chỉ xin phép `serde_json` (đọc `_ket_qua.json`, ghi snapshot springBone) nếu LOI/XUAT chưa có.

Rủi ro:
- Spring bone khác nhau giữa UniVRM và three-vrm (center space, 0.x vs 1.0): chốt công thức 1.0, có golden.
- Lặp lại bit: cấm HashMap theo thứ tự lặp, cấm reduce song song trên f32, seed cố định, dt cố định.
  Nếu sau này song song hoá PBD: tô màu đồ thị ràng buộc, thứ tự màu cố định.
- Vải mở rộng: va chạm viên nang bỏ sót vùng hông/ngực lõm → bật kc_luoi thân (đắt hơn ~5×).
- Bộ đồ lớn (japanese_school_uniform 531k tam giác, gloria texture 4K): bắt buộc proxy (VAI-3.2).
- 9 bộ kho có tất/quần vẽ lên da hoặc dính thân: ngoài phạm vi, chỉ đo phần đã tách.

Câu hỏi mở:
1. (ĐÃ CHỐT, xem TOC-3.1: 2 file tóc zHairezt trong `models/`.) Nguồn lưới tóc: kho chưa có tóc tách. Ứng viên là các GLB "chỉ tóc" trong `_phan_loai.md`
   (free_mmo_rpg_female, white_hair…, voluminous_long_ponytail…) — có được dùng, file còn trên máy không?
   Hay cần tạo tóc thẻ (hair cards) thủ tục? Tóc sợi không vào được GLB.
2. Kho quần áo đã bỏ thân người mặc gốc → vừa dáng chỉ dựa mốc + pháp tuyến. Có xuất lại kho kèm thân
   nguồn để chuyển dạng chính xác (deformation transfer) không?
3. Chống lộ da khi xuất: tách thân thành phần hiện/ẩn (đề xuất) hay xoá hẳn tam giác bị che?
4. Váy rộng khi xuất GLB/VRM: chuyển thành chuỗi lò xo (VAI-3.4, đề xuất) hay nướng hoạt ảnh?
5. Tự va chạm vải (váy nhiều lớp, áo khoác chồng áo) có cần ở bản đầu không? Hiện để sau.

Câu hỏi mở đã gom vào `CAU_HOI.md`.
