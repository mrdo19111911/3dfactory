# Chặng C — giao diện giữa các phần (chốt 2026-12-18)

Nguồn: thiết kế đã duyệt `C:\Users\Ryzen\.gstack\projects\xuong\Ryzen-unknown-design-20261217-194958.md` (dòng 191–195).
Quyết định của người dùng: **D26** công cụ chạy xong, kết quả là lưới thì TỰ THAY nhân vật đang xem; **D27** bảng Công cụ hiện mọi lệnh nhận một lưới; **D28** hàng "Màu tóc" dùng gói `mau/toc`.
Tự chốt (đã báo người dùng): **K13** thanh trượt chỉnh một khoá ĐÃ GHI trong chính tệp gói, kiểu suy từ giá trị; chỉ có số và bật-tắt (màu / chọn để sau, chưa gói nào cần). **K14** giá trị chỉnh của mọi loại gói lưu chung một mục `DuAn.tham_so`, đi qua hoàn tác; chế độ đèn đang chọn vẫn không lưu. **K15** công cụ có nút Huỷ. **K16** kết quả không phải lưới thì ghi tệp và hiện trong bảng.

Luật bất biến: không khai `[[tham_so]]`, không ghi đè ⇒ mọi thứ y như 1712g, từng bit.

## C1. Tham số tự vẽ

### Tệp gói

```toml
ten = "1 đèn"
moi_truong = 0.6666667

[[den]]
huong = [-0.4, -1.0, -0.6]
cuong_do = 1.3333334
bong = true

[[tham_so]]
khoa = "den.0.cuong_do"   # đường tới khoá trong CHÍNH tệp này; đoạn toàn chữ số = chỉ số mảng
ten = "Đèn chính"
min = 0.0
max = 3.0
buoc = 0.05               # không bắt buộc

[[tham_so]]
khoa = "den.0.bong"       # giá trị là true/false ⇒ ô bật-tắt, không có min/max/buoc
ten = "Đổ bóng"
```

### §1 `xuong-goi` (agent G)

```rust
// crates/xuong-goi/src/tham_so.rs (mới), công khai qua lib.rs
#[derive(Clone, Debug, PartialEq)]
pub struct ThamSo { pub khoa: String, pub ten: String, pub kieu: KieuThamSo, pub mac_dinh: f32 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum KieuThamSo { So { min: f32, max: f32, buoc: Option<f32>, nguyen: bool }, BatTat }
pub const THAM_SO_TOI_DA: usize = 16;

impl<T: Clone> Kho<T> {
    /// Tham số gói `ma` khai; rỗng nếu không có gói hoặc gói không khai.
    pub fn tham_so(&self, ma: &str) -> &[ThamSo];
    /// Bản của gói `ma` sau khi ghi đè. `gia_tri`: `ThamSo.khoa` → số. `None` = không có gói.
    pub fn lay_voi(&self, ma: &str, gia_tri: &BTreeMap<String, f32>) -> Option<Result<T, String>>;
}
```

Cách làm (chung cho MỌI loại gói, các hàm `doc` của từng loại KHÔNG đổi):
- Đọc tệp thành bảng TOML, tách mảng `tham_so` ra, phần còn lại đưa cho `doc(ma, …)` như cũ. Kho giữ thêm, cho mỗi mã đang dùng, phần còn lại (để ghi đè) và `Vec<ThamSo>`.
- Ghi đè = đặt giá trị vào bảng TOML tại `khoa`, rồi gọi lại đúng hàm `doc`. Không viết mã ghi đè riêng cho từng loại.
- `lay(ma)` giữ nguyên nghĩa: bản KHÔNG ghi đè. Gói có `[[tham_so]]` phải cho `T` trùng từng bit với cùng tệp đã xoá các khối `[[tham_so]]`.
- Lỗi cú pháp TOML giữ NGUYÊN lời báo hiện có (test chặng A không được đổi).

`[[tham_so]]` là lỗi (cả gói hỏng, theo luật gói hỏng của chặng A) khi:
- có khoá lạ; thiếu `khoa` hoặc `ten`; `ten` không qua `kiem_ten`; trùng `khoa`; quá `THAM_SO_TOI_DA`;
- `khoa` không dẫn tới một số (nguyên / thực) hay true/false trong tệp;
- số: thiếu `min` / `max`, không hữu hạn, `min >= max`, giá trị trong tệp nằm ngoài `[min, max]`, `buoc` không hữu hạn hoặc `<= 0`; khoá là số nguyên TOML mà `min` / `max` không nguyên (`nguyen = true`);
- bật-tắt: có `min` / `max` / `buoc`;
- đặt khoá bằng `min` (rồi bằng `max`) mà `doc` báo lỗi ⇒ "tham số `<khoa>`: khoảng ngoài mức cho phép: <lỗi của doc>".

`mac_dinh` = giá trị trong tệp (bật-tắt: 1.0 / 0.0).
`lay_voi`: bỏ qua khoá không khai và số không hữu hạn; kẹp vào `[min, max]`; `nguyen` thì làm tròn và ghi lại là số nguyên TOML; bật-tắt là `v >= 0.5`; không còn gì để ghi đè ⇒ `Ok(bản của lay)`.

### §3 Khung chung (agent S) — phần C1

```rust
// xuong-bang/src/kieu.rs
Lenh::DatThamSo { khoa: String, cu: Option<f32>, moi: Option<f32> }   // như DatThanh; moi = None: xoá khoá (về mặc định của gói)

// xuong-bang/src/tham_so.rs (mới)
#[derive(Clone, Debug, PartialEq)]
pub enum KieuThamSoXem { So { min: f32, max: f32, buoc: Option<f32>, nguyen: bool }, BatTat }
#[derive(Clone, Debug, PartialEq)]
pub struct ThamSoXem {
    pub khoa: String,          // khoá ĐẦY ĐỦ trong DuAn.tham_so: "<loai>/<ma_goi>/<khoa>"
    pub ten: String,
    pub kieu: KieuThamSoXem,
    pub mac_dinh: f32,
    pub gia_tri: Option<f32>,  // Some = đang ghi đè (đã kẹp); None = dùng mac_dinh
}
pub struct BangThamSo { /* TheoDoiKeo … */ }
impl BangThamSo {
    pub fn ve(&mut self, ui: &mut egui::Ui, ds: &[ThamSoXem], ra: &mut Vec<Lenh>);
    pub fn dung_keo(&mut self, ra: &mut Vec<Lenh>);
}

// xuong-bang/src/kieu_xem.rs
XemChonToc.tham_so: Vec<ThamSoXem>   // của kiểu tóc đang đội
XemGocNhin.tham_so: Vec<ThamSoXem>   // của gói đèn đang chọn

// xuong-app/src/kieu.rs
#[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
pub tham_so: BTreeMap<String, f32>,   // DuAn; khoá "<loai>/<ma_goi>/<khoa>", loai = "toc" | "anh_sang"
```

- `lenh::ap`: `DatThamSo` dùng `dat_khoa_so(&mut du_an.tham_so, …)` như `DatThanh`. `tang_goc`: không tầng nào (móc `nhip_tham_so` lo).
- Mỗi khung app gọi `self.nhip_tham_so()` (tệp mới `xuong-app/src/goi/tham_so.rs`), đặt cạnh `buoc_goi`, TRƯỚC `gui_tho` của khung.
- Thẻ Tóc: sau `chon_toc.ve_mau(..)` gọi `self.tham_so_toc.ve(ui, &xem.chon_toc.tham_so, ra)`.

### §4 Bảng tham số (agent B1)

- `ds` rỗng ⇒ không vẽ gì.
- Số: `hang_thanh`, nhãn = `ten`, hiện `gia_tri.unwrap_or(mac_dinh)`, in đậm khi đang ghi đè, không vượt mức (`vuot = 1.0`). Giá trị mới: `nguyen` thì làm tròn; có `buoc` thì làm tròn theo bội của `buoc` tính từ `min`; kẹp `[min, max]`. Khác giá trị đang hiện ⇒ `Lenh::DatThamSo { khoa, cu: gia_tri, moi: Some(v) }` qua `TheoDoiKeo` (một lần kéo = một bước hoàn tác).
- Bật-tắt: `ui.checkbox`, phát `moi: Some(1.0 | 0.0)`.
- Nút "Đặt lại" chỉ hiện khi có mục đang ghi đè: `day_nhom` các `DatThamSo { moi: None }`.
- Id ổn định: `egui::Id::new(("tham_so", khoa))`.
- Kịch bản cửa sổ ẩn phải tìm được thanh bằng `keo <ten> <giá trị>` và ô bằng `bam <ten>` (xem `xuong-app/src/kich_ban_buoc.rs`: cần `Role::Slider` có nhãn và khoảng).
- Đèn: trong `goc_nhin.rs`, ngay sau hộp chọn Ánh sáng, khi `xem.tham_so` không rỗng có nút "Chỉnh đèn" mở một popup (mẫu popup màu ở `chon_toc.rs:64-96`) chứa `BangThamSo::ve`.
- D28: `ngoai_hinh_bang.rs:37` hàng "Màu tóc" lấy `bang_mau.toc` thay cho `bang_mau.may`.

### §6 Nối trong app (agent A1)

```rust
// xuong-app/src/goi/tham_so.rs
pub(crate) fn khoa_day_du(loai: &str, ma: &str, khoa: &str) -> String;                       // "<loai>/<ma>/<khoa>"
pub(crate) fn cua_goi(tat_ca: &BTreeMap<String, f32>, loai: &str, ma: &str) -> BTreeMap<String, f32>;  // bỏ tiền tố
impl UngDungXuong { pub(crate) fn nhip_tham_so(&mut self); }
```

- `nhip_tham_so` mỗi khung: (1) `du_an.tham_so` khác bản đã áp lần trước ⇒ gọi `toc::ap(self)` và `anh_sang::ap(self)`, nhớ bản mới. Một móc này lo cả lệnh, hoàn tác, làm lại, mở dự án, đổi nguồn. (2) Đổ `xem.chon_toc.tham_so` (kiểu `du_an.toc`) và `xem.goc_nhin.tham_so` (gói đèn đang chọn).
- `toc::chep`, `anh_sang::ap`, `chon_anh_sang`: gói nào có ghi đè thì lấy bằng `kho.lay_voi(ma, &cua_goi(..))`; `Err` ⇒ dùng bản không ghi đè + một dòng lỗi. Tóc vẫn đi đường nạp nóng của chặng A (`chep` thấy `kieu` của kiểu đang đội đổi ⇒ tầng Tóc bẩn ⇒ `gui_tho`). `KhoToc`, bộ sinh, `xuong-toc/src/goi.rs` KHÔNG đổi.
- Gói mặc định được khai tham số (giá trị trong tệp giữ nguyên từng bit; khoá chưa ghi thì ghi thêm đúng số mặc định `NEN`):
  - `anh_sang/deu`: `moi_truong` "Độ sáng". `mot_den`: `moi_truong` "Sáng nền", `den.0.cuong_do` "Đèn chính", `den.0.bong` "Đổ bóng". `hai_den`: thêm `den.1.cuong_do` "Đèn phụ".
  - 5 gói tóc: `y_ngon` "Ngọn tóc cao thấp", `phong` "Độ phồng", `so_lon` "Số lọn"; gói có sóng thêm `song.0` "Gợn sóng"; gói có mái thêm `mai` "Mái".

## C2. Bảng Công cụ

### §2 `xuong-tien-trinh` + `xuong-cli` (agent P)

```rust
pub const DA_HUY: &str = "đã huỷ";
impl PluginTienTrinh {
    /// Như `Plugin::chay`; cờ `huy` bật thì giết tiến trình (cả cây con) và trả `Loi::ChayLoi(DA_HUY)`.
    pub fn chay_huy(&self, lenh: &str, yc: &YeuCau, huy: &AtomicBool) -> Result<KetQua, Loi>;
}
/// Dời NGUYÊN từ `xuong-cli/src/kho.rs` (cùng test); `xuong-cli` gọi lại hàm này.
pub fn tim_plugins(co: Option<&Path>, moi_truong: Option<&str>, thu_muc_exe: Option<&Path>, hien_tai: &Path) -> PathBuf;
```

`Plugin::chay` của `PluginTienTrinh` = `chay_huy` với cờ không bao giờ bật. Cờ được xét trong vòng chờ 15 ms sẵn có.

### §3 Khung chung (agent S) — phần C2

```rust
// xuong-bang/src/kieu.rs
LenhXem::ChayCongCu { dung: String, tham_so: Vec<(String, String)> }   // dung = "plugin.lenh"
LenhXem::HuyCongCu

// xuong-bang/src/cong_cu.rs (mới)
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CongCuXem { pub dung: String, pub mo_ta: String, pub tham_so: Vec<(String, String)>, pub ra_luoi: bool }  // tham_so: (tên, mặc định; "" = bắt buộc)
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KetQuaCongCuXem { pub dung: String, pub loi: Option<String>, pub tep: Vec<String>, pub van_ban: String, pub giay: f32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct XemCongCu { pub ds: Vec<CongCuXem>, pub dang_chay: Option<String>, pub ket_qua: Option<KetQuaCongCuXem> }
pub struct BangCongCu { /* chữ đang gõ trong các ô */ }
impl Bang for BangCongCu { type Xem = XemCongCu; … }

// xuong-bang: XemBoCuc.cong_cu: XemCongCu;  The::CongCu ("Công cụ"), thêm ở CUỐI TAT_CA và THU_TU_HIEN

// xuong-app/src/cong_cu.rs (mới)
#[derive(Default)] pub struct CongCu { /* … */ }
impl CongCu { pub fn mo(bien: Option<PathBuf>) -> Self; }           // bien = giá trị XUONG_PLUGINS; chỉ dung_app gọi
impl UngDungXuong {
    pub(crate) fn chay_cong_cu(&mut self, dung: &str, tham_so: &[(String, String)]);
    pub(crate) fn huy_cong_cu(&mut self);
    pub(crate) fn nhan_cong_cu(&mut self);                           // mỗi khung
}
```

`xuong-app/Cargo.toml` thêm `xuong-loi`, `xuong-tien-trinh` (crate trong workspace). `dung_app_tai` (test) để `CongCu::default()`: không plugin nào.

### §5 Bảng Công cụ (agent B2)

- `ds` rỗng ⇒ một dòng "Không tìm thấy công cụ nào (thư mục plugins)."
- Mỗi lệnh: `dung` in đậm, `mo_ta`, mỗi tham số một ô gõ một dòng (điền sẵn mặc định; mặc định rỗng thì ghi "(bắt buộc)"), nút "Chạy". Nút bật khi `dang_chay` là `None` và mọi ô bắt buộc có chữ. Bấm ⇒ `LenhXem::ChayCongCu`.
- `ra_luoi` ⇒ dòng nhỏ dưới nút: "Kết quả sẽ thay nhân vật đang xem, mất lịch sử hoàn tác."
- Lệnh đang chạy: "Đang chạy…" + nút "Huỷ" ⇒ `LenhXem::HuyCongCu`.
- `ket_qua` hiện ở đầu bảng: lệnh, số giây, các đường dẫn tệp, `van_ban` trong ô cuộn cao tối đa ~200 điểm; `loi` thì hiện lỗi.

### §7 Chạy công cụ (agent A2)

- `mo`: thư mục = `xuong_tien_trinh::tim_plugins(None, bien, thư mục exe, thư mục hiện tại)`; nạp từng plugin, plugin hỏng thì bỏ qua + một dòng lỗi; không có thư mục ⇒ danh sách rỗng, không lỗi.
- Lệnh được hiện (D27): có cổng vào `loai == "glb"`; sau khi gán nhân vật vào cổng glb ĐẦU TIÊN thì không còn cổng vào bắt buộc nào khác. `ra_luoi` = có cổng ra `loai == "glb"`.
- Thư mục ra: `<gốc dự án>/xuong/xuong_ra/cong_cu/` (test truyền thư mục tạm). Tệp vào: `_nhap/<plugin>_<lenh>/vao.glb`; tệp ra: `<plugin>_<lenh>_<cong>.<loai>`.
- Chạy: luồng chính lấy `du_lieu_xuat_kem()`; luồng nền `xuong-cong-cu` xuất GLB (`ghep::xuat::xuat_tep_voi`), gọi `chay_huy`, rồi nếu `ra_luoi` thì đọc tệp ra bằng `ghep::nguon_glb::nguon_tu_glb`; gửi kết quả qua `mpsc`. Mẫu: `ung_dung_xuat_nen.rs`, `ung_dung_mo.rs` (`MoNen`).
- `nhan_cong_cu`: thành công + có lưới ⇒ `self.doi_nguon(n)` (D26); luôn đổ `xem.cong_cu.ket_qua`. Lỗi ⇒ `nhat_ky` + `ket_qua.loi`. Huỷ ⇒ `ket_qua.loi = "đã huỷ"`, không ghi nhật ký lỗi.
- Một lúc một công cụ; đang chạy thì `ChayCongCu` bị bỏ qua. Hẹn giờ = `qua_gio_giay` của plugin.

## Chia tệp

| Agent | Lượt | Tệp được sửa |
|---|---|---|
| G | 1 | `crates/xuong-goi/**` |
| P | 1 | `crates/xuong-tien-trinh/**`, `crates/xuong-cli/src/kho.rs` |
| S | 1 | `xuong-bang/src/{kieu,kieu_xem,bo_cuc,gia,lib}.rs` + khung rỗng `tham_so.rs`, `cong_cu.rs`; `xuong-app/{Cargo.toml, src/{kieu,lenh,tang_goc,ung_dung,ung_dung_lenh,ung_dung_chay,lib}.rs}` + khung rỗng `src/goi/tham_so.rs`, `src/cong_cu.rs`, chỗ gọi mỗi khung; test cũ phải sửa vì thêm trường |
| B1 | 2 | `xuong-bang/src/{tham_so,goc_nhin,ngoai_hinh_bang}.rs`, test mới của phần này |
| B2 | 2 | `xuong-bang/src/cong_cu.rs`, test mới |
| A1 | 2 | `xuong-app/src/goi/{mod,toc,anh_sang,tham_so}.rs`, `xuong-app/goi_mac_dinh/anh_sang/**`, `xuong-toc/goi_mac_dinh/toc/**`, test mới |
| A2 | 2 | `xuong-app/src/{cong_cu,ung_dung_chay}.rs`, test mới |
