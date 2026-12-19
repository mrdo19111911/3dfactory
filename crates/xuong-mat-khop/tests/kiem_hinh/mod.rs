//! MAT-7.2 "kiểm hình học" (quyết định 2026-12-11): với mỗi núm ở w = 1, bản GAME không tệ hơn bản PHIM cùng núm
//! về (a) số cặp xuyên THÊM sâu > 0,1 mm, (b) số tam giác lật, (c) giãn cạnh max. Lỗi của chính bản phim thuộc
//! mục vùng tương ứng, không tính ở đây. Dùng nguyên `BoDoPhoi::do_dang` (đếm cặp cắt, lật, giãn của MAT-6.3).
//! Dung sai: (a), (b) = 0 (đếm nguyên). (c) `DUNG_SAI_GIAN` = 2 % giãn của bản phim, vì game và phim lệch nhau
//! tới 0,05 mm (ngưỡng nướng) trên cạnh cỡ 1 mm nên tỉ số giãn có thể chênh vài phần trăm mà không là lỗi thật.

pub mod khe_close;

use xuong_kieu::kieu::Vec3;
use xuong_mat_khop::phoi_do::BoDoPhoi;
use xuong_mat_khop::phoi_kieu::{DoPhoiHop, VaoPhoiHop};

/// Độ sâu xuyên tính (m): 0,1 mm.
pub const SAU_CHAM: f32 = 1e-4;
/// Giãn cạnh tối đa chỉ để cờ in (kế hoạch 2×); không chặn.
pub const GIAN_IN: f32 = 2.0;
pub const DUNG_SAI_GIAN: f32 = 0.02;

pub struct KiemHinh {
    bd: BoDoPhoi,
}

/// Game không tệ hơn phim; `Err` kể rõ chỉ tiêu nào tệ hơn.
pub fn game_khong_te_hon(phim: &DoPhoiHop, game: &DoPhoiHop) -> Result<(), String> {
    let mut loi = Vec::new();
    if game.cap_them_sau > phim.cap_them_sau {
        loi.push(format!("xuyên thêm {} > {}", game.cap_them_sau, phim.cap_them_sau));
    }
    if game.mat_lat > phim.mat_lat {
        loi.push(format!("lật {} > {}", game.mat_lat, phim.mat_lat));
    }
    if game.gian_max > phim.gian_max * (1.0 + DUNG_SAI_GIAN) {
        loi.push(format!("giãn {:.3} > {:.3}", game.gian_max, phim.gian_max));
    }
    if loi.is_empty() { Ok(()) } else { Err(loi.join("; ")) }
}

impl KiemHinh {
    /// `tam` = tam giác da; `la_da` = đỉnh da. Không bỏ tam giác lót khuất (cùng phép đếm cho cả hai bản).
    pub fn moi(nen: &[Vec3], tam: &[[u32; 3]], la_da: &[bool]) -> Self {
        let khong = vec![false; tam.len()];
        KiemHinh { bd: BoDoPhoi::moi(&VaoPhoiHop { nen, tam, bo_tam: &khong, dong: la_da }) }
    }

    pub fn do_dang(&self, p: &[Vec3]) -> DoPhoiHop {
        self.bd.do_dang(p, SAU_CHAM, GIAN_IN)
    }

    /// So một núm: in dòng, trả `Err` nếu game tệ hơn phim.
    pub fn so(&self, ten: &str, phim: &[Vec3], game: &[Vec3]) -> Result<(), String> {
        let (p, g) = (self.do_dang(phim), self.do_dang(game));
        println!("kiểm hình {ten:<19} xuyên thêm phim/game {:>3}/{:<3} lật {:>3}/{:<3} giãn max {:>6.3}/{:<6.3}",
            p.cap_them_sau, g.cap_them_sau, p.mat_lat, g.mat_lat, p.gian_max, g.gian_max);
        game_khong_te_hon(&p, &g).map_err(|e| format!("{ten}: {e}"))
    }
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn so_sanh_khong_te_hon() {
        let a = DoPhoiHop { cap_them_sau: 2, mat_lat: 1, gian_max: 2.0, ..Default::default() };
        let mut b = a.clone();
        assert!(game_khong_te_hon(&a, &b).is_ok());
        b.gian_max = 2.0 * (1.0 + DUNG_SAI_GIAN) * 0.999;
        assert!(game_khong_te_hon(&a, &b).is_ok(), "trong dung sai");
        b.gian_max = 2.1;
        assert!(game_khong_te_hon(&a, &b).unwrap_err().contains("giãn"));
        b = a.clone();
        b.cap_them_sau = 3;
        b.mat_lat = 2;
        let e = game_khong_te_hon(&a, &b).unwrap_err();
        assert!(e.contains("xuyên") && e.contains("lật"), "{e}");
    }
}
