//! So hai ảnh: tỉ lệ điểm lệch, PSNR, lệch lớn nhất.

use crate::kieu::{kiem_bat_bien, LoiAnh, SoAnh};
use xuong_kieu::vat_lieu::AnhRgba8;

/// So `a` với `b` (cùng cỡ, khác cỡ → `Err`).
/// Điểm lệch = điểm có ít nhất một kênh RGBA lệch > `kenh` (thang 0..255).
/// PSNR tính trên RGB: 10·log10(255² / MSE); giống hệt → `f64::INFINITY`. Ảnh rỗng → 0 %, PSNR ∞.
pub fn so_anh(a: &AnhRgba8, b: &AnhRgba8, kenh: u8) -> Result<SoAnh, LoiAnh> {
    kiem_bat_bien(a)?;
    kiem_bat_bien(b)?;
    if (a.rong, a.cao) != (b.rong, b.cao) {
        return Err(LoiAnh::KhacCo { a: (a.rong, a.cao), b: (b.rong, b.cao) });
    }
    let mut so_diem_lech = 0u64;
    let mut lech_lon_nhat = 0u8;
    let mut tong_bp = 0u64;
    for (p, q) in a.dl.as_chunks::<4>().0.iter().zip(b.dl.as_chunks::<4>().0) {
        let mut lon = 0u8;
        for k in 0..4 {
            let d = p[k].abs_diff(q[k]);
            lon = lon.max(d);
            if k < 3 {
                tong_bp += d as u64 * d as u64;
            }
        }
        if lon > kenh {
            so_diem_lech += 1;
        }
        lech_lon_nhat = lech_lon_nhat.max(lon);
    }
    let n = a.rong as u64 * a.cao as u64;
    let ti_le_lech = if n == 0 { 0.0 } else { so_diem_lech as f64 / n as f64 };
    let psnr_db = if tong_bp == 0 {
        f64::INFINITY
    } else {
        let mse = tong_bp as f64 / (n as f64 * 3.0);
        10.0 * (255.0f64 * 255.0 / mse).log10()
    };
    Ok(SoAnh { ti_le_lech, psnr_db, so_diem_lech, lech_lon_nhat })
}
