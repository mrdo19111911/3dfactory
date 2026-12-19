//! Mảnh RỘNG trong phép thử thật: proxy ≤ 5k đỉnh → vải XPBD ghim vào thân (`BoMoPhongRong`), va chạm với lưới
//! thân tư thế (`KcLuoi` dựng mỗi khung); lắng ở dáng nghỉ một lần rồi mỗi tư thế sao chép trạng thái đã lắng.
//! Đo lưới ĐẸP (dựng lại từ proxy) bằng trường độc lập, giãn = giãn kéo lớn nhất của proxy qua mọi khung.

use super::{bam_dinh, SoManh, DT};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;
use xuong_pbd::so_do::do_vai;
use xuong_va_cham::kc_hop::KcHop;
use xuong_va_cham::kc_luoi::KcLuoi;
use xuong_vai::day_dep::DayDep;
use xuong_vai::ghim_lui::PhuongAnGhim;
use xuong_vai::kieu::{Manh, MoPhongRong, ThamSoVai, ThanMac, TruongKc, Vec3};
use xuong_vai::kieu_rong::{BoMoPhongRong, MEM_UON_RONG};
use xuong_vai::vai_rong::thu_khoi_tao_voi;

/// Mật độ vải (kg/m²) như VAI-3.3.
pub const MAT_DO: f32 = 0.2;
/// Số khung lắng ở dáng nghỉ.
pub const N_LANG_NGHI: usize = 60;

/// Mảnh rộng đã khởi tạo và lắng ở dáng nghỉ.
pub struct RongGoc<'a> {
    pub m: &'a Manh,
    pub mp0: MoPhongRong,
    pub loi: Option<String>,
    /// Phương án ghim đã dùng (`ghim_lui`).
    pub pa: Option<PhuongAnGhim>,
    /// Máy đẩy lưới hiển thị ra khỏi thân (`day_dep`), dựng ở thân nghỉ.
    pub day: Option<DayDep>,
}

impl<'a> RongGoc<'a> {
    pub fn moi(m: &'a Manh, than_nghi: &ThanMac) -> RongGoc<'a> {
        let (mp, pa) = match thu_khoi_tao_voi(m, than_nghi, &ThamSoVai::default(), MAT_DO, MEM_UON_RONG) {
            Ok(x) => x,
            Err(e) => return RongGoc { m, mp0: MoPhongRong::default(), loi: Some(format!("khởi tạo: {e}")), pa: None, day: None },
        };
        let mut bo = BoMoPhongRong::tu_mp(mp, 0);
        let kc = KcLuoi::moi(than_nghi.dinh, than_nghi.tam);
        let mut loi = None;
        for _ in 0..N_LANG_NGHI {
            if let Err(e) = bo.buoc(than_nghi.dinh, than_nghi.tam, &kc, DT) {
                loi = Some(format!("lắng nghỉ: {e:?}"));
                break;
            }
        }
        let day = DayDep::moi(&bo.mp, than_nghi.dinh, than_nghi.tam).ok().map(|d| d.vo_cung(&bo.mp, &m.tam).voi_canh(&m.dinh, &m.tam));
        if day.is_none() {
            loi.get_or_insert_with(|| "dựng máy đẩy lưới hiển thị".into());
        }
        RongGoc { m, mp0: bo.mp, loi, pa: Some(pa), day }
    }
}

/// Đo xuyên lưới hiển thị bằng trường ĐỘC LẬP (`KcHop`, dựng trong mảnh) ở mỗi `MAU_XUYEN` khung (1 = mọi khung)
/// và ở khung cuối (`do_cuoi`). Giãn lưới hiển thị đo MỌI khung.
pub const MAU_XUYEN: u32 = 1;

/// Trạng thái chạy một tư thế.
pub struct RongChay<'a> {
    pub g: &'a RongGoc<'a>,
    bo: BoMoPhongRong,
    gian: f64,
    ms: f64,
    khung: u32,
    loi: Option<String>,
    /// Máy đẩy lưới hiển thị của lượt này (giữ tam giác đi bộ giữa các khung).
    day: Option<DayDep>,
    /// Lưới hiển thị khung gần nhất (sau `day_dep`), max giãn hiển thị qua khung (mọi cạnh, cạnh ≥ 1 mm).
    dep: Vec<Vec3>,
    gian_hien: (f32, f32),
    /// Max qua khung đã đo: số đỉnh hiển thị xuyên (kc < 0), độ xuyên (mm), số đỉnh không hữu hạn.
    xuyen: (u32, f32, u32),
    /// Khung đạt max giãn hiển thị / max xuyên; xuyên max (mm) theo trường va chạm `kc` của khung (đối chiếu).
    khung_max: (u32, u32),
    xuyen_va_cham: f32,
}

impl<'a> RongChay<'a> {
    pub fn moi(g: &'a RongGoc<'a>) -> RongChay<'a> {
        RongChay { g, bo: BoMoPhongRong::tu_mp(g.mp0.clone(), 0), gian: 0.0, ms: 0.0, khung: 0, loi: g.loi.clone(),
            day: g.day.clone(), dep: Vec::new(), gian_hien: (0.0, 0.0), xuyen: (0, 0.0, 0), khung_max: (0, 0), xuyen_va_cham: 0.0 }
    }

    /// Một khung: `than` = thân LBS cuối khung, `kc` = trường kc của thân đó (dựng ngoài, dùng chung).
    pub fn khung(&mut self, than: &[Vec3], tam: &[[u32; 3]], kc: &dyn TruongKc) {
        if self.loi.is_some() {
            return;
        }
        let t0 = Instant::now();
        let kq = self.bo.buoc(than, tam, kc, DT);
        self.khung += 1;
        match kq {
            Ok(()) => {
                let s = do_vai(&self.bo.mp.vai, &self.bo.mp.keo, Vec3::ZERO);
                self.gian = self.gian.max(s.gian_max);
                if s.nan {
                    self.loi = Some("NaN trong vải".into());
                }
            }
            Err(e) => self.loi = Some(format!("bộ giải: {e:?}")),
        }
        // Lưới hiển thị MỌI khung (cùng đường sản phẩm: lưới đẹp đẩy khỏi HỢP thân khung này). `KcHop` của khung
        // dựng MỘT lần, dùng chung cho mọi mảnh (`kc_hop_khung`); dùng cả để đẩy lẫn để đo xuyên.
        let o = kc_hop_khung(than, tam, self.khung);
        let kch = o.get_or_init(|| KcHop::moi(than, tam, 1e-6));
        self.dep = match &mut self.day {
            Some(d) => d.dinh_voi(&self.bo.mp, than, tam, kch).0,
            None => self.bo.dinh_dep(),
        };
        self.ms += t0.elapsed().as_secs_f64() * 1e3;
        let (h, h1) = gian_hien_thi(&self.dep, &self.g.m.dinh, &self.g.m.tam);
        if h > self.gian_hien.0 {
            self.khung_max.0 = self.khung;
        }
        self.gian_hien = (self.gian_hien.0.max(h), self.gian_hien.1.max(h1));
        if self.khung % MAU_XUYEN == 0 {
            let x = xuyen_luoi(&self.dep, kch);
            if x.0 > 0 && x.1 > self.xuyen.1 {
                self.khung_max.1 = self.khung;
            }
            self.xuyen = (self.xuyen.0.max(x.0), self.xuyen.1.max(x.1), self.xuyen.2.max(x.2));
            self.xuyen_va_cham = self.xuyen_va_cham.max(xuyen_luoi(&self.dep, kc).1);
        }
    }

    /// Ghi lỗi (ví dụ panic khi chạy song song) — mảnh dừng, `do_cuoi` báo lỗi.
    pub fn dat_loi(&mut self, loi: String) {
        self.loi.get_or_insert(loi);
    }

    /// Đỉnh vải hiện tại (lưới đẹp dựng lại từ proxy) — để so bit trước/sau tối ưu.
    pub fn dinh_dep(&self) -> Vec<Vec3> {
        self.bo.dinh_dep()
    }

    /// Đo cuối tư thế bằng trường độc lập `kc` (KcHop trên thân tư thế).
    /// THƯỚC (2026-12-12): giãn mảnh rộng = max(giãn proxy, giãn lưới HIỂN THỊ sau `day_dep` trên MỌI cạnh l0 > 0),
    /// cả hai lấy max qua MỌI khung; xuyên lưới hiển thị = max qua khung (mẫu `MAU_XUYEN`) và khung cuối, đỉnh xuyên
    /// khi kc < 0. Cạnh ≥ 1 mm chỉ in làm thông tin.
    pub fn do_cuoi(&self, kc: &dyn TruongKc) -> SoManh {
        let mut s = SoManh { so_dinh: self.g.m.dinh.len() as u32, ms: self.ms, khung: self.khung, gian: self.gian as f32, loi: self.loi.clone(), ..Default::default() };
        if s.loi.is_some() {
            return s;
        }
        let dep = if self.dep.is_empty() { self.bo.dinh_dep() } else { self.dep.clone() };
        let x = xuyen_luoi(&dep, kc);
        s.bam = bam_dinh(&dep, 0);
        let ((hien, hien_1mm), proxy) = (self.gian_hien, s.gian);
        s.gian = s.gian.max(hien);
        (s.dinh_xuyen, s.xuyen_max_mm, s.khong_huu_han) = (self.xuyen.0.max(x.0), self.xuyen.1.max(x.1), self.xuyen.2.max(x.2));
        println!("    RONG {}: giãn proxy {:.1} %, hiển thị {:.1} % (cạnh ≥ 1 mm {:.1} %), xuyên hiển thị {:.2} mm ({} đỉnh) [max {} khung; khung max giãn/xuyên {:?}; xuyên theo trường va chạm {:.2} mm]",
            self.g.m.ten, proxy * 100.0, hien * 100.0, hien_1mm * 100.0, s.xuyen_max_mm, s.dinh_xuyen, self.khung, self.khung_max, self.xuyen_va_cham);
        s
    }
}

/// Khoá một khung thân: (địa chỉ bộ đệm thân của tư thế, số khung, bit đỉnh đầu, bit đỉnh cuối).
type KhoaKhung = (usize, u32, u32, u32);
/// `KcHop` dùng chung theo khung (mọi mảnh của mọi bộ chạy cùng một tư thế đọc chung bộ đệm thân `tm` của
/// `buoc::buoc_rong`, khung đồng bộ). Mỗi bộ đệm chỉ giữ khung mới nhất.
static KC_KHUNG: Mutex<Vec<(KhoaKhung, Arc<OnceLock<KcHop>>)>> = Mutex::new(Vec::new());

/// Ô `KcHop` của khung (`get_or_init` dựng một lần cho mọi mảnh).
fn kc_hop_khung(than: &[Vec3], _tam: &[[u32; 3]], khung: u32) -> Arc<OnceLock<KcHop>> {
    let bit = |p: Option<&Vec3>| p.map_or(0, |p| p.x.to_bits() ^ p.y.to_bits().rotate_left(7) ^ p.z.to_bits().rotate_left(13));
    let khoa = (than.as_ptr() as usize, khung, bit(than.first()), bit(than.last()));
    let mut ds = KC_KHUNG.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(x) = ds.iter().find(|x| x.0 == khoa) {
        return x.1.clone();
    }
    ds.retain(|x| x.0 .0 != khoa.0);
    let o = Arc::new(OnceLock::new());
    ds.push((khoa, o.clone()));
    o
}

/// Xuyên của lưới `dep` theo trường `kc`: (số đỉnh kc < 0 — đúng như mảnh ôm `do_xuyen`, không ngưỡng; xuyên max mm;
/// số đỉnh/kc không hữu hạn).
pub fn xuyen_luoi(dep: &[Vec3], kc: &dyn TruongKc) -> (u32, f32, u32) {
    let (mut n, mut mm, mut hong) = (0u32, 0.0f32, 0u32);
    for p in dep {
        let d = if p.is_finite() { kc.kc(*p).0 } else { f32::NAN };
        if !d.is_finite() {
            hong += 1;
        } else if d < 0.0 {
            (n, mm) = (n + 1, mm.max(-d * 1e3));
        }
    }
    (n, mm, hong)
}

/// Giãn lớn nhất của lưới hiển thị `dinh` so với lưới gốc `goc` trên mọi cạnh tam giác: (mọi cạnh l0 > 0, cạnh
/// l0 ≥ 1 mm). Đỉnh không hữu hạn → ∞ (không che).
pub fn gian_hien_thi(dinh: &[Vec3], goc: &[Vec3], tam: &[[u32; 3]]) -> (f32, f32) {
    let (mut m, mut m1) = (0.0f32, 0.0f32);
    for t in tam {
        for k in 0..3 {
            let (a, b) = (t[k] as usize, t[(k + 1) % 3] as usize);
            let l0 = goc[a].distance(goc[b]);
            if l0 > 0.0 {
                let l = dinh[a].distance(dinh[b]);
                let g = if l.is_finite() { (l - l0) / l0 } else { f32::INFINITY };
                m = m.max(g);
                if l0 >= 1e-3 {
                    m1 = m1.max(g);
                }
            }
        }
    }
    (m, m1)
}
