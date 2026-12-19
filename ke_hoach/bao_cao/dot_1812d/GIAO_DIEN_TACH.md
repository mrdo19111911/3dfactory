# Hợp đồng "Tách tam giác theo ngưỡng" (đợt 1812d, viết 2026-12-18 ~13:00)

Thay cho ô đánh dấu "Chia nhỏ" + popup "Chỉnh chia nhỏ". Người dùng quyết (D40–D42):
- Không phải ô bật / tắt. Người dùng đặt HAI ngưỡng rồi bấm nút **Tách**:
  tam giác bị tách khi **cạnh dài nhất > X mm VÀ độ lệch pháp tuyến > Y độ**.
- D40: một lần bấm = tách **đệ quy tới hết** (tam giác con còn vượt cả hai ngưỡng thì tách tiếp; ngưỡng kích thước là điểm dừng; trần an toàn 1,5 triệu tam giác).
- D41: tách là **một bước sửa của dự án**: Hoàn tác / Làm lại được, lưu cùng dự án, tệp xuất GLB / VRM dùng lưới đã tách. Dự án lưu hai ngưỡng đã bấm (KHÔNG lưu lưới); đổi dáng người thì app tự tách lại theo hai ngưỡng ấy (cơ chế X-7 có sẵn).
- D42: trước khi bấm, các tam giác vượt cả hai ngưỡng được **tô màu** và có dòng **"sẽ tách N tam giác"**, đổi theo ngay khi kéo ngưỡng.

Các hợp đồng cũ còn hiệu lực: `chia_nho/GIAO_DIEN.md` (thư viện), `dot_1812d/GIAO_DIEN_XUAT.md` (X-1…X-7), trừ chỗ file này nói khác.
Bỏ: thanh "Số lượt", ô "Chia nhỏ", `LenhXem::{ChiaNho, ChiaNhoGoc, ChiaNhoLuot}`, `ChiaNhoXem`, `CHIA_NHO_GOC`, `CHIA_NHO_LUOT`, `XemGocNhin::chia_nho`.

## T-1. Kiểu dùng chung (`crates/xuong-bang/src/kieu.rs`, `kieu_xem.rs`; agent chính viết, agent khác KHÔNG sửa)

```rust
// kieu.rs
/// Hai ngưỡng của phép Tách: tam giác bị tách khi cạnh dài nhất > `canh_mm` VÀ góc lệch pháp tuyến > `goc_do`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NguongTach { pub canh_mm: f32, pub goc_do: f32 }
/// (min, max, mặc định)
pub const TACH_CANH_MM: (f32, f32, f32) = (1.0, 50.0, 5.0);
pub const TACH_GOC_DO: (f32, f32, f32) = (2.0, 45.0, 15.0);
impl Default for NguongTach { /* (5.0, 15.0) */ }
impl NguongTach { pub fn hop_le(&self) -> bool /* hữu hạn và nằm trong hai khoảng trên */ }

// LenhXem (không vào lịch sử):
/// Popup Tách đang mở với hai ngưỡng NHÁP này (app tô màu + đếm); `None` = popup đóng.
TachNhap(Option<NguongTach>),

// Lenh (sửa dự án, vào lịch sử, đảo được):
/// Đặt (`moi: Some`) hoặc bỏ (`moi: None`) phép Tách của dự án. Ngưỡng không `hop_le()` bị app TỪ CHỐI. Trùng giá trị đang có = không đổi gì.
DatTach { cu: Option<NguongTach>, moi: Option<NguongTach> },

// kieu_xem.rs: XemGocNhin.tach thay cho chia_nho
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TachXem {
    /// Ngưỡng đang áp trong dự án (`DuAn::tach`); None = chưa tách.
    pub ap: Option<NguongTach>,
    /// Số tam giác vượt cả hai ngưỡng NHÁP trên lưới gốc; None = không xem trước (popup đóng, hoặc nháp trùng `ap`).
    pub so_vuot: Option<usize>,
    /// (trước, sau) của các lưới đang tách; (0, 0) khi chưa tách / chưa lập xong.
    pub so_tam: (usize, usize),
}
```

## T-2. Thư viện `xuong-chia` (chỉ THÊM, không đổi chữ ký và kết quả cũ)

```rust
/// Số đo tiêu chí tách của từng tam giác lưới GỐC, đúng phép đo mà lượt 1 của `lap_bang` dùng để gieo.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SoDoTach { /* riêng tư: e, cạnh dài nhất, được gieo */ }
/// Nặng (hàn + kề + e): gọi khi lưới / vị trí đổi. Chỉ đọc `ts.goc_cung_do`.
pub fn so_do_tach(vi_tri: &[Vec3], tam: &[[u32; 3]], ts: &ThamSo) -> SoDoTach;
impl SoDoTach {
    /// Nhẹ, O(số tam giác): tam giác t có vượt CẢ HAI ngưỡng không. Chỉ đọc `ts.goc_do`, `ts.canh_nho_nhat`.
    pub fn vuot(&self, ts: &ThamSo) -> Vec<bool>;
}
```
- `vuot` phải dùng CHUNG vị từ gieo với `Chon::danh_dau` (rút vị từ ra một chỗ, không chép): `e > ngưỡng`, có cạnh ≥ 2 × `canh_nho_nhat`, có cạnh "đổi hình", không thuộc diện bị giữ nguyên.
- `lap_bang` giữ nguyên từng bit với mọi `ThamSo` cũ (test cũ + cổng tất định phải qua nguyên).
- Test tiêu chí (`crates/xuong-chia/tests/so_do_tach.rs`):
  (a) có `vuot` true ⇔ `!lap_bang(..).khong_chia()` (khi không chạm trần);
  (b) mọi tam giác `vuot` true đều bị chia trong bảng (`so_luot ≥ 1`);
  (c) "tới hết": lập bảng với `so_luot = 12` trên lưới cong (cầu / trụ), dựng lưới con bằng `dat_dinh`, đo lại `so_do_tach(con).vuot(ts)` → không còn true (nếu không chạm trần `tam_toi_da`). Nếu (c) không đạt: BÁO số đo, không nới tiêu chí;
  (d) tất định: gọi hai lần cho cùng kết quả; `vuot` không phụ thuộc `so_luot`, `tam_toi_da`.

## T-3. Ánh xạ ngưỡng → `ThamSo` (một chỗ duy nhất: `crates/xuong-app/src/tach.rs`)

```rust
pub const TACH_LUOT_TOI_DA: u8 = 12;   // "tới hết": vòng lặp tự dừng khi một lượt không thêm tam giác
pub fn tham_so_tach(n: NguongTach) -> xuong_chia::ThamSo {
    ThamSo { goc_do: n.goc_do, so_luot: TACH_LUOT_TOI_DA, canh_nho_nhat: n.canh_mm / 2000.0, ..ThamSo::default() }
}
```
(`canh_nho_nhat` nghĩa là "cạnh dài nhất < 2 × mức này thì thôi", nên X mm ↔ X / 2000 m.) Hiển thị, xem trước và xuất đều đi qua hàm này.

## T-4. Dự án, lệnh (`xuong-app`)

- `DuAn::tach: Option<NguongTach>`; mặc định `None`. Tệp: khoá `"tach": {"canh_mm": 5.0, "goc_do": 15.0}`; **`None` thì KHÔNG ghi khoá** (tệp dự án mặc định trùng từng byte với trước; D23). Tệp cũ không có khoá = `None`. `phien_ban` giữ 1. `DuAnTomTat` / `ApMau` không mang `tach`.
- `lenh::ap(DatTach { moi, .. })`: `moi` là `Some` không hợp lệ hoặc trùng giá trị đang có → không đổi gì (theo đúng quy ước "không đổi gì" của `DatCoNguoi`); ngược lại ghi `du_an.tach = moi`, trả lệnh đảo `DatTach { cu: moi, moi: cu_thật }`. `sua_du_an` = true. `tang_goc`: KHÔNG làm bẩn tầng nào (tách ở tầng hiển thị).
- Đồng bộ mỗi khung (một dòng trong `ung_dung_vo.rs`, ngay trước `chia.dat_dau_hieu`): `crate::tach::dong_bo(&self.du_an, &mut self.canh)` đặt `canh.chia.bat = du_an.tach.is_some()`, `canh.chia.ts = tham_so_tach(..)` (khi `Some`), `canh.xt.ap = du_an.tach`. Nhờ vậy hoàn tác / làm lại / mở dự án / dự án mới đều tự đúng. `ChiaCanh` (`chia_nho_canh.rs`) KHÔNG đổi giao diện.
- `xu_ly_xem(TachNhap(x))`: `canh.xt.nhap = x` (bỏ qua `Some` không hợp lệ). Không vào lịch sử, không đổi `du_an`.
- Xuất (thay X-5): theo `du_an.tach` (qua `canh.chia.bat / ts` đã đồng bộ, `ung_dung_xuat.rs::cach_xuat_chia` không cần đổi logic). Thông báo giữ dạng "chia nhỏ: A → B tam giác", số có dấu chấm ngăn nghìn. Ca `None` trùng từng byte mốc cũ (GLB `0x754ebde284d5577`, VRM `0x69c08b642517f3d8`).
- Đường CLI `xuong-cli`: KHÔNG sửa trong đợt này; nếu nó xuất từ tệp dự án thì ghi vào báo cáo là chỗ chưa theo `tach`.

## T-5. Xem trước (`crates/xuong-app/src/tach_xem_canh.rs`, `canh.rs`, `ung_dung_xem.rs`)

```rust
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TachXemCanh {
    /// Ngưỡng nháp của popup đang mở (None = popup đóng). Do `xu_ly_xem` ghi.
    pub nhap: Option<NguongTach>,
    /// Ngưỡng đang áp (chép từ `du_an.tach` mỗi khung).
    pub ap: Option<NguongTach>,
    /// Vật vẽ khi đang xem trước.
    pub vat: Vec<VatVe>,
    /* riêng tư: bộ nhớ theo lưới (id, vị trí, SoDoTach, lưới con), tổng số vượt */
}
impl TachXemCanh {
    /// Đang xem trước: popup mở VÀ nháp khác ngưỡng đang áp.
    pub fn bat(&self) -> bool { self.nhap.is_some() && self.nhap != self.ap }
    /// Số tam giác vượt cả hai ngưỡng nháp (tổng các lưới được tách đang hiện); None khi không `bat()`.
    pub fn so_vuot(&self) -> Option<usize>;
    /// Gọi mỗi khung sau `chia.cap_nhat`, với (được chia?, lưới GỐC, vật thường) như `ChiaCanh::cap_nhat`; `hoan` = dấu hoãn của khung.
    pub(crate) fn cap_nhat<'a>(&mut self, nguon: impl Iterator<Item = (bool, &'a LuoiDaTai, &'a VatVe)>, hoan: bool, bv: &mut dyn BoVe);
    /// Như `ChiaCanh::dong_bo_vat`.
    pub(crate) fn dong_bo_vat(&mut self, vat: &[VatVe]);
}
```
- Khi `bat()`: mỗi lưới được chia (`chia_nho_canh::duoc_chia`) đang hiện được vẽ trên **lưới GỐC** (chưa tách) thành hai phần: tam giác không vượt giữ vật liệu thường; tam giác vượt vẽ `VatLieu::Don` màu cam `TACH_MAU = [255, 140, 0]`. Lưới khác vẽ như thường. Không `bat()` → bỏ hết lưới con (trả bộ đệm cho `bv`), `vat` rỗng.
- `Canh3D::canh()` chọn vật theo thứ tự: xem trước (`xt.bat()`) → Lệch pháp tuyến → đã tách (`chia.bat`) → thường. Trong lúc xem trước `ChiaCanh` vẫn giữ bảng (xuất vẫn theo dự án).
- Tốc độ: `so_do_tach` chỉ gọi lại khi id lưới / vị trí đổi và KHÔNG `hoan` (đang hoãn thì giữ số đo cũ); kéo ngưỡng chỉ gọi `vuot` + dựng lại chỉ số tam giác của hai phần (không chép lại đỉnh nếu tránh được).
- `ung_dung_xem.rs`: `x.goc_nhin.tach = TachXem { ap: du_an.tach, so_vuot: canh.xt.so_vuot(), so_tam: canh.chia.so_tam() }` (`so_tam` = (0, 0) khi chưa tách).
- Xem trước không đổi `du_an`, lịch sử, `canh.chia`; cảnh mặc định (popup đóng) trùng như trước (cổng GD-8.1).

## T-6. Bảng (`crates/xuong-bang/src/goc_nhin.rs`, `chia_nho.rs` viết lại nội dung, giữ tên tệp)

- Dải Góc nhìn: bỏ ô "Chia nhỏ" và nút "…". Thêm MỘT nút nhỏ chữ **"Tách tam giác"** (tên `vi_tri` = "Tách tam giác"); vẽ kiểu đang chọn (`selected`) khi `xem.tach.ap.is_some()`. Dải vẫn đúng một dòng (chữ 16, rộng 760) ở mọi trạng thái.
- Bấm nút mở popup; popup **không tự đóng khi bấm ra ngoài** (người dùng cần xoay máy quay xem vùng tô màu): `PopupCloseBehavior::IgnoreClicks`, đóng bằng bấm lại nút "Tách tam giác" hoặc nút "Đóng" trong popup.
- Popup (tên `vi_tri` theo đúng chữ):
  - thanh **"Cạnh dài hơn"** (mm, `TACH_CANH_MM`, 1 số lẻ) và thanh **"Lệch hơn"** (độ, `TACH_GOC_DO`): phát lệnh NGAY khi đang kéo (không chờ thả tay);
  - dòng trạng thái: đang xem trước (`so_vuot = Some(n)`) → "sẽ tách {n} tam giác"; không xem trước và đã tách → "đã tách: {A} → {B} tam giác"; còn lại → "chưa tách";
  - nút **"Tách"**: bật khi nháp ≠ `ap`; bấm → `Lenh::DatTach { cu: ap, moi: Some(nháp) }`;
  - nút **"Bỏ tách"**: bật khi `ap.is_some()`; bấm → `Lenh::DatTach { cu: ap, moi: None }`;
  - nút **"Đóng"**.
- Nháp nằm trong `BangGocNhin` (trạng thái riêng của bảng). Mở popup: nháp = `ap` nếu có, không thì nháp lần trước (lần đầu = mặc định). Bảng phát `LenhXem::TachNhap(Some(nháp))` ở khung vừa mở và mỗi khi nháp đổi; phát `TachNhap(None)` ở khung popup đóng. Không phát lặp khi không đổi.
- Số hiện có dấu chấm ngăn nghìn (`so_cham` có sẵn).

## T-7. Test tiêu chí phía app (`crates/xuong-app/tests/`)

`tach_du_an.rs`: (a) app mới: `du_an.tach == None`, `canh.chia.bat == false`, JSON dự án mặc định không có chữ `"tach"`; (b) `DatTach` → sau vài khung `chia.so_tam().1 > .0`; hoàn tác → về `None` và hết lưới con; làm lại → như cũ; lịch sử đúng 1 bước; (c) ngưỡng NaN / ngoài khoảng → không đổi, không vào lịch sử; (d) lưu → mở: `tach` bằng nhau; tệp cũ không khoá → `None`; (e) xuất theo dự án: `Some` → số tam giác xuất > gốc và thông báo có "A → B" với B > A; `None` → trùng mốc byte cũ; (f) đổi dáng thân sau khi tách → sau khi yên, bảng được lập lại (số đo theo hình mới).
`tach_xem_truoc.rs`: (g) `TachNhap(Some(n))` → `xem.goc_nhin.tach.so_vuot == Some(N)` với N = tổng `so_do_tach(..).vuot(..)` trên các lưới được chia; cảnh có vật màu cam; `du_an`, lịch sử, `canh.chia` không đổi; (h) `TachNhap(None)` → `so_vuot == None`, cảnh trùng như trước khi mở; (i) nháp == `ap` → không xem trước, cảnh là lưới đã tách; (j) đổi nháp → N đổi theo (ngưỡng lỏng hơn thì N không giảm).
Các test cũ `chia_nho.rs`, `chia_nho_lap_lai.rs`, `chia_nho_xuat.rs`: đổi cách BẬT sang `Lenh::DatTach` / `du_an.tach`; số tam giác mốc đo lại theo `tham_so_tach` (đây là test của chính tính năng đổi giao diện, không phải mốc đáp án cũ); giữ nguyên ý kiểm.

## T-8. Chia tệp cho agent (không hai agent sửa cùng một tệp)

| Agent | Tệp |
|---|---|
| T1 thư viện | `crates/xuong-chia/src/**`, `crates/xuong-chia/tests/so_do_tach.rs` |
| T2 bảng | `crates/xuong-bang/src/{goc_nhin.rs, goc_nhin_noi.rs, chia_nho.rs, gia.rs}` (+ tệp thanh trên nếu cần cho lỗi V2), `crates/xuong-bang/tests/**` liên quan |
| T3a dự án + lệnh + xuất | `crates/xuong-app/src/{kieu.rs, tach.rs, tach_tep.rs (nếu cần), lenh.rs, tang_goc.rs, ung_dung_lenh.rs, ung_dung_xuat.rs, ghep/xuat_moi.rs}`, `tests/{tach_du_an.rs, chia_nho.rs, chia_nho_xuat.rs}` |
| T3b xem trước | `crates/xuong-app/src/{tach_xem_canh.rs, canh.rs, ung_dung_xem.rs}`, `tests/tach_xem_truoc.rs` |
| Sửa-X4 | `crates/xuong-app/src/{ung_dung_vo.rs, chia_nho_canh.rs, chia_nho_dau.rs}`, `tests/chia_nho_lap_lai.rs` |
| Sửa-X12 | `crates/xuong-app/src/ghep/{chia_xuat.rs, chia_xuat_rap.rs}`, `tests/{chia_xuat.rs, chia_da_hinh.rs}` |
| Sửa-lót | `crates/xuong-app/src/ghep/{do_lot.rs, do_lot_manh.rs}`, `tests/{do_lot.rs, do_lot_manh.rs}` |
| Sửa-nhỏ | `crates/xuong-app/src/{may_tu_vua.rs, ung_dung_chay.rs}`, `crates/xuong-ve/src/may_quay.rs`, `tests/{tu_vua_khung.rs, toc_mo_dau.rs}`, `crates/xuong-ve/tests/may_quay_tu_chinh.rs` |

## T-9. Khung đã đặt (agent chính, 2026-12-18 chiều): biên dịch được, chờ agent viết phần thật

- `xuong-bang`: `kieu.rs` (`NguongTach`, `TACH_CANH_MM`, `TACH_GOC_DO`, `LenhXem::TachNhap`, `Lenh::DatTach`), `kieu_xem.rs`
  (`TachXem`, `XemGocNhin::tach`): ĐÃ XONG, agent không sửa. `goc_nhin.rs` có nút khung "Tách tam giác"; `chia_nho.rs` còn
  `so_cham`, `thanh_tha` (popup cũ đã bỏ).
- `xuong-chia`: `src/so_do.rs` khung (`vuot` trả toàn false), đã `pub use` ở `lib.rs`.
- `xuong-app`: `tach.rs` (XONG: `TACH_LUOT_TOI_DA`, `tham_so_tach`, `dong_bo`); `tach_xem_canh.rs` khung (`so_vuot` trả 0,
  `cap_nhat` / `dong_bo_vat` rỗng); `kieu.rs` `DuAn::tach` tạm `#[serde(skip)]`; `lenh.rs` nhánh `DatTach` khung (chưa ghi dự án);
  `tang_goc.rs`, `ung_dung_lenh.rs` (`TachNhap` → `canh.xt.nhap`), `ung_dung_xem.rs` (`goc_nhin.tach`) đã nối;
  `ung_dung_vo.rs` đã có `crate::tach::dong_bo(..)` trước `dat_dau_hieu` và `canh.xt.dong_bo_vat(..)`; `canh.rs` có trường `xt`
  (CHƯA gọi `xt.cap_nhat`, CHƯA đổi `canh()`); `chia_nho_canh.rs` có `ChiaCanh::hoan()` (dấu hoãn của khung, T3b đọc).
- Tên cũ còn sót trong test (chủ tệp sửa): app `tests/chia_nho.rs`, `chia_nho_xuat.rs` (T3a), `chia_nho_lap_lai.rs` (Sửa-X4),
  `chia_xuat.rs` (Sửa-X12); bang `tests/chia_nho.rs`, `dai_mot_dong.rs`, `anh_sang.rs` (T2).
- `canh.rs` đang 301 dòng: T3b phải đưa về ≤ 300.

## T-10. Bổ sung sau review C + D (2026-12-18 tối; khung đã đặt, biên dịch được)

1. **Chạm trần.** `xuong_chia::BangChia::cham_tran: bool` = true khi có lượt bị BỎ vì `so_tam + them_tam > tam_toi_da` (không bật khi `them_tam == 0`). `ChiaCanh::cham_tran()` (đã có) gom theo các bảng đang giữ. `TachXem::cham_tran` (đã có, `ung_dung_xem.rs` đã điền). Dòng trạng thái khi đã tách và chạm trần: `đã tách: A → B tam giác (dừng ở trần 1,5 triệu)`. Chữ báo sau khi xuất (`chu_chia`) cũng thêm "(dừng ở trần)" khi bảng xuất chạm trần.
2. **Đang đo.** `TachXemCanh::so_vuot()` trả `None` khi popup đóng, khi nháp trùng `ap`, VÀ khi còn lưới (được chia, đang hiện) chưa có số đo. Bảng: popup mở, nháp khác `ap`, `so_vuot == None` → dòng trạng thái `đang đo…`.
3. **Nút "Tách"** chỉ bật khi `so_vuot == Some(n)` với `n > 0`.
4. **Chú thích trong popup** (một dòng chữ nhỏ, mờ): `Không tách tam giác nằm trọn trên cạnh gãy hoặc mép lưới.`
5. **Nháp lúc mở popup** = ngưỡng đang áp nếu có, không thì mặc định (sửa lời T-6 "nháp lần trước").
6. **Dấu nghỉ** thêm: `cai_dat.mo_phong_vai`, `cai_dat.cach_gan` (đã làm), và bộ đếm "số lần mặt game về" (để bảng lập lại khi lưới mặt đổi sau khi luồng nền xong).
7. Ngưỡng cạnh ở hiển thị / xem trước chia cho `co_nguoi` (đã làm: `tach::tham_so_tach_co`).
8. So sánh cạnh là `>=` (tam giác có cạnh dài nhất đúng bằng ngưỡng vẫn tách): giữ nguyên, chỉ ghi chú.

## T-11 (2026-12-18, sau khi đo trên nhân vật thật)
1. Lỗi "nổ số tam giác" đã sửa ở `xuong-chia/src/luot.rs`: con chia 4 của tam giác xanh KHÔNG còn xanh (trước đây kế thừa cờ
   xanh làm cả dải xanh bị chia 4 dây chuyền, ×4 mỗi lượt). Ở 5 mm / 15°: da 49.856 → 65.081 (trước sửa 1.194.649, chạm trần),
   áo 6.824 → 59.668. Với `so_luot ≤ 2` kết quả y từng bit. Bất biến B1–B4 kiểm ở `xuong-chia/tests/no_bat_bien.rs`.
2. `TACH_LUOT_TOI_DA` = 24 (thay cho 12 ở T-3): da ở 2 mm / 5° cần 19 lượt mới hết tam giác vượt.
3. Khoảng trượt GIỮ như T-1 (cạnh 1–50 mm, góc 2–45°). Ngưỡng rất nhỏ (1 mm / 2°) trên da cần cỡ 12 triệu tam giác nên dừng
   ở trần là hợp lệ; app báo "(dừng ở trần 1,5 triệu)" theo T-10.
4. Đã biết, chưa sửa: `so_do_tach` hàn đỉnh theo vị trí nên trên áo có đỉnh gần trùng (< 0,02 mm) phép đo lại lệch vài
   tam giác so với bảng của `lap_bang` (2 / 59.668 ở 5 mm / 15°). Đóng kín có lúc lan 3–4 vòng quanh tam giác gieo.

## T-12 (2026-12-18, sau lượt thử app thật trong cửa sổ ẩn)
1. Chữ chạm trần (sửa T-10 điểm 1): trần `tam_toi_da` tính theo TỪNG lưới còn số hiện là tổng mọi lưới, nên đuôi dòng trạng thái là
   `(có lưới chạm trần 1,5 triệu)`, ví dụ `đã tách: 65.614 → 4.879.717 tam giác (có lưới chạm trần 1,5 triệu)`.
2. Tên truy cập cho kịch bản phải tìm được bằng lệnh `keo` / `bam`: thanh "Cạnh dài hơn", thanh "Lệch hơn", nút "Đóng tách".
3. Màu xem trước trên màn hình phải xấp xỉ cam (255,140,0) ở ánh sáng mặc định "Đều" (lượt thử ra vàng).
4. Dòng trạng thái xuất không được cắt mất số tam giác ở cửa sổ 1280 px; dùng chữ "tách" (không "chia nhỏ").
5. Số đo app thật (bộ Công sở, 5 mm / 15°): xem trước 15.519; tách 65.614 → 448.103; đứng hình khoảng 0,8 s. Ở 2,6 mm / 5,4°:
   1.846.435, khoảng 5 s. Ở 1,3 mm / 2,3°: 4.879.717 (chạm trần), khoảng 9 s. Lập bảng vẫn đồng bộ trên luồng giao diện (việc sau).
6. D47 (người dùng): chấp nhận dải nút hai dòng khi cửa sổ hẹp 1000–1100 px.
