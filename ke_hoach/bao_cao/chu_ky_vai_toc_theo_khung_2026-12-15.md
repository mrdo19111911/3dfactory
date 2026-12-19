# Chữ ký công khai Vải + Tóc theo từng khung hình (2026-12-15)

Phạm vi: chỉ đọc mã. Không thuật toán mới, không đổi số/ngưỡng. Mọi dòng dời nguyên văn từ test.
Phụ thuộc đã đủ: `xuong-vai` đã có `xuong-va-cham`, `xuong-pbd`, `xuong-toc`, `xuong-kieu` là dependency thường (không phải dev) → dời được `KcLuoi`/`KcHop`/`BoMoPhongRong`. `ThanMac` = `xuong_toc::kieu::ThanToc` (alias ở `xuong-vai/src/kieu.rs:15`).

## 0. Quyết định chung

- Tạo kiểu MỚI, sở hữu bộ nhớ (không có lifetime `'a`, không giữ `&Manh`), đặt trong `src`. KHÔNG sửa `RongGoc/RongChay/OmGoc/OmChay` trong test (nhiều test khác dùng `g.m`, `g.da`: `chan_doan*.rs`, `do_thoi_gian.rs`, `so_bit.rs`, `kiem_anh.rs`…). Test vẫn nguyên; sau khi có bản src và test so bit trùng thì mới (tuỳ chọn) cho test ủy quyền sang src.
  Lý do: `RongChay<'a>` mượn `&'a RongGoc<'a>` mượn `&Manh` → app phải giữ cấu trúc tự tham chiếu (BoDo + RongGoc cùng một struct) — không dùng được.
- Phần ĐO (xuyên, giãn, băm, `MAU_XUYEN`, `kc_hop_khung`/`KC_KHUNG`, `do_vai`, `gian_hien_thi`, `xuyen_luoi`) ở lại test; không dời.
- Thân mới biểu diễn bằng MẢNG ĐỈNH ĐÃ SKIN (`&[Vec3]`) + tam giác (`&[[u32;3]]`) (+ ma trận da `&[Mat4]` cho áo ôm). KHÔNG cần `ThanMac` mỗi khung; `ThanMac` chỉ cần ở lúc dựng (dáng nghỉ).
- Trường khoảng cách thân dựng LẠI MỖI KHUNG và do NGƯỜI GỌI (app) dựng, dùng chung cho mọi mảnh: `KcLuoi::moi(than, tam)` (cho XPBD), `KcHop::moi(than, tam, 1e-6)` (cho `DayDep`), `ThanKhung::chuan_bi(than, tam, KHOANG_HO)` (cho áo ôm). Test cũng làm vậy (`buoc.rs`).
- dt: hằng `DT = 1/60`. Test luôn chạy dt cố định 1/60 (`buoc(.., DT)`). App phải gom thời gian rồi bước CON cố định (xem mục 4); không đổi thuật toán/`buoc_con`.

## 1. VẢI — chữ ký

### 1.1 Hằng (dời, không đổi giá trị)

Nguồn `tests/chung_that/rong.rs:17-20` + `mod.rs:19` → `xuong-vai/src/mac_khung.rs` (mới, `pub`):

```rust
pub const DT: f32 = 1.0 / 60.0;        // mod.rs:19; trùng xuong_lo_xo::kieu::DT_CHUAN
pub const MAT_DO: f32 = 0.2;           // rong.rs:17 (kg/m²)
pub const N_LANG_NGHI: usize = 60;     // rong.rs:20 (khung lắng ở dáng nghỉ)
```
Test đổi `pub const` của mình thành `pub use xuong_vai::mac_khung::{DT, MAT_DO, N_LANG_NGHI};` (cùng giá trị, một nguồn). Hằng khác của test (`XUYEN_MAX_MM`, `GIAN_MAX`, `NGUONG_RONG`, `MAU_XUYEN`, `OM_CHUYEN/OM_LANG/RONG_CHUYEN/RONG_LANG`) là hằng đo/kịch bản → KHÔNG dời. Hằng sản phẩm đã `pub` sẵn: `kieu_rong::MEM_UON_RONG = 0.0`, `kieu::KHOANG_HO = 0.005`.

### 1.2 Mảnh RỘNG (XPBD proxy + đẩy lưới đẹp) — dời `RongGoc` + `RongChay` thành MỘT kiểu

Nguồn: `rong.rs:22-62` (`RongGoc::moi`) và `rong.rs:78-83, 90-93` (`RongChay::moi`, phần `bo.buoc` + `day.dinh_voi` của `khung` ở dòng ~99-123). Đích: `xuong-vai/src/rong_khung.rs`.

```rust
use crate::day_dep::DayDep;
use crate::ghim_lui::PhuongAnGhim;
use crate::kieu::{Manh, ThamSoVai, ThanMac, TruongKc, Vec3};
use crate::kieu_rong::{BoMoPhongRong, MEM_UON_RONG};
use crate::vai_rong::thu_khoi_tao_voi;
use xuong_va_cham::kc_hop::KcHop;
use xuong_va_cham::kc_luoi::KcLuoi;

/// Mảnh áo rộng đang chạy. Sở hữu proxy XPBD + máy đẩy lưới đẹp + bộ đệm đỉnh ra.
pub struct RongSong {
    bo: BoMoPhongRong,
    day: Option<DayDep>,
    dep: Vec<Vec3>,                    // đỉnh lưới đẹp khung gần nhất (len = Manh::dinh.len())
    pub loi: Option<String>,           // lỗi khởi tạo/lắng/bộ giải; Some => buoc() trả đỉnh nghỉ cuối cùng, không chạy nữa
    pub pa: Option<PhuongAnGhim>,      // phương án ghim đã dùng (chẩn đoán)
}

impl RongSong {
    /// Dựng + lắng `N_LANG_NGHI` khung ở thân nghỉ (BLOCKING, ~giây). `m` = mảnh ĐÃ vừa dáng (kết quả `mac_nghi`),
    /// `than_nghi` = thân dáng nghỉ (cần `dinh`, `tam`, `khung`, `da`). Dời nguyên `RongGoc::moi`, rồi
    /// `dep = bo.dinh_dep()` (đỉnh nghỉ đã lắng) để khung 0 có sẵn đỉnh.
    pub fn moi(m: &Manh, than_nghi: &ThanMac) -> RongSong;

    /// MỘT khung: `than`,`tam` = thân đã skin ở cuối khung (cùng topology với `than_nghi`); `kc_luoi` = KcLuoi::moi(than, tam)
    /// (XPBD), `kc_hop` = KcHop::moi(than, tam, 1e-6) (đẩy lưới đẹp); `dt` nên = `DT`.
    /// = `bo.buoc(than, tam, kc_luoi, dt)` rồi `day.dinh_voi(&bo.mp, than, tam, kc_hop).0` (hoặc `bo.dinh_dep()` nếu `day`=None).
    /// Trả đỉnh áo mới (m, theo thứ tự `Manh::dinh`), mượn từ bộ đệm trong `self`, hợp lệ tới lần gọi sau.
    pub fn buoc(&mut self, than: &[Vec3], tam: &[[u32; 3]], kc_luoi: &KcLuoi, kc_hop: &KcHop, dt: f32) -> &[Vec3];
}
```
Lưu ý thực tế (đúng như code test): `dinh_voi` hiện trả `Vec<Vec3>` mới mỗi khung (`day_dep_dinh.rs:65`) → `self.dep = ...0` gán lại, 1 allocation/khung; không đổi (không tối ưu trong đợt dời). Lỗi bộ giải `Err(LoiBuoc)` ở test chỉ ghi `loi` và dừng mảnh; giữ nguyên.

Nếu app thấy cần kiểu `&dyn TruongKc` thay vì hai tham số cụ thể thì KHÔNG đổi: `buoc` cần hai trường khác nhau (`KcLuoi` XPBD vs `KcHop` đẩy), giữ hai tham số cụ thể.

Chi phí/khung: KHÔNG có số đo riêng một mảnh. Số có: `ba_bo` in `ms_khung` mỗi bộ (đã trung bình theo tư thế, các mảnh chạy song song nên đã dính tranh luồng): `_thu/vai/vong_2/B_ba_bo_mac_dinh.csv` → vay_xanh_mu 277.9 ms, do_chien 52.9 ms, bo_cong_so 311.1 ms (bản release?). Log `_thu/vai/vong_2/B_gd6_G1.log`: bước đẩy lưới đẹp một mình ~50 ms/khung. => **áo RỘNG KHÔNG real-time 60 Hz** (xem rủi ro R1).

### 1.3 Mảnh ÔM (bám da) — dời `OmGoc` + `OmChay` thành MỘT kiểu

Nguồn: `om.rs:27-53` (`OmGoc::moi/moi_ts`), `om.rs:70-98` (`OmChay::moi`, `khung`, `khung_voi`). Đích: `xuong-vai/src/om_khung.rs`.

```rust
use crate::bam_mat::ThamSoBamMat;
use crate::bam_om::{BamOm, NhoBamOm, SoBamOm};
use crate::gian_vuot::ThanNghi;
use crate::kieu::{DayAoNhanh, Manh, ThanMac, Vec3};
use crate::om_gioi_han::ThamSoGioiHan;
use crate::than_khung::ThanKhung;
use xuong_kieu::kieu::Mat4;

pub struct OmSong {
    dinh0: Vec<Vec3>,         // đỉnh nghỉ (đã vừa) = Manh::dinh; BamOm::khung cần `ao`
    bo: BamOm,                // bám da sản phẩm, dựng một lần ở nghỉ
    day: DayAoNhanh,          // đẩy áo; trạng thái đi bộ trên lưới thân giữa các khung
    nho: NhoBamOm,            // bộ nhớ vòng khung
    dinh: Vec<Vec3>,          // đỉnh ra
    pub loi: Option<String>,  // "DayAoNhanh::moi: ..." nếu dựng đẩy lỗi
    pub so: SoBamOm,          // cộng dồn số đếm (chẩn đoán)
}

impl OmSong {
    /// Dựng ở dáng nghỉ (một lần, ~trăm ms–giây). = `OmGoc::moi(m, than_nghi)` + `OmChay::moi` (dùng mặc định
    /// ThamSoGioiHan::default(), ThamSoBamMat::default()). Bỏ `da: chuyen_trong_so(..)` (chỉ dùng chẩn đoán/xuất) và
    /// `ThanNghi` (chỉ để dựng `BamOm` và đo cuối; dựng cục bộ rồi bỏ).
    pub fn moi(m: &Manh, than_nghi: &ThanMac) -> OmSong;

    /// MỘT khung. `mt` = ma trận da (skin) của khung này, `than`/`tam` = thân đã skin cùng khung,
    /// `tk` = ThanKhung ĐÃ `chuan_bi(than, tam, KHOANG_HO)` (một lần mỗi khung cho mọi mảnh ôm).
    /// = `bo.khung(&dinh0, mt, than, tam, &mut day, tk, &mut nho, &mut dinh)` (om.rs:khung_voi). Không cấp phát trong vòng.
    pub fn buoc(&mut self, mt: &[Mat4], than: &[Vec3], tam: &[[u32; 3]], tk: &ThanKhung) -> &[Vec3];
}
```
Thực tế: `ThanKhung::moi(than_nghi.dinh, than_nghi.tam)` dựng MỘT lần cho cả nhân vật ở app (như `ThanThat::tk`); mỗi khung `tk.chuan_bi(than, tam, KHOANG_HO)` rồi truyền `&tk` cho mọi `OmSong`. `khung_voi` còn `assert_eq!(tk.offset().to_bits(), KHOANG_HO.to_bits())` — giữ. Test hiện có `OmChay::khung` (tự chuẩn bị thân) chậm hơn — không dời, `buoc` ở trên là `khung_voi`.

Chi phí/khung: log `ba_bo` `ms_khung` = ms/khung/mảnh gộp theo bộ (xem 1.2). Áo ôm dùng `OM_CHUYEN+OM_LANG=12` khung cho 1 tư thế trong test (nhanh hơn nhiều so với rộng); số ms riêng áo ôm chưa trích được từ log (do_chien có 2 ôm + 1 rộng + 6 cứng = 52.9 ms/khung gộp, nên ôm ≤ vài chục ms) → cần đo (R1).

### 1.4 Gộp cấp bộ đồ — khuyến nghị: CÓ, nhưng chỉ là vòng lặp mỏng

Vì áo thật có nhiều mảnh (`BoDo::manh`, `LoaiManh::{Om, Rong, Cung}`), app khỏi tự xếp ba loại. Đích: `xuong-vai/src/ao_khung.rs`:

```rust
use crate::kieu::{BoDo, LoaiManh, ThanMac, Vec3};
use crate::than_khung::ThanKhung;

/// Một bộ đồ đang chạy: đỉnh ra của MỖI MẢNH theo đúng thứ tự `BoDo::manh` (dựng gộp ở app như `gop` của vai_that.rs).
pub struct AoChay {
    manh: Vec<LoaiChay>,       // enum LoaiChay { Om(OmSong), Rong(RongSong), Cung(Vec<Vec3> /*đỉnh cứng đã đặt, xem R3*/) }
}
impl AoChay {
    /// `bo` ĐÃ qua `mac_nghi`. Dựng mọi mảnh (rộng song song được, như `phien.rs::dung_goc`; ở đây tuần tự là đủ).
    pub fn moi(bo: &BoDo, than_nghi: &ThanMac) -> AoChay;
    /// `than`,`mt`: thân skin + ma trận da khung này. Dựng `KcLuoi`/`KcHop`/`ThanKhung::chuan_bi` MỘT lần ở đây (nếu bộ có mảnh loại đó).
    /// `tk` cũng truyền vào để nhiều bộ cùng dùng. Trả đỉnh từng mảnh (Vec<&[Vec3]>, cùng thứ tự manh).
    pub fn buoc(&mut self, mt: &[Mat4], than: &[Vec3], tam: &[[u32;3]], tk: &ThanKhung, dt: f32) -> Vec<&[Vec3]>;
}
```
Khuyến nghị: dùng `OmSong` + `RongSong` làm lõi; `AoChay` là tuỳ chọn, VIẾT SAU (≤ 60 dòng) khi miền Xem cần. Mảnh Cứng (xem R3) chưa có mô phỏng theo khung dời gọn → trong `AoChay` tạm "đặt cứng": giữ đỉnh vừa dáng nghỉ rồi LBS theo `da` mảnh (đã gắn `Manh::da`) — CHỈ khi có `do_cung`/`CungGoc` dời (R3), nếu không thì `AoChay` bỏ qua mảnh Cứng (trả đỉnh nghỉ).

### 1.5 `mac_nghi` đã công khai

`xuong-vai/src/mac_nghi.rs`: `pub fn mac_nghi(bo: BoDo, than: &ThanMac, kc: &dyn TruongKc, cao: Option<f32>) -> (BoDo, Vec<(String, f32)>)` — đã đủ, `vai_that.rs` của app (đường `KhoVaiThat::mac`) đang gọi lại bản chép của nó (phan_loai_bo → loc_manh_hong → vua_dang_do) — có thể đổi sang gọi `mac_nghi` (việc của miền Xem; không bắt buộc).

## 2. TÓC — chữ ký

Phần lớn ĐÃ `pub` trong `xuong-toc/src`. Chỉ cần: (a) hai hằng, (b) một vỏ mỏng gộp `MoPhongToc + DayTocNhanh + gắn da`.

Đã có, dùng nguyên:
```rust
// dựng (một lần, ~1 s, BLOCKING: dựng chuỗi xương + nhường tư thế)
xuong_toc::dung_toc::dung_toc(toc: &LuoiToc, than: &ThanToc, ch: &CauHinhToc) -> KetQuaToc
xuong_toc::va_cham_toc::cau_hinh_toc_that() -> CauHinhToc          // cấu hình đã chốt (40 cụm × 8 đốt)
xuong_toc::nhuong_tu_the::nhuong_tu_the(kq: &mut KetQuaToc, khung_than: &BoKhung, tu_the: &[TuThe], ho: f32) -> u32
xuong_toc::va_cham_toc::HO_GOC: f32 = 0.001
xuong_toc::xuat_lo_xo::xuat(kq: &KetQuaToc, khung_than: &BoKhung) -> Result<XuatLoXo, String>
xuong_toc::vung_than::cac_vung(dinh: &[Vec3], tam: &[[u32;3]], da: &Da, khung: &BoKhung) -> Vec<ThanVung>
MoPhongToc::moi(x: &XuatLoXo, so_xuong_than: usize) -> MoPhongToc          // mo_phong.rs
MoPhongToc::{dat_than(&mut self, &TuThe), dat_lai(&mut self), buoc(&mut self, dt: f32) -> DemBuoc, gan_da(&self, dinh:&[Vec3], da:&Da, ra:&mut Vec<Vec3>)}
DayTocNhanh::{moi_nhieu(Vec<ThanVung>, than:&[Vec3], toc:&[Vec3]) -> DayTocNhanh, day(&mut self, toc:&mut [Vec3], than:&[Vec3], toi_thieu: f32) -> DemDay}; pub gioi_han_buoc: f32
xuong_lo_xo::kieu::DT_CHUAN: f32 = 1.0/60.0
```
Phải dời/thêm (nguồn: `tests/day_toc_that.rs:27-33`, vòng `chay` dòng 62-84):
```rust
// xuong-toc/src/toc_khung.rs (mới, ~55 dòng)
use crate::kieu::{DayTocNhanh, Da, LuoiToc, MoPhongToc, NhanVat, TuThe, Vec3, KetQuaToc, XuatLoXo};

pub const TOI: f32 = 1e-3;          // day_toc_that.rs:30 — khe tối thiểu tóc–da (m)
pub const GIOI_HAN: f32 = 0.003;    // day_toc_that.rs:32 — DayTocNhanh::gioi_han_buoc (m/khung)
// DT_CHUAN đã có ở xuong_lo_xo::kieu (re-export qua kieu::DT_CHUAN).

pub struct TocSong {
    mp: MoPhongToc,
    day: DayTocNhanh,
    dinh0: Vec<Vec3>,     // LuoiToc::dinh (đỉnh tóc nghỉ, đã căn đầu)
    da: Da,               // KetQuaToc::da (da tóc, KHÁC da thân)
    ra: Vec<Vec3>,        // đỉnh tóc ra (thế giới)
}
impl TocSong {
    /// `toc` = lưới tóc đã căn (`can_vao_than`), `kq` = `dung_toc(..)` + `nhuong_tu_the` đã làm, `nv` = thân A (để lấy khung + vùng đẩy + da thân).
    /// = dời ĐÚNG `day_toc_that.rs:114-127`: xuat → MoPhongToc::moi(.., nv.khung.so_xuong()) → dat_than(nghi) → dat_lai → gan_da(r0) →
    /// DayTocNhanh::moi_nhieu(cac_vung(nv.dinh, nv.tam, da_than, nv.khung), &nv.dinh, &r0); day.gioi_han_buoc = GIOI_HAN.
    pub fn moi(toc: &LuoiToc, kq: &KetQuaToc, nv: &NhanVat) -> Result<TocSong, String>;

    /// MỘT khung: `tt` = tư thế thân khung này (TRS cục bộ các xương thân, như đang đưa cho lbs), `than` = thân đã skin KHUNG NÀY
    /// (MỌI đỉnh `nv.dinh`, cùng đánh số lúc dựng). = `mp.dat_than(tt); mp.buoc(dt); mp.gan_da(dinh0, da, &mut ra); day.day(&mut ra, than, TOI)`.
    /// Trả đỉnh tóc thế giới (mét), mượn từ `self`.
    pub fn buoc(&mut self, tt: &TuThe, than: &[Vec3], dt: f32) -> &[Vec3];

    pub fn dat_lai(&mut self, tt: &TuThe);   // nhảy tư thế / đổi nhân vật: dat_than + dat_lai (không dựng lại `day`)
}
```
Ghi chú đúng thực tế: (1) `day0` ở test được CLONE cho mỗi tư thế; app chỉ cần một bản chạy liên tục. Khi nhảy tư thế (không đi liên tục) gọi `dat_lai`; bộ đẩy tự tìm lại tam giác (đi bộ) nên tạm xuyên được cho vài khung (test có chặn `GIOI_HAN` nên không giật). (2) `dat_than` chép chỉ `so_xuong_than` xương đầu (xương thân); tóc là các xương sau; tịnh tiến gốc/đi bộ phải nằm TRONG `tt.cuc_bo` (root TRS) để lò xo cảm được quán tính — nếu app tịnh tiến nhân vật bằng ma trận ngoài, thì đưa `than` và collider ở KHÔNG GIAN CỤC BỘ rồi nhân ma trận ngoài sau cùng (tóc sẽ không bay theo gia tốc, chấp nhận). (3) `than` truyền cho `day` là toàn bộ đỉnh thân GỐC (`nv.dinh.len()`), không phải đỉnh áo.

Chi phí/khung (release, 1 luồng): lò xo `MoPhongToc::buoc` min 0.1627 – 0.2143 ms/khung (log `_thu/vai/vong_cuoi/K_dau_cuoi.log:7-8`; ngưỡng cổng < 0.3 ms). Gắn da tóc + đẩy `DayTocNhanh`: test in `ms/khung (tb/p99/max)` ở `day_toc_that` — KHÔNG tìm thấy log lưu trong phạm vi được phép → chưa trích (đề nghị người nối chạy một lần để lấy). Dựng một lần: 0.9–1.1 s (`dung_toc`, cùng log).

## 3. Bảng nguồn dời (ước lượng)

| Kiểu/hàm | Nguồn (file:dòng) | Đích đề xuất | Dòng dời | Sở hữu |
|---|---|---|---|---|
| `DT, MAT_DO, N_LANG_NGHI` | `mod.rs:19`, `rong.rs:17,20` | `xuong-vai/src/mac_khung.rs` | 6 | hằng |
| `RongSong` (moi, buoc) | `rong.rs:22-62, 78-83, ~99-123` | `xuong-vai/src/rong_khung.rs` | ~65 | tự sở hữu proxy+DayDep+`dep` |
| `OmSong` (moi, buoc) | `om.rs:27-53, 70-98` | `xuong-vai/src/om_khung.rs` | ~60 | tự sở hữu BamOm+DayAoNhanh+bộ nhớ |
| `AoChay` (tuỳ chọn) | mới, vòng lặp mỏng | `xuong-vai/src/ao_khung.rs` | ~60 | các `*Song` |
| `TOI, GIOI_HAN, TocSong` | `day_toc_that.rs:30,32, 62-84, 114-127` | `xuong-toc/src/toc_khung.rs` | ~55 | tự sở hữu MoPhongToc+DayTocNhanh |

Mọi file mới < 300 dòng. Cần thêm `pub mod` vào `xuong-vai/src/lib.rs` và `xuong-toc/src/lib.rs`. Test dựa vào bản cũ giữ nguyên.

## 4. Ví dụ vòng khung hình của app (giả mã Rust)

```rust
// Dựng (ngoài vòng, nền/thread riêng — rộng lắng 60 khung + toc ~1 s)
let (bo, _hong) = mac_nghi(bo_goc, &than_nghi, &kc_nghi, cao);
let mut om:   Vec<OmSong>   = bo.manh.iter().filter(|m| m.loai == LoaiManh::Om  ).map(|m| OmSong::moi(m, &than_nghi)).collect();
let mut rong: Vec<RongSong> = bo.manh.iter().filter(|m| m.loai == LoaiManh::Rong).map(|m| RongSong::moi(m, &than_nghi)).collect();
let mut tk = ThanKhung::moi(than_nghi.dinh, than_nghi.tam);
let mut toc = TocSong::moi(&toc_luoi, &kq_toc, &nv)?;
let mut du = 0.0f32;                       // dư thời gian

// Mỗi khung hình app (dt_thuc = giây thực):
let tt: TuThe = dong_tac.tu_the(t);                      // tư thế thân khung này
lbs(&nv, &tt, &mut than); the_gioi(&nv.khung, &tt, &mut tg); ma_tran_da(&nv.khung, &tg, &mut mt);
tk.chuan_bi(&than, &nv.tam, KHOANG_HO);                  // một lần/khung
for o in &mut om { ve(o.buoc(&mt, &than, &nv.tam, &tk)); }        // áo ôm: 1 bước/khung hình, không dt
du += dt_thuc.min(0.1);                                   // chặn khung dài
while du >= DT {                                          // bước CON cố định, thuật toán không đổi
    let kcl = KcLuoi::moi(&than, &nv.tam);  let kch = KcHop::moi(&than, &nv.tam, 1e-6);
    for r in &mut rong { r.buoc(&than, &nv.tam, &kcl, &kch, DT); }
    toc.buoc(&tt, &than, DT);
    du -= DT;
}
for r in &rong { ve(r.dinh()); }  ve(toc.dinh());   // đỉnh bước con gần nhất (không nội suy)
```
(`RongSong::dinh()`/`TocSong::dinh()` = `&self.dep`/`&self.ra`; thêm getter 1 dòng. Hoặc app giữ `&[Vec3]` trả về từ `buoc` lần cuối trong vòng `while`.) Áo ôm không có dt: nó là hàm của tư thế hiện tại (+ trạng thái ấm ngắn), test chạy 10+2 khung/tư thế.

## 5. Dữ liệu giả cho miền Xem (cùng chữ ký, không logic)

Đặt ở `xuong-vai/src/gia_khung.rs` hoặc trong `xuong-app` (tránh sửa lõi). Cách tối thiểu — struct cùng tên, `moi` copy đỉnh nghỉ, `buoc` trả lại đỉnh nghỉ:

```rust
pub struct RongSong { dep: Vec<Vec3>, pub loi: Option<String>, pub pa: Option<PhuongAnGhim> }
impl RongSong {
    pub fn moi(m: &Manh, _t: &ThanMac) -> RongSong { RongSong { dep: m.dinh.clone(), loi: None, pa: None } }
    pub fn buoc(&mut self, _th: &[Vec3], _tam: &[[u32;3]], _kl: &KcLuoi, _kh: &KcHop, _dt: f32) -> &[Vec3] { &self.dep }
}
pub struct OmSong { dinh: Vec<Vec3>, pub loi: Option<String> }
impl OmSong {
    pub fn moi(m: &Manh, _t: &ThanMac) -> OmSong { OmSong { dinh: m.dinh.clone(), loi: None } }
    pub fn buoc(&mut self, _mt: &[Mat4], _th: &[Vec3], _tam: &[[u32;3]], _tk: &ThanKhung) -> &[Vec3] { &self.dinh }
}
pub struct TocSong { ra: Vec<Vec3> }
impl TocSong {
    pub fn moi(toc: &LuoiToc, _kq: &KetQuaToc, _nv: &NhanVat) -> Result<TocSong, String> { Ok(TocSong { ra: toc.dinh.clone() }) }
    pub fn buoc(&mut self, _tt: &TuThe, _than: &[Vec3], _dt: f32) -> &[Vec3] { &self.ra }
    pub fn dat_lai(&mut self, _tt: &TuThe) {}
}
```
Đổi stub → thật chỉ đổi `use` (khác module, cùng tên/chữ ký). Chỉ cần `RongSong::dinh()` nếu muốn getter.

## 6. Rủi ro / điều chưa chắc

- **R1 — Hiệu năng áo rộng (lớn nhất).** `ms_khung` các bộ chuẩn 53–311 ms/khung (CSV `vong_2/B_ba_bo_mac_dinh.csv`), riêng đẩy lưới đẹp `DayDep` ~50 ms/khung (`B_gd6_G1.log`) → xa 16 ms. Ngoài ra mỗi khung phải dựng `KcLuoi` + `KcHop` trên thân (số ms chưa có log riêng; test dùng chung theo khung `kc_hop_khung`). Phương án (không đổi thuật toán): chạy `RongSong` trên thread nền, app vẽ đỉnh khung đã xong gần nhất (độ trễ vài khung chấp nhận được), hoặc chạy ở tần số thấp hơn (bước con cố định nhưng bỏ bớt khung hiển thị). Số liệu có thể gộp luồng (`ba_bo` chạy song song nên ms bị tranh luồng, thực một mảnh có thể thấp hơn) → cần một lần đo riêng.
- **R2 — Áo ôm chưa có ms riêng** trong log đã đọc; kỳ vọng nhẹ hơn rộng nhưng cần đo trước khi chốt "1 bước/khung hình".
- **R3 — Mảnh CỨNG (`LoaiManh::Cung`: giày, mũ…)** nằm trong `tests/chung_that/cung.rs` (`CungGoc`, `do_cung`) dùng `KcLuoi` + đẩy tịnh tiến, có thể phụ thuộc phần đo. Chưa đọc kỹ (ngoài danh sách được yêu cầu); `vay_xanh_mu` có 1 Cung, `do_chien` có 6. Đề xuất: pha 2 dời `CungGoc::moi` + phần đẩy khung (≈76 dòng) hoặc tạm để giày/mũ theo LBS đơn thuần.
- **R4 — Trạng thái test không dời:** `KC_KHUNG` (cache `KcHop` theo khung, toàn cục) là cơ chế chia sẻ của test; app tự dựng 1 `KcHop` + 1 `KcLuoi` mỗi khung rồi truyền vào (đã thiết kế ở `buoc`). `OmChay` cũng cộng `SoBamOm` mỗi khung (nhẹ, giữ `pub so`).
- **R5 — `RongGoc::moi` lắng 60 khung ở lúc dựng** (blocking, giây). App cần dựng nền + thanh chờ. Lỗi khởi tạo (`loi: Some`) → `buoc` trả đỉnh nghỉ, miền Xem phải hiển thị cảnh báo.
- **R6 — dt khác `DT`:** thuật toán cố định theo 1/60; không đưa dt tuỳ ý vào `buoc`. Phải dùng bộ tích luỹ (mục 4); không nội suy đỉnh giữa hai bước con (có thể giật nhẹ ở màn >60 Hz — chấp nhận, hoặc nội suy ở tầng vẽ).
- **R7 — Tóc & đi bộ:** nếu thân chuyển động gốc (root motion) không nằm trong `TuThe`, lò xo tóc/va chạm không cảm được; đảm bảo `tt.cuc_bo[root]` có tịnh tiến, `than` (đỉnh) cùng hệ. Tóc cần `NhanVat` (đỉnh, khung, da) cùng bộ với áo.
- **R8 — Đẩy tóc sau nhảy tư thế:** bộ đẩy nhớ tam giác; khi nhảy cóc lớn có thể xuyên tạm vài khung (test bảo đảm 0 xuyên khi chuyển MƯỢT; `GIOI_HAN` chặn giật). Nhảy cóc → dùng `dat_lai`.
- **Chưa kiểm:** các giá trị ms cho gắn da tóc + `DayTocNhanh::day` (không có log trong phạm vi); chữ ký `ThamSoGioiHan`/`ThamSoBamMat` Default dùng đúng như test (đã đọc: `OmGoc::moi` dùng `default()`); `BoDo::manh` có thứ tự bất biến giữa lúc `mac_nghi` và `AoChay`.
- Không file nào vượt 300 dòng. Không có dependency vòng (xuong-vai đã phụ thuộc xuong-toc/va-cham/pbd; `TocSong` ở xuong-toc dùng `xuong-lo-xo`, `xuong-va-cham` đã có sẵn trong `mo_phong.rs`).
