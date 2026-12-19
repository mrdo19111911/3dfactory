# Hợp đồng: Chia nhỏ vào tệp xuất + tự lập lại vùng chia (đợt 1812d, 2026-12-18)

Khảo sát gốc: `ke_hoach/bao_cao/dot_1812d/ks_xuat.txt` (đọc mục 1, 2, 5, 6, 8). Hợp đồng chia nhỏ gốc: `ke_hoach/bao_cao/chia_nho/GIAO_DIEN.md`.
Tệp này THẮNG khảo sát ở những chỗ khác nhau (nhất là X-1 và X-7).

## Điều đã chốt
- **X-1 Chỗ đặt mã**: mọi mã mới nằm trong `crates/xuong-app` (`src/ghep/chia_*.rs`). KHÔNG sửa crate `xuong-xuat`, `xuong-vrm`, `xuong-kieu`, `xuong-chia` (không đổi chữ ký công khai nào của chúng), không thêm cổng vào `kiem/**`.
- **X-2 Lỗi**: `String` (như `xuat_byte_voi`).
- **X-3 Thuộc tính đỉnh mới**: vị trí = `BangChia::dat_dinh` (cong trên cạnh mềm); pháp tuyến = của `dat_dinh` (chỉ khi `nv.phap` là `Some`); UV = `noi_suy` trung bình hai cha; trọng số xương = trung bình hai hàng cha theo hợp xương, sắp giảm dần, giữ tối đa K của da gốc, Σw = 1; morph = "cách B": delta của đỉnh mới = `dat_dinh(đỉnh nghỉ + delta)` − `dat_dinh(đỉnh nghỉ)`, bỏ delta có độ dài < 1e-7 m, giữ thưa và chỉ số tăng ngặt.
- **X-4 Vị trí trong đường xuất**: trong closure luồng nền, trên nhân vật cuối (sau `an_da`, nâng, phóng), NGAY TRƯỚC `xuat_byte_voi`. GLB và VRM đều nhận. CLI, plugin công cụ, test cũ không truyền tham số ⇒ không đổi.
- **X-5 Bật theo gì** (tạm chốt, có thể đổi sau khi người dùng trả lời): theo ô "Chia nhỏ" đang bật ở dải Góc nhìn, cùng Ngưỡng góc và Số lượt. Thông báo xuất thêm "chia nhỏ: A → B tam giác"; nếu B > 300.000 thêm "(tệp nặng)".
- **X-6 Ca TẮT**: tệp xuất trùng TỪNG BYTE với hiện nay (test băm cố định ghi TRƯỚC khi sửa).
- **X-7 Tự lập lại vùng chia** (khác khảo sát 6.3): "dấu nghỉ" KHÔNG lấy từ `the_he` của tầng Mat (chớp mắt tự nhiên làm tầng Mat bẩn liên tục). Dấu nghỉ = băm (FNV-1a 64) các trường của `DuAn` quyết định HÌNH NGHỈ của da và vải: thanh dáng người và thanh mặt / biểu cảm / nút gạt do người dùng đặt. KHÔNG gồm tư thế, clip, giây, màu, tóc, và KHÔNG gồm phần mắt sống ghi đè (`phu_mat_song`).
  - Lập lại khi dấu nghỉ khác dấu lúc lập VÀ dấu đã đứng yên ≥ `CHIA_NHO_YEN_KHUNG = 12` khung VÀ không bị hoãn.
  - **Hoãn** (áp cho MỌI lần lập bảng, kể cả lần đầu bật và khi id lưới đổi): đang kéo (`lich_su.dang_keo()`) hoặc đang giữa một lần chớp mắt (trọng số chớp đã gửi khác 0). Trong lúc hoãn: giữ bảng cũ nếu có (vẫn `dat_dinh` mỗi khung), chưa có bảng thì vẽ lưới gốc. Mục đích: cùng nhân vật thì cùng bảng, không phụ thuộc lúc bấm.
  - Chỉ phát clip / đổi tư thế: KHÔNG lập lại (như nay). Mặc / cởi đồ: id đổi ⇒ lập lại (như nay).
  - Không dùng đồng hồ tường (đếm khung) để test được.

## Chữ ký

```rust
// crates/xuong-app/src/ghep/chia_xuat.rs   (agent X12; khung đã có, trả nguyên nv)
pub struct ThongKeChia { pub dinh: (usize, usize), pub tam: (usize, usize) }   // (trước, sau)
pub fn chia_nhan_vat(nv: &NhanVat, ts: &xuong_chia::ThamSo) -> Result<(NhanVat, ThongKeChia), String>;
//  Nguồn chia: mọi nhóm LoaiBe::Da gộp MỘT nguồn; mỗi nhóm LoaiBe vải MỘT nguồn (dải đỉnh riêng); nhóm khác nguyên văn.
//  Mỗi nguồn: lap_bang trên lát đỉnh + tam giác của nó (chỉ số dịch về 0) → ráp lại dinh / phap / uv / da / hinh / tam / nhom.
//  Đỉnh cũ giữ nguyên chỉ số và từng bit; đỉnh mới nối vào CUỐI mảng đỉnh. Khoảng tam giác của nhóm đếm lại. `nv.kiem()` phải Ok.
//  Không nguồn nào sinh đỉnh mới ⇒ trả `nv.clone()` (== nv).

// crates/xuong-app/src/ghep/chia_da.rs     (agent X12)
pub fn noi_suy_da(bang: &xuong_chia::BangChia, da: &Da, k_toi_da: usize) -> Da;      // số hàng = bang.so_dinh()

// crates/xuong-app/src/ghep/chia_hinh.rs   (agent X12)
pub fn noi_suy_hinh(bang: &xuong_chia::BangChia, dinh_nghi: &[Vec3], h: &Hinh) -> Hinh;

// crates/xuong-app/src/ghep/xuat.rs        (agent X3)
pub struct CachXuat { pub dang, pub cho_de, pub k, pub chia: Option<xuong_chia::ThamSo> }   // bỏ derive Eq; Default: chia = None
pub fn xuat_byte_voi_chia(dang: &str, nv: &NhanVat, cd: &[ChuyenDong], them: Option<&ThemVrm>, k: u8,
                          chia: Option<&xuong_chia::ThamSo>) -> Result<(KetQuaXuat, Option<ThongKeChia>), String>;
//  chia = None ⇒ gọi thẳng `xuat_byte_voi` (byte như cũ), thống kê None. `xuat_byte_voi` GIỮ nguyên chữ ký.

// crates/xuong-app/src/chia_nho_canh.rs    (agent X4)
pub(crate) struct DauHieuNghi { pub nghi: u64, pub hoan: bool }
impl ChiaCanh { pub(crate) fn dat_dau_hieu(&mut self, d: DauHieuNghi); }   // gọi mỗi khung TRƯỚC `canh.cap_nhat` (ung_dung_vo.rs)
//  `DuLieuCanh::cap_nhat` và `ChiaCanh::cap_nhat` GIỮ nguyên chữ ký; `canh.rs` (298 dòng) không cần sửa.
```

## Chia tệp (không hai agent chung tệp)
| Agent | Tệp được sửa |
|---|---|
| X12 | `crates/xuong-app/src/ghep/{chia_xuat.rs, chia_da.rs, chia_hinh.rs}`; test mới `crates/xuong-app/tests/{chia_xuat.rs, chia_da_hinh.rs}` |
| X3 | `crates/xuong-app/src/ghep/{xuat.rs, xuat_moi.rs}`, `crates/xuong-app/src/{ung_dung_xuat.rs, ung_dung_xuat_nen.rs}`; test mới `crates/xuong-app/tests/chia_nho_xuat.rs` |
| X4 | `crates/xuong-app/src/{chia_nho_canh.rs, ung_dung_vo.rs, ung_dung_mat_song.rs}`, tệp mới `crates/xuong-app/src/chia_nho_dau.rs` (+1 dòng `mod` ở `lib.rs`); test mới `crates/xuong-app/tests/chia_nho_lap_lai.rs` |
`crates/xuong-app/src/ghep/mod.rs` đã có ba dòng `pub mod chia_*` (agent chính thêm): không ai sửa nữa.

## Test tiêu chí
Theo `ks_xuat.txt` mục 8.4 (X1 + X2 → X12; X3; X4), cộng:
- X12: số tam giác của tệp xuất ở hình nghỉ, biểu cảm 0 == `so_tam` mà `ChiaCanh` báo cho cùng nhân vật và cùng `ThamSo` (đường hiển thị và đường xuất phải chia giống nhau).
- X4: (g) bật Chia nhỏ đúng lúc đang chớp ⇒ bảng chỉ lập sau khi chớp xong, và giống từng tam giác với bảng lập lúc không chớp; (h) chớp mắt lặp lại 10 lần ⇒ 0 lần lập lại.
- Mọi test cũ của `crates/xuong-app/tests/chia_nho.rs` qua NGUYÊN, không sửa kỳ vọng.
