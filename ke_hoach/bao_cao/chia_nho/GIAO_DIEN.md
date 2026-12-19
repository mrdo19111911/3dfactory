# Chia nhỏ tam giác theo độ lệch pháp tuyến — hợp đồng giữa các phần (2026-12-18)

Yêu cầu người dùng (18/12): "với góc lệch pháp tuyến lớn, thì tách ra thành 4 tam giác con. cứ thế đệ quy".
Thước đo có sẵn: chế độ xem "Lệch pháp tuyến" (`crates/xuong-app/src/lech_phap_tuyen.rs`): e_t = trung bình |v_t − v_i|² trên các tam giác chung cạnh (v = pháp tuyến mặt đơn vị), e = 2 − 2cos θ.

## Điều tôi (agent chính) tự chốt, đã báo người dùng
- G1. Đỉnh mới KHÔNG nằm giữa cạnh thẳng (chia phẳng không đổi hình, độ lệch không giảm) mà được đẩy ra theo mặt cong suy từ pháp tuyến hai đầu cạnh. Đỉnh cũ giữ nguyên vị trí và chỉ số.
- G2. Tam giác hàng xóm của tam giác bị chia được chia 2 để không hở khe (lưới luôn kín mép, không có đỉnh nằm giữa cạnh của tam giác khác).
- G3. Mặc định TẮT; bật bằng ô "Chia nhỏ" cạnh ô "Lệch pháp tuyến", kèm hai thanh "Ngưỡng góc" và "Số lượt". Tắt thì ảnh trùng từng byte với hiện nay.
- G4. Lượt đầu chỉ áp cho hình hiển thị của da và vải (không áp cho tóc, lông mi, lông mày). Tệp xuất GLB/VRM chưa đổi; làm sau khi người dùng xem.

## 1. Crate mới `crates/xuong-chia` (thuần tính toán, chỉ phụ thuộc `glam`)

```rust
use glam::Vec3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThamSo {
    /// Tam giác có góc lệch (độ, θ = acos(1 − e/2)) lớn hơn mức này thì bị chia 4.
    pub goc_do: f32,          // mặc định 15.0
    /// Số lượt chia tối đa (đệ quy). 0 = không chia.
    pub so_luot: u8,          // mặc định 2
    /// Tam giác có cạnh dài nhất ngắn hơn 2 × mức này (m) thì không chia nữa.
    pub canh_nho_nhat: f32,   // mặc định 0.001
    /// Lượt kế tiếp mà làm số tam giác vượt mức này thì dừng trước lượt đó.
    pub tam_toi_da: usize,    // mặc định 1_500_000
}
impl Default for ThamSo { /* các số trên */ }

/// Bảng chia. Đỉnh 0..so_dinh_goc giữ nguyên chỉ số. Bảng còn dùng được khi vị trí đổi (tư thế) miễn `tam` gốc không đổi.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BangChia {
    pub so_dinh_goc: u32,
    /// Đỉnh mới thứ k (chỉ số so_dinh_goc + k) nằm trên cạnh nối hai đỉnh `cha[k]`; mỗi cha có chỉ số nhỏ hơn đỉnh con.
    pub cha: Vec<[u32; 2]>,
    /// Tam giác sau khi chia, giữ chiều quấn của tam giác gốc.
    pub tam: Vec<[u32; 3]>,
    /// `goc[i]` = tam giác gốc sinh ra `tam[i]`.
    pub goc: Vec<u32>,
    // trường riêng: tam giác gốc, bảng hàn đỉnh… (đủ để `dat_dinh` tính lại pháp tuyến đặt đỉnh)
}

/// Lập bảng từ hình hiện tại. `vi_tri`, `tam` là lưới gốc (đỉnh có thể bị tách ở đường may UV: hàn theo vị trí như `BangKe`).
pub fn lap_bang(vi_tri: &[Vec3], tam: &[[u32; 3]], ts: &ThamSo) -> BangChia;

impl BangChia {
    pub fn khong_chia(&self) -> bool;          // cha rỗng
    pub fn so_dinh(&self) -> usize;            // so_dinh_goc + cha.len()
    /// Tam giác gốc mà bảng này được lập cho (để bên gọi biết bảng còn đúng topology không).
    pub fn dung_cho(&self, tam: &[[u32; 3]]) -> bool;
    /// Vị trí + pháp tuyến tô bóng cho mọi đỉnh (gốc chép nguyên từng bit, rồi đỉnh mới theo thứ tự `cha`).
    /// `phap` = pháp tuyến tô bóng của lưới gốc. Gọi lại mỗi khi vị trí gốc đổi; không cấp phát nếu `ra_*` đủ chỗ.
    pub fn dat_dinh(&self, vi_tri: &[Vec3], phap: &[Vec3], ra_vi_tri: &mut Vec<Vec3>, ra_phap: &mut Vec<Vec3>);
    /// Thuộc tính khác (uv, trọng số da…): đỉnh gốc chép nguyên, đỉnh mới = `tron(cha0, cha1)`.
    pub fn noi_suy<T: Clone>(&self, goc: &[T], tron: impl Fn(&T, &T) -> T) -> Vec<T>;
}

/// Thước đo dùng chung với chế độ xem (dời từ `xuong-app/src/lech_phap_tuyen.rs`, giữ nguyên phép tính từng bit).
pub mod lech { pub struct BangKe; pub struct Tinh; /* y như bản trong app */ }
```

### Luật (bản 2, 18/12: thêm cạnh biên / cạnh cứng; bắt buộc, để hai bên cạnh tính ra cùng một điểm)
`ThamSo` thêm `pub goc_cung_do: f32` (mặc định 60.0). `BangChia` thêm `pub fn so_tam_goc(&self) -> usize`.
- Hàn đỉnh theo vị trí (lượng tử 1e-5 m như `BangKe`). Mọi quyết định chia đặt trên CẠNH ĐÃ HÀN.
- Phân loại cạnh đã hàn, làm lúc `lap_bang` trên lưới của từng lượt, ĐÓNG BĂNG trong bảng: BIÊN = số tam giác chung cạnh ≠ 2; CỨNG = 2 tam giác, góc pháp tuyến mặt > `goc_cung_do`; MỀM = còn lại. Đỉnh mới trên cạnh biên / cứng = trung điểm THẲNG (da và đồ là lưới riêng, mép hở giáp lưới khác: đẩy cong thì hở khe; nếp cứng: đẩy cong thì mặt phẳng bên cạnh bị phồng).
- Cạnh mềm (a, b), hai tam giác kề t1, t2: n_c = chuẩn hoá(n_t1 + n_t2); n̂a = chuẩn hoá(Σ A_f·n_f) trên các tam giác f quanh đỉnh hàn a thoả n_f · n_c > cos(goc_cung_do); n̂b tương tự; danh sách f đóng băng trong bảng. KHÔNG dùng pháp tuyến tô bóng để đặt đỉnh.
- Đỉnh mới trên cạnh mềm: `m = (a + b)/2 − [((b − a)·n̂a) n̂a + ((a − b)·n̂b) n̂b] / 8` (điểm giữa của đường cong bậc ba Hermite / PN-triangle). Pháp tuyến tô bóng của đỉnh mới = chuẩn hoá(phap[a] + phap[b]). Tổng bằng 0 hoặc không hữu hạn thì dùng trung điểm thẳng / pháp tuyến của cha.
- `dat_dinh`: đi theo từng lượt; tính pháp tuyến mặt × diện tích của lưới lượt đó từ vị trí hiện tại rồi đặt đỉnh mới của lượt; lượt sau dùng đỉnh lượt trước.
- Một lượt: tính e trên lưới hiện tại (đã đặt đỉnh cong của các lượt trước) → chọn tam giác có e > ngưỡng (e hữu hạn), cạnh dài nhất ≥ 2 × `canh_nho_nhat`, VÀ "chia thì hình có đổi" (ít nhất một trong ba điểm giữa lệch khỏi trung điểm thẳng hơn 1e-3 × độ dài cạnh đó) → đánh dấu 3 cạnh của chúng → đóng: tam giác có đúng 2 cạnh bị đánh dấu thì đánh dấu nốt cạnh thứ ba, lặp tới khi ổn định → tam giác 3 cạnh đánh dấu chia 4 (ba đỉnh giữa cạnh), tam giác 1 cạnh đánh dấu chia 2 (nối đỉnh giữa cạnh với đỉnh đối diện). Không tam giác nào được chọn thì dừng.
- Kết quả phải tất định (cùng đầu vào ⇒ cùng bảng từng bit), không phụ thuộc thứ tự băm.

### Bổ sung sau khi CN1 làm xong (bản 2.1, agent chính đã CHẤP NHẬN; chi tiết `CN1_xong.txt`)
- Thêm luật đóng: tam giác sinh từ phép chia 2 ở lượt trước mà lượt này có cạnh bị đánh dấu thì chia 4 (luật red-green chuẩn; giữ góc nhỏ nhất sau 3 lượt ≥ 17,85° thay vì 12,20°).
- e trong `lap_bang` tính bằng hàm riêng (cùng công thức với `lech::Tinh`, lệch bit cuối do thứ tự cộng). Đỉnh NaN / vô cực chỉ hàn với chính nó. Tam giác có chỉ số ngoài phạm vi hoặc hai đỉnh trùng sau khi hàn: giữ nguyên. Cạnh kề tam giác suy biến coi là CỨNG.
- `lech` chỉ có `BangKe`, `Tinh`, `SO_BAC`, `E_NHO`, `E_LON`; `bac`, `e_giua`, `goc_do`, `mau`, `chu_giai` ở lại app.
- Số đo (profile `thu`, 120.050 tam giác): mặc định 15° / 2 lượt `lap_bang` 31,8 ms, `dat_dinh` 0,16 ms; chia nặng 5° / 2 lượt 89,0 ms, `dat_dinh` 6,41 ms (vượt mục tiêu 5 ms; để vào lượt sửa gom: bỏ cấp phát mảng tạm mỗi lần gọi).
- Biết trước: lưới rất thưa (khối 20 mặt) thì luật lọc góc chỉ giữ 2–4 / 5 mặt quanh đỉnh, lệch bán kính 6,2 % (bản 1: 3,2 %); lưới nhân vật mịn nên không ảnh hưởng.

## 2. Nối vào app (chốt 18/12 sau khảo sát)
Khảo sát: app gắn da hoàn toàn ở CPU (không bật feature `gpu` của `xuong-ve`); mọi lưới tới cảnh là `LuoiDaTai { id, luoi: LuoiVe }` (`crates/xuong-app/src/canh_luoi.rs:11-14`) với vị trí + pháp tuyến ĐÃ TẠO DÁNG; cùng cấu trúc thì `ghi_dinh`, khác cấu trúc thì `IdLuoi` mới (`canh_luoi.rs:87-101`). Vì thế chia ở tầng hiển thị, không cần trọng số da hay morph.

### 2a. Giao diện (`xuong-bang`) — chữ ký chung cho hai agent
```rust
// kieu.rs, enum LenhXem: thêm
ChiaNho(bool),          // bật / tắt
ChiaNhoGoc(f32),        // ngưỡng góc, độ
ChiaNhoLuot(u8),        // số lượt
// kieu_xem.rs
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChiaNhoXem { pub goc_do: f32, pub so_luot: u8, pub so_tam: (usize, usize) /* trước, sau */ }
// XemGocNhin: thêm
pub chia_nho: Option<ChiaNhoXem>,   // None = đang tắt (mặc định)
// hằng dùng chung, pub ở kieu_xem.rs
pub const CHIA_NHO_GOC: (f32, f32, f32) = (2.0, 45.0, 15.0);   // min, max, mặc định (độ)
pub const CHIA_NHO_LUOT: (u8, u8, u8) = (1, 4, 2);
```
- Ô bật-tắt "Chia nhỏ" đứng ngay sau ô "Lệch pháp tuyến" (`goc_nhin.rs:75-83`). Khi bật: nút "Chỉnh chia nhỏ" mở popup (khuôn popup "Chỉnh đèn", `goc_nhin.rs:98-110`) có thanh "Ngưỡng góc" (độ, `thanh_keo::hang_thanh` + `DangSo::DO`), thanh "Số lượt" (nấc nguyên), và một dòng chữ "<trước> → <sau> tam giác". Dải không được tràn ở rộng 240 px (`tests/anh_sang.rs:50-65`).
- Lệnh xem không vào lịch sử hoàn tác, không lưu vào dự án.

### 2b. App (`xuong-app`)
- Tệp mới `src/chia_nho_canh.rs`: `pub struct ChiaCanh { pub bat: bool, pub ts: xuong_chia::ThamSo, … }`, khuôn theo `LptCanh` (`lech_phap_tuyen_canh.rs`).
  - `cap_nhat(nguon, bv)` gọi mỗi khung TRƯỚC `lpt.cap_nhat` trong `DuLieuCanh::cap_nhat` (`canh.rs:184-185`). `bat == false` ⇒ trả về ngay (lần đầu sau khi tắt: `bv.bo` mọi lưới con); không `collect`, không so đỉnh (cổng trễ `tests/tre.rs:71`).
  - Nguồn được chia: lưới DA của tầng GanDa (lưới 0; kể cả lưới đơn và phần 0 của thân mở từ tệp) + mọi lưới của tầng Vai. KHÔNG chia: mắt, răng, lợi, lưỡi, móng, lông mi, lông mày, lông mu, tóc. Nhận biết theo (tầng, chỉ số lưới) như `canh.rs` đang ghép `vat`, không theo tên.
  - Mỗi nguồn giữ: `id` nguồn, `BangChia`, `LuoiDaTai` của lưới con (`dong: true`, uv = `noi_suy` trung bình), bản chép vị trí nguồn để biết có đổi không. Lập lại bảng (`lap_bang` trên vị trí hiện tại) khi: `id` nguồn đổi, tham số đổi, vừa bật. Vị trí nguồn đổi mà `id` giữ nguyên ⇒ chỉ `dat_dinh` + `bv.ghi_dinh` (bảng giữ nguyên để hình không nhảy khi đang phát chuyển động). `khong_chia()` ⇒ dùng thẳng lưới nguồn, không tải lưới con.
  - `vat` thay thế = bản chép `self.vat` với `luoi` đổi ở các mục được chia (màu / vật liệu / `hien` lấy từ `self.vat` mỗi khung). `self.vat` KHÔNG đổi (nhiều test đọc thẳng trường này).
- `canh.rs`: `lpt.cap_nhat` nhận nguồn đã thay bằng lưới con khi Chia nhỏ bật (để chế độ Lệch pháp tuyến tô màu LƯỚI ĐÃ CHIA: người dùng nhìn thấy độ lệch giảm); `canh()` (`canh.rs:264`): `lpt` bật ⇒ `lpt.vat`; không thì chia bật ⇒ `chia.vat`; không thì `vat`.
- `ung_dung_lenh.rs:63-90`: ba nhánh lệnh mới (kẹp giá trị theo hằng `CHIA_NHO_*`). `ung_dung_xem.rs:63-66`: điền `goc_nhin.chia_nho` (kèm tổng số tam giác trước → sau của các lưới được chia).
- `lech_phap_tuyen.rs`: `BangKe`, `Tinh` thành `pub use xuong_chia::lech::{BangKe, Tinh};` (bỏ bản chép; phần `bac`, `mau`, `chu_giai`… giữ nguyên).
- Test mới `tests/chia_nho.rs`: tắt ⇒ `canh().vat` y như cũ và bộ vẽ giả không nhận lưới mới; bật ⇒ lưới da có nhiều tam giác hơn, `u.canh.vat` không đổi; đổi ngưỡng ⇒ lập lại; tắt lại ⇒ lưới con bị `bo` hết; bật cùng Lệch pháp tuyến ⇒ số tam giác tô màu = số tam giác sau chia.

## Chia tệp
| Lượt | Agent | Tệp |
|---|---|---|
| 1 | CN1 (thuật toán) | `crates/xuong-chia/**` (mới) |
| 2 | CN-gd (giao diện) | `crates/xuong-bang/src/{kieu.rs, kieu_xem.rs, goc_nhin.rs, gia.rs}`, `crates/xuong-bang/tests/**` (thêm test, sửa chỗ gãy) |
| 2 | CN-app (nối app) | `crates/xuong-app/src/{chia_nho_canh.rs (mới), canh.rs, lib.rs (1 dòng), ung_dung_lenh.rs, ung_dung_xem.rs, lech_phap_tuyen.rs}`, `crates/xuong-app/tests/chia_nho.rs` (mới) |
| — | agent chính | dòng phụ thuộc `xuong-chia`, `xuong-anh-sang` trong `crates/xuong-app/Cargo.toml` |
