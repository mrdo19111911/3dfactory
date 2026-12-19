//! Mảnh RỘNG bước theo khung (dời nguyên `RongGoc::moi` + phần bước của `RongChay::khung` từ `tests/chung_that`):
//! proxy XPBD ghim vào thân (`BoMoPhongRong`) lắng `N_LANG_NGHI` khung ở thân nghỉ, rồi mỗi khung một bước XPBD với
//! `KcLuoi` của thân khung và đẩy lưới đẹp ra khỏi `KcHop` của thân đó (`DayDep`). Tự sở hữu bộ nhớ (không mượn `Manh`).

use crate::day_dep::DayDep;
use crate::ghim_lui::PhuongAnGhim;
use crate::kieu::{Manh, MoPhongRong, ThamSoVai, ThanMac, Vec3};
use crate::kieu_rong::{BoMoPhongRong, MEM_UON_RONG};
use crate::mac_khung::{DT, MAT_DO, N_LANG_NGHI};
use crate::vai_rong::thu_khoi_tao_voi;
use xuong_va_cham::kc_hop::KcHop;
use xuong_va_cham::kc_luoi::KcLuoi;

/// Kết quả lắng nghỉ: (trạng thái vải đã lắng, máy đẩy lưới đẹp, lỗi, phương án ghim).
pub type LangNghi = (MoPhongRong, Option<DayDep>, Option<String>, Option<PhuongAnGhim>);

/// Khởi tạo proxy + ghim rồi lắng `N_LANG_NGHI` khung ở thân nghỉ, dựng máy đẩy lưới đẹp. Lỗi khởi tạo → vải mặc định.
pub fn lang_nghi(m: &Manh, than_nghi: &ThanMac) -> LangNghi {
    let (mp, pa) = match thu_khoi_tao_voi(m, than_nghi, &ThamSoVai::default(), MAT_DO, MEM_UON_RONG) {
        Ok(x) => x,
        Err(e) => return (MoPhongRong::default(), None, Some(format!("khởi tạo: {e}")), None),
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
    (bo.mp, day, loi, Some(pa))
}

/// Mảnh áo rộng đang chạy. Sở hữu proxy XPBD + máy đẩy lưới đẹp + bộ đệm đỉnh ra.
pub struct RongSong {
    bo: BoMoPhongRong,
    day: Option<DayDep>,
    dep: Vec<Vec3>,
    /// Lỗi khởi tạo/lắng/bộ giải; Some ⇒ `buoc` trả đỉnh khung cuối, không chạy nữa.
    pub loi: Option<String>,
    /// Phương án ghim đã dùng (chẩn đoán).
    pub pa: Option<PhuongAnGhim>,
}

impl RongSong {
    /// Dựng + lắng ở thân nghỉ (BLOCKING, ~giây). `m` = mảnh ĐÃ vừa dáng (`mac_nghi`); `than_nghi` cần `dinh`, `tam`,
    /// `khung`, `da`.
    pub fn moi(m: &Manh, than_nghi: &ThanMac) -> RongSong {
        let (mp0, day, loi, pa) = lang_nghi(m, than_nghi);
        let mut s = RongSong::tu_lang(mp0, day, loi, pa);
        if s.dep.len() != m.dinh.len() {
            s.dep = m.dinh.clone();
        }
        s
    }

    /// Bắt đầu chạy từ trạng thái đã lắng (`lang_nghi`); bộ giải mới như mỗi tư thế của phép thử.
    pub fn tu_lang(mp0: MoPhongRong, day: Option<DayDep>, loi: Option<String>, pa: Option<PhuongAnGhim>) -> RongSong {
        let bo = BoMoPhongRong::tu_mp(mp0, 0);
        let dep = if loi.is_some() && bo.mp.proxy.dinh.is_empty() { Vec::new() } else { bo.dinh_dep() };
        RongSong { bo, day, dep, loi, pa }
    }

    /// MỘT khung: `than`,`tam` = thân đã skin cuối khung (cùng topology thân nghỉ); `kc_luoi` = `KcLuoi::moi(than, tam)`,
    /// `kc_hop` = `KcHop::moi(than, tam, 1e-6)`; `dt` nên = `DT`. Trả đỉnh áo (thứ tự `Manh::dinh`), hợp lệ tới lần gọi sau.
    pub fn buoc(&mut self, than: &[Vec3], tam: &[[u32; 3]], kc_luoi: &KcLuoi, kc_hop: &KcHop, dt: f32) -> &[Vec3] {
        if self.loi.is_some() {
            return &self.dep;
        }
        if let Err(e) = self.bo.buoc(than, tam, kc_luoi, dt) {
            self.loi = Some(format!("bộ giải: {e:?}"));
        }
        self.dep = match &mut self.day {
            Some(d) => d.dinh_voi(&self.bo.mp, than, tam, kc_hop).0,
            None => self.bo.dinh_dep(),
        };
        &self.dep
    }

    /// Đỉnh áo của khung gần nhất.
    pub fn dinh(&self) -> &[Vec3] {
        &self.dep
    }

    /// Proxy XPBD (chẩn đoán/đo).
    pub fn bo(&self) -> &BoMoPhongRong {
        &self.bo
    }
}
