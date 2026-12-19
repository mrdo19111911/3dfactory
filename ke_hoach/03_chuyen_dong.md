# 03 — Miền CHUYỂN ĐỘNG (mã DONG)
> **Bản gộp 2026-12-10:** đã sửa theo `KIEN_TRUC.md` (file đó thắng khi khác). Đợt toàn cục + trạng thái: `CHECKLIST.md`. Câu hỏi: `CAU_HOI.md`.

## 1. Mục đích
Sinh, sửa, trộn và nhập chuyển động cho bộ khung VRM: chuyển các động tác thủ tục của `bo_xuong` (đi bộ có đáp
gót, thở, thử biên độ), thêm động tác mới (đứng nghỉ có sức nặng, chạy, ngồi, quay người), IK (chân bám sàn, tay với
đích, nhìn theo), trộn/chuyển tiếp/xếp lớp, dòng thời gian, nhập BVH và gán sang khung VRM, giới hạn khớp.
Đầu ra duy nhất là `ChuyenDong` (kiểu của LOI) cho xương chính; xương phụ do miền DA nướng sau.
Mọi động tác KHÔNG dựa vào roll của xương: viết xoay theo hướng thế giới rồi đổi về cục bộ (như `_dong_xoay.py`).

## 2. Cây crate/module (6 crate, mỗi crate: `lib.rs` chỉ `pub mod`, `kieu.rs`, `gia.rs`)
```
crates/xuong-dong/            NỀN: trait bộ sinh, công cụ xoay, khớp bản lề, giới hạn khớp
  src/kieu.rs                 trait BoSinhDongTac, ThamSo, MoTaThamSo, DongTacRa, KhoangCham, Ben, LoiDong
  src/gia.rs                  khung người giả 54 xương (+ngón, bỏ xương tuỳ chọn, roll ngẫu nhiên xorshift)
  src/huong.rs                TRUOC=(0,0,1), TRAI=(1,0,0), LEN=(0,1,0), SAN y=0; huong(), truc_gap(), don_vi()
  src/xoay_tg.rs              xoay_the_gioi, delta_cha, dat_delta, dat_tinh_tien_tg (port _dong_xoay)
  src/tra_xuong.rs            chi_so(khung, TenVrm, bat_buoc), can(khung, ds, dong_tac) → LoiDong::ThieuXuong
  src/khop.rs                 truc_ban_le, goc_gap, quay_toi_goc, q_xoan_ve (port _dong_khop BẢN MỚI NHẤT) (dựa trên xuong_kieu::khop_tn)
  src/xuong_don.rs            goc_don, dat_canh_tay — nhịp vai–bả vai (port _dong_khop BẢN MỚI NHẤT)
  src/tay.rs                  co_ngon, q_ha_tay, nam_tay (port _dong_tay)
  src/de_chan.rs              mui_nghi, diem_de (gót, đế, đầu ngón) — dùng chung cho IK và đo
  src/gioi_han.rs             tách swing–twist theo trục suy từ khung; kiểm/kẹp một xương
  src/gioi_han_bang.rs        bảng giới hạn giải phẫu (độ) theo TenVrm
crates/xuong-dong-ik/
  src/hai_doan.rs             IK giải tích hai đoạn (port ik_hai_doan) + báo khoảng thiếu khi ngoài tầm
  src/buoc.rs                 noi_muot, quy_dao_buoc (đáp gót–lăn–đẩy mũi), ban_chan_tu_mui (port _dong_chan)
  src/chan.rs                 dat_chan: đùi/ống/bàn/ngón theo đích cổ chân thế giới (port _dong_chan)
  src/tay_dich.rs             tay với điểm đích: vai→cổ tay, hướng khuỷu (pole), hướng bàn tay tuỳ chọn
  src/nhin.rs                 nhìn theo điểm: chia góc cổ/đầu/(mắt), kẹp giới hạn, làm mượt khi đích nhảy
  src/bam_san.rs              hậu xử lý cho clip bất kỳ: dò khoảng chạm, khoá điểm tì, IK chân sửa lại
crates/xuong-dong-tac/        mỗi động tác một module sau trait BoSinhDongTac
  src/dang_ky.rs              danh_sach() -> Vec<Box<dyn BoSinhDongTac>>
  src/di_bo/{mod,hong,than,chan,ha_hong,tay}.rs   port _dong_di (mỗi file một hàm như bản Python)
  src/di_bo/goi_tru.rs        tuỳ chọn: hông nhún theo pha để gối chân trụ duỗi gần thẳng
  src/tho.rs                  port dong_tac.tho
  src/thu_bien_do/{mod,ban_le,vai,than_dau,ngon}.rs   port _dong_thu (meta doan, goc_do)
  src/dung_nghi.rs            đứng nghỉ dồn trọng một chân (contrapposto) + đung đưa trọng tâm
  src/chay.rs                 chạy có pha bay
  src/ngoi.rs                 đứng → ngồi ghế cao h → giữ → đứng lên (+ biến thể ngồi giữ lặp kín)
  src/quay_nguoi.rs           quay tại chỗ góc tham số bằng bước chân, thân dẫn trước
crates/xuong-dong-tron/
  src/noi_suy.rs              slerp/nlerp chọn bán cầu, lấy mẫu tại thời điểm giây, đổi fps (dùng toan::slerp_ngan của lõi)
  src/tron.rs                 trộn N clip theo trọng số, đồng bộ pha theo meta chu kỳ
  src/chuyen_tiep.rs          trộn chéo + quán tính (inertialization)
  src/lop.rs                  xếp lớp cộng (additive) + mặt nạ nhóm xương
  src/dong_thoi_gian/{kieu_dtg,cat,ray,nuong}.rs   clip, cắt, lặp, tốc độ, ray, nướng ra ChuyenDong
crates/xuong-dong-nhap/
  src/bvh_doc.rs              tách từ + cây HIERARCHY/MOTION, lỗi có số dòng
  src/bvh_sang_cd.rs          Euler theo thứ tự kênh → quaternion, OFFSET → khung nghỉ, đơn vị + trục
  src/bvh_ghi.rs              ghi ChuyenDong ra BVH (để thử khứ hồi và trao đổi)
  src/ten_xuong.rs            bảng tên → TenVrm (Mixamo, CMU/MotionBuilder, Rigify DEF-, VRoid) + chuẩn hoá L/R
  src/gan_vrm.rs              gán sang khung VRM theo hướng đoạn thế giới, sửa lệch tư thế nghỉ, tỉ lệ gốc
  src/sau_nhap.rs             dò chạm + bam_san + kẹp giới hạn khớp
crates/xuong-dong-do/         đo, dùng làm tiêu chuẩn pass cho mọi mục trên
  src/{truot,chim,lap_kin,gia_toc,doi_xung,gioi_han_do,sai_so_ik,trong_tam,nguong,bao_cao,ve_svg}.rs
  examples/do_dong_mau.rs     (xuong-dong-do) thử khói bảng PASS/FAIL trên khung giả; bản chạy mọi động tác thật là xuong-dong-tac/examples/do_dong.rs
xuong/vang_py/sinh_dong.py (+ sinh_dong_bvh.py chạy Blender nền) → xuong/vang/dong/*.npz (golden, KIEN_TRUC #32)
```

## 3. Interface
```rust
// xuong-dong/src/kieu.rs  (dùng BoKhung, ChuyenDong, TenVrm, Q, V3, M3 của xuong-kieu; mọi số f64)
// V3/M3/Q = glam DVec3/DMat3/DQuat (f64) dùng NỘI BỘ DONG; BoKhung, ChuyenDong của lõi là f32 — đổi ở biên (KIEN_TRUC #6).
// TenVrm lấy từ xuong-kieu (LOI-1.8); meta của ChuyenDong là BTreeMap<String,String> (JSON).
pub enum Ben { Trai, Phai }
pub struct MoTaThamSo { pub ten: &'static str, pub nho: f64, pub lon: f64, pub mac_dinh: f64, pub don_vi: &'static str }
pub struct ThamSo { pub fps: f64, pub gia_tri: BTreeMap<&'static str, f64> }   // thiếu khoá → mặc định
pub struct KhoangCham { pub ben: Ben, pub diem: &'static str /*got|de|dau_ngon*/, pub tu: usize, pub den: usize }
pub struct DongTacRa { pub cd: ChuyenDong, pub cham: Vec<KhoangCham>, pub moc: Vec<(String, f64)> }
pub enum LoiDong { ThieuXuong(Vec<TenVrm>), ThamSoSai(String), NgoaiTam(String), BvhHong { dong: usize, ly_do: String } }
pub trait BoSinhDongTac: Send + Sync {
    fn ten(&self) -> &'static str;
    fn tham_so(&self) -> &'static [MoTaThamSo];          // GD sinh thanh trượt từ đây
    fn xuong_can(&self) -> &'static [TenVrm];
    fn sinh(&self, khung: &BoKhung, ts: &ThamSo) -> Result<DongTacRa, LoiDong>;
}
// xuong-dong-ik
pub fn ik_hai_doan(goc: V3, dich: V3, dai1: f64, dai2: f64, huong_gap: V3) -> (V3, V3, f64 /*thiếu, m*/);
pub fn dat_chan(k: &BoKhung, cd: &mut ChuyenDong, ben: Ben, co_chan: &[V3], d_ban: Option<&[M3]>, d_ngon: Option<&[M3]>);
pub fn voi_tay(k: &BoKhung, cd: &mut ChuyenDong, ben: Ben, dich: &[V3], huong_khuyu: V3, huong_tay: Option<&[M3]>) -> Vec<f64>;
pub fn nhin_theo(k: &BoKhung, cd: &mut ChuyenDong, dich: &[V3], phan: &[(TenVrm, f64)]) -> Vec<V3> /*hướng nhìn → MAT*/;
pub fn bam_san(k: &BoKhung, cd: &mut ChuyenDong, cham: Option<&[KhoangCham]>) -> Vec<KhoangCham>;
// xuong-dong-tron
pub fn lay_mau(cd: &ChuyenDong, giay: f64) -> TuThe;   pub fn doi_fps(cd: &ChuyenDong, fps: f64) -> ChuyenDong;
pub fn tron(ds: &[(&ChuyenDong, f64)], dong_bo_pha: bool) -> ChuyenDong;
pub fn chuyen_tiep(a: &ChuyenDong, b: &ChuyenDong, tai_giay: f64, dai_giay: f64, kieu: KieuChuyenTiep) -> ChuyenDong;
pub fn cong_lop(goc: &ChuyenDong, lop: &ChuyenDong, mat_na: &[f64] /*B*/, trong_so: f64) -> ChuyenDong;
pub struct DoanClip { pub nguon: usize, pub vao: f64, pub ra: f64, pub bat_dau: f64, pub toc_do: f64,
                      pub so_lap: u32, pub tron_vao: f64, pub tron_ra: f64 }
pub struct Ray { pub doan: Vec<DoanClip>, pub mat_na: Vec<f64>, pub cong: bool }
pub struct DongThoiGian { pub clip: Vec<ChuyenDong>, pub ray: Vec<Ray> }
impl DongThoiGian { pub fn nuong(&self, fps: f64) -> ChuyenDong; pub fn cat(&mut self, ray: usize, giay: f64); }
// xuong-dong-nhap
pub fn doc_bvh(chu: &str) -> Result<Bvh, LoiDong>;
pub fn bvh_sang_cd(b: &Bvh, don_vi_m: f64, truc: DoiTruc) -> (BoKhung, ChuyenDong);
pub fn anh_xa_ten(ten: &[String]) -> (BTreeMap<TenVrm, usize>, Vec<String> /*không nhận ra*/);
pub fn gan_vrm(nguon: &BoKhung, cd: &ChuyenDong, anh_xa: &BTreeMap<TenVrm, usize>, dich: &BoKhung) -> ChuyenDong;
// xuong-dong-do  (mọi hàm thuần, chỉ cần BoKhung + ChuyenDong + FK của LOI)
pub struct KetQuaDo { pub truot_mm: f64, pub chim_mm: f64, pub lap_ti_so: f64, pub gia_toc_max: f64,
                      pub gai: f64, pub doi_xung_mm: f64, pub doi_xung_do: f64, pub vuot_gioi_han: (usize, f64) }
pub fn do_tat_ca(k: &BoKhung, ra: &DongTacRa, nguong: &Nguong) -> (KetQuaDo, bool /*PASS*/);
```
Dữ liệu giả: `gia.rs` của mỗi crate — khung người giả (roll ngẫu nhiên, có/không ngón, thiếu Toes/Shoulder/neck),
ChuyenDong giả (đứng nghỉ; con lắc một xương; clip "trượt chân 30 mm"; clip "chìm sàn 5 mm"; clip có gai gia tốc),
BVH giả viết tay (3 và 6 kênh, End Site, thứ tự ZXY/YXZ, CRLF, file hỏng). Mỗi crate chạy + test được khi các crate
DONG khác chỉ có thân giả.

## 4. Phụ thuộc
- Vào: `xuong-kieu` (LOI): BoKhung, ChuyenDong, TenVrm, toán quaternion/ma trận, FK, đọc .npz. Không gì khác.
- Trong miền: `xuong-dong` ← ik, tac, tron, nhap, do. `tac` ← ik. `nhap` ← ik (bam_san). `do` chỉ ← `xuong-dong`.
- Ra: XEM phát/vẽ; GD đọc `tham_so()` và sửa `DongThoiGian`; DA nướng xương phụ lên `ChuyenDong`;
  MAT nhận hướng nhìn; XUAT ghi animation; KIEM gọi `xuong-dong-do`.

## 5. Checklist
Ngưỡng chung (đặt trong `nguong.rs`, 30 fps, đo tại đầu/đuôi xương và điểm tì đế chân; đổi ngưỡng phải hỏi người dùng):
G-golden: hàm f64 nội bộ lệch Python < 1e-9; vị trí khớp thế giới tính từ ChuyenDong f32 lệch ≤ 2e-5 m, hướng xương ≤ 1e-4 rad (ngưỡng lõi `xuong_vang::nguong`), so THẾ GIỚI vì roll giả khác nhau.
T-truot: điểm tì trong khoảng chạm dời ngang ≤ 1 mm (thủ tục), ≤ 3 mm (nhập/trộn); `tai_cho` trừ vận tốc đất.
T-chim: điểm thấp nhất đế ≥ −0,5 mm mọi khung. T-lap: |bước cuối→đầu| ≤ 1,5 × max |bước liền kề| cho vị trí và
vận tốc. T-gia-toc: max gia tốc khớp ≤ 1,05 × bản Python (port); đi ≤ 60, chạy ≤ 250, nghỉ/thở ≤ 2 m/s²;
gai ≤ 4; gia tốc lớn nhất < 0,1 m/s² thì gai = 0 (2026-12-11, quyết định người dùng qua điều phối). Định nghĩa gai (2026-12-11, sửa sau đợt kiểm 5): CŨ — đỉnh một khung theo gia tốc: ngược = min(−d[f]·d[f−1], −d[f]·d[f+1]) / |d[f]|, tỉ số = ngược / max(|d[f−2]|, |d[f+2]|, 0,01·max, 0,001) (d = sai phân bậc 2, m/s²) — bị chấm TRƯỢT: nền là gia tốc của chính khớp nên gai 1–2 cm trên clip thật lọt 222/462 ca, khung 0, 1, F−2, F−1 clip không lặp không đo được, gai xoay ở xương lá không hiện. MỚI — PHẦN DƯ NỘI SUY (mét, không phụ thuộc fps): chuỗi đo = vị trí mỗi đầu xương + ngọn ảo xương lá (đầu + trục·dài) + với mỗi cặp CỨNG (6 điểm gần nhất ở khung 0, trung vị |khoảng cách − trung vị| < 0,1 mm) véc-tơ p_j − p_k và độ dài |p_j − p_k|. Mỗi chuỗi, mỗi khung f: cửa 7 khung chứa f (lặp: f±3 lấy vòng; không lặp: kẹp trong clip ⇒ ngoại suy một phía ở hai đầu), khớp bậc ba bình phương tối thiểu qua 6 khung còn lại; e = min(|c[f] − bậc ba(f)|, |c[f] − ngoại suy bậc hai 3 khung trái|, … phải) (gãy vận tốc một phía → e ≈ 0); ρ = √(Σ phần dư²/2) của 6 khung (độ nhám không gồm f); thang = max(1 mm, 1,2·γ·ρ, 2·trung vị sạch e của chuỗi), γ bù ngoại suy ở hai đầu; gai = max e / thang. Một khung lệch D trên khớp trơn → D/1 mm (2 cm → 20); cụm 3 khung liền → ≤ 2,9 (trừ khi chạm 4 khung đầu/cuối clip không lặp); NaN/vô cực → +∞. Số (cũ → mới): di_bo 0,13 → 1,81, chay → 1,93, quay_nguoi 0 → 1,65, thu_bien_do 0 → 1,19, ngoi → 1,56, tho/dung_nghi 0 (luật < 0,1 m/s²); gai giả ra_gai_gia 50 → 50. Còn lọt: gai 1 cm ngang ở GỐI (leftLowerLeg) đúng pha vung chân của đi/chạy — phần dư thật của gối ở 30 fps đã ~1 cm và chân gần thẳng nên độ dài xương không đổi. T-doi-xung: trái ↔ phản chiếu phải (lệch pha 0,5 với đi/chạy) ≤ 1 mm, ≤ 0,5°.
T-ik: chân ≤ 0,1 mm, tay ≤ 1 mm, nhìn ≤ 1° (khi đích trong tầm/giới hạn). T-gioi-han: 0 khung vượt quá 0,5°.
TỒN: sửa chuyển động sải dài + chạy (cổ chân vượt giới hạn gập mu 30° thêm ~5°; gối trụ sải dài) — chưa tính đạt, sửa sau (2026-12-11, người dùng uỷ quyền quyết ở phiên DONG: 'bạn quyết hộ tôi đi').

Quy tắc file: DONG-0.2 tạo MỌI file ở mục 2 với chữ ký + thân giả; từ đó mỗi file chỉ do mục ghi ở cột 4 sửa.
Mỗi mục sở hữu thêm file test `tests/<tên module>.rs` cùng tên. Lệnh chung: `cargo test -p <crate> --test <tên>`.

| ID | việc | tiêu chuẩn pass | file sở hữu | phụ thuộc | cỡ | trạng thái |
|---|---|---|---|---|---|---|
| DONG-0.1 | Script Python sinh golden từ bản `bo_xuong` đã chốt ở GHEP-0.3 (sinh lại khi sha256 đổi) | `python xuong/vang_py/sinh_dong.py` ghi ≥ 12 npz: khung giả hạt 0/1, có/không ngón, thiếu Toes+Shoulder; di_bo (3 bộ tham số, tai_cho T/F), tho, thu_bien_do; mẫu đơn vị (1000 ca ik_hai_doan, quy_dao_buoc lưới u 1000 điểm, truc_ban_le/quay_toi_goc, goc_don, ban_chan_tu_mui); npz ghi ngày + sha256 các `_dong_*.py`; `pytest bo_xuong/tests` xanh trước khi sinh; đổi trục bằng hằng C của NGUON | `xuong/vang_py/sinh_dong.py`, `xuong/vang/dong/*.npz` | GHEP-0.3, LOI-3.2 | M | chưa |
| DONG-0.2 | Khung 6 crate: Cargo.toml, lib.rs, kieu.rs đủ chữ ký mục 3, mọi file mục 2 với thân giả | `cargo build` + `cargo test` 6 crate xanh; mỗi crate chỉ phụ thuộc `xuong-kieu` (+ crate DONG theo mục 4); 0 file > 200 dòng; lib.rs chỉ `pub mod` | `xuong-dong*/Cargo.toml`, `*/src/lib.rs`, `*/src/kieu.rs` | LOI-1.1 | M | chưa |
| DONG-0.3 | Khung người giả + dữ liệu giả các crate | khung giả 54 xương (+30 ngón) đối xứng x: lệch ≤ 1e-12; `bo=[...]` nối lên tổ tiên đúng như Python; nạp khung golden cho ra cùng đầu/đuôi < 1e-9 m | `*/src/gia.rs` | 0.2 | S | chưa |
| DONG-1.1 | Hướng + xoay thế giới + tra xương | so golden < 1e-9; đổi roll ngẫu nhiên 10 lần: hướng thế giới mọi xương không đổi (≤ 1e-9) | `huong.rs`, `xoay_tg.rs`, `tra_xuong.rs` | 0.2 | M | chưa |
| DONG-1.2 | Khớp bản lề — port `_dong_khop.py` VÒNG 2 (md5 `b0c0f3ec…`): ĐƯỜNG CHÍNH `phan_ra` + `q_gap` (tổ hợp ba phép quay); `truc_ban_le`/`quay_toi_goc` một trục chỉ giữ chữ ký, BỎ ngưỡng 0,5° (quyết định người dùng 2026-12-11, `bao_cao/codex_tu_van.md` B2) | góc tuyệt đối đo TRÊN HÌNH SAU KHI QUAY = yêu cầu ± 0,01° trên 0–150°, gập sẵn 0/2/5/20° × trước/chéo/ngang/ngược × toi ±TRUOC; trục gập f đổi ≤ 0,2 /° và phép quay đầu ra liên tục khi quét qua chi thẳng; bất biến phép cứng + roll; suy biến không panic; golden chính thức (q ≡ −q, < 1e-9 rad, ô sát biên 1e-7) CHỈ chấm khi pytest Python xanh và golden sinh lại (tới lúc đó test `#[ignore]`) | `khop.rs` | 1.1, 0.1 | M | chưa |
| DONG-1.3 | Xương đòn + tay + đế chân | goc_don, q_ha_tay, nam_tay, diem_de lệch golden < 1e-9; tay nâng 150°: hướng cánh tay cuối = q_tg ± 0,01° | `xuong_don.rs`, `tay.rs`, `de_chan.rs` | 1.1, 0.1 | M | chưa |
| DONG-1.4 | Giới hạn khớp: bảng + swing–twist + kẹp | bảng đủ mọi xương VRM bắt buộc; 30 ca viết tay (trong/ngoài/biên) đúng; kẹp lặp lại không đổi (≤ 1e-12); bài thu_bien_do mặc định nằm trong giới hạn (0 khung vượt); giới hạn xoắn bàn tay (leftHand/rightHand) ±90° (2026-12-11, quyết định người dùng qua điều phối: 'theo đề nghị của bạn cả các câu'); gập mu cổ chân (gập lên) 20° → 30° (2026-12-11, quyết định người dùng qua điều phối); sải dài và chạy còn vượt thì KHÔNG nâng tiếp — ghi tồn kèm số đo, sửa chuyển động sau; CÁCH ĐO khớp bản lề (khuỷu, gối) (cũ: trục gập từ hướng tham chiếu của bảng, góc tương đối so với nghỉ → mới: trục bản lề thật từ hình học nghỉ của khung + cộng góc gập nghỉ, `CachDoBanLe::HinhHoc`; `TuyChonDo::CU` giữ để so; bảng giới hạn và ngưỡng giữ nguyên; đo và kẹp cùng định nghĩa; khung giả trùng bit cũ) (2026-12-12, người dùng duyệt qua điều phối: 'cho đổi cả hai cách chấm'); số trên khung thật antonia_e (`do_dong_that`, vuot khung/độ): trước di_bo 32/15,54 · thu_bien_do 58/80,24 · dung_nghi 180/12,35 · chay 18/44,15 · ngoi 121/12,35; sau di_bo 6/1,57 (cổ chân, ngón chân) · thu_bien_do 8/1,36 (leftLowerLeg/rightLowerLeg) · dung_nghi, chay, ngoi 0/0 | `gioi_han.rs`, `gioi_han_bang.rs` | 1.1 | M | chưa |
| DONG-2.1 | IK hai đoạn | 1000 ca golden < 1e-9; trong tầm: đầu mút sai ≤ 1e-6 m; ngoài tầm: duỗi thẳng về đích, trả thiếu đúng ± 1e-9; 10⁵ lần < 20 ms | `hai_doan.rs` | 1.1 | S | chưa |
| DONG-2.2 | Quỹ đạo bước + bàn chân từ mũi | quy_dao_buoc, noi_muot, ban_chan_tu_mui lệch golden < 1e-9; vận tốc mũi trong pha chạm = vận tốc đất ± 1e-6 m/s | `buoc.rs` | 1.3, 0.1 | M | chưa |
| DONG-2.3 | Đặt chân theo đích | cổ chân sai ≤ 0,1 mm (T-ik); lệch golden dat_chan < G-golden | `chan.rs` | 2.1, 1.1 | M | chưa |
| DONG-2.4 | Tay với điểm đích | 500 đích ngẫu nhiên trong tầm: sai ≤ 1 mm; khuỷu về phía pole ± 2°; góc khuỷu trong giới hạn; ngoài tầm: sai = khoảng thiếu ± 1 mm | `tay_dich.rs` | 2.1, 1.2, 1.4 | M | chưa |
| DONG-2.5 | Nhìn theo | hướng mặt lệch đích ≤ 1° khi trong giới hạn; ngoài giới hạn: kẹp, 0 khung vượt; đích nhảy 90° tức thì: gia tốc góc đầu ≤ 3000°/s² | `nhin.rs` | 1.1, 1.4 | M | chưa |
| DONG-2.6 | Bám sàn hậu xử lý | clip giả trượt 30 mm → ≤ 2 mm; chìm 5 mm → ≥ −0,5 mm; khoảng chạm tự dò khớp khoảng thật ± 1 khung; gai ≤ 4 (gia tốc lớn nhất < 0,1 m/s² → gai = 0 (2026-12-11, quyết định người dùng qua điều phối)) | `bam_san.rs` | 2.3, 1.3 | M | chưa |
| DONG-3.1 | Port đi bộ có đáp gót | G-golden với 3 bộ tham số × tai_cho T/F; T-truot ≤ 1 mm; T-chim; T-lap; T-doi-xung; T-gioi-han chấm ở bộ tham số mặc định (bộ sải dài: ghi tồn) (2026-12-11, quyết định người dùng qua điều phối); meta (toc_do, ti_le_*) lệch < 1e-9, riêng `ha_hong` 1e-9 → 1e-7 (giới hạn khung f32; Python chạy trên f32 cũng lệch 1,59e-8) (2026-12-11, quyết định người dùng qua điều phối); < 10 ms/clip; `giu_co_chan` (hàm `di_bo_giu_co_chan`) là tuỳ chọn THỬ NGHIỆM, mặc định tắt, không thuộc tiêu chuẩn chấm của 3.1 (cũ: chưa quy định → mới: ngoài tiêu chuẩn) (2026-12-11, điều phối quyết theo uỷ quyền người dùng); TỒN: bật ở sải 0,75 hết vượt cổ chân (4,88° → 0°) nhưng gia tốc tăng 1,067× (đích 1,05× chưa đạt); sải 0,80 còn vượt 2,33°, 0,85 còn 5,69° | `di_bo/{mod,hong,than,chan,ha_hong,tay}.rs` | 2.2, 2.3, 1.2, 1.3 | L | chưa |
| DONG-3.2 | Port thở | G-golden; T-lap; đầu: hướng nhìn lệch nghỉ ≤ 0,2°; gia tốc ≤ 2 m/s² | `tho.rs` | 1.1, 1.3 | S | chưa |
| DONG-3.3 | Port thử biên độ (bản mới nhất) | G-golden; meta doan/goc_do lệch < 0,01°; góc đo trên khung đạt góc tối đa ± 0,1° mỗi đoạn; T-chim: chấm → MIỄN (vẫn in số; bài thử, không phải động tác dùng thật; Python cũng chìm −46,265 mm ở đoạn gap_goi) (2026-12-11, người dùng uỷ quyền quyết ở phiên DONG: 'bạn quyết hộ tôi đi') | `thu_bien_do/*.rs` | 1.2, 1.3, 1.4 | M | chưa |
| DONG-3.4 | Gối chân trụ duỗi gần thẳng (tham số `goi_tru`, tắt = y bản Python) | bật: góc gối tuyệt đối chân trụ ở u ∈ [0,10; 0,30] trong [1°; 6°] (Python "hiện ~11°" → "15–22° trong cửa sổ trụ (đo 2026-12-11)") (2026-12-11, quyết định người dùng qua điều phối); tiêu chuẩn áp cho sải ≤ 0,65 m trên khung giả (≈ 0,79 × chiều dài chân); sải dài hơn ghi tồn kèm số đo, không tính đạt (2026-12-11, quyết định người dùng qua điều phối); gia tốc hông ≤ 1,2 × lúc tắt; T-truot, T-chim, T-lap giữ; tắt: G-golden | `di_bo/goi_tru.rs` | 3.1 | M | chưa |
| DONG-4.1 | Đứng nghỉ có sức nặng | trọng tâm chiếu trong đa giác đế chân trụ 100% khung; hông nghiêng 3–8°, vai nghiêng NGƯỢC dấu; gối trụ ≤ 5°, gối chân nghỉ 10–25°; T-truot ≤ 0,5 mm; T-chim; T-lap; đổi bên = phản chiếu ≤ 1 mm | `dung_nghi.rs` | 2.3, 1.4, 7.4 (7.7 → 7.4: bảng không có mục 7.7 (2026-12-11, quyết định người dùng qua điều phối)) | M | chưa |
| DONG-4.2 | Chạy | pha bay đo được = tham số ± 2% chu kỳ (10–25%); tốc độ 2,5–5 m/s; sải 0,8–2,0 m → 0,85–1,7 × chiều dài chân (= 0,7–1,4 m trên khung giả chân 0,82 m) (2026-12-11, quyết định người dùng qua điều phối); gối chân đáp 15–30°; T-truot; T-chim; T-lap; T-doi-xung; gia tốc ≤ 250 m/s² | `chay.rs` | 2.2, 2.3, 3.1 | L | chưa |
| DONG-4.3 | Ngồi xuống / đứng lên | đáy chậu chạm mặt ghế h ± 5 mm (h = 0,40–0,55 m); bàn chân trượt ≤ 1 mm; trọng tâm trên đế chân tới lúc chạm ghế; gối/háng trong giới hạn; biến thể giữ: T-lap; (2026-12-12, điều phối đồng ý) đầu cúi theo thân; tay đưa ra trước làm đối trọng (tới ~150° ở bản mặc định, bản B `tay_truoc_toi_da` 90 thì trọng tâm sau gót 8,61 mm (A45) / 9,18 mm (A0) — chờ người dùng chọn bản A/B); trần ngả thân 60°; đoạn tì ghế chỉ được bỏ qua khi đáy chậu ở mặt ghế ± 5 mm | `ngoi.rs` | 2.3, 1.4, 7.4 (7.7 → 7.4: bảng không có mục 7.7 (2026-12-11, quyết định người dùng qua điều phối)) | L | chưa |
| DONG-4.4 | Quay người tại chỗ | hướng hông cuối = góc ± 1° (90°, 180°, −90°); đầu dẫn trước hông 2–6 khung; chân trụ trượt tại điểm xoay ≤ 2 mm; T-chim; ghi chú hành vi (2026-12-11, điều phối quyết theo uỷ quyền người dùng): clip tự dài hơn `giay` khi quay nhanh (tệ nhất 3,6×; khung thiếu cổ 4,5×), số bước tự đổi (180° → 7 bước; bớt bước khi mỗi lần vung < 5 khung), có meta `giay_xin`/`giay_thuc`/`so_buoc_xin`/`so_buoc`; (2026-12-12, điều phối đồng ý) mặc định `giay` 1,5 → 2,3 s (có pha dồn trọng tâm sang chân trụ; 90° → 2,30 s, 180° → 4,53 s); chấm trọng tâm theo bao lồi 2D của đế chân đang chạm, 0 mm (bề ngang đế = 0 vì khung chưa có dữ liệu bề ngang bàn chân, xem `yeu_cau/dong_gui_nguon.md`) | `quay_nguoi.rs` | 2.2, 2.3, 2.5 | L | chưa |
| DONG-4.5 | Đăng ký động tác | `danh_sach()` đủ 7; mỗi cái chạy trên khung giả thiếu xương tuỳ chọn không panic; thiếu bắt buộc → ThieuXuong nêu đúng tên; tham số ngoài [nho, lon] → ThamSoSai | `dang_ky.rs` | 3.1–4.4 | S | chưa |
| DONG-5.1 | Nội suy + đổi fps | lấy mẫu tại khung nguyên = y nguyên (≤ 1e-12); \|q\| = 1 ± 1e-9; 30→60→30 fps khứ hồi ≤ 1e-9 | `noi_suy.rs` | 0.2 | S | chưa |
| DONG-5.2 | Trộn N clip, đồng bộ pha | w = 0/1 → y clip gốc (≤ 1e-9); đi 1,2 + chạy 3,0 ở w = 0,5 rồi bam_san: T-truot ≤ 3 mm, T-lap | `tron.rs` | 5.1 | M | chưa |
| DONG-5.3 | Chuyển tiếp | trộn chéo và quán tính xin 0,1–0,5 s: code tự nâng độ dài chuyển tiếp tối thiểu theo luật chung tính bằng giây (nghỉ↔đi ≥ 0,2 s), không phụ thuộc fps; gia tốc tại mối ≤ 1,5 × max của hai clip, chấm trên dai thực phát, ở fps của clip; thêm ca kiểm ở 120 fps cũng ≤ 1,5× (2026-12-11, quyết định người dùng qua điều phối: 'theo đề nghị của bạn cả các câu'); dư địa nội bộ 1,4× → chấp nhận ca xấu nhất 1,4964× ≤ 1,5 (96 cặp tự dựng 30/60/120 fps): 1,4× không đạt được bằng luật độ dài (hạ hệ số tới c = 0,2 chỉ còn 1,4773× mà đi→đi bị nâng oan lên 0,131 s) — RỦI RO đã ghi (2026-12-11, người dùng uỷ quyền quyết ở phiên DONG: 'bạn quyết hộ tôi đi'); nghỉ→đi→nghỉ: T-truot ≤ 3 mm sau bam_san | `chuyen_tiep.rs` | 5.1 | M | chưa |
| DONG-5.4 | Xếp lớp + mặt nạ | lớp = nghỉ → kết quả không đổi (≤ 1e-12); mặt nạ 0 → xương không đổi; đi + thở cộng: biên độ ngực = tổng ± 1% | `lop.rs` | 5.1 | S | chưa |
| DONG-5.5 | Dòng thời gian | cắt tại t rồi ghép lại = gốc (≤ 1e-9); toc_do 2× → thời lượng ½ ± 1 khung; lặp n lần: mối nối T-lap; nướng 10 s × 54 xương < 20 ms | `dong_thoi_gian/*.rs` | 5.2, 5.3, 5.4 | M | chưa |
| DONG-6.1 | Đọc BVH | 6 file giả đọc đúng (kênh 3/6, End Site, ZXY/YXZ, CRLF, tab); file hỏng → BvhHong đúng số dòng; 1 MB < 50 ms | `bvh_doc.rs` | 0.2 | M | chưa |
| DONG-6.2 | BVH → ChuyenDong + ghi BVH | khứ hồi ghi→đọc ≤ 1e-6 rad; so với Blender nhập cùng file (golden vị trí khớp do script Blender sinh) ≤ 0,1 mm | `bvh_sang_cd.rs`, `bvh_ghi.rs`, `xuong/vang_py/sinh_dong_bvh.py`, `xuong/vang/dong/bvh_*.npz` | 6.1, 1.1 | M | chưa |
| DONG-6.3 | Bảng tên → VRM | 4 bộ tên mẫu (Mixamo, CMU, Rigify DEF-, VRoid): 100% xương VRM bắt buộc ánh xạ đúng; tên lạ vào danh sách "không nhận ra" | `ten_xuong.rs` | 0.2 | S | chưa |
| DONG-6.4 | Gán sang khung VRM | nguồn = đích → y nguyên (≤ 1e-9); nguồn T-pose → đích A-pose: hướng đoạn thế giới lệch ≤ 1° TB, ≤ 3° max; độ dài xương đích không đổi; gốc theo tỉ lệ chiều cao hông | `gan_vrm.rs` | 6.2, 6.3, 1.1 | M | chưa |
| DONG-6.5 | Sau nhập | di_bo xuất BVH trên khung phóng 1,15× rồi nhập về khung giả: T-truot ≤ 3 mm, chìm ≥ −1 mm, 0 khung vượt giới hạn; chấm trên MỌI clip → chỉ clip TRONG giới hạn (p1 mặc định, p2 sải ngắn), trượt chấm trên cả khoảng chạm trả về lẫn khoảng dò ban đầu; p3 sải dài (còn vượt cổ chân/đùi 4,88° trước xử lý) chỉ in số tồn (0,512 mm trên khoảng trả về; 15,6 mm trên khoảng chạm thật), tồn chung với DONG-3.1 sải dài (2026-12-11, người dùng uỷ quyền quyết ở phiên DONG: 'bạn quyết hộ tôi đi') | `sau_nhap.rs` | 6.4, 2.6, 1.4 | M | chưa |
| DONG-7.1 | Đo trượt + chìm | clip giả trượt 30 mm đo 30 ± 0,1; chìm 5 mm đo −5 ± 0,01; đứng nghỉ đo 0 | `truot.rs`, `chim.rs` | 0.2, 0.3 | S | chưa |
| DONG-7.2 | Đo lặp kín + gia tốc | clip cắt lệch 1 khung → T-lap FAIL; clip giả có gai → gai > 4 (cũ: "clip giả có gai → gai > 4", không định mức phát hiện → mới: gai giả một khung (lệch vị trí một khớp ở đúng một khung) từ 3 cm phải bị bắt (gai > 4) ở ≥ 99 % ca; từ 5 cm bắt 100 %; ca 2 cm chỉ ghi số) (2026-12-11, điều phối quyết theo uỷ quyền người dùng); số đo hiện tại (462 ca mỗi mức): 0,5 cm lọt 74; 1 cm lọt 26; 2 cm lọt 6; 3 cm lọt 1; 5 cm lọt 0; TỒN: lỗ ở gối lúc vung chân (lệch ngang) và mũi chân; hai khung liền không bắt; cụm 3 khung sát đầu/cuối clip không lặp bị tính oan (tới 9,6); gia tốc lớn nhất < 0,1 m/s² → gai = 0 (2026-12-11, quyết định người dùng qua điều phối); con lắc giải tích: gia tốc lệch ≤ 1% | `lap_kin.rs`, `gia_toc.rs` | 0.2 | S | chưa |
| DONG-7.3 | Đo đối xứng + giới hạn + sai số IK | clip đối xứng giả → 0; lệch 5 mm → đo 5 ± 0,01; vượt giới hạn 10° → báo đúng xương, khung, độ; CÁCH CHẤM đối xứng (cũ: so vị trí khớp trái với gương phải, khung phải đối xứng tuyệt đối → mới: `KieuDoiXung::ChuanHoaDai` = chuẩn hoá chiều dài liên kết trái/phải về trung bình rồi chấm công thức cũ; hướng (độ) như cũ; `do_doi_xung` mặc định đi qua cách mới, `do_doi_xung_cu`/`KieuDoiXung::Cu` giữ để so; `SoGocKhop` chỉ để chẩn đoán; ngưỡng 1 mm / 0,5° giữ nguyên; khung giả: lệch giữa cũ và mới ≤ 2,5e-7) (2026-12-12, người dùng duyệt qua điều phối: 'cho đổi cả hai cách chấm'); khung thật antonia_e dx_mm: trước di_bo 6,121 · chay 6,681; sau di_bo 0,567 · chay 0,786 (hướng 0,129°/0,130° không đổi); khung giả: bảng 7 PASS không đổi số nào | `doi_xung.rs`, `gioi_han_do.rs`, `sai_so_ik.rs` | 1.4 | S | chưa |
| DONG-7.4 | Trọng tâm | bảng tỉ lệ khối đoạn (ghi nguồn số liệu); khung đối xứng nghỉ: trọng tâm x = 0 ± 1e-9 | `trong_tam.rs` | 0.2 | S | chưa |
| DONG-7.5 | Ngưỡng + báo cáo + ví dụ + ảnh SVG | `cargo run -q -p xuong-dong-tac --offline --example do_dong` in bảng (2026-12-12, điều phối: example mẫu của xuong-dong-do đổi tên thành `do_dong_mau` để hết trùng tên) mọi động tác × chỉ số, kết luận PASS/FAIL (thu_bien_do: chìm chỉ in, không chấm — `nguong_cho` (2026-12-11, người dùng uỷ quyền quyết ở phiên DONG: 'bạn quyết hộ tôi đi')), thoát mã ≠ 0 nếu FAIL; (2026-12-12, thêm chỉ tiêu mới, chi tiết ở 8.1) cột giật thân quy 30 fps (miễn thu_bien_do), cột trọng tâm ngoài đế (tt_z / tt_2d, mm), cột khung_bay (chặn = 0 trừ chay, thu_bien_do); SVG người que 8 khung/động tác, XML hợp lệ, < 1 MB | `nguong.rs`, `bao_cao.rs`, `ve_svg.rs`, `xuong-dong-tac/examples/do_dong.rs`, `xuong-dong-do/examples/do_dong_mau.rs` | 7.1–7.4 | M | chưa |
| DONG-8.1 | Chạy trên khung thật A (do NGUON cấp) | `do_dong --khung <A>`: mọi động tác PASS (2026-12-12, cũ → mới: bỏ số cũ "5 PASS / 2 FAIL, di_bo còn vượt ≈ 1,5°, thu_bien_do còn vượt 1,36°"; nay 7/7 PASS, biên bản `kiem/bien_ban/DONG-8.1.toml` kết luận "đạt"; cách chấm hiện tại: (a) khớp bản lề đo theo hình học thật + góc gập nghỉ, và thước đối xứng chuẩn hoá chiều dài rồi so 1 mm — người dùng duyệt 2026-12-12 "duyệt 3 ảnh đứng nghỉ, cho đổi cả hai cách chấm"; (b) điều phối duyệt 2026-12-12 (siết): giật thân ≤ 1°/khung quy về 30 fps (miễn `thu_bien_do`, số 2,82 vẫn in); trọng tâm trong đế chân 0 mm theo trục trước–sau cho `dung_nghi`, `tho`, `ngoi` tới lúc chạm ghế (đi bộ, chạy miễn vì thăng bằng động); `quay_nguoi` chấm bao lồi 2D của đế chân đang chạm, 0 mm (bề ngang đế = 0 vì khung chưa có dữ liệu bề ngang bàn chân, xem `yeu_cau/dong_gui_nguon.md`); "chạm" = có khai chạm VÀ cao ≤ 0,5 mm; đoạn tì ghế chỉ được bỏ qua khi đáy chậu ở mặt ghế ± 5 mm (số của 4.3); kiểm chặn `khung_bay` = 0 cho mọi động tác trừ `chay` và `thu_bien_do` (tên cứng). Cổng: `cargo run -q -p xuong-dong-tac --offline --example do_dong_that` 7/7 PASS); ảnh SVG đi bộ đặt cạnh ảnh Python `bo_xuong/_thu/dong_tac_di_bo.png` cho người dùng duyệt | `xuong-dong-tac/examples/do_dong_that.rs` (2026-12-12: đặt ở xuong-dong-tac cho khớp cổng; do không được phụ thuộc tac) | 7.5, 4.5, NGUON-4.5 | S | chưa |
| DONG-8.2 | (Chờ duyệt) FBX qua Blender | script Blender chạy nền đổi 1 FBX → BVH; đọc lại bằng 6.1 không lỗi; T-truot ≤ 3 mm sau 6.5 | `xuong-dong-nhap/cong_cu/fbx_sang_bvh.py` | 6.5 | S | chưa |
| DONG-99.1 | File cổng dong.toml | mỗi mục DONG có ≥ 1 [[cong]] (id = ID mục); xuong-kiem cong --mien dong chạy hết, in bảng | `xuong/kiem/cong/dong.toml` | KIEM-1.9 | S | chưa |

## 6. Đợt song song (tối đa 8 agent cùng lúc)
Đợt toàn cục ở `CHECKLIST.md`; phần dưới chỉ để tham khảo.
- Đợt 1 (1 agent): 0.2 — chốt interface; mục này chặn mọi mục khác.
- Đợt 2 (8): 0.1, 0.3, 1.1, 1.4, 5.1, 6.1, 6.3, 7.4 (+ 7.1, 7.2 nếu còn chỗ: chỉ cần thân giả).
- Đợt 3 (8): 1.2, 1.3, 2.1, 7.1, 7.2, 7.3, 5.4, 6.2.
- Đợt 4 (8): 2.2, 2.3, 2.4, 2.5, 3.2, 5.2, 5.3, 7.5.
- Đợt 5 (7): 3.1, 3.3, 2.6, 5.5, 6.4, 4.1, 4.3.
- Đợt 6 (5): 3.4, 4.2, 4.4, 6.5, 4.5.   Đợt 7 (2): 8.1, 8.2 (8.2 chỉ khi được duyệt).
Mọi mục port (1.x, 2.1–2.3, 3.1–3.3) phải chạy lại so golden khi 0.1 sinh lại.

## 7. Yêu cầu gửi miền khác
- Đã xử lý ở KIEN_TRUC §6: TenVrm (55 tên + doi_ben, ben), ChuyenDong.meta, toan::slerp_ngan, khop_tn ở lõi; lõi KHÔNG đổi sang f64 (#6); đọc npz qua xuong-npz/xuong-vang; trait DiemDaDeChan hoãn (#34).
- LOI: `TenVrm` (đủ 55 xương humanoid VRM + ngón) có `doi_ben()`, `ben()`; `BoKhung` có `ten_vrm` tra 2 chiều,
  `nghi` 4×4 f64, `dai`; `ChuyenDong` f64 (xoay (F,B) quaternion x,y,z,w; tinh_tien; hinh; lap; meta kiểu
  `BTreeMap<String, GiaTriMeta>`); toán: q_nhan, q_nghich, q_xoay, q_tu_truc_goc, q↔M3, slerp; FK `the_gioi(k, cd)`;
  `chuyen_dong_nghi`; hàm đọc .npz (crate zip). Quy ước xoay cục bộ giống `bo_xuong/kieu.py` (q nhân SAU xoay nghỉ).
- NGUON: hằng ma trận đổi trục C (Python z lên, mặt −y → glTF) công bố cả bản Python để golden dùng đúng một phép
  đổi; khung thật nhân vật A ở hệ glTF có `ten_vrm` đầy đủ (cho 8.1).
- DA: nướng xương phụ CHẠY SAU DONG trên ChuyenDong; cung cấp trait `DiemDaDeChan` (đỉnh vùng đế đã LBS) để đo chìm sàn
  trên da (DONG hiện đo trên điểm tì của xương).
- MAT: nhận `Vec<V3>` hướng nhìn mỗi khung từ `nhin_theo` → nút gạt eyeLook* hoặc xương mắt.
- XEM: phát ChuyenDong (cộng dồn `quang_duong_chu_ky` khi `tai_cho=false`), vẽ sàn y = 0, điểm tì và `KhoangCham`.
- GD: thanh trượt từ `tham_so()`; trình sửa `DongThoiGian` chỉ gọi API ở mục 3.
- XUAT: ghi ChuyenDong → animation glTF (LINEAR), nhiều clip, cờ lặp.
- KIEM: gọi `do_tat_ca` + `Nguong` trong bộ kiểm tổng, không định nghĩa lại chỉ số chuyển động.

## 8. Crate ngoài, rủi ro, câu hỏi mở
- Crate ngoài: KHÔNG cần crate mới. BVH tự viết. RNG giả tự viết (xorshift). Tuỳ chọn xin phép:
  `serde` + `serde_json` (lưu `DongThoiGian` ra file; không có thì tự viết định dạng văn bản đơn giản).
  FBX: KHÔNG khuyên dùng crate (`fbxcel-dom` chưa ổn định, định dạng nhị phân lớn); đề xuất đổi FBX → BVH bằng
  Blender đã có (mục 8.2). Nếu người dùng muốn FBX trực tiếp thì phải xin `fbxcel-dom`.
- Rủi ro: (1) agent khác đang sửa trục bản lề khuỷu/gối và nhịp xương đòn → 0.1 phải sinh golden SAU khi bản đó
  chốt; 1.2, 1.3, 3.3 chuyển bản mới nhất. (2) Roll giả trong Python dùng RNG numpy, Rust không tái tạo được →
  golden so THẾ GIỚI, không so quaternion cục bộ (trừ khi nạp khung golden). (3) Ngưỡng gia tốc chạy/ngồi là ước
  lượng, cần chốt sau khi đo bản đi bộ. (4) Không có dữ liệu mocap thật trên máy (không tải mạng) → 6.x chỉ thử
  bằng BVH tự sinh; bản quyền mocap ngoài phải người dùng tự xét.
- Câu hỏi mở: (a) người dùng có file BVH/FBX mocap nào để thử không? (b) FBX qua Blender (8.2) hay xin crate?
  (c) lưu dòng thời gian: cho `serde_json` hay định dạng tự viết? → serde_json đã có trong Cargo.lock, được dùng. (d) ngồi có cần va chạm với vật thể ghế thật hay
  chỉ tham số chiều cao h? (e) ChuyenDong lưu f64 (đề xuất, khớp golden) hay f32 (nhẹ hơn khi xuất)? → ĐÃ CHỐT: lõi f32, DONG tính f64 bên trong.
- Các câu hỏi còn lại đã gom vào `CAU_HOI.md`.
