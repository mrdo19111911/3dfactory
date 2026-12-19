# 01 — LÕI (`xuong-kieu`, `xuong-vang`) + NGUỒN (`xuong-npz`, `xuong-nguon`)
> **Bản gộp 2026-12-10:** đã sửa theo `KIEN_TRUC.md` (file đó thắng khi khác). Đợt toàn cục + trạng thái: `CHECKLIST.md`. Câu hỏi: `CAU_HOI.md`.

## 1. Mục đích
- **LÕI**: mọi kiểu dùng chung (toán, khung xương, da CSR, lưới, nút gạt, chuyển động, tư thế), động học thuận,
  LBS tham chiếu, dữ liệu giả, và bộ so với đáp án golden do Python sinh. 6 miền khác chỉ dựa vào đây.
- **NGUỒN**: đọc `.npy/.npz`, đọc nhân vật `newcharmorph` (nguồn mặc định `du_lieu/antonia_e.npz`, 709 thanh; `antonia_d.npz` còn dùng cho vài golden và 3 test (NGUON-1.2/2.2, numpy_that)), tính lưới từ thanh trượt, dựng
  khung xương VRM (luật `bo_xuong/_tu_ncm_khung.py`, `ten_vrm.py`), cắt da, đổi trục Python (z lên, mặt −y) → glTF
  (y lên, mặt +z). Đây là NƠI DUY NHẤT đổi trục. Đọc thêm file npz của `bo_xuong` để miền khác nạp đầu ra Python.
- Bản Python (`bo_xuong`, `newcharmorph`) giữ làm đáp án; không sửa.

## 2. Cây crate / module (mỗi file một dòng trách nhiệm)
```
crates/xuong-kieu/                 LÕI — chỉ phụ thuộc glam
  src/lib.rs          chỉ `pub mod`
  src/kieu.rs         `pub use` toàn bộ kiểu công khai (cửa vào duy nhất cho miền khác)
  src/loi.rs          enum LoiKieu (thông báo tiếng Việt)
  src/trs.rs          Trs (t, r, s) + ma_tran()
  src/toan.rs         quaternion/trục-góc, ma_tran_thanh_q, khung_tu_dau_duoi, goc_lech
  src/khung.rs        Xuong, LopXuong, BoKhung (+ kiểm tra, tra tên, tra VRM, đầu/đuôi)
  src/da.rs           Da CSR: kiểm, tu_bang_k, cat_k, chuan_hoa, nhieu_nhat
  src/luoi.rs         Hinh, NhanVat (+ kiểm)
  src/chuyen_dong.rs  ChuyenDong (độ lệch so với nghỉ), HoatAnh/KenhXuong (tuyệt đối kiểu glTF), TuThe
  src/may_nguoi.rs    trait MayHinhNguoi, ThanhTruot, TuyChonDung (để GD/ứng dụng không phụ thuộc xuong-nguon)
  src/dong_hoc.rs     nghi_cuc_bo, tu_the_khung, the_gioi, ma_tran_da
  src/lbs.rs          cong_hinh, lbs (tham chiếu, đơn giản), phap_tuyen
  src/doi_hoat.rs     ChuyenDong ↔ HoatAnh, lay_mau (nội suy, lặp kín)
  src/gia.rs          ống 3 đốt + chuyển động giả (bản Rust của bo_xuong/gia.py, đã ở hệ glTF) + máy người giả
  src/nguong.rs       hằng dùng chung: TONG_TRONG_SO = 1e-5 …
  src/ten_vrm.rs      enum TenVrm: 55 tên VRM 1.0 (ten, tu_ten, bat_buoc, ben, doi_ben, cha_chuan)
  src/khop_dinh.rs    KhopDinh (khớp tính từ đỉnh lưới)
  src/vat_lieu.rs     MoTaVatLieu, AnhRgba8, Anh, NhomLuoi, LoaiBe
  src/lo_xo.rs        kiểu lò xo + va chạm thuần dữ liệu
  src/bieu_cam.rs     trait BieuCamXuong
  src/gan_da.rs       trait GanDa
  src/khop_tn.rs      trục bản lề tự nhiên, góc gập
  src/ke.rs           kề đỉnh CSR
  src/bam.rs          bam_f32 (FNV-1a)
  tests/vang_*.rs     so với golden (dev-dep xuong-vang)
crates/xuong-vang/                 LÕI — chỉ dùng làm dev-dependency; phụ thuộc xuong-npz + glam (KHÔNG phụ thuộc xuong-kieu, để xuong-kieu dùng làm dev-dep không sinh hai bản kiểu)
  src/lib.rs, src/kieu.rs (Vang, Nguong, KetQua, BaoCao), src/nap.rs (đường dẫn, bỏ qua khi thiếu),
  src/so.rs (so số/Vec3/Mat4/quat/nguyên/chuỗi), src/bao_cao.rs (bảng kết quả, kiem() panic kèm bảng), src/gia.rs
crates/xuong-npz/                  NGUỒN — chỉ phụ thuộc zip
  src/lib.rs, src/kieu.rs (MangNd, DuLieu, LoiNpz), src/npy.rs (đọc header + 7 dtype), src/npz.rs (mở zip,
  liệt kê, đọc khoá), src/gia.rs (ghi npy/npz trong bộ nhớ, CHỈ cho test)
crates/xuong-nguon/                NGUỒN — phụ thuộc xuong-kieu, xuong-npz, serde_json; toán f64 bằng glam DVec3/DMat4
  src/lib.rs, src/kieu.rs   NcmNhanVat (+ KhoMorph, BangThanh, BangMeta, BoXuongNguon), ThamSo, KetQuaDung, LoiNguon
  src/doc_ncm.rs      npz (định dạng newcharmorph.nhan_vat v1, kho_tep.py) → NcmNhanVat
  src/tham_so.rs      JSON newcharmorph.tham_so v1 ↔ ThamSo
  src/doc_bo_xuong.rs npz của bo_xuong (_kieu_tep.py, nén deflate, khoá json) → NhanVat / ChuyenDong (đã đổi trục)
  src/thanh.rs        bước 1–2: giá trị thanh cuối (meta, kẹp) → trọng số morph (DON/DUONG/AM/TO_HOP/TAT, bat)
  src/may.rs          MayHinh: bước 3, cộng chênh khi đổi một thanh (bản Rust của may_numpy.py)
  src/may_trait.rs    impl MayHinhNguoi cho MayHinh (đổi trục ở đầu ra)
  src/khop.rs         bước 4: khớp = Σ k_trong_so·đỉnh + k_lech
  src/tu_the_ncm.rs   bước 5–6 của nguồn: Rodrigues, FK quanh khớp đầu, LBS (bản Rust của _may_numpy_hinh.TuTheNumpy)
  src/khung_luat.rs   thu_tu_cha_truoc, dau_duoi (luật đầu/đuôi của _tu_ncm_khung.py)
  src/khung_truc.rs   dung_nghi: luật trục gập 1–4 + chọn dấu Z
  src/ten_vrm.rs      ánh xạ tên rigify → TenVrm (bảng 55 tên nằm ở lõi), thieu_bat_buoc, sai_cay
  src/da_csr.rs       CSR nguồn → Da: đổi chỉ số xương, giữ K lớn nhất (sắp ỔN ĐỊNH), chuẩn hoá, thống kê phần cắt
  src/dung.rs         tu_newcharmorph: ghép các bước trên → KetQuaDung (chỉ gọi module con)
  src/tu_the_doi.rs   tư thế nguồn (trục-góc thế giới) → ChuyenDong 1 khung
  src/doi_truc.rs     Python → glTF cho điểm, hướng, ma trận, quaternion, NhanVat, ChuyenDong
  src/hinh_tu_thanh.rs thanh tuyến tính (DON) → Hinh (morph target) cho MAT/XUAT
  src/gia.rs          NcmNhanVat giả: 2 kiểu thân, đủ 5 loại morph, 1 meta, 6 xương tên rigify
  src/doc_mat.rs      đọc mặt L3: hình, nhóm trọng số đầu, khớp, vật liệu, mốc mặt (NGUON-7.1)
  src/moc_than.rs     13 mốc thân có tên (NGUON-7.2)
xuong/vang_py/  (Python, sinh golden)   chung.py (LÕI) · sinh_loi.py (LÕI) · sinh_nguon_hinh.py · sinh_nguon_khung.py · sinh_nguon_mat.py (NGUON-7.1) (NGUỒN)
xuong/vang/<mien>/<ca>.npz             file golden; mỗi miền sở hữu thư mục của mình
```

## 3. Interface
**Quy ước số**: kiểu lõi dùng f32 (glam `Vec2/Vec3/Quat/Mat4`, như glTF). NGUỒN tính f64 rồi ép f32 ở cuối.
Hệ trục glTF: mét, y lên, mặt +z, +x = bên TRÁI nhân vật (đúng VRM 1.0). Quaternion (x,y,z,w). Xương: cột Y của
ma trận nghỉ = hướng đầu→đuôi (quy ước Blender, giữ để luật trục và ChuyenDong của Python dùng lại nguyên).
```rust
// xuong-kieu/src/kieu.rs — chỉ pub use; dưới đây là định nghĩa ở các file con
pub use glam::{Vec2, Vec3, Quat, Mat3, Mat4};
pub struct Trs { pub t: Vec3, pub r: Quat, pub s: Vec3 }          // DON_VI, ma_tran()
pub enum LopXuong { Chinh, Xoan, Sua, Mat, Mem }
pub struct Xuong { pub ten: String, pub cha: Option<usize>,       // cha < chỉ số của chính nó
    pub nghi: Mat4,                // xương→thế giới lúc nghỉ; gốc = ĐẦU xương; không co giãn (trừ GLB lạ)
    pub dai: f32, pub lop: LopXuong }
pub struct BoKhung { pub xuong: Vec<Xuong>,
    pub ten_vrm: Vec<(String, usize)>,  // tên VRM ("hips", "leftUpperArm"…) → chỉ số xương, theo thứ tự bảng VRM
    pub nghich_gan: Option<Vec<Mat4>>,  // None = nghi⁻¹; GLB có inverseBindMatrix khác thì giữ ở đây
    tra: HashMap<String, usize> }       // riêng, dựng trong moi()
impl BoKhung { fn moi(xuong, ten_vrm) -> Result<Self, LoiKieu>; fn rong() -> Self; fn so_xuong(&self) -> usize;
    fn vi_tri(&self, ten: &str) -> Option<usize>; fn vrm(&self, ten_vrm: &str) -> Option<usize>;
    fn dau(&self, i) -> Vec3; fn duoi(&self, i) -> Vec3; fn nghich_gan_cua(&self, i) -> Mat4;
    fn con(&self, i) -> impl Iterator<Item = usize> }
// moi() từ chối: tên trùng, cha ≥ i, ten_vrm trỏ sai, NaN, dai < 0.
pub struct Da { pub con_tro: Vec<u32>, pub xuong: Vec<u32>, pub trong_so: Vec<f32> }  // CSR theo đỉnh, KHÔNG giới hạn K
impl Da { fn tu_bang_k(chi_so: &[u32], trong_so: &[f32], k: usize) -> Result<Da, LoiKieu>;
    fn kiem(&self, n_dinh: usize, so_xuong: usize) -> Result<(), LoiKieu>;   // |Σw − 1| ≤ 1e-5, chỉ số hợp lệ
    fn hang(&self, i) -> (&[u32], &[f32]); fn nhieu_nhat(&self) -> usize;
    fn cat_k(&self, k: usize) -> (Da, f32 /* phần trọng số bị cắt lớn nhất */); fn chuan_hoa(&mut self) }
pub struct Hinh { pub ten: String, pub chi_so: Vec<u32>, pub delta: Vec<Vec3> }        // chi_so tăng dần
pub struct NhanVat { pub ten: String, pub dinh: Vec<Vec3>, pub tam: Vec<[u32; 3]>,
    pub uv: Option<Vec<Vec2>>, pub khung: BoKhung, pub da: Option<Da>, pub hinh: Vec<Hinh>,
    pub ghi_chu: BTreeMap<String, String> }
impl NhanVat { fn kiem(&self) -> Result<(), LoiKieu>; fn tu_the_nghi(&self) -> TuThe }
pub struct ChuyenDong { pub ten: String, pub fps: f32, pub so_khung: usize, pub so_xuong: usize,
    pub xoay: Vec<Quat>,        // F·B, hàng theo khung; cục bộ = xoay_nghỉ_so_với_cha ∘ xoay[f,b]
    pub tinh_tien: Vec<Vec3>,   // F·B; cục bộ = tịnh_tiến_nghỉ + tinh_tien[f,b] (hệ CHA; gốc: hệ thế giới)
    pub hinh: Vec<(String, Vec<f32>)>, pub lap: bool }
impl ChuyenDong { fn nghi(k: &BoKhung, so_khung, fps, ten) -> Self; fn o(&self, f, b) -> usize;
    fn kiem(&self, k: &BoKhung) -> Result<(), LoiKieu> }
pub struct KenhXuong { pub xuong: usize, pub t: Option<Vec<Vec3>>, pub r: Option<Vec<Quat>>, pub s: Option<Vec<Vec3>> }
pub struct HoatAnh { pub ten: String, pub fps: f32, pub so_khung: usize, pub kenh: Vec<KenhXuong>,
    pub hinh: Vec<(usize, Vec<f32>)> }           // giá trị TUYỆT ĐỐI cục bộ như glTF (y hệt xuong-xem hiện tại)
pub struct TuThe { pub cuc_bo: Vec<Trs>, pub hinh: Vec<f32> }
pub struct ThanhTruot { pub ten: String, pub nho_nhat: f32, pub lon_nhat: f32, pub mac_dinh: f32, pub nhom: String }
pub struct TuyChonDung { pub ha_tay_do: f32, pub so_xuong_moi_dinh: u32 /* 0 = không cắt */ }
pub trait MayHinhNguoi {                       // GD/ứng dụng chỉ thấy trait này
    fn thanh(&self) -> &[ThanhTruot]; fn gia_tri(&self, k: usize) -> f32; fn dat_thanh(&mut self, k: usize, x: f32);
    fn tam(&self) -> &[[u32; 3]]; fn luoi_nghi(&self, ra: &mut Vec<Vec3>);         // hệ glTF
    fn dung_nhan_vat(&self, tc: &TuyChonDung) -> Result<NhanVat, LoiKieu> }
// toan.rs
pub fn q_tu_truc_goc(v: Vec3) -> Quat; pub fn ma_tran_thanh_q(m: Mat3) -> Quat /* trực chuẩn hoá trước, w ≥ 0 */;
pub fn goc_lech(a: Quat, b: Quat) -> f32 /* q ≡ −q */; pub fn khung_tu_dau_duoi(dau, duoi, truc_phu: Vec3) -> Result<Mat4, LoiKieu>
// dong_hoc.rs / lbs.rs / doi_hoat.rs  (mọi hàm `_vao` ghi vào bộ nhớ có sẵn, không cấp phát mỗi khung)
pub fn nghi_cuc_bo(k: &BoKhung) -> Vec<Trs>;  pub fn tu_the_khung(nv: &NhanVat, cd: &ChuyenDong, f: usize, ra: &mut TuThe);
pub fn the_gioi(k: &BoKhung, tt: &TuThe, ra: &mut Vec<Mat4>); pub fn ma_tran_da(k: &BoKhung, tg: &[Mat4], ra: &mut Vec<Mat4>);
pub fn cong_hinh(nv: &NhanVat, gia_tri: &[f32], ra: &mut Vec<Vec3>);   // nút gạt cộng TRƯỚC khi gắn da
pub fn lbs(nv: &NhanVat, tt: &TuThe, ra: &mut Vec<Vec3>); pub fn phap_tuyen(dinh: &[Vec3], tam: &[[u32; 3]], ra: &mut Vec<Vec3>);
pub fn sang_hoat_anh(nv: &NhanVat, cd: &ChuyenDong) -> HoatAnh; pub fn tu_hoat_anh(nv: &NhanVat, ha: &HoatAnh) -> ChuyenDong;
pub fn lay_mau(nv: &NhanVat, ha: &HoatAnh, giay: f32, ra: &mut TuThe);
// gia.rs: nhan_vat_gia(so_vong=12, so_tang=25) -> NhanVat (4 xương goc→canh_tay→cang_tay→ban_tay, nút gạt "phinh",
//   ten_vrm leftUpperArm/LowerArm/Hand); chuyen_dong_gia(nv, 16) -> ChuyenDong (gập khuỷu 0→90°→0, vặn cổ tay ±60°);
//   MayNguoiGia: impl MayHinhNguoi, 2 thanh ("dai_tay", "phinh") trên ống đó.
```
Bổ sung theo KIEN_TRUC §6: TenVrm (BoKhung.ten_vrm: Vec<(TenVrm, usize)>, vrm(TenVrm)), KhopDinh, NhomLuoi +
NhanVat.nhom, MoTaVatLieu/AnhRgba8/Anh, kiểu lò xo/va chạm, trait GanDa và BieuCamXuong, MayHinhNguoi::thanh_doi_xuong,
ChuyenDong.meta: BTreeMap<String,String>, toan::slerp_ngan, khop_tn, ke, bam, nguong::TONG_TRONG_SO; derive
Clone/Debug/PartialEq, feature serde tuỳ chọn.
```rust
// xuong-npz
pub enum DuLieu { Bool(Vec<bool>), I8(Vec<i8>), I32(Vec<i32>), I64(Vec<i64>), F32(Vec<f32>), F64(Vec<f64>), Chuoi(Vec<String>) }
pub struct MangNd { pub hinh: Vec<usize>, pub du_lieu: DuLieu }  // so_phan_tu, f64(), i64(), chuoi(), mot_so(), mot_chuoi()
pub fn doc_npy(b: &[u8]) -> Result<MangNd, LoiNpz>;             // '<' hoặc '|'; '<U n' = UTF-32LE; fortran_order → lỗi
pub struct Npz;  impl Npz { fn mo(p: &Path) -> Result<Self, LoiNpz>; fn tu_bytes(v: Vec<u8>) -> Result<Self, LoiNpz>;
    fn khoa(&self) -> Vec<String>; fn co(&self, k: &str) -> bool; fn doc(&mut self, k: &str) -> Result<MangNd, LoiNpz> }
// xuong-vang
pub fn nap(mien: &str, ca: &str) -> Result<Option<Vang>, LoiVang>;  // $XUONG_VANG hoặc xuong/vang; thiếu file → None
//   None + biến XUONG_VANG_BAT_BUOC=1 → lỗi. Vang: f64(k), i64(k), chuoi(k), vec3(k), mat4(k), quat(k), mo_ta (JSON).
pub struct Nguong { pub tuyet_doi: f64, pub rms: Option<f64> }
pub fn so_so(k, thuc: &[f64], vang: &[f64], n: Nguong) -> KetQua;   // + so_vec3, so_mat4, so_nguyen (bằng tuyệt đối),
pub fn so_quat(k, thuc: &[Quat], vang: &[Quat], goc_max: f64) -> KetQua;  //   so_chuoi
pub struct KetQua { pub khoa: String, pub lech_max: f64, pub o_lech_max: usize, pub rms: f64, pub dat: bool }
pub struct BaoCao;  impl BaoCao { fn moi(ca) ; fn them(KetQua); fn dat() -> bool; fn bang() -> String; fn kiem(self) }
pub mod nguong { VI_TRI_M = 2e-5; GOC_RAD = 1e-4; TRONG_SO = 1e-6; F64_CHAT = 1e-9; F32_DON = 1e-6 }
// xuong-nguon (hàm chính; kiểu NcmNhanVat là bản Rust đúng từng trường của newcharmorph/kieu.py)
doc_ncm::nap(p) -> Result<NcmNhanVat, LoiNguon>;  tham_so::{nap(p), ghi(p, &ThamSo, ghi_de)};
doc_bo_xuong::{nap_nhan_vat(p) -> NhanVat, nap_chuyen_dong(p, &BoKhung) -> ChuyenDong};
MayHinh::moi(&NcmNhanVat); dat_thanh(k, x); dat_meta(e, x); dat_kieu(l); dat_tham_so(&ThamSo); luoi_nghi_py() -> Vec<DVec3>;
khop::khop_tu_luoi(x: &BoXuongNguon, dinh: &[DVec3]) -> Vec<DVec3>;  tu_the_ncm::dat_tu_the(x, dinh, goc: &[DVec3]) -> Vec<DVec3>;
dung::tu_newcharmorph(nv: &NcmNhanVat, p: &ThamSo, tc: &TuyChonDung) -> Result<KetQuaDung, LoiNguon>;
pub struct KetQuaDung { pub nv: NhanVat /* glTF */, pub tam_xoay: Vec<Option<Vec3>>, pub bao_cao: BaoCaoDung }
//   BaoCaoDung: thanh_da_kep, ha_tay_do, so_xuong, so_xuong_moi_dinh(_nguon), cat_k4, cat_k8, cat, vrm_thieu_bat_buoc, vrm_sai_cay
tu_the_doi::sang_chuyen_dong(kq: &KetQuaDung, tu_the_py: &BTreeMap<String, [f64; 3]>) -> Result<ChuyenDong, LoiNguon>;
doi_truc::{diem, huong, ma_tran, quat, nhan_vat, chuyen_dong};  hinh_tu_thanh::hinh(nv, &[&str]) -> Result<Vec<Hinh>, LoiNguon>
```
**Đổi trục** (chỉ ở `doi_truc.rs`): C = [[1,0,0],[0,0,1],[0,−1,0]], điểm (x,y,z) → (x, z, −y); ma trận nghỉ
nghi' = C·nghi (hệ cục bộ của xương KHÔNG đổi); quaternion thế giới (x,y,z,w) → (x, z, −y, w). Hệ quả: `xoay` của
ChuyenDong (hệ xương) giữ nguyên; `tinh_tien` chỉ đổi ở xương gốc. `dung` vẫn chạy toàn bộ luật ở hệ Python (luật
dùng TRUOC = −y, LEN = +z) rồi đổi một lần ở cuối, để so golden từng bước được.
**`dung` khớp Python**: chỉ dùng `ThamSo.gia_tri` (bỏ meta/kieu/tu_the/ti_le như `_sinh_luoi`); hạ tay bằng LBS nguồn;
khớp tính lại trên lưới đã hạ tay; da cắt K bằng sắp ỔN ĐỊNH (giống `np.argsort(kind="stable")`).

**Golden** (`xuong/vang/<mien>/<ca>.npz`, `np.savez` không nén): khoá `_dinh_dang`="xuong.vang", `_phien_ban`=1,
`_truc`="gltf"|"py", `_mo_ta` (JSON: lệnh sinh, file nguồn, ngày); đầu vào `vao.*`, đầu ra `ra.*`; chuỗi = mảng `<U`.
`chung.py`: `ghi_vang(mien, ca, vao, ra, mo_ta, truc)`, `doi_truc_diem/ma_tran/quat` (đúng công thức trên),
`--tu_thu` (ghi rồi đọc lại). Mỗi miền viết `sinh_<mien>.py` dùng `chung.py`. Chạy từ `D:\single-person-v4`:
`python xuong/vang_py/sinh_loi.py` (tương tự `sinh_nguon_hinh.py`, `sinh_nguon_khung.py`). Golden LÕI+NGUỒN ≤ 40 MB.

## 4. Phụ thuộc vào / ra
- Vào: `glam` (đã có), `zip`, `serde_json` (đã có trong workspace); dữ liệu: `newcharmorph/du_lieu/antonia_e.npz` (nguồn mặc định, 709 thanh) và
  `antonia_d.npz` (23 MB, 385 thanh, 36 030 đỉnh, 54 xương; golden trong_so/luoi_nghi/tu_the và test NGUON-1.2/2.2), `tham_so_*.json`; Python `bo_xuong`, `newcharmorph` chỉ để sinh golden.
- Ra: mọi miền dùng `xuong_kieu::kieu::*`; dev-dep `xuong-vang`; DA/DONG/MAT/XUAT nạp đầu ra Python qua
  `doc_bo_xuong`; GD dùng trait `MayHinhNguoi`; ứng dụng ghép `MayHinh` + `dung`.

## 5. Checklist
Lệnh chung: `cargo test -p <crate>` (golden thiếu → in "BỎ QUA", pass; đặt `XUONG_VANG_BAT_BUOC=1` thì trượt).
Đo thời gian: `cargo test -p <crate> --release -- --ignored do_` trên máy này. Mọi file < 200 dòng, `cargo clippy -D warnings` sạch.

| ID | việc | tiêu chuẩn pass | file sở hữu | phụ thuộc | cỡ | trạng thái |
|---|---|---|---|---|---|---|
| LOI-0.1 | Cargo gốc: `members = ["crates/*"]` + `[workspace.dependencies]` (glam, zip, serde, serde_json, toml, png, gltf, egui, wgpu, winit, bytemuck, pollster) | `cargo metadata` liệt kê mọi crate trong `crates/`; manifest hợp lệ | xuong/Cargo.toml (chủ DUY NHẤT) | — | S | chưa |
| LOI-1.1 | Interface lõi ĐẦY ĐỦ: mọi kiểu + chữ ký hàm (gồm bổ sung KIEN_TRUC §6) với thân giả biên dịch được; tạo mọi file con, khai đủ `pub mod`, sở hữu tạm các file con tới khi mục chủ nhận | `cargo check -p xuong-kieu` qua; `Trs::DON_VI.ma_tran()==Mat4::IDENTITY`; `Box<dyn GanDa>`, `Box<dyn BieuCamXuong>`, `Box<dyn MayHinhNguoi>` biên dịch | xuong-kieu/{Cargo.toml, src/lib.rs, kieu.rs, loi.rs, trs.rs, src/nguong.rs} | LOI-0.1 | M | chưa |
| LOI-1.2 | toan.rs | test: 1000 quat ngẫu nhiên `goc_lech(q·q⁻¹, I) ≤ 1e-6`; khung_tu_dau_duoi: \|RᵀR−I\| ≤ 1e-6, det = 1 ± 1e-6, cột Y ∥ duoi−dau; dài 0 → LoiKieu; golden `loi/toan` lệch ≤ 1e-6; `slerp_ngan` chọn bán cầu (q·p<0 → đảo) | src/toan.rs | 1.1 | S | chưa |
| LOI-1.3 | khung.rs | 6 test từ chối (tên trùng, cha ≥ i, vrm sai, NaN, dai < 0, rỗng hợp lệ); vi_tri trên 800 xương ≤ 1 µs/lần | src/khung.rs | 1.1 | S | chưa |
| LOI-1.4 | da.rs | tu_bang_k ↔ CSR khứ hồi bằng nhau; cat_k(4) trên golden `loi/da_cat` khớp `da_tu_csr` Python: chỉ số bằng tuyệt đối, trọng số ≤ 1e-6, phần cắt ≤ 1e-6; `Da::kiem` dùng `nguong::TONG_TRONG_SO` = 1e-5 | src/da.rs | 1.1 | S | chưa |
| LOI-1.5 | luoi.rs | kiem() bắt: tam trỏ ngoài, da khác số đỉnh, da trỏ xương không có, Hinh chi_so không tăng, uv sai độ dài (5 test) | src/luoi.rs | 1.1 | S | chưa |
| LOI-1.6 | chuyen_dong.rs | nghi(): mọi xoay = I, tịnh tiến = 0; kiem() bắt sai F·B và hinh sai độ dài (3 test); có trường `meta` | src/chuyen_dong.rs | 1.1 | S | chưa |
| LOI-1.7 | may_nguoi.rs (trait + 2 struct) | `cargo check`; trait object-safe (`Box<dyn MayHinhNguoi>` biên dịch) | src/may_nguoi.rs | 1.1 | S | chưa |
| LOI-1.8 | Bổ sung lõi: ten_vrm, khop_dinh, vat_lieu, lo_xo, bieu_cam, gan_da | 55 tên, 15 bắt buộc; tu_ten(ten(x)) = x; doi_ben∘doi_ben = đồng nhất; KhopDinh.vi_tri trên lưới giả lệch ≤ 1e-6; GanDa, BieuCamXuong object-safe | xuong-kieu/src/{ten_vrm,khop_dinh,vat_lieu,lo_xo,bieu_cam,gan_da}.rs | LOI-1.1 | M | chưa |
| LOI-2.1 | dong_hoc.rs | golden `loi/gia_fk` (16 khung): nghi_cuc_bo, the_gioi, ma_tran_da lệch vị trí ≤ 1e-5 m, góc ≤ 1e-4 rad; 800 xương the_gioi ≤ 50 µs | src/dong_hoc.rs | 1.2–1.6 | M | chưa |
| LOI-2.2 | lbs.rs | golden `loi/gia_fk`: đỉnh ≤ 1e-5 m mọi khung; `loi/antonia_fk` (5 tư thế ngẫu nhiên ≤ 40°): max ≤ 2e-5 m, RMS ≤ 5e-6 m; pháp tuyến đơn vị ±1e-5; Antonia lbs ≤ 15 ms | src/lbs.rs | 2.1 | M | chưa |
| LOI-2.3 | doi_hoat.rs | khứ hồi ChuyenDong→HoatAnh→ChuyenDong ≤ 1e-6; lay_mau tại giây k/fps = tu_the_khung(k) ≤ 1e-6; lặp kín: t = F/fps cho khung 0 | src/doi_hoat.rs | 2.1 | S | chưa |
| LOI-2.4 | gia.rs | đỉnh/nghi của nhan_vat_gia trùng `vao.*` của golden `loi/gia_fk` ≤ 1e-6 (Python đã đổi trục); MayNguoiGia: dat_thanh("phinh", 1) đổi đúng các đỉnh giữa cẳng tay | src/gia.rs | 1.2–1.7 | S | chưa |
| LOI-2.5 | khop_tn.rs, ke.rs, bam.rs | trục bản lề tự nhiên ⟂ cả hai đoạn (\|dot\| ≤ 1e-6) trên tay giả; gập 90° đo ra 90 ± 0,01°; ke_dinh trùng vét cạn 100 %; bam_f32 cùng vào cùng ra, đổi 1 bit → khác | src/{khop_tn,ke,bam}.rs | LOI-1.2, LOI-1.3 | S | chưa |
| LOI-3.1 | Crate xuong-vang | 6 test trên npz trong bộ nhớ: bắt đúng ô lệch, q ≡ −q đạt, sai shape → trượt có thông báo, thiếu file → None, bat_buoc → lỗi, bảng in có cột khoá/lệch max/ngưỡng; NaN = trượt; ngưỡng tuyệt đối + tương đối; API chỉ dùng glam/số nguyên thuỷ (gộp KIEM-1.3) | xuong-vang/** | NGUON-1.2 | M | chưa |
| LOI-3.2 | vang_py/chung.py | `python xuong/vang_py/chung.py --tu_thu` in OK; đổi trục: (0,−1,0)→(0,0,1), (0,0,1)→(0,1,0), det C = 1; chạy 2 lần cùng hạt → mảng trùng bit; `_mo_ta` có sha256 mọi file nguồn (gộp KIEM-2.1) | xuong/vang_py/chung.py | — | S | xong (chờ kiểm) |
| LOI-3.3 | vang_py/sinh_loi.py → `vang/loi/{toan,da_cat,gia_fk,antonia_fk}.npz` | chạy ≤ 60 s, 4 file, tổng ≤ 15 MB; antonia_fk lấy từ `bo_xuong.tu_ncm` + `dong_hoc.lbs` | xuong/vang_py/sinh_loi.py, xuong/vang/loi/ (4 tệp đã có) | 3.2, GHEP-0.3 | M | xong (chờ kiểm) |
| LOI-3.4 | Test golden của lõi | `XUONG_VANG_BAT_BUOC=1 cargo test -p xuong-kieu` qua hết, bảng BaoCao in ra | xuong-kieu/tests/vang_*.rs | 2.1–2.4, 3.1, 3.3 | S | chưa |
| LOI-3.5 | Tài liệu cách dùng lõi trong doc comment `kieu.rs` + ví dụ | `cargo doc -p xuong-kieu` 0 cảnh báo; `cargo test --doc` qua (≥ 3 ví dụ: dựng khung, FK, LBS) | xuong-kieu/examples/vi_du.rs | 3.4 | S | chưa |
| LOI-99.1 | File cổng loi.toml + nguon.toml | mỗi mục LOI/NGUON có ≥ 1 `[[cong]]` (id = ID mục); `xuong-kiem cong --mien loi` và `--mien nguon` chạy hết, in bảng | xuong/kiem/cong/{loi,nguon}.toml | KIEM-1.9 | S | chưa |
| NGUON-1.1 | Crate xuong-npz (miền LÕI theo 00_subchat.md, 15 test): kieu + npy.rs (chủ DUY NHẤT của xuong-npz; KIEM-1.1 gộp vào; lib.rs khai đủ npy, npz, gia) | đọc đúng 10 dtype (bool, i1, u1, u2, i4, u4, i8, f4, f8, <U) + mảng 0 chiều + mảng rỗng từ byte tự dựng; `>f8`, fortran_order=True, header hỏng → LoiNpz rõ tên | xuong-npz/{Cargo.toml, src/lib.rs, kieu.rs, npy.rs} | LOI-0.1 | S | xong (chờ kiểm) |
| NGUON-1.2 | npz.rs + gia.rs | zip stored + deflate + zip64 (numpy ghi force_zip64); antonia_d.npz: 41 khoá, shape/dtype/tổng khớp `vang/nguon/npz_tom_tat` (số nguyên bằng tuyệt đối, thực ≤ 1e-9 tương đối); nạp ≤ 300 ms | src/npz.rs, src/gia.rs | NGUON-1.1 | M | xong (chờ kiểm) |
| NGUON-2.1 | Khung crate xuong-nguon: kieu.rs đủ kiểu ở mục 3, tạo rỗng file con; khai đủ mod kể cả doc_mat, moc_than | `cargo check -p xuong-nguon` | xuong-nguon/{Cargo.toml, src/lib.rs, kieu.rs} | LOI-1.1, 1.1 | S | chưa |
| NGUON-2.2 | doc_ncm.rs | antonia_d: 385 thanh, 385 morph, 36 030 đỉnh, 71 980 tam, 54 xương, 250 khớp; sai dinh_dang/phien_ban/thiếu khoá → lỗi; nạp ≤ 300 ms | src/doc_ncm.rs | 1.2, 2.1 | S | chưa |
| NGUON-2.3 | tham_so.rs | đọc cả 9 file `newcharmorph/du_lieu/tham_so_*.json`, số thanh trùng Python (385/709/198/208); ghi→đọc khứ hồi bằng tuyệt đối; không ghi đè khi ghi_de=false | src/tham_so.rs | 2.1 | S | chưa |
| NGUON-2.4 | doc_bo_xuong.rs | đọc `vang/nguon/bx_nhan_vat.npz`, `bx_chuyen_dong.npz` (do `bo_xuong.luu_*` ghi): đỉnh/nghi ≤ 1e-6 sau đổi trục, da Python (N,K) → CSR bỏ ô 0, tên/ten_vrm bằng tuyệt đối | src/doc_bo_xuong.rs | 1.2, 2.1, 5.1 | M | chưa |
| NGUON-2.5 | gia.rs | NcmNhanVat giả qua được MayHinh + dung (không file ngoài); có đủ DON/DUONG/AM/TO_HOP/TAT, 2 kiểu, 1 meta | src/gia.rs | 2.1 | S | chưa |
| NGUON-3.1 | thanh.rs | golden `nguon/trong_so` (20 ThamSo ngẫu nhiên × {gia, antonia}, kep T/F): w (M,) ≤ 1e-12 | src/thanh.rs | 2.1 | S | chưa |
| NGUON-3.2 | may.rs | golden `nguon/luoi_nghi` (20 bộ): ≤ 1e-9 m (f64); 1000 dat_thanh ngẫu nhiên rồi so dat_tham_so cùng P ≤ 1e-9; dat_thanh ≤ 1 ms, dat_tham_so ≤ 40 ms (Antonia) | src/may.rs | 3.1 | M | chưa |
| NGUON-3.3 | khop.rs + tu_the_ncm.rs | golden `nguon/tu_the`: khớp ≤ 1e-9, `dat_tu_the` (5 tư thế + chữ T của `tham_so_makima_chu_T.json`) ≤ 1e-9 m; ≤ 25 ms | src/khop.rs, src/tu_the_ncm.rs | 2.1 | M | chưa |
| NGUON-3.4 | may_trait.rs | MayHinh qua `dyn MayHinhNguoi`: luoi_nghi = doi_truc(luoi_nghi_py) ≤ 1e-6; thanh() đủ 385, khoảng trùng Python; `thanh_doi_xuong(k)` đúng cho thanh đổi khung | src/may_trait.rs | 3.2, 4.5, 5.1, LOI-1.7 | S | chưa |
| NGUON-4.1 | ten_vrm.rs: ánh xạ rigify → TenVrm (55 tên + 15 bắt buộc nằm ở lõi LOI-1.8) | 55 tên, 15 bắt buộc; anh_xa cho 54 xương Antonia + 3 danh sách thử (rigify gốc, thiếu chest, thiếu mắt) bằng tuyệt đối golden `nguon/ten_vrm`; sai_cay trùng | src/ten_vrm.rs | 2.1, LOI-1.8 | S | chưa |
| NGUON-4.2 | khung_luat.rs | golden `nguon/khung`: thu_tu bằng tuyệt đối (cả ca cha sau con, ca vòng lặp → lỗi); dau/duoi/tam ≤ 1e-9 | src/khung_luat.rs | 2.1 | S | chưa |
| NGUON-4.3 | khung_truc.rs | golden `nguon/khung`: nghi ≤ 1e-9 trên Antonia (hạ tay 0 và 45°) + 4 ca suy biến (thẳng, song song, không cha, trục trùng); đối xứng: X trái = gương X phải ≤ 1e-6 ở hạ tay 0°; ở hạ tay khác 0 thì bằng số của Python đáp án (45°: ~1,0e-4 m; bước hạ tay là LBS của nguồn, không gương tuyệt đối, dữ liệu đúng, không phải lỗi; xem `kiem/bien_ban/NGUON-4.3.toml`, `vang/nguon/KHOA_KHUNG.md`) | src/khung_truc.rs | 2.1 | M | chưa |
| NGUON-4.4 | da_csr.rs | golden `nguon/da`: K ∈ {0, 4, 8}: chỉ số bằng tuyệt đối (sắp ổn định), trọng số ≤ 1e-6, cat_k4/cat_k8 ≤ 1e-9 | src/da_csr.rs | 2.1 | S | chưa |
| NGUON-4.5 | dung.rs | golden `nguon/dung` (makima, nv_giap_tim_canh × hạ tay {0, 45°} × K {0, 8}): đỉnh ≤ 1e-5 m, nghi ≤ 1e-5, da chỉ số tuyệt đối, bao_cao bằng; ≤ 150 ms | src/dung.rs | 3.2, 3.3, 4.1–4.4, 5.1 | M | chưa |
| NGUON-4.6 | tu_the_doi.rs | 5 tư thế (≤ 40°, có xương gốc lệch tâm): `xuong_kieu::lbs` của kết quả so `dat_tu_the` Python (đã đổi trục) ≤ 2e-5 m; tên lạ → lỗi | src/tu_the_doi.rs | 4.5, LOI-2.2 | S | chưa |
| NGUON-5.1 | doi_truc.rs | C trực chuẩn, det = 1; mặt −y → +z, lên z → y, trái +x giữ; khứ hồi ≤ 1e-12; LBS(đổi trục(nv), đổi trục(cd)) = đổi trục(LBS(nv, cd)) ≤ 1e-5 trên gia | src/doi_truc.rs | 2.1 | S | chưa |
| NGUON-5.2 | hinh_tu_thanh.rs | thanh DON: delta = Σ delta morph ≤ 1e-7; thanh DUONG/AM tách 2 Hinh "<tên>+"/"<tên>−"; TO_HOP → lỗi rõ | src/hinh_tu_thanh.rs | 2.1, 5.1 | S | chưa |
| NGUON-6.1 | sinh_nguon_hinh.py → npz_tom_tat, trong_so, luoi_nghi, tu_the | chạy ≤ 90 s, mỗi file ≤ 8 MB | xuong/vang_py/sinh_nguon_hinh.py, xuong/vang/nguon/{npz_tom_tat,trong_so,luoi_nghi,tu_the}.npz | LOI-3.2, GHEP-0.3 | M | chưa |
| NGUON-6.2 | sinh_nguon_khung.py → ten_vrm, khung, da, dung, bx_* | chạy ≤ 120 s, mỗi file ≤ 8 MB | xuong/vang_py/sinh_nguon_khung.py, xuong/vang/nguon/{ten_vrm,khung,da,dung,bx_nhan_vat,bx_chuyen_dong}.npz | LOI-3.2, GHEP-0.3 | M | chưa |
| NGUON-7.1 | doc_mat.rs: L3 (33 hình), 93 nhóm trọng số đầu (không gộp head), khớp rigify dạng KhopDinh, vật liệu từng mặt → NhomLuoi, 48 mốc mặt; golden sinh_nguon_mat.py | đủ 33/93/48; sau đổi trục lệch golden ≤ 1e-6; mỗi tam giác thuộc đúng 1 nhóm | src/doc_mat.rs, xuong/vang_py/sinh_nguon_mat.py, xuong/vang/nguon/mat_*.npz | NGUON-1.2, NGUON-5.1, LOI-1.8, LOI-3.2 | M | chưa |
| NGUON-7.2 | moc_than.rs: 13 mốc thân có tên (đỉnh đầu, 2 tai, gáy, 2 vai, ngực, eo, hông, 2 gối, 2 mắt cá) | đủ 13; cặp trái/phải đối xứng ≤ 1 mm; mỗi mốc cách da ≤ 5 mm trên Antonia; đi theo thanh trượt | src/moc_than.rs | NGUON-2.2, NGUON-5.1 | S | chưa |
| NGUON-6.3 | Test golden + đo thời gian của NGUỒN | `XUONG_VANG_BAT_BUOC=1 cargo test -p xuong-npz -p xuong-nguon` qua; `--release -- --ignored do_` in bảng ms, mọi ngưỡng ms ở trên đạt | xuong-nguon/tests/*.rs, xuong-npz/tests/*.rs | mọi mục NGUON, NGUON-7.1, NGUON-7.2 | S | chưa |

## 6. Đợt song song (LÕI + NGUỒN chung, tối đa 8 agent cùng lúc)
Đợt toàn cục (xuyên miền) ở `CHECKLIST.md`; bảng dưới chỉ để tham khảo.

| Đợt | Mục chạy cùng lúc | Số agent |
|---|---|---|
| 0 | LOI-1.1, NGUON-1.1, LOI-3.2 | 3 |
| 1 | LOI-1.2, 1.3, 1.4, 1.5, 1.6, 1.7, NGUON-1.2, NGUON-2.1 | 8 |
| 2 | LOI-2.1, 2.4, 3.1, 3.3, NGUON-6.1, 6.2, 2.3, 2.5 | 8 |
| 3 | LOI-2.2, 2.3, NGUON-2.2, 3.1, 3.3, 4.1, 4.2, 5.1 | 8 |
| 4 | LOI-3.4, NGUON-3.2, 4.3, 4.4, 2.4, 5.2 | 6 |
| 5 | LOI-3.5, NGUON-4.5 → 4.6, 3.4 | 3 |
| 6 | NGUON-6.3 (miền khác KHÔNG phải chờ: xong đợt 1 đã đủ kiểu, `gia.rs` có ở đợt 2) | 1 |

## 7. Yêu cầu gửi miền khác
- Yêu cầu các miền khác gửi LÕI đã được xử lý ở KIEN_TRUC §6 (bổ sung) và §5 (quyết định).
- **LOI-0.1 (miền LÕI, chốt ở 00_subchat.md)**: `members = ["crates/*"]` nên crate mới tự vào workspace; chỉ LÕI sửa
  `xuong/Cargo.toml` gốc. Ý cũ dưới đây (thêm sẵn mọi crate) không còn cần; giữ phần `[workspace.dependencies]`:
  thêm sẵn MỌI crate của 11 miền vào
  `members` + `[workspace.dependencies]` (`xuong-kieu`, `xuong-vang`, `xuong-npz`, `xuong-nguon`, `glam = "0.34.3"`,
  `zip`) trước đợt 0, để không hai agent cùng sửa file này. Lưu ý tên: crate `xuong-loi` đã có là lõi PLUGIN, không
  phải LÕI kiểu; LÕI kiểu là `xuong-kieu`.
- **XEM** (chuyển `xuong-xem` sang `xuong-kieu`, mục của XEM, sau LOI-2.3):
  1. `kieu.rs` của xem chỉ còn `LenhCam`, `Doan`, `KhungHinh`, `UngDung`, `LuoiRa`; còn lại `pub use xuong_kieu::kieu::*`.
  2. `Xuong{nghi: Trs, nghich_gan}` cũ → `Xuong{nghi: Mat4 thế giới}` + `BoKhung.nghich_gan = Some(IBM)` khi đọc GLB;
     `doc/xuong.rs` tính `nghi` thế giới bằng FK từ TRS nút, `dai` = khoảng tới con đầu tiên (không con: 0,1 m).
  3. `NhanVat.xuong: Vec<Xuong>` → `NhanVat.khung: BoKhung`; `hoat_anh` tách khỏi NhanVat: `(NhanVat, Vec<HoatAnh>)`.
  4. gắn da CPU của xem chuyển sang xuong-da (DA-1.2), GPU sang xuong-ve (XEM-8.3); `hoat.rs::lay_mau` → `xuong_kieu::doi_hoat::lay_mau` (cùng thuật toán).
  5. `gia.rs` của xem → `xuong_kieu::gia`.
- **Mọi miền**: dùng `xuong-vang` làm dev-dependency; golden ghi bằng `chung.ghi_vang`, script `xuong/vang_py/sinh_<mien>.py`,
  file ở `xuong/vang/<mien>/`; dùng hằng `xuong_vang::nguong::*` thay vì tự đặt ngưỡng (khác thì ghi lý do).
- **DA, DONG, MAT, XUAT**: cần thêm trường vào `NhanVat`/`BoKhung` (pháp tuyến gốc, nhóm vật liệu, ràng buộc xương
  phụ, lò xo VRM…) thì ghi vào "Yêu cầu gửi miền LÕI", không tự thêm. Đã có sẵn `uv`, `LopXuong`, `ghi_chu`.
- **MAT**: thanh "NM …" của `antonia_e.npz` lấy làm `Hinh` qua `hinh_tu_thanh` (chỉ thanh DON).
- **GD**: chỉ dùng trait `MayHinhNguoi`; nhóm thanh (`ThanhTruot.nhom`) theo luật `newcharmorph/blender/nhom.py` —
  NGUỒN điền `nhom` = từ đầu tiên của tên (Antonia "Breast big left" → "Breast"), "NM <vùng>" → "Nét · <vùng>".

## 8. Crate ngoài, rủi ro, câu hỏi mở
**Crate**: `zip` (ĐÃ được phép) với `default-features = false, features = ["deflate"]` — kéo theo `flate2` +
`miniz_oxide` (thuần Rust), cần xác nhận. XIN PHÉP: `glam` cho xuong-kieu (đã có trong `xuong-xem`, cùng bản 0.34.3);
`serde_json` cho xuong-nguon (đã có trong workspace; đọc ThamSo và khoá `json` trong npz của bo_xuong). Không
dùng `ndarray`/`npyz`/`byteorder`: tự đọc header npy (~120 dòng). → glam, serde_json đã có trong Cargo.lock, được phép.
**Rủi ro**:
- f32 trong lõi vs f64 Python: chuỗi FK dài (ngón tay ~12 tầng) có thể lệch tới ~1e-5 m → ngưỡng 2e-5 m; nếu trượt
  ở xương mặt 150–200 xương thì cân nhắc `the_gioi` tính f64 bên trong.
- `ma_tran_thanh_q` Python dùng trị riêng (Bar-Itzhack), Rust dùng glam `from_mat3` sau trực chuẩn hoá: khác ở ma
  trận nhiễu; so bằng `goc_lech` (q ≡ −q) chứ không so từng thành phần.
- numpy `savez` ghi zip64 cho mọi mục; `<U` là UTF-32LE có đệm NUL cuối — phải cắt.
- Sắp xếp da phải ỔN ĐỊNH khi trọng số bằng nhau, không thì chỉ số lệch dù hình giống.
- Golden Antonia phụ thuộc `antonia_e.npz` (dung/khung/mat) hoặc `antonia_d.npz` (trong_so/luoi_nghi/tu_the); file đổi → sinh lại golden (ghi băm SHA-256 file nguồn vào `_mo_ta`).
**Câu hỏi mở**:
1. Chấp nhận lõi f32 (như glTF) + NGUỒN tính f64 bên trong? (đề xuất: có) → ĐÃ CHỐT: có (KIEN_TRUC #6)
2. Nhân vật mặc định cho app: Antonia D (385 thanh) hay E (709 thanh, có "NM" mặt)? Ảnh hưởng thời gian nạp (23 vs 38 MB).
3. Tư thế nghỉ mặc định của app: chữ T (hạ tay 0°) hay chữ A (hạ tay ~45°)? VRM khuyên chữ T.
4. `so_xuong_moi_dinh` mặc định: 0 (không cắt, xem CPU) hay 8? Xuất GLB 4 xương/đỉnh là việc của XUAT.
5. Golden ≤ 40 MB nằm trong `xuong/vang/` (không git) — có cần bản sao ở chỗ khác không?

Câu hỏi 2–5 đã gom vào `CAU_HOI.md`.
