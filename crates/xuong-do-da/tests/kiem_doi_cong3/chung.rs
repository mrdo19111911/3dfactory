//! Dựng chung: nhân vật mặc định (xương phụ mặc định, cắt k = 6), gắn da một tư thế.
use crate::chung_cong::{antonia, lbs};
use xuong_do_da::cong::{cat::cat_nhan_vat, gan_tu_the};
use xuong_do_da::tu_the_chuan::TuTheChuan;
use xuong_kieu::kieu::*;

pub fn nvk() -> NhanVat {
    cat_nhan_vat(&xuong_phu::cau_hinh::them_mac_dinh(&antonia()).unwrap(), 6)
}

/// (da đã gắn, thế giới, ma trận da) như cổng.
pub fn tu_the_gan(nv: &NhanVat, t: &TuTheChuan) -> (Vec<Vec3>, Vec<Mat4>, Vec<Mat4>) {
    let g = lbs(nv);
    gan_tu_the(nv, g.as_ref(), &xuong_phu::chuoi::mac_dinh(), t).unwrap()
}
