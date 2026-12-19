//! Mô phỏng mảnh rộng (VAI-3.3): proxy (`proxy`, ≤ `TOI_DA_PROXY` đỉnh) → vải XPBD (`xuong_pbd::dung`) + ghim
//! vào thân (`ghim_than`, ghim cứng) + va chạm thân (TruongKc: viên nang của khung hoặc kc lưới thân).
//!
//! NỘI SUY TRONG KHUNG: thân chỉ cho mỗi khung một lần; nếu đặt đích ghim mới ngay ở bước con đầu thì đỉnh ghim
//! NHẢY cả quãng của khung trong dt/buoc_con → láng giềng nhận xung vận tốc lớn (càng nhiều bước con càng
//! mạnh: nhún 1,5 cm làm váy giãn 14–18 %). Vì vậy mỗi khung gọi `BoGiai::buoc` `buoc_con` lần, mỗi lần MỘT
//! bước con, đích ghim nội suy tuyến tính từ vị trí ghim đầu khung tới đích cuối khung, collider lấy theo
//! tỉ lệ thời gian (`buoc_theo`). Gói ràng buộc của bộ giải được giữ (khoá không đổi) → không dựng lại.
//! MỌI vị trí ở hệ cục bộ gốc hông (xem `kieu_rong`).

use crate::ghim_lui::{chon_ghim_lui, PhuongAnGhim};
use crate::ghim_khung::{ghim_theo_khung, nhom_vo, tha_ghim_lech, LECH_THA};
use crate::ghim_than::cap_nhat_ghim_vao;
use crate::proxy_gop::gop_canh_ngan;
use crate::kieu::{Manh, MoPhongRong, ThamSoVai, ThanMac, TruongKc, Vec3};
use crate::kieu_rong::{BoMoPhongRong, MEM_UON_RONG, NGUONG_GHIM, TOI_DA_PROXY};
use crate::proxy::ap_proxy;
use crate::proxy_han::dung_proxy_han;
use crate::vo_theo::{tach_vo_theo, VoTheo};
use xuong_kieu::lbs::phap_tuyen;
use xuong_pbd::buoc::{BoGiai, LoiBuoc};
use xuong_pbd::kieu::{DemBoQua, Ghim};
use xuong_va_cham::kc_luoi::KcLuoi;

/// Số lượt kéo sau va chạm tối thiểu của mảnh rộng (`xuong_pbd::buoc_phu::keo_sau_va_cham`; đo vòng 3: 16 lượt
/// đưa giãn dáng đứng 24–232 % → 3,6–20 %, lượt kéo rẻ hơn nhiều so với truy vấn va chạm).
pub const KEO_SAU_RONG: u32 = 16;

/// Số vòng Gauss–Seidel mỗi bước con tối thiểu của mảnh rộng (vòng 5, đo 3 bộ chuẩn: dáng đứng proxy 1 → 2 vòng:
/// LowerBody 5,4 → 2,3 %, `do_chien` 11,1 → 5,9 %, váy 9,6 → 8,4 %; keo_sau 48 thay vào kém hơn ở ngồi xổm/ngồi).
/// ĐỂ 1 (tắt): với 2, `ba_bo` mất 326 s > 3 phút và vẫn trượt (ngồi xổm 300–400 %); bật lại khi tối ưu tốc độ.
pub const VONG_RONG: u32 = 1;

/// Giới hạn giãn cứng của mảnh rộng (`xuong_pbd::buoc_phu::gioi_han_gian`): 4 % (chừa 1 % cho va chạm cuối vòng).
pub const GIOI_HAN_RONG: f32 = 0.04;

/// Khởi tạo từ mảnh ở tư thế nghỉ của thân. `mat_do_kg_m2` = mật độ vải (≈ 0.2). Ghim: đỉnh proxy có
/// |kc tới lưới thân| ≤ `NGUONG_GHIM` có vòng ôm thân; không có → phương án lùi của `ghim_lui`; ghim cứng.
pub fn khoi_tao(m: &Manh, than: &ThanMac, ts: &ThamSoVai, mat_do_kg_m2: f32) -> MoPhongRong {
    khoi_tao_voi(m, than, ts, mat_do_kg_m2, MEM_UON_RONG)
}

/// Như `khoi_tao`, độ mềm uốn `mem_uon` (compliance 1/(N·m), 0 = cứng như giấy) cho mọi ràng buộc uốn.
/// Đầu vào hỏng → panic kèm lý do (xem `thu_khoi_tao_voi`).
pub fn khoi_tao_voi(m: &Manh, than: &ThanMac, ts: &ThamSoVai, mat_do_kg_m2: f32, mem_uon: f32) -> MoPhongRong {
    thu_khoi_tao_voi(m, than, ts, mat_do_kg_m2, mem_uon).unwrap_or_else(|e| panic!("khoi_tao_voi: {e}")).0
}

/// Như `khoi_tao_voi`, trả kèm phương án ghim. Proxy: mảnh nhỏ có đỉnh trùng được hàn (`proxy_han`); ghim không
/// đòi vòng ôm thân (`ghim_lui`: vòng → vòng ngưỡng thích nghi → dải gần thân). Lỗi: chỉ khi đầu vào hỏng.
pub fn thu_khoi_tao_voi(m: &Manh, than: &ThanMac, ts: &ThamSoVai, mat_do_kg_m2: f32, mem_uon: f32)
    -> Result<(MoPhongRong, PhuongAnGhim), String> {
    let proxy = dung_proxy_han(m, TOI_DA_PROXY);
    let proxy = gop_canh_ngan(proxy, &m.dinh);
    let mp = Manh { ten: m.ten.clone(), dinh: proxy.dinh.clone(), tam: proxy.tam.clone(), ..Default::default() };
    let kc = KcLuoi::moi(than.dinh, than.tam);
    let (ghim, pa) = chon_ghim_lui(&mp, than, &kc, NGUONG_GHIM)?;
    // Vỏ không ghim → đi theo cứng (vải gần hoặc thân), không mô phỏng (`vo_theo`). `khau_vo` đã bỏ.
    let VoTheo { proxy, ghim, neo, .. } = tach_vo_theo(proxy, ghim, than, &kc);
    let (mut vai, mut keo, mut uon) = xuong_pbd::dung::dung(&proxy.dinh, &proxy.tam, mat_do_kg_m2);
    if !neo.is_empty() {
        let mut la_neo = vec![false; proxy.dinh.len()];
        neo.iter().for_each(|&i| la_neo[i as usize] = true);
        keo.retain(|k| !la_neo[k.a as usize] && !la_neo[k.b as usize]);
        uon.retain(|u| !u.p.iter().any(|&i| la_neo[i as usize]));
    }
    uon.iter_mut().for_each(|u| u.mem = mem_uon);
    khoi_luong_deu(&mut vai.w);
    // `phia_vung` (va chạm theo vùng) đã thử vòng 4: squat/ngồi tệ hơn (xem `xuong_pbd::va_cham_vung`) → tắt.
    let ts = ThamSoVai { keo_sau: ts.keo_sau.max(KEO_SAU_RONG), vong: ts.vong.max(VONG_RONG), gioi_han_gian: GIOI_HAN_RONG, phia_cu: true, ..*ts };
    Ok((MoPhongRong { proxy, vai, keo, uon, ghim, mem_ghim: 0.0, ts }, pa))
}

/// KHỐI LƯỢNG ĐỀU (VAI-3.6, đo 2026-12-12 `tests/chan_doan_rong.rs`): lưới GLB thật ≤ 5k đỉnh dùng thẳng làm
/// proxy có cạnh 0,08–225 mm → khối lượng đỉnh kề chênh > 100 lần (w tới 2,7e6 cạnh 5e3); Gauss–Seidel 1 vòng
/// không hội tụ: chỉ lắng ở dáng nghỉ đã giãn 59–345 %. Chia đều tổng khối lượng cho mọi đỉnh có khối lượng (giữ
/// tổng, đỉnh w = 0 giữ nguyên) → lắng nghỉ 16–97 %, dáng đứng bộ `bo_cong_so` 1017 % → 24 %. Lưới đều: gần như
/// không đổi. Tất định (tổng f64 theo thứ tự chỉ số).
pub fn khoi_luong_deu(w: &mut [f32]) {
    let (tong, n) = w.iter().filter(|&&x| x > 0.0).fold((0f64, 0usize), |(s, n), &x| (s + 1.0 / x as f64, n + 1));
    if n == 0 || !(tong > 0.0) {
        return;
    }
    let wd = (n as f64 / tong) as f32;
    w.iter_mut().filter(|x| **x > 0.0).for_each(|x| *x = wd);
}

/// Tiến một khung `dt` (tiện dụng, CẤP PHÁT bộ giải mới mỗi lần — vòng lặp nên dùng `BoMoPhongRong`).
/// Bộ giải báo lỗi (tham số sai, NaN) → panic kèm lý do (không che).
pub fn buoc_rong(mp: &mut MoPhongRong, dinh_than_moi: &[Vec3], tam_than: &[[u32; 3]], vc: &dyn TruongKc, dt: f32) {
    let mut bo = BoMoPhongRong::tu_mp(std::mem::take(mp), 0);
    let kq = bo.buoc(dinh_than_moi, tam_than, vc, dt);
    *mp = bo.mp;
    if let Err(e) = kq {
        panic!("buoc_rong: {e:?}");
    }
}

/// Đỉnh lưới đẹp hiện tại (qua `proxy::ap_proxy`).
pub fn dinh_dep(mp: &MoPhongRong) -> Vec<Vec3> {
    ap_proxy(&mp.proxy, &mp.vai.x)
}

/// Bỏ phần tử có cờ `tha` (giữ thứ tự).
fn loc<T>(v: &mut Vec<T>, tha: &[bool]) {
    let mut k = 0;
    v.retain(|_| (!tha[k], k += 1).0);
}

/// Bỏ các ghim có cờ `tha` (giữ thứ tự).
fn bo_ghim(g: &mut crate::kieu::GhimThan, tha: &[bool]) {
    loc(&mut g.dinh, tha);
    loc(&mut g.bam.tam_than, tha);
    loc(&mut g.bam.bary, tha);
    loc(&mut g.bam.cao, tha);
}

/// Mượn `&dyn TruongKc` thành kiểu có kích thước (cho `buoc_theo`).
struct Muon<'a>(&'a dyn TruongKc);

impl TruongKc for Muon<'_> {
    fn kc(&self, p: Vec3) -> (f32, Vec3) {
        self.0.kc(p)
    }
}

impl BoMoPhongRong {
    /// Như `khoi_tao`, kèm bộ giải `so_luong` luồng (0 = tự chọn; số luồng không đổi bit).
    pub fn moi(m: &Manh, than: &ThanMac, ts: &ThamSoVai, mat_do_kg_m2: f32, so_luong: usize) -> BoMoPhongRong {
        BoMoPhongRong::tu_mp(khoi_tao(m, than, ts, mat_do_kg_m2), so_luong)
    }

    /// Bọc trạng thái có sẵn.
    pub fn tu_mp(mp: MoPhongRong, so_luong: usize) -> BoMoPhongRong {
        let giai = if so_luong == 0 { BoGiai::default() } else { BoGiai::voi_so_luong(so_luong) };
        let (ghim, dich_dau, ghim_con, pt_than) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        BoMoPhongRong { mp, giai, ghim, dich_dau, ghim_con, pt_than, dem: DemBoQua::default(), ghim_hong: 0 }
    }

    /// Tiến một khung với collider `vc` cố định trong khung (đích ghim vẫn nội suy).
    pub fn buoc(&mut self, dinh_than: &[Vec3], tam_than: &[[u32; 3]], vc: &dyn TruongKc, dt: f32) -> Result<(), LoiBuoc> {
        self.buoc_theo(dinh_than, tam_than, |_| Muon(vc), dt)
    }

    /// Tiến một khung: thân cuối khung `dinh_than` (cùng topology lúc khởi tạo); `vc_luc(a)` = collider ở tỉ
    /// lệ thời gian a ∈ (0, 1] của khung (gọi một lần mỗi bước con, a = (s+1)/buoc_con). Lỗi bộ giải trả
    /// nguyên (vải ở trạng thái đầu bước con hỏng, xem `xuong_pbd::buoc`).
    pub fn buoc_theo<V: TruongKc>(
        &mut self,
        dinh_than: &[Vec3],
        tam_than: &[[u32; 3]],
        mut vc_luc: impl FnMut(f32) -> V,
        dt: f32,
    ) -> Result<(), LoiBuoc> {
        let mp = &mut self.mp;
        phap_tuyen(dinh_than, tam_than, &mut self.pt_than);
        self.ghim.resize(mp.ghim.dinh.len(), Ghim::default());
        self.ghim_hong += cap_nhat_ghim_vao(&mp.ghim, dinh_than, tam_than, &self.pt_than, mp.mem_ghim, &mut self.ghim) as u64;
        // Ghim ở da lệch khỏi khớp cứng của vỏ bị THẢ vĩnh viễn (trong lượt chạy này) — `ghim_khung::tha_ghim_lech`.
        let mut vo = nhom_vo(&mp.proxy.dinh, &mp.proxy.tam, &self.ghim);
        let tha = tha_ghim_lech(&mp.proxy.dinh, &vo, &self.ghim, LECH_THA, &vc_luc(1.0), &mp.ghim.bam.cao, mp.ts.day);
        if tha.iter().any(|&t| t) {
            bo_ghim(&mut mp.ghim, &tha);
            loc(&mut self.ghim, &tha);
            vo = nhom_vo(&mp.proxy.dinh, &mp.proxy.tam, &self.ghim);
        }
        // Đích ghim mỗi vỏ theo khớp cứng của chính nó (`ghim_khung`): da thân giãn không kéo giãn cạnh ghim–ghim.
        ghim_theo_khung(&mp.proxy.dinh, &vo, &mut self.ghim);
        // Đầu khung = vị trí hiện tại của đỉnh ghim (ghim cứng kết thúc khung trước ĐÚNG ở đích).
        self.dich_dau.clear();
        self.dich_dau.extend(mp.ghim.dinh.iter().map(|&i| mp.vai.x[i as usize]));
        self.ghim_con.clone_from(&self.ghim);
        let n = mp.ts.buoc_con.max(1);
        let ts1 = ThamSoVai { buoc_con: 1, ..mp.ts };
        for s in 0..n {
            let a = (s + 1) as f32 / n as f32;
            for ((g, &d0), g1) in self.ghim_con.iter_mut().zip(&self.dich_dau).zip(&self.ghim) {
                g.dich = if s + 1 == n { g1.dich } else { d0 + (g1.dich - d0) * a };
            }
            let vc = vc_luc(a);
            let d = self.giai.buoc(&mut mp.vai, &mp.keo, &mp.uon, &self.ghim_con, &vc, &ts1, dt / n as f32)?;
            let c = &mut self.dem;
            (c.keo, c.uon, c.ghim, c.va_cham) = (c.keo + d.keo, c.uon + d.uon, c.ghim + d.ghim, c.va_cham + d.va_cham);
            (c.kep_uon, c.kep_van_toc) = (c.kep_uon + d.kep_uon, c.kep_van_toc + d.kep_van_toc);
        }
        Ok(())
    }

    /// Đỉnh lưới đẹp hiện tại.
    pub fn dinh_dep(&self) -> Vec<Vec3> {
        dinh_dep(&self.mp)
    }
}
