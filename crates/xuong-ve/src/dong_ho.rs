//! Đồng hồ của vòng vẽ: dt mỗi khung (đồng hồ thật, hoặc cố định khi có `XUONG_XEM_DT`), khi nào thoát, khi nào chụp.
//! Không đụng cửa sổ hay GPU → test được.

use crate::tat_dinh::{CauHinhChup, ThoatSau};
use std::time::Instant;

/// Không đặt `XUONG_XEM_THOAT_SAU` mà có `XUONG_XEM_CHUP` thì chụp ở khung này rồi chạy tiếp (hành vi cũ).
pub const KHUNG_CHUP_MAC_DINH: u64 = 60;

pub struct DongHo {
    dt_co_dinh: Option<f32>,
    thoat_giay: Option<f32>,
    khung_cuoi: Option<u64>,
    bat_dau: Instant,
    luc_truoc: Option<Instant>,
    /// Số khung đã vẽ xong.
    pub so_khung: u64,
}

impl DongHo {
    pub fn moi(c: &CauHinhChup) -> Self {
        let khung_cuoi = c.khung_cuoi();
        // thoát theo giây thật chỉ khi KHÔNG quy được ra số khung
        let thoat_giay = match c.thoat_sau {
            Some(ThoatSau::Giay(g)) if khung_cuoi.is_none() => Some(g),
            _ => None,
        };
        DongHo { dt_co_dinh: c.dt, thoat_giay, khung_cuoi, bat_dau: Instant::now(), luc_truoc: None, so_khung: 0 }
    }

    /// Có hẹn giờ thoát (theo giây hoặc theo khung) không.
    pub fn co_hen_thoat(&self) -> bool {
        self.thoat_giay.is_some() || self.khung_cuoi.is_some()
    }

    /// Gọi ở đầu khung sắp vẽ (khung thứ `so_khung + 1`). Trả (dt, đây là khung cuối?).
    /// Có dt cố định: mọi khung (kể cả khung đầu) tiến đúng dt; không thì khung đầu dt = 0 rồi theo đồng hồ thật.
    pub fn buoc(&mut self) -> (f32, bool) {
        let nay = Instant::now();
        let dt_that = self.luc_truoc.map_or(0.0, |t| (nay - t).as_secs_f32());
        self.luc_truoc = Some(nay);
        let dt = self.dt_co_dinh.unwrap_or(dt_that);
        let het = match (self.khung_cuoi, self.thoat_giay) {
            (Some(n), _) => self.so_khung + 1 >= n,
            (None, Some(g)) => (nay - self.bat_dau).as_secs_f32() >= g,
            (None, None) => false,
        };
        (dt, het)
    }

    /// Khung đang vẽ (đã gọi `buoc`) có phải khung cần chụp không.
    pub fn den_luc_chup(&self, het_gio: bool) -> bool {
        if self.co_hen_thoat() {
            het_gio
        } else {
            self.so_khung + 1 >= KHUNG_CHUP_MAC_DINH
        }
    }

    /// Giây thật từ lúc mở tới khung cuối (cho dòng tóm tắt).
    pub fn giay_that(&self) -> f32 {
        self.luc_truoc.map_or(0.0, |t| (t - self.bat_dau).as_secs_f32())
    }
}

#[cfg(test)]
mod thu {
    use super::*;

    fn dong_ho(dt: Option<f32>, thoat: Option<ThoatSau>) -> DongHo {
        DongHo::moi(&CauHinhChup { dt, thoat_sau: thoat, ..Default::default() })
    }

    /// Chạy tới khi hết giờ, trả (số khung đã vẽ, các dt).
    fn chay(mut d: DongHo, toi_da: u64) -> (u64, Vec<f32>) {
        let mut cac_dt = Vec::new();
        while d.so_khung < toi_da {
            let (dt, het) = d.buoc();
            cac_dt.push(dt);
            d.so_khung += 1;
            if het {
                break;
            }
        }
        (d.so_khung, cac_dt)
    }

    #[test]
    fn dt_co_dinh_va_thoat_theo_giay_gia_lap() {
        let (n, cac_dt) = chay(dong_ho(Some(1.0 / 60.0), Some(ThoatSau::Giay(0.25))), 1000);
        assert_eq!(n, 15, "0,25 s / (1/60) = 15 khung");
        assert!(cac_dt.iter().all(|&d| d == 1.0 / 60.0));
    }

    #[test]
    fn thoat_theo_so_khung() {
        assert_eq!(chay(dong_ho(None, Some(ThoatSau::Khung(7))), 1000).0, 7);
        assert_eq!(chay(dong_ho(Some(0.1), Some(ThoatSau::Khung(1))), 1000).0, 1);
    }

    #[test]
    fn chup_mac_dinh_khung_60_khi_khong_hen_thoat() {
        let mut d = dong_ho(Some(0.01), None);
        d.so_khung = 58;
        assert!(!d.den_luc_chup(false));
        d.so_khung = 59;
        assert!(d.den_luc_chup(false));
        let (dt, _) = dong_ho(None, None).buoc();
        assert_eq!(dt, 0.0, "không có DT: khung đầu dt = 0 như cũ");
    }
}
