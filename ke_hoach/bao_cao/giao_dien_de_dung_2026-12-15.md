# Thiết kế "giao diện dễ dùng" cho xuong-app (2026-12-15)

Yêu cầu người dùng: "làm giao diện cho dễ dùng đi" + áo/tóc theo người khi đi, áo/tóc/biểu cảm vào tệp xuất,
chớp mắt + nhìn theo, mở GLB có sẵn. Nguyên tắc: không code > code đơn giản > code phức tạp. Chỉ sửa
`xuong-app`, `xuong-bang`, `xuong-ve`, `xuong-anh` (thực tế KHÔNG cần sửa `xuong-ve`, `xuong-anh`). Không thêm crate ngoài.

## 1. Hiện trạng (đã đọc code) và thứ bị test khoá

| Thứ | Ở đâu | Ghi chú |
|---|---|---|
| Lệnh / xem | `xuong-bang/src/kieu.rs:96` `Lenh` (14), `:83` `LenhXem` (7); `kieu_xem.rs:181` `XemBoCuc` | dùng lại `ApMau`, `ChonClip`+`Phat`, `MacDo`, `ChonToc`, `Xem(Xuat)` |
| Bố cục, thanh | `bo_cuc.rs` `The{Tao,ChuyenDong,Xuong}`, `o_the:[Rect;3]`; `tao_than.rs`+`nhom_thanh.rs` (nhóm theo `ThanhXem.nhom`, lọc) | 709 thanh, nhóm từ `xuong-nguon/src/may_trait_nhom.rs` |
| Nút xuất | `cai_dat.rs` "Xuất GLB…/VRM…" → `LenhXem::Xuat`; app tự đặt tên (`ung_dung_xuat.rs`), nền (`ung_dung_xuat_nen.rs`) | không hộp thoại |
| Mở tệp | chỉ `--mo`, `--nguon`; `xuong-app x.glb` → thoát mã 2 | |
| Tóc/áo | `ghep/toc_vai.rs` tầng Toc/Vai: lưới tư thế NGHỈ, không theo Dong | `tang.rs:truoc(Ve)=[GanDa,Toc,Vai,Dong]` |
| Xuất | `ghep/xuat.rs:69` `GoiXuat{vat_lieu:&[], bieu_cam:None}`, `them_vrm_mac_dinh` không có biểu cảm | 37 hình ARKit (`mat_nguon.rs`) đã nằm trong `nv.hinh` → đã ra morph target GLB |
| Hộp thoại tệp | `rfd` KHÔNG có trong `Cargo.lock`; `windows-sys` có nhưng chỉ bắc cầu | egui-winit đã chuyển "kéo thả tệp" vào `raw.dropped_files` |

**Bị test khoá (không được phá):**
- Dựng literal ĐỦ trường (thêm trường = vỡ biên dịch test): `DuAn`, `CaiDatTang`, `XemCaiDat`, `DuAnTomTat`, `ThanhXem`,
  `MonDoXem`, `KieuTocXem`, `XemTaoThan/TaoMat/ChonDo/ChonToc/ChuyenDong/DongThoiGian/ThongTin/BaoLoi`.
  `XemBoCuc`, `BangBoCuc`, `DoiSo` luôn dùng `..Default` → THÊM TRƯỜNG ĐƯỢC.
- `match` ĐỦ biến thể trên `Lenh` (`tests/kiem_gd_1_1.rs:97`) → KHÔNG thêm biến thể `Lenh`. `LenhXem` chỉ bị bắt qua
  `Lenh::Xem(_)` → thêm biến thể `LenhXem` được.
- `The::TAT_CA` + `o_the[k]` theo thứ tự `TAT_CA`; `o_the[2]` phải là `The::Xuong` (`bo_cuc.rs:91`, `kiem_gd_3_6.rs:89`);
  `The::Tao` mặc định phải vẽ `tao_than` (ô lọc `tao_than.loc`, hàng `tao_than.ds.o_hang(0)`).
- Mọi thẻ: `cai_dat.vi_tri` có "LBS/DQS/CoR/Mô phỏng vải/Xuất GLB…/Xuất VRM…" (`cai_dat_nut.rs:64`), không tràn ở 360/480 điểm.
- Vùng 3D ≥ 50 % ở 1280×800 khi dải trái 520 (`bo_cuc.rs:70`) → tổng cao dải trên + dải dưới ≤ ~125 điểm.
  ⇒ KHÔNG thêm dòng trạng thái riêng ở đáy; trạng thái nằm ở dải trên. Cỡ chữ đặt ở APP (không trong `xuong-bang`).
- Không lệnh khi không bấm (mọi thẻ); Space = đúng 1 `Phat`. `x.glb` trên dòng lệnh vẫn thoát 2 (`tac_gia_dot10_sua.rs:69`).
- Xuất nền + test dùng tên tự sinh: hộp lưu chỉ bật ở app thật (`!d.gia`), test luôn `gia: true`.

## 2. Bố cục mới (1280×800, chữ Body/Button 16 pt, Heading 20, Small 13 — đặt một lần trong app bằng `ctx.style_mut`)

```
+--------------------------------------------------------------------------------------------+
| [Mở…] [Lưu] [Xuất GLB…] [Xuất VRM…]    ⟳ Đang mặc áo… 12 s  |  ⚠ Không mặc được bộ đồ…    | dải trên, 1 dòng
+---------------------------+----------------------------------------------------------------+
| Dáng người|Quần áo|Tóc|   |                                                                |
| Biểu cảm|Chuyển động|Xương|                     VÙNG XEM 3D                                |
| [tìm: ____] [Về mặc định] |     (kéo thả .npz/.glb/.vrm/.xuong.json vào đây = Mở)          |
| ▸ Toàn thân (23) ▸ Đầu & mặt (171) … ▸ Nâng cao (gập)                                      |
| Góc nhìn · Cài đặt & xuất · Thông tin · Báo lỗi (giữ nguyên, dưới mọi thẻ)                  |
+---------------------------+----------------------------------------------------------------+
| [Phát] [Về đầu] ───────●─────────── dòng thời gian (giữ nguyên)                             |
+--------------------------------------------------------------------------------------------+
```
- Thẻ (thứ tự HIỆN): Dáng người | Quần áo | Tóc | Biểu cảm | Chuyển động | Xương. `horizontal_wrapped` (2 dòng ở 300 điểm).
- Dáng người: `BangTaoThan` (tên Việt, ô tìm, "Về mặc định" tất cả, nhóm chính mở, "Nâng cao" gập) + thư viện mẫu (cuối).
- Quần áo: nút lớn mỗi bộ + "Cởi hết"; Tóc: `BangChonToc` sẵn có (ô + "Bỏ tóc"), tên Việt + dòng ghi công CC-BY.
- Biểu cảm: nút dựng sẵn + ô "Chớp mắt", "Mắt nhìn theo" + "Chi tiết" (gập) = `BangTaoMat` cũ.
- Chuyển động: nút lớn [Đứng] [Đi bộ] (chọn clip + phát) + `BangChuyenDong` cũ (tên clip Việt).
- Xương: `BangCayXuong` + `BangNutGat` + `BangChonDo` cũ (nâng cao).

## 3. Interface bảng ↔ app (tối thiểu)

`xuong-bang/src/kieu.rs` — thêm vào `LenhXem` (KHÔNG thêm `Lenh`):
```rust
MoTep,              // "Mở…": app mở hộp chọn tệp
Luu,                // "Lưu": = Ctrl+S (luu_nhanh)
ChopMat(bool),      // bật/tắt chớp mắt tự động (trạng thái app, không vào DuAn/hoàn tác)
NhinTheo(bool),     // bật/tắt mắt nhìn theo máy quay
```
`xuong-bang/src/kieu_xem.rs` — thêm kiểu + MỘT trường `XemBoCuc.de_dung: XemDeDung`:
```rust
#[derive(Clone, Debug, Default, PartialEq)]
pub struct XemDeDung { pub trang_thai: String, pub dang_tinh: bool, pub loi_moi: Option<String>, pub chop_mat: bool, pub nhin_theo: bool }
```
`xuong-bang/src/bo_cuc.rs`: `The` thêm `QuanAo, Toc, BieuCam`; `TAT_CA: [The;6] = [Tao, ChuyenDong, Xuong, QuanAo, Toc, BieuCam]`
(giữ chỉ số 0..2 cũ), `pub const THU_TU_HIEN: [The;6] = [Tao, QuanAo, Toc, BieuCam, ChuyenDong, Xuong]`; `o_the: [Rect;6]`
(chỉ số theo `TAT_CA`); `chu()`: Tao→"Dáng người", Xuong→"Xương". `BangBoCuc` thêm `pub thanh_tren: BangThanhTren,
pub quan_ao: BangQuanAo, pub bieu_cam: BangBieuCam`; `Panel::top` vẽ `thanh_tren` TRƯỚC `Panel::bottom`.
Bảng mới nhận cả `XemBoCuc` (`type Xem = XemBoCuc`) → không cần kiểu Xem riêng.
Biểu cảm dựng sẵn = MỘT `Lenh::ApMau { moi.mat = mat hiện tại (xem.thu_vien.hien_tai.mat) bỏ 52 khoá ARKit + núm của mẫu }`
→ 1 bước hoàn tác, chỉ bẩn Mat. Đổi bộ đồ = `day_nhom([MacDo cũ false, MacDo mới true])` (1 bước, như nút "Thay").
Đứng/Đi bộ = `[ChonClip{moi:"dung_nghi"|"di_bo"}, Phat(true)]` (chỉ hiện nút nếu clip có trong `xem.chuyen_dong.clip`).
Trạng thái/lỗi: app điền `XemDeDung` mỗi khung trong `dong_bo_xem` (không kênh mới).

## 4. Tệp dữ liệu tên tiếng Việt

`xuong-bang` không có serde → dùng **TSV** nhúng bằng `include_str!` (bộ đọc ~50 dòng, chạy 1 lần qua `OnceLock`).
Hai tệp: `crates/xuong-bang/du_lieu/ten_viet.tsv` và `crates/xuong-bang/du_lieu/bieu_cam.tsv`. Dòng `#` = chú thích, cột cách tab.
```
chinh	Toàn thân                      # nhóm CHÍNH, theo thứ tự hiện (nhóm không có dòng chinh → vào "Nâng cao")
nhom	Athletic	Toàn thân           # tiền tố tên thanh → nhóm (tiền tố DÀI NHẤT thắng)
ten	Belly flat	Bụng phẳng          # tên hiện của thanh/núm/clip/bộ đồ/kiểu tóc (khoá = tên/id thật)
tu	chu vi	vòng                    # thay từ cho tên "MR …" chưa có dòng ten (L→trái, R→phải)
```
Quy tắc nhóm (đã đếm trên `antonia_e.npz`, đủ 709):

| Nhóm | Tiền tố | Số | |
|---|---|---|---|
| Toàn thân | Athletic Chubby Thin Petite Old Young Neanderthal Hourglass Pear | 23 | chính |
| Chiều dài & tỉ lệ | `MR ` (trừ dưới) = `MR dai/cao/rong` | 20 | chính |
| Đầu & mặt | `MR mat `, Neck, còn lại (Face Eye* Nose Lips Mouth Chin Cheek Ear Head Jaw…) | 171 | chính |
| Ngực | Breast Chest Nipples Aureola PBM | 38 | chính |
| Bụng, eo & lưng | Belly Waist Navel Rib Backbone Bladebone Hollow Front | 22 | chính |
| Hông & mông | Hip Glute Pelvis Intergluteal | 20 | chính |
| Tay & chân | Arms Hands Nails Thigh Calf Foot Shoulder | 9 | chính |
| Nét mặt chi tiết | `NM ` | 324 | nâng cao |
| Vòng từng đoạn / Bề ngang & độ dày thân | `MR chu vi` / `MR ngang`,`MR day` | 43/30 | nâng cao |
| Vùng kín / Khác | Genital Labia Mons / Hair Distort Skin | 5/4 | nâng cao |

Ví dụ `ten`: Athletic→Săn chắc · Chubby→Mũm mĩm · Thin→Gầy · Petite→Nhỏ nhắn · Old→Già hơn · Young→Trẻ hơn · Belly flat→Bụng
phẳng · Waist narrow→Eo thon · Breast big→Ngực to · Hip wide→Hông rộng · Thigh full→Đùi đầy · Neck scale Y→Cổ dài · Shoulder small→
Vai nhỏ · Face long→Mặt dài · Eyes big→Mắt to · Nose small→Mũi nhỏ · Lips full top→Môi trên dày · Chin wide→Cằm rộng · MR dai dui L→
Dài đùi trái · MR rong vai→Rộng vai · eyeBlinkLeft→Nhắm mắt trái · jawOpen→Há miệng · di_bo→Đi bộ · dung_nghi→Đứng.
Thanh/nhóm KHÔNG có trong bảng giữ tên gốc; ô tìm khớp CẢ tên Việt lẫn tên gốc. Nếu không thanh nào thuộc nhóm chính
(nguồn giả, GLB) → mọi nhóm coi là chính (giữ hành vi cũ, test `gia::*` không đổi).
`bieu_cam.tsv`: `ten <tab> vrm_preset|- <tab> num=giá,…`, CHỈ dùng 37 núm có hình. Mẫu: Cười(happy): mouthSmileL/R .8,
cheekSquintL/R .4 · Ngạc nhiên(surprised): browInnerUp .8, browOuterUpL/R .7, eyeWideL/R .7, jawOpen .35 ·
Nhắm mắt(blink): eyeBlinkL/R 1 · Nháy mắt(-): eyeBlinkLeft 1, mouthSmileLeft .4 · Buồn(sad): browInnerUp .7,
mouthFrownL/R .6 · Giận(angry): browDownL/R .9, noseSneerL/R .5, mouthFrownL/R .4 · Chu môi(ou): mouthPucker .8 ·
Há miệng(aa): jawOpen .6 · Bình thường(neutral): rỗng.

## 5. Phân việc (mỗi gói file RIÊNG; G0 làm TRƯỚC, G1–G6 song song; test MỘT lượt, review MỘT lượt)

**G0 — Khung (opus, ~250 dòng).** Sửa: `xuong-bang/src/{kieu.rs, kieu_xem.rs, bo_cuc.rs, lib.rs}`,
`xuong-app/src/{lib.rs, ung_dung.rs, ung_dung_lenh.rs, ung_dung_vo.rs, ung_dung_gui.rs, ung_dung_xem.rs, kieu_ghep.rs, ghep/mod.rs}`.
Thêm đúng mục 3 + STUB (chữ ký thật, thân trả rỗng/không làm gì) cho mọi tệp G1–G6; `ten_viet.rs` viết ĐỦ (bộ đọc + API) + 2 TSV mẫu:
- `ung_dung.rs`: trường `pub mo_nen: crate::ung_dung_mo::MoNen`, `pub mat_song: crate::ung_dung_mat_song::MatSong`,
  `pub(crate) luc_gui: Option<Instant>`, `pub hoi_duong: bool` (hộp thoại bật; `dung_app_tai` đặt `!d.gia`), `pub(crate) da_dat_chu: bool`.
- `ung_dung_lenh.rs::xu_ly_xem`: `MoTep→self.bam_mo()`, `Luu→self.luu_nhanh()`, `ChopMat(b)→self.mat_song.chop=b`, `NhinTheo(b)→self.mat_song.nhin=b`.
- `ung_dung_vo.rs`: `giao_dien` đầu: `self.dat_co_chu(ctx); self.nhan_tha_tep(ctx);` — `khung`: sau `buoc_phat`:
  `self.nhan_mo_nen(); self.buoc_mat_song(Instant::now());`, trước `canh.cap_nhat`: `self.tao_dang_toc_vai(&mut moi);`.
- `ung_dung_gui.rs`: `luc_gui = Some(luc)`; gửi `{ let mut d = self.du_an.clone(); self.phu_mat_song(&mut d); d }`.
- `ung_dung_xem.rs`: `x.de_dung = self.xem_de_dung();` · `kieu_ghep.rs`: `DuLieuTang.da_luoi: Option<Arc<Vec<Option<Da>>>>`
  (cùng chỉ số `KetQuaTang.luoi`) · `ghep/mod.rs`: `pub fn goc_du_an() -> PathBuf` (SP4_GOC | `D:\single-person-v4`, dùng lại trong
  `nguon_tu_tep`), `pub mod nguon_glb; pub mod xuat_gop;`, `danh_muc` gọi `xuong_bang::ten_viet::xep_thanh(&mut x.tao_than.thanh)`.
- API `xuong_bang::ten_viet` (chốt): `pub fn ten<'a>(khoa:&'a str)->&'a str`, `pub fn nhom_cua(ten:&str)->Option<&'static str>`,
  `pub fn la_nhom_chinh(nhom:&str)->bool`, `pub fn xep_thanh(t:&mut Vec<ThanhXem>)` (đổi `nhom` sang tên Việt, xếp ỔN ĐỊNH theo thứ tự
  `chinh`), `pub struct BieuCamSan{pub ten:String,pub vrm:Option<String>,pub num:Vec<(String,f32)>}`, `pub fn bieu_cam()->&'static [BieuCamSan]`.
Kiểm G0: `cargo build -p xuong-app` + `cargo test -p xuong-bang -p xuong-app` xanh như trước (stub không đổi hành vi).

**G1 — Mở tệp + Antonia + GLB (sonnet, ~230).** Tạo/sửa: `xuong-app/src/{hop_thoai.rs, ung_dung_mo.rs, ung_dung_chay.rs}`,
`xuong-app/src/ghep/nguon_glb.rs`; test `xuong-app/tests/de_dung_mo.rs`.
- `hop_thoai.rs`: `pub enum HopTep { Mo, Luu { ten_goi_y: String, duoi: &'static str } }`,
  `pub fn hoi(h: HopTep) -> Receiver<Result<Option<PathBuf>, String>>` — luồng riêng chạy `powershell -NoProfile -STA -Command -`,
  kịch bản qua stdin (OpenFileDialog/SaveFileDialog System.Windows.Forms, form TopMost làm chủ, `[Console]::OutputEncoding=UTF8`),
  cờ `CREATE_NO_WINDOW`; `Ok(None)` = huỷ. Rẻ nhất: 0 phụ thuộc, ~40 dòng, không `unsafe` (so với `windows-sys` ~70 dòng `unsafe`,
  hộp egui tự vẽ ~150 dòng). Dự phòng miễn phí: kéo thả tệp.
- `ung_dung_mo.rs`: `pub struct MoNen` (Default); `bam_mo(&mut self)` (hoi_duong=false → lỗi dễ hiểu), `mo_tep_bat_ky(&mut self,&Path)`
  theo đuôi: `.xuong.json`→`mo()`; `.npz`→nạp nền `ghep::nguon_tu_tep`; `.glb/.vrm`→nạp nền `ghep::nguon_glb::nguon_tu_glb`;
  `doi_nguon(&mut self, n: NguonGhep)`: thay `tho`, `co_may`, `xem` (giữ `thu_vien`), `thanh_khong_doi_xuong`, xoá `kho/cho_ve/bi_loi/
  dang_bay/da_gui`, `du_an = DuAn::default()`, `lich_su` mới, `do_thi.danh_dau_tang(Than)` (thế hệ TIẾP TỤC tăng → cảnh thay lưới),
  `gui_tho()`; `nhan_mo_nen`, `nhan_tha_tep(ctx)` (`raw.dropped_files`).
- `ghep/nguon_glb.rs`: `pub fn nguon_tu_glb(tep:&Path, goc:&Path)->Result<NguonGhep,String>` = `doc_tep` → `MayNguoiCoDinh(nv)` +
  `KhoTocThat`/`KhoVaiThat`/`KhoClipDong::moi(Some(&nv.khung))`.
- `ung_dung_chay.rs`: không `--gia`, không `--nguon` → `nguon = goc_du_an()/newcharmorph/du_lieu/antonia_e.npz` nếu có (nạp ĐỒNG BỘ
  như `--nguon`, đường GD-7.1 ≤ 3 s); thiếu → nguồn giả + lỗi "Không thấy nhân vật mặc định Antonia ở … — bấm Mở… để chọn tệp".
  Đặt `u.hoi_duong = !d.gia`. KHÔNG đổi `doi_so`/`CACH_DUNG` (khoá test).
- Mức hỗ trợ GLB (ghi vào bảng Thông tin): XEM được; DÁNG NGƯỜI KHÔNG (0 thanh — thẻ hiện "Tệp GLB không có thanh dáng người");
  nút gạt GLB chỉnh ở thẻ Xương; biểu cảm dựng sẵn chạy nếu nút gạt tên ARKit; ĐI BỘ / tóc / áo được nếu khung có tên xương VRM
  (GLB do xưởng xuất, `models/_vrm_names`) và có da — không thì bảng lỗi báo thiếu xương; xuất lại GLB/VRM được.
Test: định tuyến theo đuôi; `doi_nguon` hai lần liên tiếp không sập, thế hệ tăng; GLB tự dựng (`xuong_glb` ghi) mở được; tệp hỏng → lỗi, app sống.

**G2 — Dáng người + tên Việt (sonnet, ~150 code + dữ liệu).** Sửa: `xuong-bang/du_lieu/ten_viet.tsv` (đủ 261 tên charmorph +
`tu` cho "MR", tên 52 núm, 7 clip, 3 bộ, 2 tóc), `xuong-bang/src/{nhom_thanh.rs, tao_than.rs}`; test `xuong-bang/tests/de_dung_ten_viet.rs`.
`NhomThanh::ve`: nhãn = `ten_viet::ten(&t.ten)`, lọc khớp tên Việt HOẶC tên gốc; `CachVe` thêm `chinh: Option<bool>` (chỉ vẽ nhóm chính/
không chính; `None` = tất cả). `BangTaoThan`: tiêu đề "Dáng người", nút "Về mặc định tất cả" (1 bước `day_nhom`), nhóm chính, rồi
`CollapsingHeader "Nâng cao"` gập (mở khi đang lọc). Test: 709 tên mẫu (danh sách cứng trong test) → mọi thanh có nhóm, 7 nhóm chính;
dữ liệu `gia::tao_than()` cho đúng kết quả cũ; tìm "bụng" ra "Bụng phẳng".

**G3 — Dải trên + Quần áo/Tóc + trạng thái (sonnet, ~250).** Tạo/sửa: `xuong-bang/src/{thanh_tren.rs, quan_ao.rs, chon_toc.rs}`,
`xuong-app/src/ung_dung_trang_thai.rs`, `xuong-app/src/ghep/toc_that.rs` (tên = `ten_viet::ten(id)` + " · " + ghi công);
test `xuong-bang/tests/de_dung_thanh_tren.rs`, `xuong-app/tests/de_dung_trang_thai.rs`.
- `BangThanhTren` (Xem=XemBoCuc): 4 nút → `MoTep`/`Luu`/`Xuat(Glb)`/`Xuat(Vrm)`; chữ trạng thái + lỗi đỏ; `vi_tri` theo chữ nút.
- `BangQuanAo` (Xem=XemBoCuc): nút lớn mỗi `xem.chon_do.mon` (chọn = đang mặc), "Cởi hết"; mặc bộ khác = 1 bước.
- `ung_dung_trang_thai.rs`: `pub const VIEC: [&str;9]` ("Đang dựng dáng người", "Đang dựng khung xương", "Đang gắn da",
  "Đang tạo nét mặt", "Đang đội tóc", "Đang mặc áo", "Đang tạo dáng", "Đang ghép hình", ""), `pub fn loi_de_hieu(d:&DongLoi)->String`
  (theo tầng: Vai→"Không mặc được bộ đồ này: …"; Toc→"Không đội được tóc: …"; Tep→"Không mở/ghi được tệp …"), `xem_de_dung(&self)`
  (tầng đầu tiên còn chờ trong `dang_bay` + giây từ `luc_gui`, hiện khi > 0,5 s; "Sẵn sàng" khi xong; thêm `thong_bao_xuat`),
  `dat_co_chu(&mut self, ctx)` (một lần: Body/Button 16, Heading 20, Small 13, Monospace 15).

**G4 — Biểu cảm + chớp/nhìn theo (sonnet, ~220).** Tạo/sửa: `xuong-bang/src/bieu_cam.rs`, `xuong-bang/du_lieu/bieu_cam.tsv`,
`xuong-app/src/ung_dung_mat_song.rs`; test `xuong-app/tests/de_dung_mat_song.rs` (kiểm mọi núm trong bieu_cam.tsv thuộc 37 núm
`xuong_mat::cong_thuc::cong_thuc_goc(n).is_some()`).
- `BangBieuCam` (Xem=XemBoCuc): nút mỗi `ten_viet::bieu_cam()` → `ApMau` (mục 3); ô "Chớp mắt"/"Mắt nhìn theo"; "Chi tiết" gập chứa `BangTaoMat`
  (BangBoCuc giữ `tao_mat` và truyền `&xem.tao_mat`).
- `MatSong { pub chop: bool, pub nhin: bool, .. }` (Default = tắt cả hai để test cũ không bị Mat bẩn định kỳ; `dung_app_tai` bật
  `chop` khi `!d.gia`); `pub fn trong_so(t:f32, chop:bool, nhin:Option<(Vec3,Trs,Trs)>)
  -> [(&'static str,f32);10]` dùng `xuong_mat_song::chop::chop(t, seed, &mut TrongNut)` và `nhin_theo::nhin_theo(diem,&mat_l,&mat_r)->[f32;8]`;
  `buoc_mat_song`: t = đồng hồ app; điểm nhìn = `keo_gizmo.nhin…MayQuay::mat()`; mắt = xương `TenVrm::LeftEye/RightEye`, thiếu → `Head`
  (vị trí `mtd[b]·dau(b)`, quay = phần quay `mtd[b]`); đổi > 0,01 so với lần gửi → `do_thi.danh_dau_tang(Mat)`.
  `phu_mat_song(&self, d:&mut DuAn)`: ghi đè 10 khoá vào `d.mat` của BẢN GỬI THỢ (không vào dự án/hoàn tác/tự lưu).

**G5 — Chuyển động + áo/tóc theo người (opus, ~200).** Sửa: `xuong-bang/src/chuyen_dong.rs` (nút [Đứng] [Đi bộ], tên clip Việt),
`xuong-app/src/ghep/toc_vai.rs`, tạo `xuong-app/src/ung_dung_theo.rs`; test `xuong-app/tests/de_dung_theo.rs`.
- `toc_vai.rs`: `pub fn da_toc(l:&LuoiVe, nv:&NhanVat)->Option<Da>` = `xuong_vai::chuyen_trong_so::da_mot_xuong(n, Head)`;
  `pub fn da_vai(l:&LuoiVe, nv:&NhanVat, than:&[Vec3])->Option<Da>` = `thu_chuyen_trong_so(&Manh{dinh,tam,..Default}, &ThanMac{..})`;
  ghi `du_lieu.da_luoi`. Lỗi → `None` IM LẶNG (không `ghi_chu`: test cũ đếm lỗi = 0).
- `ung_dung_theo.rs`: `pub fn tao_dang(goc:&KetQuaTang, mtd:&[Mat4], the_he:u64)->KetQuaTang` (`xuong_kieu::lbs::lbs_dinh` + pháp tuyến);
  `tao_dang_toc_vai(&self, moi:&mut BTreeMap<TangId,KetQuaTang>)`: khi `moi` có Dong/Toc/Vai và dự án có clip hoặc xoay tay → thay
  `moi[Toc|Vai]` bằng bản tạo dáng (thế hệ = max(Toc|Vai, Dong) để `canh.cap_nhat` nhận, đường `ghi_dinh` rẻ); không clip → giữ nguyên
  (tư thế nghỉ, kết quả test cũ y hệt). `kho` KHÔNG đổi (test đọc kho).
Test: clip giả gập khuỷu + áo giả → đỉnh áo trong cảnh đổi theo giây; không clip → cảnh y hệt trước.

**G6 — Xuất: hộp lưu + tóc/áo/biểu cảm vào tệp (opus, ~230).** Sửa: `xuong-app/src/{ung_dung_ghep.rs, ung_dung_xuat_nen.rs}`,
`xuong-app/src/ghep/{xuat.rs, xuat_gop.rs}`; test `xuong-app/tests/de_dung_xuat.rs`.
- `xuat_gop.rs`: `pub fn gop_xuat(nv:&NhanVat, phu:&[(LoaiBe,&LuoiVe,&Da)])->NhanVat` (nối đỉnh/tam/uv, nối Da CSR, `nhom` mới
  `NhomLuoi{loai:Toc|Vai, vat_lieu:1|2}`, `hinh` giữ nguyên chỉ số thân); `pub fn vat_lieu_cho(nv)->Vec<MoTaVatLieu>` (da/tóc/vải màu phẳng);
  `pub fn bieu_cam_vrm(nv)->Vec<BieuCamVrm>` (preset từ `ten_viet::bieu_cam()` có `vrm`, + custom mỗi hình ARKit có trong `nv.hinh`;
  bỏ bind tới hình không có → không lỗi `kiem-vrm`).
- `ung_dung_ghep.rs::du_lieu_xuat`: có tóc/áo (kho Toc/Vai có `da_luoi`) → trả nhân vật đã `gop_xuat`; kiểm "đang tính" chỉ trên
  {Than, Xuong, Dong, Toc, Vai} (chớp mắt làm Mat bẩn định kỳ, không được chặn xuất). Không tóc/áo → nhân vật y như cũ (byte cũ).
- `xuat.rs::xuat_byte_voi`: `vat_lieu: &vat_lieu_cho(nv)` khi `nv.nhom` có Toc/Vai, ngược lại `&[]`; `them_vrm_mac_dinh` thêm `bieu_cam_vrm`.
- `ung_dung_xuat_nen.rs`: `hoi_duong` → `hop_thoai::hoi(HopTep::Luu{ten_goi_y: ten_goc_xuat(), duoi})` → luồng xuất ghi đúng đường
  (`ghi_tep(.., cho_de=true)`, hộp Windows đã hỏi ghi đè); huỷ → "Đã huỷ xuất"; `hoi_duong=false` → đường cũ (test giữ nguyên).
Test: áo giả + tóc giả → GLB đọc lại có 3 primitive, số đỉnh = thân+tóc+áo; VRM `xuong-kiem-vrm` 0 lỗi; không đồ → số đỉnh = thân.

Sau G1–G6: MỘT agent sonnet chạy `cargo test -p xuong-bang -p xuong-app --offline` + cổng `cong --mien gd`, `--mien xem`; MỘT review; gom sửa.

## 6. C và D: làm được ngay vs CẦN MIỀN KHÁC CẤP

| Việc | Làm NGAY bằng interface có sẵn | Giới hạn còn lại |
|---|---|---|
| C. Tóc theo đầu khi đi | `xuong_vai::chuyen_trong_so::da_mot_xuong(n, Head)` + `xuong_kieu::lbs::lbs_dinh` ở bước Ve (G5) | cứng, không đung đưa |
| C. Áo theo thân khi đi | `xuong_vai::chuyen_trong_so::thu_chuyen_trong_so(&Manh,&ThanMac)` + `lbs_dinh` (G5) | không vật lý; váy dài có thể rách giữa 2 chân |
| D. Tóc + áo vào GLB/VRM | `NhanVat.nhom` nhiều primitive chung skin (`xuong-xuat/src/luoi.rs`) + `GoiXuat.vat_lieu` (G6) | màu phẳng, chưa ảnh vải |
| D. Biểu cảm vào tệp | 37 hình ARKit đã trong `nv.hinh` (GLB morph); VRM `ThemVrm.bieu_cam: Vec<BieuCamVrm>` (G6) | 15 núm thiếu hình (cheekPuff, mouthRoll…) |
| B. Chớp / nhìn theo | `xuong_mat_song::chop::chop`, `nhin_theo::nhin_theo` (G4) | mắt = hình eyeLook (không xoay xương mắt) |

**CẦN MIỀN KHÁC CẤP (chữ ký đề nghị):**
1. MAT — đủ 52 núm + xương mặt vào nhân vật (thay `ghep/mat_nguon.rs`):
   `xuong_mat_khop::gan_mat_game(nv: &mut xuong_kieu::kieu::NhanVat, g: &xuong_mat::MatGame, nen: &[Vec3]) -> Result<(), LoiMat>`
   — thay `nv.dinh` bằng `nen`, thêm 52 `Hinh` tên ARKit, thêm `g.xuong` vào `nv.khung` (cha = Head), trộn `g.da` vào `nv.da`.
   `xuong_mat::lai_xuong_mat(g: &MatGame, w: &TrongNut, xuong_dau: usize, tt: &mut TuThe)` — ghi TRS cục bộ xương mặt (hàm, mắt)
   theo trọng số núm, để tầng Dong cộng vào tư thế. (Đã có `dung_mat_game(nv,&du)->Result<(MatGame,Vec<Vec3>),LoiMat>`.)
2. VAI — áo lắc theo bước đi (thay LBS cứng của G5):
   `xuong_vai::theo_buoc::VaiDong::moi(ao: &Manh, da: &Da, than: &ThanMac) -> Result<VaiDong, String>`;
   `VaiDong::buoc(&mut self, dinh_than_tu_the: &[Vec3], ma_tran_da: &[Mat4], dt: f32) -> &[Vec3]` (≤ 4 ms/khung ở release).
   Và `mac_nghi` trả sẵn `Manh.da = Some(..)` để app khỏi `thu_chuyen_trong_so`:
   `xuong_vai::mac_nghi::mac_nghi(bo: BoDo, than: &ThanMac, kc: &dyn TruongKc, cao: Option<f32>) -> (BoDo /*manh.da Some*/, Vec<(String,f32)>)`.
3. TOC — tóc có xương lò xo (đung đưa + `springBone` trong VRM), từ GLB "with bones":
   `xuong_toc::nguon_toc::toc_co_xuong(tho: &LuoiToc, nv: &NhanVat, hop_dau: (Vec3, Vec3)) -> Result<KetQuaToc, String>`
   (lưới đã căn + xương tóc + da + chuỗi lò xo), rồi app dùng `xuat_lo_xo::xuat(&kq, &nv.khung)` cho `ThemVrm.lo_xo`.
   Và chốt (đã thấy trong src) `xuong_toc::hop_dau_than::hop_dau(nv: &NhanVat) -> (Vec3, Vec3)` để app bỏ `hop_dau` riêng ở `ghep/toc_that.rs`.

## 7. Rủi ro + cố ý KHÔNG làm

- Rủi ro: mở Antonia đồng bộ có thể > 3 s ở bản debug (cửa sổ chậm hiện) → nếu khó chịu, dùng `mo_tep_bat_ky` nền của G1.
  Đổi nguồn khi thợ cũ đang mặc áo 47 s: luồng cũ chạy nốt rồi tự thoát (không chặn UI, tốn RAM tạm). Mặc áo chặn tạo dáng
  (thứ tự tầng) → hình đứng yên tới khi mặc xong; dòng trạng thái báo "Đang mặc áo… N s". LBS áo/tóc ở luồng chính mỗi khung
  (~30 k đỉnh, vài ms release). Hộp thoại PowerShell mất ~0,5–1 s để hiện; có thể nằm sau cửa sổ (form TopMost giảm rủi ro).
  Vùng 3D 50 %: dải trên phải đúng 1 dòng ở 1280 điểm (test `bo_cuc.rs` đo cỡ chữ mặc định egui).
- KHÔNG làm: không thêm biến thể `Lenh`, không thêm trường vào kiểu bị dựng literal (mục 1), không đổi cạnh đồ thị tầng,
  không trait mới, không crate mới (kể cả `rfd`), không mở GLB bằng dòng lệnh (khoá test), không mô phỏng vải/tóc,
  không ảnh/vật liệu thật cho áo, không đổi tên bin, không sửa `xuong-ve`/`xuong-anh`.
