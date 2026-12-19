//! Một bộ đồ bước theo khung: vòng lặp mỏng trên các mảnh (`OmSong`, `RongSong`, mảnh cứng `CungTheo` đặt lên thân
//! khung như `tests/chung_that/cung.rs`). Đỉnh ra theo đúng thứ tự `BoDo::manh`.

use crate::cung_theo::{CungTheo, ThamSoCung};
use crate::kieu::{BoDo, LoaiManh, ThanMac, Vec3};
use crate::om_khung::OmSong;
use crate::rong_khung::RongSong;
use crate::than_khung::ThanKhung;
use xuong_kieu::kieu::Mat4;
use xuong_va_cham::kc_hop::KcHop;
use xuong_va_cham::kc_luoi::KcLuoi;

/// Một mảnh đang chạy.
pub enum LoaiChay {
    Om(OmSong),
    Rong(RongSong),
    /// Neo cứng dựng ở nghỉ + đỉnh đã đặt khung gần nhất.
    Cung(CungTheo, Vec<Vec3>),
}

/// Một bộ đồ đang chạy.
pub struct AoChay {
    pub manh: Vec<LoaiChay>,
}

impl AoChay {
    /// `bo` ĐÃ qua `mac_nghi`. Dựng mọi mảnh tuần tự (mảnh rộng lắng ở nghỉ: BLOCKING, ~giây).
    pub fn moi(bo: &BoDo, than_nghi: &ThanMac) -> AoChay {
        let kc = bo.manh.iter().any(|m| m.loai == LoaiManh::Cung).then(|| KcLuoi::moi(than_nghi.dinh, than_nghi.tam));
        let manh = bo.manh.iter().map(|m| match m.loai {
            LoaiManh::Om => LoaiChay::Om(OmSong::moi(m, than_nghi)),
            LoaiManh::Rong => LoaiChay::Rong(RongSong::moi(m, than_nghi)),
            LoaiManh::Cung => {
                let kc = kc.as_ref().expect("KcLuoi nghỉ");
                LoaiChay::Cung(CungTheo::moi(&m.dinh, &m.tam, than_nghi.dinh, than_nghi.tam, kc, ThamSoCung::default()), m.dinh.clone())
            }
        }).collect();
        AoChay { manh }
    }

    /// MỘT khung: `mt` = ma trận da, `than`/`tam` = thân đã skin khung này, `tk` ĐÃ `chuan_bi(than, tam, KHOANG_HO)`
    /// (dùng chung nhiều bộ), `dt` nên = `DT`. `KcLuoi`/`KcHop` của thân dựng MỘT lần ở đây nếu bộ cần.
    /// Trả đỉnh từng mảnh, cùng thứ tự `BoDo::manh`.
    pub fn buoc(&mut self, mt: &[Mat4], than: &[Vec3], tam: &[[u32; 3]], tk: &ThanKhung, dt: f32) -> Vec<&[Vec3]> {
        let co = |f: fn(&LoaiChay) -> bool| self.manh.iter().any(f);
        let rong = co(|x| matches!(x, LoaiChay::Rong(_)));
        let kcl = (rong || co(|x| matches!(x, LoaiChay::Cung(..)))).then(|| KcLuoi::moi(than, tam));
        let kch = rong.then(|| KcHop::moi(than, tam, 1e-6));
        self.manh.iter_mut().map(|x| match x {
            LoaiChay::Om(o) => o.buoc(mt, than, tam, tk),
            LoaiChay::Rong(r) => r.buoc(than, tam, kcl.as_ref().expect("KcLuoi"), kch.as_ref().expect("KcHop"), dt),
            LoaiChay::Cung(c, ra) => {
                c.dat(than, kcl.as_ref().expect("KcLuoi"), ra);
                &ra[..]
            }
        }).collect()
    }
}
