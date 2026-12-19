//! Ghép một bước khung XPBD (VAI-1.8): `ts.buoc_con` bước con, mỗi bước con `ts.vong` vòng Gauss–Seidel.
//!
//! Một bước con (dt_con = dt / buoc_con), thứ tự CỐ ĐỊNH (luật ghép ở `kieu.rs`):
//! 1. dự đoán (trọng lực, tắt dần) → x_cu; đặt ngay đỉnh ghim cứng về đích;
//! 2. đặt mọi λ = 0;
//! 3. lặp `vong` lần: neo tầm xa (`neo_nhieu`) → kéo XUÔI rồi NGƯỢC (thứ tự xa dần ghim cứng, xem `goi`) → uốn (KẸP bước,
//!    `uon::KEP_UON`; theo MÀU, song song — `nhom_luong`; chỉ ở bước con chia hết cho `ts.chu_ky_uon`) →
//!    ghim mềm → va chạm (chỉ sửa x) → ghim CỨNG (cuối vòng);
//! 4. cập nhật vận tốc, kẹp |v| ≤ `ts.van_toc_max` (đếm vào `DemBoQua::kep_van_toc`);
//! 5. kiểm x, v hữu hạn: hỏng → TRẢ trạng thái về đầu bước con đó và báo `LoiBuoc` (NaN không lan).
//!
//! KÉO ĐỐI XỨNG (gói sửa VAI-3.5): một lượt Gauss–Seidel một chiều G (tích các phép chiếu) KHÔNG đối xứng;
//! ghép với cập nhật vận tốc x_{n+1} = G(2x_n − x_{n−1}) thì trị riêng phức của G sát vòng tròn đơn vị cho
//! nghiệm |μ| > 1 → vải đứng yên, KHÔNG trọng lực, không va chạm vẫn tự rung lớn dần (lưới proxy không đều 5000
//! đỉnh: giãn 0 → 35 % sau 2 s; lưới đều chậm hơn). Quét xuôi rồi ngược (G*·G, tự liên hợp theo khối lượng,
//! trị riêng thực ∈ [0, 1]) thì hết hẳn (động năng giữ ~1e-16 J). Đổi lại mặc định 12 bước con thay 16.
//!
//! Khi giải ràng buộc, đỉnh ghim CỨNG coi như w = 0 (khối lượng vô hạn); dự đoán/cập nhật vận tốc dùng w thật
//! → đỉnh ghim nhận vận tốc theo đích di chuyển. Ràng buộc đóng gói (`goi`), giải bằng nhân nhanh (`keo_bon`,
//! `nhan`, `nhan_uon`). Không HashMap; uốn song song theo màu (không hai ràng buộc cùng màu chung đỉnh) → cùng đầu
//! vào cho kết quả giống từng bit, BẤT KỂ số luồng. Không cấp phát khi kích thước và tập ghim không đổi.
//!
//! HỆ TOẠ ĐỘ: mọi vị trí (x của vải, `Ghim::dich`, trường `vc`) phải ở hệ CỤC BỘ của nhân vật (gốc tại
//! hông, |x| ≲ 2 m) — f32 ở toạ độ thế giới xa gốc làm tròn sai đáng kể (luật 3 ở `kieu.rs`).

use crate::buoc_phu::{dat_ghim_cung, gioi_han_gian, giai_ghim, luot_uon};
use crate::va_cham_vung::{va_cham_vung, KeVai};
use crate::kieu::{DemBoQua, Ghim, RangBuocKeo, RangBuocUon, ThamSoVai, TruongKc, Vai, Vec3};
use crate::keo_bon::KeoBon;
use crate::goi::Goi;
use crate::nhom_luong::NhomLuong;
use crate::{nhan, tich_phan_gop, uon, va_cham_vai};
use std::sync::atomic::AtomicU32;

/// Số ràng buộc uốn tối thiểu để dùng nhóm luồng (ít hơn: luồng chính giải hết, cùng thứ tự màu → cùng bit).
pub const NGUONG_SONG_SONG: usize = 4096;
/// Số luồng tối đa khi tự chọn (`BoGiai::default`). ĐO 2026-12-17 (đi bộ, bộ công sở, ms/khung cả áo): 1 → 6,8; 3 → 5,8;
/// 4 → 5,75; 6 → 5,7; 8 → 5,75: hết lời từ 4 luồng → chọn 4, chừa lõi cho thợ nền và phần vẽ.
pub const LUONG_TOI_DA: usize = 4;

/// Lỗi một bước khung. Khi trả lỗi, `Vai` ở đúng trạng thái đầu bước con hỏng (hữu hạn nếu đầu vào hữu hạn).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoiBuoc {
    /// Tham số sai: dt ≤ 0/không hữu hạn, buoc_con = 0, vong = 0, chu_ky_uon = 0, hoặc độ dài x/v/w khác nhau.
    ThamSoSai,
    /// Đầu vào đã có x hoặc v không hữu hạn tại đỉnh `dinh` (không chạy gì).
    DauVaoHong { dinh: u32 },
    /// Sau bước con thứ `buoc_con` (đếm từ 0) đỉnh `dinh` có x hoặc v không hữu hạn.
    KhongHuuHan { buoc_con: u32, dinh: u32 },
}

/// Bộ nhớ đệm của bước (x_cu, v_cu, w hiệu dụng, λ, gói ràng buộc, nhóm luồng). Tạo một lần, truyền lại mỗi
/// khung. Đổi NỘI DUNG `k`/`u` (giữ số lượng) thì tạo `BoGiai` mới. Số luồng chỉ đổi tốc độ, không đổi bit.
#[derive(Debug, Default)]
pub struct BoGiai {
    x_cu: Vec<Vec3>,
    v_cu: Vec<Vec3>,
    /// Như `Vai::w` nhưng đỉnh ghim CỨNG = 0.
    w_hd: Vec<f32>,
    keo: KeoBon,
    lg: Vec<f32>,
    goi: Goi,
    /// λ uốn (bit f32), cùng thứ tự `goi.uon`.
    lu: Vec<AtomicU32>,
    nhom: NhomLuong,
    /// Số luồng muốn dùng (0 = tự chọn min(số lõi, `LUONG_TOI_DA`)).
    so_luong: usize,
    /// Kề đỉnh qua ràng buộc kéo + bộ đệm kc cho va chạm: (d, n) theo vùng (`ThamSoVai::phia_vung`), (d, vị trí) theo `phia_cu`.
    ke: KeVai,
    ke_so_keo: usize,
    nho_kc: Vec<(f32, Vec3)>,
}

/// Đầu vào không đổi trong một khung.
struct DauVao<'a> {
    g: &'a [Ghim],
    vc: &'a dyn TruongKc,
    ts: &'a ThamSoVai,
    dtc: f32,
}

/// Đỉnh đầu tiên có x hoặc v không hữu hạn.
fn dinh_hong(v: &Vai) -> Option<u32> {
    (0..v.x.len()).find(|&i| !v.x[i].is_finite() || !v.v[i].is_finite()).map(|i| i as u32)
}

impl BoGiai {
    /// Nhóm luồng của bộ giải (rảnh giữa hai lần gọi `buoc`).
    pub fn nhom(&mut self) -> &mut NhomLuong {
        &mut self.nhom
    }

    /// Bộ giải dùng đúng `so_luong` luồng (≥ 1, gồm luồng gọi). Kết quả trùng bit với mọi số luồng khác.
    pub fn voi_so_luong(so_luong: usize) -> Self {
        BoGiai { so_luong: so_luong.max(1), ..Default::default() }
    }

    /// Chuẩn bị bộ đệm cho khung (cấp phát chỉ khi kích thước/tập ghim đổi).
    fn chuan_bi(&mut self, v: &Vai, k: &[RangBuocKeo], u: &[RangBuocUon], g: &[Ghim], dtc: f32, chu_ky_uon: u32, phia_vung: bool) {
        let n = v.x.len();
        self.x_cu.resize(n, Vec3::ZERO);
        self.v_cu.resize(n, Vec3::ZERO);
        self.w_hd.clear();
        self.w_hd.extend_from_slice(&v.w);
        for r in g.iter().filter(|r| r.mem == 0.0) {
            if let Some(w) = self.w_hd.get_mut(r.dinh as usize) {
                *w = 0.0;
            }
        }
        // Uốn giải thưa (mỗi `chu_ky_uon` bước con) → compliance theo bước hiệu dụng chu_ky_uon · dt_con.
        if self.goi.cap_nhat(&self.w_hd, k, u, g, dtc, dtc * chu_ky_uon as f32) {
            self.keo.dung(&self.goi.keo, n);
        }
        self.lu.resize_with(self.goi.uon.len(), || AtomicU32::new(0));
        self.lg.resize(g.len(), 0.0);
        if phia_vung && (self.ke.ct.len() != n + 1 || self.ke_so_keo != k.len()) {
            (self.ke, self.ke_so_keo) = (KeVai::moi(n, k), k.len());
        }
        if self.goi.uon.len() >= NGUONG_SONG_SONG {
            let tu_chon = || std::thread::available_parallelism().map_or(1, |s| s.get()).min(LUONG_TOI_DA);
            self.nhom.dam_bao(if self.so_luong == 0 { tu_chon() } else { self.so_luong });
        }
    }

    /// Tiến vải một khung `dt` (giây, > 0); trả số lần bỏ qua/kẹp của khung này.
    /// Mọi vị trí đầu vào phải ở hệ cục bộ nhân vật (xem đầu file).
    #[allow(clippy::too_many_arguments)]
    pub fn buoc(&mut self, v: &mut Vai, k: &[RangBuocKeo], u: &[RangBuocUon], g: &[Ghim], vc: &dyn TruongKc, ts: &ThamSoVai, dt: f32) -> Result<DemBoQua, LoiBuoc> {
        self.nho_kc.clear();
        self.buoc_tiep(v, k, u, g, vc, ts, dt)
    }

    /// Như `buoc` khi `vc` KHÔNG ĐỔI từ lần gọi trước: kc đã nhớ còn dùng được (`va_cham_phia_cu`).
    #[allow(clippy::too_many_arguments)]
    pub fn buoc_tiep(
        &mut self,
        v: &mut Vai,
        k: &[RangBuocKeo],
        u: &[RangBuocUon],
        g: &[Ghim],
        vc: &dyn TruongKc,
        ts: &ThamSoVai,
        dt: f32,
    ) -> Result<DemBoQua, LoiBuoc> {
        let n = v.x.len();
        if !(dt > 0.0) || !dt.is_finite() || ts.buoc_con == 0 || ts.vong == 0 || ts.chu_ky_uon == 0 || v.v.len() != n || v.w.len() != n {
            return Err(LoiBuoc::ThamSoSai);
        }
        if let Some(i) = dinh_hong(v) {
            return Err(LoiBuoc::DauVaoHong { dinh: i });
        }
        let dv = DauVao { g, vc, ts, dtc: dt / ts.buoc_con as f32 };
        self.chuan_bi(v, k, u, g, dv.dtc, ts.chu_ky_uon, ts.phia_vung);
        let mut dem = DemBoQua::default();
        for bc in 0..ts.buoc_con {
            tich_phan_gop::du_doan(&mut v.x, &mut v.v, &v.w, &mut self.x_cu, &mut self.v_cu, ts.trong_luc, ts.tat_dan, dv.dtc);
            dat_ghim_cung(&mut v.x, g);
            self.keo.xoa_lambda();
            self.lg.fill(0.0);
            let co_uon = bc % ts.chu_ky_uon == 0;
            for lan in 0..ts.vong {
                let bo = BoVong { nhom: &mut self.nhom, goi: &self.goi, lu: &self.lu, keo: &mut self.keo, lg: &mut self.lg, w: &self.w_hd, x_cu: &self.x_cu, ke: &self.ke, nho: &mut self.nho_kc };
                vong(bo, &mut v.x, &dv, co_uon, lan == 0, &mut dem);
            }
            let (kep, hong) = tich_phan_gop::ket_thuc(&v.x, &mut v.v, &v.w, &self.x_cu, dv.dtc, ts.van_toc_max);
            dem.kep_van_toc += kep;
            if let Some(i) = hong {
                v.x.copy_from_slice(&self.x_cu);
                v.v.copy_from_slice(&self.v_cu);
                return Err(LoiBuoc::KhongHuuHan { buoc_con: bc, dinh: i });
            }
        }
        Ok(dem)
    }
}

/// Phần của `BoGiai` một vòng cần (mượn tách trường).
struct BoVong<'a> {
    nhom: &'a mut NhomLuong,
    goi: &'a Goi,
    lu: &'a [AtomicU32],
    keo: &'a mut KeoBon,
    lg: &'a mut [f32],
    w: &'a [f32],
    x_cu: &'a [Vec3],
    ke: &'a KeVai,
    nho: &'a mut Vec<(f32, Vec3)>,
}

/// Một vòng Gauss–Seidel: neo tầm xa → kéo xuôi + ngược → uốn (kẹp, nếu `co_uon`) → ghim mềm → va chạm →
/// [`keo_sau` lượt kéo → va chạm] → ghim cứng.
/// `dau` = vòng đầu của bước con (uốn đặt λ = 0 trước khi giải).
fn vong(mut b: BoVong, x: &mut [Vec3], d: &DauVao, co_uon: bool, dau: bool, dem: &mut DemBoQua) {
    nhan::quet_neo(x, &b.goi.neo, d.g);
    dem.keo += b.keo.keo(x, 1) + 2 * b.goi.keo_hong;
    if co_uon {
        let (bo, kep) = luot_uon(x, b.goi, b.lu, b.nhom, uon::KEP_UON, dau);
        dem.uon += bo + b.goi.uon_hong;
        dem.kep_uon += kep;
    }
    dem.ghim += giai_ghim(x, b.w, d.g, b.lg, d.dtc, false);
    dem.va_cham += va_cham_chon(x, &mut b, d);
    if d.ts.keo_sau > 0 {
        // Kéo sau va chạm rồi va chạm lại một lần (xem `buoc_phu::keo_sau_va_cham`).
        dem.keo += b.keo.keo(x, d.ts.keo_sau);
        dem.va_cham += va_cham_chon(x, &mut b, d);
    }
    // Giới hạn giãn SAU va chạm cuối (tắt = 0): độ dài cạnh được ƯU TIÊN hơn va chạm (xem `buoc_phu::gioi_han_gian`).
    gioi_han_gian(x, &b.goi.keo, d.ts.gioi_han_gian);
    dem.ghim += giai_ghim(x, b.w, d.g, b.lg, d.dtc, true);
}

/// Va chạm từng đỉnh (`va_cham_vai`) hoặc theo vùng (`va_cham_vung`, khi `ts.phia_vung`); trả số đỉnh trường hỏng.
fn va_cham_chon(x: &mut [Vec3], b: &mut BoVong, d: &DauVao) -> u64 {
    if d.ts.phia_vung {
        va_cham_vung(x, b.x_cu, b.w, d.vc, d.ts.day, d.ts.ma_sat, b.ke, b.nho) as u64
    } else if d.ts.phia_cu {
        va_cham_vai::va_cham_phia_cu(x, b.x_cu, b.w, d.vc, d.ts.day, d.ts.ma_sat, b.nho, b.nhom) as u64
    } else {
        va_cham_vai::va_cham(x, b.x_cu, b.w, d.vc, d.ts.day, d.ts.ma_sat) as u64
    }
}

/// Tiện dụng: như `BoGiai::buoc` nhưng tự tạo bộ đệm mới mỗi lần gọi (CẤP PHÁT, dựng lại neo và — với lưới
/// lớn — sinh nhóm luồng mỗi khung; vòng lặp mô phỏng nên giữ một `BoGiai`).
pub fn buoc(
    v: &mut Vai,
    k: &[RangBuocKeo],
    u: &[RangBuocUon],
    g: &[Ghim],
    vc: &dyn TruongKc,
    ts: &ThamSoVai,
    dt: f32,
) -> Result<DemBoQua, LoiBuoc> {
    BoGiai::default().buoc(v, k, u, g, vc, ts, dt)
}
