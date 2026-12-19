//! Hàm trợ giúp của `kiem_gd_3_5.rs` (tách để mỗi tệp ≤ 300 dòng; nội dung phép thử không đổi).

use crate::chung::*;
use egui::{Event, Key, Modifiers};
use xuong_bang::kieu::*;
use xuong_bang::dong_thoi_gian::BangDongThoiGian;

pub fn dtg(dai: f32, giay: f32, fps: f32) -> XemDongThoiGian {
    XemDongThoiGian { dai, giay, fps, dang_phat: false, khoa: vec![], lap: None }
}

/// Chạy khung, áp DatGiay/Phat vào xem như app.
pub fn chay(p: &mut Phien, b: &mut BangDongThoiGian, xem: &mut XemDongThoiGian, khung: Vec<Vec<Event>>) -> Vec<Lenh> {
    let mut tat = vec![];
    for sk in khung {
        let kq = p.khung(b, xem, sk);
        for l in &kq.lenh {
            match l {
                Lenh::DatGiay(t) => xem.giay = *t,
                Lenh::Phat(v) => xem.dang_phat = *v,
                _ => {}
            }
        }
        tat.extend(kq.lenh);
    }
    tat
}

pub fn giay_cuoi(l: &[Lenh]) -> Option<f32> {
    l.iter().rev().find_map(|x| if let Lenh::DatGiay(t) = x { Some(*t) } else { None })
}

pub fn space(lap: bool) -> Event {
    Event::Key { key: Key::Space, physical_key: None, pressed: true, repeat: lap, modifiers: Modifiers::NONE }
}

/// LCG tất định.
pub struct Ngau(pub u64);
impl Ngau {
    pub fn f(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 40) as f32) / (1u64 << 24) as f32
    }
}
