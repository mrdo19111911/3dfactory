# 04 — Miền MẶT (mã MAT)
> **Bản gộp 2026-12-10:** đã sửa theo `KIEN_TRUC.md` (file đó thắng khi khác). Đợt toàn cục + trạng thái: `CHECKLIST.md`. Câu hỏi: `CAU_HOI.md`.

## 1. Mục đích
Biến lưới đầu của nhân vật (đã kéo thanh hình dáng) thành một khuôn mặt điều khiển được bằng **52 núm ARKit**, ở hai mức:
- **Mức game**: 52 nút gạt hình dáng (blendshape) tên đúng ARKit + xương hàm, hai mắt, lưỡi. Đi theo dáng mặt.
- **Mức phim**: 150–200 xương mặt (83 xương rigify làm gốc + lớp môi, mí, má, mũi, mày) lái bởi 52 núm, cộng hình sửa.
Kèm: lưới riêng mắt/răng/lưỡi/lợi có xương riêng, nhìn theo + chớp tự động, khẩu hình từ âm vị, trọng số nếp nhăn,
và luật chặn lỗi cũ B1 (môi dưới méo khi cúi đầu). Bản Python `bo_xuong/arkit.py` (37/52 núm) là đáp án đối chiếu.

## 2. Cây crate / module (mỗi file một dòng trách nhiệm)
```
crates/xuong-mat/            lõi miền: interface, bảng ARKit, trộn, nướng
  lib.rs           chỉ `pub mod`
  kieu.rs          NutArkit, TrongNut, VungTen, trait VungMat, XuongMat, HinhSua, BangLai, LoiMat (KhopDinh, Hinh, Da, NhomLuoi lấy từ xuong-kieu)
  gia.rs           đầu giả ~2 000 đỉnh (cầu da + khe miệng + 2 cầu mắt), 3 hình L3 giả, 12 xương giả
  bang_arkit.rs    52 tên đúng thứ tự ARKit, cặp đối xứng, đặc tả vùng/hướng/kiểu (port _arkit_bang.py)
  cong_thuc.rs     công thức lái ngay: núm → hình L3 / khối cứng (port _arkit_cong_thuc.py)
  ap.rs            áp hình + khối cứng lên lưới (port _arkit_ap.py)
  kha_nang.rs      báo cáo núm nào lái được và bằng gì
  bien_do.rs       bảng ngưỡng biên độ/khe từng núm (dùng cho test, mục 5)
  doi_xung.rs      bảng cặp đỉnh gương + đo lệch trái/phải
  tron.rs          TrongNut → tư thế xương mặt + trọng số hình sửa → lưới (gọi các VungMat)
  nuong.rs         nướng rig phim thành 52 nút gạt mức game
  vrm_preset.rs    bảng ARKit → 18 preset VRM 1.0 (MAT-7.4)
crates/xuong-mat-hinh/       toán tử hình học dùng chung (không biết gì về ARKit)
  trac_dia.rs      khoảng cách trắc địa (Dijkstra trên cạnh) + mặt nạ Gauss
  khung_dinh.rs    khung tiếp tuyến–pháp tuyến từng đỉnh
  truot.rs         trượt mảng da theo tiếp tuyến;  phong.rs  đẩy theo pháp tuyến (phồng má)
  xoay.rs          quay mảng da quanh trục (cuộn môi);  khep.rs  ràng buộc khép (mí/môi chạm, khe ≤ ngưỡng)
  chuyen_dang.rs   chuyển delta L3 từ mặt gốc sang mặt đã đổi dáng (theo khung đỉnh) rồi khép lại
crates/xuong-mat-xuong/      bộ xương mặt mức phim
  rigify.rs        83 xương rigify từ khớp tổ hợp đỉnh + nhóm trọng số; cây cha–con suy từ tên
  duong.rs         đường trên bề mặt: bờ mí, nếp mí, viền môi ngoài/trong, rãnh mũi–má, cung mày
  lop.rs           bảng lớp thêm: vùng → số xương, đường đặt (mục 3)
  rai.rs           rải xương đều theo đường, ghi mỗi xương thành tổ hợp đỉnh (đi theo dáng)
  trong_so.rs      trọng số Gauss trắc địa + trộn với trọng số rigify + chuẩn hoá
  cat.rs           cắt còn ≤ 8 ảnh hưởng/đỉnh, chuẩn hoá lại, báo mất mát
  cay.rs           cây cha–con: mọi xương mặt dưới `head`; môi dưới/cằm/răng dưới/lưỡi dưới `ham`
crates/xuong-mat-vung/       8 vùng, mỗi vùng một file cài trait VungMat
  chung.rs  may.rs  mi.rs  nhan_cau.rs  mui.rs  ma.rs  moi.rs  ham.rs  luoi.rs
crates/xuong-mat-khop/       khớp bảng lái và hình sửa
  khop_l3.rs       giải tư thế xương sát nhất với hình L3 (bình phương tối thiểu, 6 bậc/xương)
  sua.rs           phần dư → hình sửa lưu trong khung đỉnh (đi theo dáng)
  phoi_hop.rs      hình sửa phối hợp (kích hoạt = tích trọng số 2 núm)
crates/xuong-mat-tach/       lưới riêng
  tach.rs          tách mắt/răng/lưỡi/lợi khỏi da theo nhóm trọng số + vật liệu + thành phần liên thông
  loc.rs           lọc đỉnh lạc của nhóm (vd 18 đỉnh `DEF-tongue` ở lợi trên) theo luật liên thông
  xuong_phu.rs     xương riêng: mat.L/R, rang_tren (con head), rang_duoi + luoi.0–4 (con ham)
crates/xuong-mat-song/       chuyển động tự động
  nhin_theo.rs     điểm nhìn → góc nhãn cầu (kẹp) → eyeLook*, mí đi theo
  chop.rs          chớp tự động (seed cố định) + chớp khi liếc lớn;  liec.rs  liếc nhỏ (saccade)
  am_vi.rs         bảng âm vị → 15 viseme;  viseme.rs  viseme → TrongNut;  dong_phat.rs  đồng phát âm
crates/xuong-mat-nep/        nếp nhăn
  vung_nep.rs      8 vùng nếp (trán ngang, giữa mày, đuôi mắt L/R, sống mũi, rãnh mũi–má L/R, cằm)
  trong_so_nep.rs  TrongNut → độ đậm 8 vùng;  nen_canh.rs  độ nén cạnh của lưới biến dạng → độ đậm tự động
```
Mỗi crate có `kieu.rs` + `gia.rs` riêng cho phần công khai của nó (chỉ dùng kiểu của `xuong-mat::kieu` + `xuong-kieu`).

## 3. Interface (Rust, hệ glTF: mét, y lên, mặt +z; "Left" = trái NHÂN VẬT = +x)
```rust
#[repr(u8)] pub enum NutArkit { EyeBlinkLeft = 0, /* … 52 biến thể đúng thứ tự ARKit … */ TongueOut = 51 }
pub type TrongNut = [f32; 52];                                  // 0..1
pub enum VungTen { May, Mi, NhanCau, Mui, Ma, Moi, Ham, Luoi }
pub enum Muc { Game, Phim }
pub struct XuongMat { pub ten: String, pub cha: u16, pub dau: KhopDinh, pub duoi: KhopDinh } // KhopDinh: CSR đỉnh→trọng số (LÕI) = xuong_kieu::KhopDinh (LOI-1.8)
pub struct HinhSua { pub ten: String, pub kich: Vec<(NutArkit, f32)>, pub hinh: HinhKhung }    // kích = tích các trọng số
pub struct HinhKhung { pub chi_so: Vec<u32>, pub delta_khung: Vec<[f32; 3]> }                    // delta trong khung đỉnh
pub struct VaoVung<'a> { pub luoi: &'a Luoi, pub nen_goc: &'a [Vec3], pub l3: &'a [Hinh],
                          pub nhom: &'a NhomTrongSo, pub khop: &'a KhopRigify, pub muc: Muc }
pub struct RaVung { pub xuong: Vec<XuongMat>, pub da: Da, pub bang: BangLai, pub sua: Vec<HinhSua> }
pub struct BangLai { pub dong: Vec<(NutArkit, u16 /*xương*/, Trs /*ở trọng số 1*/)> }      // tư thế = Σ trọng×Trs (log-quat)
pub trait VungMat {
    fn ten(&self) -> VungTen;
    fn nut(&self) -> &'static [NutArkit];                        // núm vùng này nhận
    fn dung(&self, vao: &VaoVung) -> Result<RaVung, LoiMat>;      // xương + trọng số + bảng lái + hình sửa
    fn lai(&self, ra: &RaVung, w: &TrongNut, tu_the: &mut [Trs]); // núm → tư thế xương vùng
    fn theo(&self) -> &'static [(&'static str, &'static str, f32)]; // xương theo xương (vd mí theo mắt 0,25)
}
pub fn tron(vung: &[&dyn VungMat], ra: &[RaVung], w: &TrongNut, nen: &[Vec3], out: &mut [Vec3]); // < 1,5 ms
pub fn nuong(vung: &[&dyn VungMat], ra: &[RaVung], nen: &[Vec3]) -> [Hinh; 52];
pub fn nhin_theo(diem: Vec3, mat_l: &Trs, mat_r: &Trs) -> [f32; 8];            // 8 núm eyeLook*
pub fn chop(t: f32, seed: u64, w: &mut TrongNut);
pub fn viseme(am_vi: &[(AmVi, f32, f32)], fps: f32) -> Vec<TrongNut>;
pub fn nep(w: &TrongNut, nen_canh: Option<&[f32]>) -> [f32; 8];
```
**Dữ liệu giả (`gia.rs`)**: đầu cầu r = 9 cm ~2 000 đỉnh, khe miệng 50 mm, 2 cầu mắt r = 12 mm, 3 hình L3 giả
(UprLidDnLeft/Right, SmileLeft) đặt đối xứng; 12 xương giả (head, ham, mat.L/R, 8 môi); mọi vùng chạy độc lập trên đầu giả.
**Lớp xương mức phim** (đích 170 ± 20): mày 2 hàng + giữa mày 20, trán 12, mí trên 9 bờ + 5 nếp ×2 = 28, mí dưới 9 + 3 ×2
= 24, nhãn cầu/đồng tử 4, má + rãnh mũi–má 20, mũi 11, môi vòng ngoài 16 + vòng trong 16 + 2 khoé = 34, hàm/cằm/viền 12,
lưỡi 5 + răng 2, cổ/yết hầu 4, tai 2. 83 xương rigify giữ nguyên tên và vị trí; xương mới tên `<vung>.<hàng>.<L|R>.<số>`.

## 4. Phụ thuộc vào / ra
- **Vào**: LOI (`xuong-kieu`: Vec3, Quat, Trs, BoKhung, Da CSR, Hinh, Luoi, KhopDinh, HoatAnh); NGUON (L3 33 hình,
  93 nhóm trọng số đầu KHÔNG gộp vào `head`, khớp rigify dạng tổ hợp đỉnh, 48 mốc mặt, vật liệu từng mặt, đã đổi trục).
- **Ra**: xương mặt + da mặt + 52 Hinh + hình sửa → DA (ghép vào da thân), XEM, XUAT; TrongNut theo thời gian → DONG/GD;
  độ đậm 8 vùng nếp → XEM/XUAT; tập đỉnh bờ mí → TOC (lông mi bám).

## 5. Checklist
Lệnh test chung: `cargo test -p <crate>`; đo: `cargo run --release -p xuong-mat --example do_mat -- --ra do.json`.
"5 dáng thử" = mặt gốc, Eyes big ±1, Eyes round +1, Lips full +1 (thanh L2). "Combo 20" = danh sách trong `bien_do.rs`.

| ID | việc | tiêu chuẩn pass | file sở hữu | phụ thuộc | cỡ | trạng thái |
|---|---|---|---|---|---|---|
| MAT-0.0 | Khảo sát + lái ngay 37 núm bằng Python | `pytest bo_xuong/tests/test_arkit.py` 7/7 | `bo_xuong/arkit.py`, `_arkit_*.py` | — | M | xong |
| MAT-0.1 | Interface `kieu.rs` + `gia.rs` của xuong-mat (lib.rs khai cả vrm_preset) | `cargo test -p xuong-mat` biên dịch, test giả: 52 tên đúng thứ tự ARKit, tron() trên đầu giả chạy | `xuong-mat/{lib,kieu,gia}.rs` | LOI-1.1 | S | chưa |
| MAT-0.2 | Khung 7 crate con (hinh, xuong, vung, khop, tach, song, nep): Cargo.toml, lib/kieu/gia chạy được | `cargo test -p <crate>` xanh cho cả 8 crate MAT (không chạy --workspace) | `xuong-mat-*/src/{lib,kieu,gia}.rs`, Cargo.toml các crate | 0.1 | S | chưa |
| MAT-0.3 | Python sinh golden: 37 núm × giá trị {0,5; 1} trên 5 dáng thử | `xuong/vang/mat/vang_mat.npz` có 37×2×5 lưới; chạy lại trùng bit | `xuong/vang_py/sinh_mat.py`, `xuong/vang/mat/vang_mat.npz` (không ghi vào bo_xuong) | MAT-0.0, GHEP-0.3, LOI-3.2 | S | chưa |
| MAT-1.1 | Bảng 52 núm + đối xứng + đặc tả | 52 tên khớp `_arkit_bang.TEN` từng ký tự; 20 cặp L/R; hướng = Python (đã đổi trục) lệch < 1e-6 | `bang_arkit.rs` | 0.1 | S | chưa |
| MAT-1.2 | Công thức lái ngay + áp | 37 núm: lệch golden < 1e-6 m (max) ở cả 5 dáng thử | `cong_thuc.rs`, `ap.rs` | 1.1, 0.3, NGUON-7.1 | M | chưa |
| MAT-1.3 | Báo cáo khả năng | ra đúng 37 "ngay"/8 "can_xuong"/7 "can_xuong_va_sua_hinh" như Python trên dữ liệu thật; 0/52 khi thiếu thư mục gốc | `kha_nang.rs` | 1.2 | S | chưa |
| MAT-1.4 | Cặp đỉnh gương + đo đối xứng | lưới nghỉ: ≥ 98 % đỉnh mặt có cặp lệch < 0,5 mm; hàm đo trả p95/max mm; đầu giả lệch 0 | `doi_xung.rs` | 0.1 | S | chưa |
| MAT-1.5 | Bảng ngưỡng biên độ từng núm + combo 20 | đủ 52 dòng (xem cuối bảng) | `bien_do.rs` | 1.1 | S | chưa |
| MAT-2.1 | Trắc địa + mặt nạ Gauss | lưới cầu giả: sai số so với cung lớn < 3 %; 15 k đỉnh < 20 ms | `trac_dia.rs` | 0.2 | S | chưa |
| MAT-2.2 | Khung đỉnh | khung trực chuẩn (lệch < 1e-5); quay cả lưới 37° thì delta khung không đổi (< 1e-6) | `khung_dinh.rs` | 0.2 | S | chưa |
| MAT-2.3 | Toán tử trượt / phồng / xoay | mảng giả: trượt dời đúng ±1 %, ngoài mặt nạ 0; phồng 5 mm theo pháp tuyến ±0,1 mm; xoay giữ khoảng cách tới trục ±0,05 mm | `truot.rs`, `phong.rs`, `xoay.rs` | 2.1, 2.2 | M | chưa |
| MAT-2.4 | Ràng buộc khép | đầu giả: khe mí 8 mm → ≤ 0,2 mm, không đỉnh nào xuyên qua mí đối diện > 0,05 mm | `khep.rs` | 2.2 | M | chưa |
| MAT-2.5 | Chuyển dáng L3 | eyeBlink=1 ở 5 dáng thử: khe mắt ≤ 0,3 mm (Python hiện: hở 2,5 / đè 2,4 mm); mặt gốc lệch L3 < 0,05 mm | `chuyen_dang.rs` | 2.2, 2.4, 1.2 | M | chưa |
| MAT-3.1 | Tách lưới riêng | ra 4 mảnh mắt (514+209 ×2), răng trên, răng dưới, lưỡi, lợi+túi miệng, da; tổng đỉnh = 36 030 (không mất/nhân đỉnh), bảng ánh xạ chỉ số ngược trùng 100 % | `tach.rs` | NGUON-7.1 | M | chưa |
| MAT-3.2 | Lọc đỉnh lạc nhóm | `DEF-tongue`: bỏ ~18 đỉnh không liên thông với khối lưỡi; mọi nhóm mặt còn 1 thành phần chính ≥ 95 % trọng số | `loc.rs` | 3.1 | S | chưa |
| MAT-3.3 | Xương riêng mắt/răng/lưỡi | tâm mat.L/R cách tâm cầu mắt ≤ 0,5 mm; quay mắt 35°: bán kính cầu giữ ±0,01 mm; răng dưới + lưỡi đi cứng theo ham (lệch 0) | `xuong_phu.rs` | 3.1 | M | chưa |
| MAT-4.1 | 83 xương rigify | đủ 83 xương, vị trí = khớp Python < 1e-6 m; mọi xương mặt có cha, gốc là `head`; nhóm xương cằm/hàm (`chin.*`, `jaw.*.001`, `cheek.B.*`, `moi.trong`) có cha `jaw` thay vì `head`; MAT-4.1 MỞ LẠI, chấm lại (quyết định 2026-12-11, người dùng qua điều phối: 'theo đề nghị của bạn cả các câu, nếu k biết làm thì hỏi codex'; chi tiết codex_tu_van.md mục A1); nhóm xương cằm/hàm = CÂY CON jaw (ngoại lệ: `cheek.B.*.001` giữ cha `head`, vì ép sang jaw thì MAT-4.4 tệ nhất 28,99 %) (quyết 2026-12-11 lần 2, người dùng) | `rigify.rs`, `cay.rs` | NGUON-7.1 | M | chưa |
| MAT-4.2 | Đường trên bề mặt | 7 đường mỗi bên + viền môi; mỗi đường nằm trên da (cách < 0,1 mm), đi qua mốc 48 điểm ±1 mm | `duong.rs` | 2.1, NGUON-7.1 | M | chưa |
| MAT-4.3 | Rải lớp xương mới | tổng 150–200 xương; khoảng cách đều ±15 % trên mỗi đường; đổi dáng Eyes big +1 thì xương bờ mí vẫn trên da < 0,2 mm | `lop.rs`, `rai.rs` | 4.1, 4.2 | M | chưa |
| MAT-4.4 | Trọng số + cắt 8 ảnh hưởng + mặt nạ vùng mặt: trong mặt nạ chỉ head + xương mặt (không neck), dải chuyển tiếp dưới cằm ≥ 15 mm dưới môi dưới (luật B1; trước gửi DA, nay MAT tự làm) | tổng = 1 ± 1e-5; ≤ 8 ảnh hưởng; mất trọng số trung bình < 1 %, tệ nhất < 15 % (hiện cắt 4: 2 %/57 %); 0 đỉnh da mặt có trọng số cổ | `trong_so.rs`, `cat.rs` | 4.3 | M | chưa |
| MAT-5.1 | Vùng mày | browDown/InnerUp/OuterUp: biên độ ≥ ngưỡng, đối xứng p95 ≤ 0,1 mm, rò ngoài vùng ≤ 0,05 mm | `may.rs` | 4.4, 1.5 | M | chưa |
| MAT-5.2 | Vùng mí | blink/squint/wide: khe mắt blink ≤ 0,3 mm; mí không xuyên nhãn cầu (khoảng cách ≥ 0,2 mm; đỉnh 0–0,2 mm ở nghỉ không lún thêm; không chấm đỉnh lót lún sẵn trong nhãn cầu ở lưới nghỉ) ở mọi giá trị và mọi hướng nhìn; da–da mới ≤ 0,1 mm trên da nhìn thấy (bỏ tam giác lót khuất: cả 3 đỉnh lún sẵn); GHI TỒN da–da sâu nhất 0,285 mm (29/252 ca > 0,1 mm) theo quyết định người dùng 2026-12-10, vì kiểm độc lập đã tái lập đúng số này (đỉnh tồn lún thêm 0,338 mm so ngưỡng 0,001 không nằm trong quyết định 2026-12-10; nay quyết riêng: 2 đỉnh/bên đó GHI TỒN lưới nguồn, không thêm vòng sửa; khe blink khi nhìn lên (blink 1 + lookUp 1: 1,68 mm) chỉ ghi số, không thêm tiêu chí; mọi xuyên chỉ đếm cặp THÊM so lưới nghỉ, sâu > 0,1 mm (quyết định 2026-12-11, người dùng qua điều phối: 'theo đề nghị của bạn cả các câu, nếu k biết làm thì hỏi codex'; chi tiết codex_tu_van.md mục A6 h, A2, A3)) | `mi.rs` | 4.4, 3.3 | M | chưa |
| MAT-5.3 | Vùng nhãn cầu | 8 eyeLook*: góc đúng ±0,5° (lên 25, xuống 30, ngang 35); mí trên theo nhìn xuống ≥ 40 % góc | `nhan_cau.rs` | 3.3 | S | chưa |
| MAT-5.4 | Vùng mũi | noseSneer L/R ≥ 2,5 mm cánh mũi; đối xứng p95 ≤ 0,1 mm | `mui.rs` | 4.4 | S | chưa |
| MAT-5.5 | Vùng má | cheekSquint, cheekPuff (phồng ≥ 5 mm, môi mím), dimple, stretch: biên độ theo `bien_do.rs`; "môi mím" của cheekPuff = môi đứng yên (không dời); lúm (dimple) đo theo PHÁP TUYẾN cục bộ (nhất quán với cheekPuff): số người kiểm 1,93 mm hiện trượt ý lúm, biên bản 5.5 chấm lại ở lượt kiểm sau (quyết 2026-12-11 lần 2, người dùng) | `ma.rs` | 4.4, 2.3 | M | chưa |
| MAT-5.6 | Vùng môi | 15 núm mouth* (trừ Smile/Frown dùng chung khoé) gồm Roll/Press/Funnel/Close/Shrug/Left/Right: mỗi núm đạt ngưỡng; 0 xuyên môi trên–dưới > 0,1 mm (xuyên THÊM so lưới nghỉ, sâu > 0,1 mm, không phép miễn; 583 cặp có sẵn ghi tồn lưới nguồn; mốc so = lưới nghỉ + jawOpen MỘT MÌNH ở cùng w: cặp xuyên do jawOpen một mình (0,005–0,03) tính cho MAT-5.7, không phạt 5.6) (quyết định 2026-12-11, người dùng qua điều phối: 'theo đề nghị của bạn cả các câu, nếu k biết làm thì hỏi codex'; chi tiết codex_tu_van.md mục A2, A3); khe Press ≤ 0,3 mm (nới từ 0,1 theo quyết định người dùng 2026-12-10; Close ≤ 0,5 mm giữ, chấm ở Close = 1 với jawOpen ≥ 0,05; ở jawOpen = 0 là khe nghỉ 1,108 mm, Close không có việc phải làm), chấm theo cột 1 mm, GIỮ luật bỏ cột nằm trong vùng lưới nghỉ cài răng lược (bán kính bỏ R = 0,02 × rộng miệng; số mọi-cột chỉ báo như chẩn đoán) (quyết định 2026-12-11, người dùng qua điều phối: 'theo đề nghị của bạn cả các câu, nếu k biết làm thì hỏi codex'; chi tiết codex_tu_van.md mục A2); Roll giảm ≥ 60 % diện tích "môi đỏ" = phần môi đỏ nhìn thấy lúc nghỉ (z-buffer nhìn thẳng); giới hạn đã biết, không tính trượt: 14 núm môi cùng w = 1 tự xuyên ~1,4 mm; vùng môi chấm ở cấu hình CÓ RĂNG (`nap_ham`, góc hàm thật); "0 xuyên thêm > 0,1 mm" áp ở MỌI w (kể cả w nhỏ) cho núm đơn và các tổ hợp Close × jaw, Press × jaw, Press × Close; tổ hợp ngẫu nhiên 2–4 núm ngoài danh sách: chỉ in số, không chấm; Roll chấm bằng bộ đo diện tích `BoDo` (định nghĩa môi đỏ đã chốt 2026-12-10), một thước duy nhất cho 5.6 và 7.2 (quyết 2026-12-11 lần 2, người dùng) | `moi.rs` | 4.4, 2.3, 2.4 | L | chưa |
| MAT-5.7 | Vùng hàm | jawOpen: khe răng cửa 22–30 mm (đo = khoảng cách ĐỨNG giữa hai mép răng cửa tương ứng trong hệ đầu, hiện 26,0; khoảng 3D gần nhất 17,2 chỉ để kiểm khoảng hở), tâm quay ở lồi cầu ±3 mm (mốc danh định Beyron 13 mm; dải 10–15 mm chỉ để thử độ nhạy); jawForward 6 mm; jawLeft/Right 7°; giới hạn cứng 25°; giãn cạnh da: ca CÓ há hàm (jawOpen một mình) ≤ 5×, ca không há hàm (jawLeft/Right/Forward một mình) ≤ 2× (người dùng 2026-12-11, qua điều phối: 'há hàm, thì ngưỡng là 5 lần cơ. vì thực tiễn mà'); tiếp xúc hàm–môi (xuyên THÊM sâu > 0,1 mm, kể cả cặp do jawOpen một mình 0,005–0,03) sửa bằng code chung, mượt theo độ mở, KHÔNG sửa lưới nghỉ (quyết định 2026-12-11, người dùng qua điều phối: 'theo đề nghị của bạn cả các câu, nếu k biết làm thì hỏi codex'; chi tiết codex_tu_van.md mục A2, A6 e3, e4); "tiếp xúc hàm–môi" GỒM jawLeft/Right/Forward; "mượt theo độ mở" = C1 (đạo hàm liên tục); độ ép dẹt khoé của Close = 1 không có ngưỡng số: ghi số (dày dải khoé trước/sau), chờ người dùng xem bằng mắt trong app, không chặn (quyết 2026-12-11 lần 2, người dùng); lưỡi cứng theo hàm (lệch ≤ 0,001 mm) chỉ còn chấm khi TRƯỢT (jawForward/Left/Right) — lưỡi được biến dạng CHỈ ở vùng chạm (đỉnh lưỡi ở dáng cứng cách đỉnh răng trên — khi trượt ngang thêm đỉnh tam giác nối hai hàm — ≤ 5 mm; ngoài vùng vẫn ≤ 0,001 mm) do hình sửa tiếp xúc lưỡi: jawForward ≤ 2 mm (2026-12-12, người dùng: 'Có, cho biến dạng ≤ 1 mm', nới 'Có, 2 mm, lượt cuối'), jawLeft/Right ≤ 1 mm (2026-12-12, người dùng: 'Cho lưỡi biến dạng ≤ 1 mm'; xuyên lưỡi–nối VẪN đếm); xuyên mới của vùng hàm (`ham_xuyen_that`) MIỄN ĐẾM cặp (tam giác NỐI hai hàm, răng trên) — tam giác nối = tam giác lưới răng có đỉnh ở cả mảnh răng trên lẫn răng dưới — nhưng in số cặp/sâu riêng mỗi lần chạy (`DO ham_noi_mien_*`); cặp khác (lưỡi–nối, da–răng…) vẫn đếm (2026-12-12, người dùng: 'Có, miễn đếm + in số riêng'); khi HÁ lưỡi mềm dần về gốc (trọng số 1 ở đầu lưỡi → 0 ở gốc) nên không chấm (cũ: lưỡi cứng theo hàm ở mọi núm); vùng hàm 3 xương `ham.goc`, `ham`, `ham.luoi.goc` (cũ 2), trượt có hạ tách khớp cắn 4,8 mm (2026-12-12, người dùng: 'Có, áp A + B') | `ham.rs` | 4.4, 3.3 | M | chưa |
| MAT-5.8 | Vùng lưỡi | tongueOut: đầu lưỡi qua môi ≥ 15 mm khi jawOpen ≥ 0,3 (đo THEO HƯỚNG THÈ trong hệ đầu, độ vượt tính từ biên môi ở cùng tư thế); lưỡi 5 đốt, không xuyên răng khi jawOpen=0 (tự giới hạn ra 2 mm: 2 mm là TRẦN an toàn, không buộc thò đủ 2 mm, nhưng phải tăng mượt theo khoảng hở răng–môi, không dồn bật ra trong dải jawOpen hẹp) (quyết định 2026-12-11, người dùng qua điều phối: 'theo đề nghị của bạn cả các câu, nếu k biết làm thì hỏi codex'; chi tiết codex_tu_van.md mục A6 e1, e2) | `luoi.rs` | 3.3 | S | chưa |
| MAT-6.1 | Khớp bảng lái theo L3 | 24 núm có L3: chỉ xương, chấm trên đỉnh DA: RMS ≤ 1,0 mm trên vùng đích (\|L3\| ≥ 2 % max), max ≤ 3 mm so với L3 (mặt gốc); lưới răng kiểm cứng: lệch khỏi chuyển động cứng (Kabsch từng thành phần răng) ≤ 0,05 mm; xương răng khoá: khối răng không dời ở núm không có hàm; chạy ≤ 10 s (chấm thời gian song song) | `khop_l3.rs` | 5.1–5.6 | L | chưa |
| MAT-6.2 | Hình sửa từ phần dư | xương + sửa vs L3: RMS ≤ 0,2 mm, max ≤ 0,8 mm; ở Eyes big +1 vẫn khép mí ≤ 0,3 mm; CHỈ chấm ở w = 1 (sai số ở w = 0,25 / 0,5 / 0,75 so L3 nội suy tuyến tính chỉ ghi để chẩn đoán) (quyết định 2026-12-11, người dùng qua điều phối: 'theo đề nghị của bạn cả các câu, nếu k biết làm thì hỏi codex'; chi tiết codex_tu_van.md mục A6 d) | `sua.rs` | 6.1, 2.5 | M | chưa |
| MAT-6.3 | Hình sửa phối hợp | combo 20 (jawOpen×mouthClose, ×Smile L/R, ×Funnel, blink×lookDown, smile×cheekSquint…): 0 cặp tam giác da ngoài tự cắt THÊM so lưới nghỉ, sâu > 0,1 mm (da ngoài và khoé tính; tam giác lót khuất, cả 3 đỉnh lún sẵn, bỏ; 583 cặp có sẵn ghi tồn lưới nguồn; cách chấm (ii)) — combo 0 (há + ngậm môi) và 18 (hàm + môi trái) giữ TRƯỢT cho tới khi sửa tầng hàm–môi, không ghi tồn (quyết định 2026-12-11, người dùng qua điều phối: 'theo đề nghị của bạn cả các câu, nếu k biết làm thì hỏi codex'; chi tiết codex_tu_van.md mục A1, A3); cạnh giãn: tổ hợp CÓ jawOpen ≤ 5×, tổ hợp không có há hàm ≤ 2× (người dùng 2026-12-11, qua điều phối: 'há hàm, thì ngưỡng là 5 lần cơ. vì thực tiễn mà') (QA cũ: 17–32 cạnh > 2×, 18 mặt lật), chấm CẢ ở w trung gian (lấy mẫu trung gian, dày quanh cực trị) (quyết định 2026-12-11, người dùng qua điều phối: 'theo đề nghị của bạn cả các câu, nếu k biết làm thì hỏi codex'; chi tiết codex_tu_van.md mục A6 f); jawOpen=1+mouthClose=1 khe môi ≤ 0,5 mm; ngân sách sinh hình sửa: chỉ cảnh báo khi > 20 s (12 hình sửa, máy và cấu hình chuẩn, ghi điều kiện đo), không loại (quyết định 2026-12-11, người dùng qua điều phối: 'theo đề nghị của bạn cả các câu, nếu k biết làm thì hỏi codex'; chi tiết codex_tu_van.md mục A6 g) | `phoi_hop.rs` | 6.2, 5.7 | L | chưa |
| MAT-7.1 | Trộn toàn mặt | 52/52 núm lái được ở mức phim ('lái được' = dời max ≥ 1 mm ở w = 1; mouthClose và tongueOut chấm so với dáng jawOpen = 1, so lưới nghỉ hai núm này một mình dời 0 do thiết kế); 15 751 đỉnh đầu, ~170 xương, ≤ 60 hình sửa: ≤ 1,5 ms/khung (release, 1 luồng), chấm CẢ mặt thật (36 030 đỉnh, 298 xương, 64 hình sửa; phần vượt 60 báo riêng) và rig cỡ chuẩn (15 751 đỉnh, 170 xương × 8, 60 hình sửa), mỗi cái ≤ 1,5 ms (quyết định 2026-12-11, người dùng qua điều phối: 'theo đề nghị của bạn cả các câu, nếu k biết làm thì hỏi codex'; chi tiết codex_tu_van.md mục A6 a) | `tron.rs` | 5.*, 6.3 | M | chưa |
| MAT-7.2 | Nướng mức game | 52 Hinh tên ARKit; nướng ≤ 300 ms; nút gạt vs rig phim ở w=1: max ≤ 0,05 mm (trừ jaw*/eyeLook* giữ xương thật); biên độ: sàn theo vùng + đúng hướng + kiểm hình học (xuyên, mặt lật, giãn); số Python chỉ để chẩn đoán, không còn điều kiện '37 núm cũ ≥ Python'; con số sàn (miền Mặt đề xuất 2026-12-11 theo quyết định người dùng qua điều phối; chờ kiểm độc lập; bảng đầy đủ ở `bao_cao/mat_san_7_2.md`): tỉ lệ theo kích thước mặt đo trên lưới nghỉ (khe mắt cao 10/rộng 30, miệng 50, cánh mũi 35 mm ⇒ mặt trung bình ra đúng số MAT-1.5), hàm và nhãn cầu giữ mm/độ của MAT-5.7/5.3, đúng hướng cos ≥ 0,5, kiểm hình học theo từng núm; cheekPuff đo theo PHÁP TUYẾN cục bộ của má; khe mắt (blink/wide/squint) đo bằng CHIỀU CAO y mí trên − y mí dưới; Roll chấm bằng phép đo diện tích môi đỏ như MAT-5.6 (quyết định người dùng 2026-12-10); mày giữ tỉ lệ 0,13 × rộng khe mắt; mouthClose và tongueOut nướng thành delta trên nền jawOpen = 1 (quyết định 2026-12-11, người dùng qua điều phối: 'theo đề nghị của bạn cả các câu, nếu k biết làm thì hỏi codex'; chi tiết codex_tu_van.md mục A4); "kiểm hình học" = bản game KHÔNG TỆ HƠN bản phim cùng núm (xuyên, lật, giãn); lỗi của chính bản phim thuộc mục vùng tương ứng; Roll chấm bằng `BoDo` của MAT-5.6 (người kiểm chấm đúng định nghĩa đó); độ rộng khe mắt W dùng MỘT định nghĩa chung cho vùng mày và sàn; số hình sửa: gộp hình cùng tập (núm, mốc) trước, 60 của MAT-7.1 là cỡ rig chuẩn không phải trần cứng (tiêu chí là tốc độ trộn đã có trong lời; vượt 60 chỉ báo) (quyết 2026-12-11 lần 2, người dùng); trần |dời y| / dời của núm trượt (bảng sàn `mat_san_7_2.md`): jawForward ≤ 0,81, jawLeft/Right ≤ 0,47 (cũ 0,2 cả ba) vì hàm hạ tách khớp cắn khi trượt (2026-12-12, người dùng: 'Có, áp A + B'; số trần 2026-12-12, người dùng: 'Có, 0,81 / 0,47') | `nuong.rs` | 7.1 | M | chưa |
| MAT-7.3 | Luật chặn B1 (môi dưới khi cúi đầu) | cúi 35°, ngửa 30°, nghiêng 20°, xoay 45°, mỗi tư thế ×jawOpen {0; 0,5}: đỉnh môi–cằm lệch khỏi biến đổi cứng (head∘ham) ≤ 0,05 mm (QA abc68: p95 20 mm); đỉnh có trọng số cổ nằm thấp hơn môi dưới ≥ 15 mm ('môi dưới' = VIỀN môi dưới, không phải rãnh dưới môi; mốc 15 mm đo trong hệ tọa độ đầu ở tư thế nghỉ; nhóm xương cằm/hàm có cha `jaw`, xem MAT-4.1) (quyết định 2026-12-11, người dùng qua điều phối: 'theo đề nghị của bạn cả các câu, nếu k biết làm thì hỏi codex'; chi tiết codex_tu_van.md mục A1); tập "môi–cằm" GỒM cả mặt dưới cằm (tới menton, tới đường viền hàm, không có điều kiện z ≥ z menton) nên mép mặt nạ cổ MAT-4.4 phải hạ xuống dưới menton để mọi đỉnh từ viền môi dưới tới menton có trọng số cổ = 0 (quyết 2026-12-11 lần 2, người dùng); tập môi–cằm lấy thêm điều kiện z ≥ z bản lề hàm (đầu xương jaw) để loại gáy, và 4 đỉnh dưới viền hàm sau bản lề chỉ ghi số, không thuộc tập (miền tự quyết 2026-12-11, theo người kiểm đợt 13) | `xuong-mat-xuong/tests/b1.rs` | MAT-7.1, MAT-4.4 | S | chưa |
| MAT-7.4 | Bảng ARKit → 18 preset VRM 1.0 (aa, ih, ou, ee, oh, blink, blinkLeft, blinkRight, happy, angry, sad, relaxed, surprised, lookUp, lookDown, lookLeft, lookRight, neutral) | đủ 18 tên đúng chính tả VRM 1.0; mỗi preset (trừ neutral) ≥ 1 núm ARKit; trọng số ∈ [0, 1] | `xuong-mat/src/vrm_preset.rs`, `tests/vrm_preset.rs` | MAT-1.1 | S | chưa |
| MAT-8.1 | Nhìn theo + liếc nhỏ | điểm nhìn ở 1 m lệch 20°: hai trục mắt hội tụ cách điểm ≤ 5 mm; kẹp góc đúng; liếc nhỏ 0,5–2°, 1–3 lần/s | `nhin_theo.rs`, `liec.rs` | 5.3 | S | chưa |
| MAT-8.2 | Chớp tự động | seed cố định → chuỗi trùng bit; khoảng cách chớp trung bình 4 ± 0,5 s trên 10 phút; đóng 60 ms, mở 90 ms ±1 khung; chớp khi liếc > 20° | `chop.rs` | 0.1 | S | chưa |
| MAT-8.3 | Âm vị → viseme → núm | 15 viseme có TrongNut; viseme PP/BB/MM: khe môi ≤ 0,5 mm (cách chấm: chấm viseme PP, kiểm P/B/M → PP; ở w = 1 theo luật bỏ cột của MAT-5.6, hiện 0,415 mm; số mọi-cột 0,537 mm chỉ báo như chẩn đoán); viseme đã chứa jawOpen nên không cộng hàm lần hai (lỗi m4 cũ: 178 mặt lật → 0; cách chấm: 0 = không viseme nào lật hơn riêng jawOpen cùng mức; số lật tuyệt đối, 7/14 viseme, do vùng hàm 5.7, chỉ báo); bảng hệ số viseme tự chỉnh của tác giả được chấp nhận (quyết định 2026-12-11, người dùng qua điều phối: 'theo đề nghị của bạn cả các câu, nếu k biết làm thì hỏi codex'; chi tiết codex_tu_van.md mục A6 b; ở điểm luật bỏ cột không theo Codex) | `am_vi.rs`, `viseme.rs` | 7.1 | M | chưa |
| MAT-8.4 | Đồng phát âm | âm vị 40 ms vẫn đạt ≥ 70 % đỉnh viseme (mức đạt = min tỉ số trên các núm của viseme, kẹp ≤ 1, ở khung tốt nhất trong [bắt đầu, kết thúc); chấm từ 30 fps, 24 fps chỉ in số); đạo hàm trọng số ≤ 25 /s (không giật); 1 phút thoại tính ≤ 5 ms (không tính BoTron, BoTron báo riêng); không thêm tiêu chí mặt lật ở khung chuyển tiếp (quyết định 2026-12-11, người dùng qua điều phối: 'theo đề nghị của bạn cả các câu, nếu k biết làm thì hỏi codex'; chi tiết codex_tu_van.md mục A6 c) | `dong_phat.rs` | 8.3 | M | chưa |
| MAT-9.1 | Vùng nếp + trọng số theo núm | 8 vùng có mặt nạ UV; browInnerUp=1 → trán ngang = 1, mọi vùng khác ≤ 0,1; bảng đối xứng L/R chính xác | `vung_nep.rs`, `trong_so_nep.rs` | 1.1 | S | chưa |
| MAT-9.2 | Độ nén cạnh | lưới giả nén 20 % → 1,0; giãn → 0; (bỏ ngưỡng tương quan 0,8 với bảng 9.1); ≤ 0,3 ms/khung, chấm p95 trên thứ app thật sự xuất ra (quyết định 2026-12-11, người dùng qua điều phối: 'theo đề nghị của bạn cả các câu, nếu k biết làm thì hỏi codex'; chi tiết codex_tu_van.md mục A5); thứ app xuất = 8 hệ số vùng `NenVung::do_dam` (chấm p95 ≤ 0,3 ms trên đó); bản đồ từng đỉnh chỉ in; việc nối vào app ghi thành yêu cầu sang miền dùng nó, không chặn 9.2 (quyết 2026-12-11 lần 2, người dùng) | `nen_canh.rs` | 9.1, 7.1 | S | chưa |
| MAT-10.1 | Tổng kiểm miền | `do_mat` in đủ: 52/52 núm, biên độ mm từng núm, đối xứng, xuyên môi/mí THÊM (sâu > 0,1 mm) = 0, (quyết định 2026-12-11, người dùng qua điều phối: 'theo đề nghị của bạn cả các câu, nếu k biết làm thì hỏi codex'; chi tiết codex_tu_van.md mục A2, A3) lệch L3, ms; mọi số đạt ngưỡng; đã ghi vào `ke_hoach/04_mat.md` mục trạng thái | `xuong-mat/examples/do_mat.rs` | 7.*, 8.*, 9.* | M | chưa |
| MAT-99.1 | File cổng mat.toml | mỗi mục MAT có ≥ 1 `[[cong]]` (id = ID mục); `xuong-kiem cong --mien mat` chạy hết, in bảng | `xuong/kiem/cong/mat.toml` | KIEM-1.9 | S | chưa |

**Ngưỡng biên độ chính (`bien_do.rs`, đo ở w = 1, mặt gốc)**: eyeBlink khe ≤ 0,3 mm; eyeWide mí trên lên ≥ 2 mm;
eyeSquint mí dưới lên ≥ 1,5 mm; brow* ≥ 4 mm; mouthSmile khoé ≥ 6 mm (L3: 7–10; QA cũ chỉ 3,6); mouthFrown ≥ 3 mm;
UpperUp/LowerDown ≥ 4 mm (QA cũ 2,5); mouthLeft/Right ≥ 5 mm; Dimple khoé lùi ≥ 3 mm; Stretch ≥ 4 mm; Shrug ≥ 3 mm;
Pucker khoé thu ≥ 6 mm; Funnel lỗ miệng ≥ 40 mm², rộng/cao ≤ 1,5; Roll: diện tích môi đỏ nhìn thẳng giảm ≥ 60 %;
Press: hai môi chạm (khe ≤ 0,1 mm) và môi dẹt ≥ 1 mm; cheekSquint ≥ 1,5 mm; noseSneer ≥ 2,5 mm. Rò ngoài vùng ≤ 0,05 mm.
Đối xứng mọi cặp L/R: p95 ≤ 0,1 mm, max ≤ 0,3 mm. Tự xuyên: 0 cặp THÊM so lưới nghỉ (sâu > 0,1 mm; 583 cặp có sẵn ghi tồn lưới nguồn) tam giác da ngoài cắt nhau ở w ∈ {0,5; 1} và combo 20. (quyết định 2026-12-11, người dùng qua điều phối: 'theo đề nghị của bạn cả các câu, nếu k biết làm thì hỏi codex'; chi tiết codex_tu_van.md mục A2, A3)

**15 núm còn thiếu làm thế nào** (mức game làm bằng toán tử 2.3 trên vùng Gauss; mức phim làm bằng xương + sửa):
mouthLeft/Right = trượt cả vòng môi ngang trên răng (xương: dời cả 34 xương môi); mouthDimple = khoé lùi vào má;
mouthStretch = khoé ra–xuống + 4 xương cổ; mouthShrugLower = môi dưới + ụ cằm lên; mouthShrugUpper = môi trên lên, môi
vẫn khép (khep.rs); mouthClose = hình sửa phối hợp với jawOpen; mouthFunnel/RollLower/RollUpper = xoay vòng môi trong
quanh trục chân môi (xoay.rs) + sửa; mouthPress L/R = khép + dẹt (khep.rs) + sửa; cheekPuff = phồng theo pháp tuyến, môi mím.
Hình L3 thừa (BrowMidDn, BrowSqueeze, LwrLipUp, UprLipDn) làm hình đích phụ cho Press/Shrug khi khớp 6.1.

## 6. Đợt song song (tối đa 9 agent cùng lúc)
Đợt toàn cục ở `CHECKLIST.md`; phần dưới chỉ để tham khảo.
- Đợt 0 (1 agent): MAT-0.1 → rồi 0.2 (1 agent). MAT-0.3 chạy song song từ đầu (Python, không phụ thuộc Rust).
- Đợt 1 (≤ 8): 1.1, 1.4, 2.1, 2.2, 3.1, 4.1, 8.2, 9.1.
- Đợt 2 (≤ 8): 1.2→1.3, 1.5, 2.3, 2.4, 3.2, 3.3, 4.2, (2.5 khi 1.2 + 2.4 xong).
- Đợt 3 (≤ 4): 4.3 → 4.4; 5.3, 5.8 làm sớm được (chỉ cần 3.3).
- Đợt 4 (≤ 6): 5.1, 5.2, 5.4, 5.5, 5.6, 5.7 — mỗi vùng một agent, mỗi agent một file.
- Đợt 5 (tuần tự từng cặp): 6.1 → 6.2 → 6.3 → 7.1; song song 8.1, 9.2 (khi 7.1 có), rồi 7.2, 7.3, 8.3 → 8.4.
- Đợt 6 (1): 10.1.
Mọi vùng 5.x chạy được trên đầu giả trước khi có dữ liệu thật (gia.rs), nên đợt 4 có thể bắt đầu sớm với dữ liệu giả.

## 7. Yêu cầu gửi miền khác
- Đã xử lý ở KIEN_TRUC: Hinh thưa, Da CSR không giới hạn, KhopDinh, ke_dinh, pháp tuyến ở lõi; dữ liệu NGUON (L3, 93 nhóm, khớp, vật liệu, 48 mốc) → NGUON-7.1; mặt nạ DA → MAT tự làm (MAT-4.4); KIEM: đếm tự xuyên dùng dev-dep xuong-do-da (DA-3.8), golden qua xuong-vang; XUAT: preset VRM → MAT-7.4.
- **LOI**: `Hinh` thưa (chi_so u32 + delta), `Da` CSR KHÔNG giới hạn 4 ảnh hưởng; `KhopDinh` (khớp = CSR đỉnh→trọng số,
  có hàm tính vị trí trên lưới bất kỳ); `Luoi` có kề đỉnh CSR + pháp tuyến; `HoatAnh` có kênh trọng số hình theo tên (52 ARKit).
- **NGUON**: đọc `morphs/L3.npz` (33 hình), `weights/rigify.npz` giữ riêng 93 nhóm đầu (không gộp vào `head`),
  `joints/rigify.npz` dạng tổ hợp đỉnh, chỉ số vật liệu từng mặt (cornea/iris/sclera/mouth/skin), 48 mốc mặt; tất cả đã
  đổi trục sang glTF; kèm golden đọc từ Python.
- **DA**: cấp mặt nạ "vùng mặt"; trong mặt nạ chỉ được trọng số `head` + xương mặt (không `neck`), dải chuyển tiếp dưới
  cằm ≥ 15 mm dưới môi dưới (luật B1). MAT ghi đè trọng số trong mặt nạ.
- **DONG**: xương `head` là cha của gốc mặt; kênh TrongNut và điểm nhìn trong hoạt ảnh; hàm kẹp 0–25°.
- **XEM**: ≥ 52 nút gạt + ≤ 64 hình sửa chạy theo khung; 8 ảnh hưởng/đỉnh (JOINTS_0 + JOINTS_1); trộn 8 vùng nếp
  (ảnh pháp tuyến × độ đậm); bảng 52 thanh trượt để thử.
- **XUAT**: tên morph target đúng chính tả ARKit; ánh xạ VRM 1.0 (blink, blinkLeft/Right, aa/ih/ou/ee/oh, look*, happy…
  ← tổ hợp ARKit); bản game: 4 ảnh hưởng + 52 nút gạt nướng; bản phim: 8 ảnh hưởng + xương mặt.
- **TOC**: lông mi bám đỉnh bờ mí (MAT cấp tập đỉnh); kiểm lông mi không xuyên nhãn cầu khi chớp.
- **KIEM**: bộ kiểm tam giác tự cắt (BVH), so golden npz, đo thời gian; MAT dùng lại chứ không tự viết.
- **GD**: ô nhập chuỗi âm vị + thời gian; bật/tắt nhìn theo, chớp tự động.

## 8. Crate ngoài, rủi ro, câu hỏi mở
**Crate ngoài**: không bắt buộc. Giải bình phương tối thiểu (6×6 mỗi xương, lặp khối) và số ngẫu nhiên (xorshift) tự
viết. Nếu MAT-6.1 chậm quá 10 s: xin `nalgebra` (giải hệ thưa/Cholesky). Sinh ảnh nếp (nếu chọn thủ tục): xin `png`
(dùng chung với XEM/XUAT nếu họ đã xin). png đã có trong Cargo.lock (được dùng qua xuong-anh); nalgebra chỉ xin khi MAT-6.1 > 10 s.
**Rủi ro**: (1) môi chỉ 8 xương rigify, không có hình cuộn/chu/ép → MAT-5.6 và 6.3 là phần nặng nhất; (2) L3 không đi
theo dáng → phải qua 2.5 trước khi dùng; (3) trán/cằm/má thưa (cạnh 4–6,5 mm) → nếp nhăn chỉ làm bằng ảnh;
(4) 80 đỉnh chịu > 8 xương → cắt 8 vẫn mất trọng số cục bộ, cần đo; (5) răng 8 075 đỉnh (22 % nhân vật) nối với lợi
qua 62–124 cạnh → tách lưới đổi topology so với golden Python, phải giữ bảng chỉ số ngược.
**Câu hỏi mở**:
1. Răng quá nặng: giữ nguyên, hay cho phép giảm đỉnh (đi ngược "không sửa model")?
2. Không có lưới mắt phụ (màng nước mắt, khoé mắt hồng, bóng che mắt): tự sinh thủ tục dọc bờ mí, hay bỏ?
3. Ảnh nếp nhăn lấy đâu: sinh thủ tục từ đường cong trên UV, hay người dùng vẽ? Ảnh da gốc là CC-BY (phải ghi công).
4. Âm vị đầu vào: tiếng Việt hay tiếng Anh, công cụ nào cho chuỗi âm vị + thời gian?
5. Cây cha–con và ràng buộc thật của rigify nằm trong `metarig.blend`; được phép chạy Blender một lần xuất ra JSON
   không, hay suy từ tên + `tweaks/*.yaml` (đã có: mí theo mắt, má theo khoé, `nose.005` theo `lip.T`, `chin.002` theo `lip.B`)?
6. L3 có đóng vào gói `newcharmorph` không (chủ gói quyết), hay NGUON đọc thẳng thư mục CharMorph?
7. Xuất VRM: nhiều trình xem VRM chỉ nhận 4 ảnh hưởng — chấp nhận VRM chỉ có bản game?

Câu hỏi mở đã gom vào `CAU_HOI.md`.

## 9. Trạng thái miền MẶT (ghi theo lời MAT-10.1; ngày 2026-12-13; nguồn: biên bản kiểm độc lập đợt 20 `xuong/kiem/bien_ban/MAT-*.toml` + `scratchpad/kiem_dot20`, log `do_mat` thoát 0: 28 đạt / 0 trượt / 0 chưa chạy)

Cột "trạng thái" ở bảng mục 5 giữ nguyên chữ cũ; trạng thái thật nằm ở đây và ở biên bản. **44 biên bản: 44 đạt, 0 trượt (đợt 20).** Đợt 18 (trước đó) có 43 đạt, 1 trượt (MAT-10.1); đợt 18 chấm lại 5.2 (v3), 5.6 (v10), 5.7 (v4), 6.3 (v6), 7.1 (v3), 7.2 (v7), 8.3 (v4), 10.1 (v3).
- **ĐỢT 20 (2026-12-13; `do_mat` thoát 0: 28 đạt / 0 trượt / 0 chưa chạy; đợt 19: 27 / 1 / 0):** **MAT-5.7 ĐẠT** và **MAT-10.1 ĐẠT** qua kiểm độc lập. jawForward 21 cặp / 0,352 mm → 0; jawLeft 4 cặp / 0,368 mm → 0, sâu nhất 0,028 mm; ngưỡng 0,1 mm không đổi; dòng `ham_xuyen_that` xanh. Lịch sử: 2026-12-12 người dùng từng bảo bỏ hai mục này, sau đó bảo làm lại.
- **TỒN đợt 20 (ngoài lời, chưa sửa):** giãn da jawLeft/Right 1,93× sát trần 2× (đợt 19: 1,36×); răng dưới–răng trên xuyên 0,39–0,51 mm ở w ≤ 0,0475; 3 test mí `#[ignore]` vẫn đỏ (khe_nham_theo_nhin 0,58 mm, mi_ngau_nhien_co_nghia, mi_khong_xuyen_w_nho); hằng mm chưa co theo cỡ đầu; chưa ai xem bằng mắt các dáng hàm mới. Chi tiết: `ke_hoach/bao_cao/mat.md` mục "Đợt 20".
- **ĐỢT 19 (người kiểm 1: hàm–lưỡi, nướng, cổng; 2026-12-12; bản chép `scratchpad/kiem_dot19a/ws`; chi tiết `bao_cao/mat.md` mục "Đợt 19" và "ĐỂ TỐI ƯU SAU"):** đã áp A + B (3 xương, hạ tách 4,8 mm) + hình sửa tiếp xúc lưỡi + miễn đếm cặp nối × răng trên. **5.5 ĐẠT (v5)**, **5.7 TRƯỢT (v5)**, **7.2 ĐẠT (v8; 52/52; trần 0,81/0,47/0,47 là thay đổi duy nhất của `san_mat.rs`)**, **10.1 TRƯỢT (v4; chỉ đạt khi dòng `ham_xuyen_that` xanh)**. Biên bản hiện có 44: 42 đạt, 2 trượt (5.7, 10.1) — chưa gồm phần môi/mí/phối hợp của người kiểm 2 (`bao_cao/mat_dot19_moi_mi.md`), điều phối ghép số cuối. Lời tiêu chuẩn KHÔNG đổi bởi người kiểm. Số chính 5.7: khe 26,455 mm; góc 23,258°; giãn 2,11×/1,20×/1,36×; lưỡi trong vùng chạm 1,900/0,950 mm (≤ 2/≤ 1), ngoài vùng ≤ 0,00012; `ham_xuyen_that` ĐỎ: jawForward 21 cặp/0,352 mm (răng trên–lưỡi), jawLeft 4 cặp/0,368 mm (da–răng trên), jawOpen 0, jawRight 0; miễn trên–nối 110/0,750 (L), 115/0,681 (R). Phát hiện mới: răng dưới–trên 0,2–0,5 mm ở w < 0,05; hằng mm không co theo đầu; dựng vùng hàm 0,52–0,78 s (cũ 0,13–0,17 s). `do_mat` đợt 19: thoát 1, 1180 s, 27 đạt / 1 trượt (MAT-5.7) / 0 chưa chạy; 3 đỏ TỒN ngoài lời như đợt 18.
- **Đổi định nghĩa mouthClose sang quy ước ARKit (2026-12-12, điều phối quyết):** rig PHIM đổi biến trong `BoTron`: C_hd = s(clamp(C/ĵ, 0, 1)), s(x) = 2x − x², ĵ = √(j0² + (1 − j0²)·jaw²), j0 = 0,05; bật mặc định; game không đổi bit.
- Đạt (ket_luan = "dat"): MAT-0.0 (pytest 7/7), 0.1–0.3, 1.1–1.5, 2.1–2.5, 3.1–3.3, 4.1–4.4, 5.1 (mày), **5.2 (mí; khe blink 0,040/0,140 mm; đỉnh sạch 0,210; da–da 0/252 ca; giãn nhắm × 8 hướng 1,965×)**, 5.3–5.5, **5.6 (Close 0,360 mm; 0 xuyên môi–môi trên lưới dày qua BoTron)**, **5.7 (khe 26,455 mm; cờ nháp hàm–lưỡi TẮT trùng bit đợt 17)**, 5.8, 6.1 (24/24; Smile max da 2,038 mm), 6.2, **6.3 (0 cặp > 0,1 mm ở mọi điểm; giãn <= ngưỡng; w < 0,125 còn 2,375–2,449× do núm đơn; 22 hình, sinh 13,5–14,2 s)**, **7.1 (52/52; mặt thật 0,227–0,265 ms)**, **7.2 (52/52; Close game jaw 1: 0,035 mm)**, 7.3, 7.4, **8.3 (PP 0,289 mm)**, 8.1, 8.2, 8.4, 9.1, 9.2, 99.1, 10.1 (đạt từ đợt 20).
- Trượt (đợt 19, nay đạt ở đợt 20): **MAT-10.1** — `do_mat` 27 đạt / 1 trượt: MAT-5.7 / `ham_xuyen_that` (ngoài lời 5.7, bị gộp vào dòng 5.7); theo quyết định điều phối 10.1 chỉ đạt khi dòng này xanh. JSON nay `{chi_so, ton}`; khối "TỒN ngoài lời (không tính cổng)" có 3 test mí `#[ignore]`.
- Tồn đã biết (không chặn mục đạt): `ham_xuyen_that` (răng–răng, lưỡi–răng; răng/lưỡi xuyên da môi 0,69–1,79 mm khi jawL/R/F; hàm–lưỡi A + B ĐÃ DUYỆT, áp ở đợt 19); `mouthClose` game đường chéo lệch 0,64/0,89/0,64 mm (câu người dùng: thêm hình sửa tổ hợp cho MatGame?); Funnel × Close xuyên môi–môi 33/320 ca ngẫu nhiên (cũ 9); giãn núm đơn UpperUp/LowerDown 2,44×, RollUpper 2,38×, RollLower 2,07× (eyeBlink hết: 1,90×); dựng mí 2,6–3,3 s, 230 hình sửa mí; khe blink 0,50–0,52 mm khi nhìn lên; Roll gập cục bộ.
- Thời gian chạy: `do_mat --chay-test --bat ham,phoi_hop` 1175 s (đợt 17: 1031 s); phoi_that 890,8 s (chậm nhất; đề xuất tách cổng nặng).
