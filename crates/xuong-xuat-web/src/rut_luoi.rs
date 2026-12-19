//! XUAT-5.4 (phần 1d) — rút khoá có VÒNG ĐIỀU KHIỂN THEO SAI SỐ LƯỚI.
//! Pass (07 mục 5): lệch lưới mọi khung ≤ 0,5 mm. Sai số 0,1°/0,1 mm của từng kênh cộng dồn dọc chuỗi xương
//! nên ngưỡng kênh không đủ bảo đảm; ở đây đo thẳng lệch lưới (`do_luoi`) rồi chỉnh ngưỡng.
//!
//! Thuật toán: rút với ngưỡng kênh hiện tại (trần = `TuyChonWeb`) → lấy mẫu lại tại MỌI khung gốc → lệch lưới
//! lớn nhất trên mẫu đỉnh. Nếu > `NGUONG_LUOI_MM` (0,45, dư biên so với 0,5 vì mẫu chỉ là tập con của đỉnh) thì
//! nhân ngưỡng kênh với min(0,7, 0,38 / lệch) và rút lại; khi đã có hệ số đạt và hệ số hỏng thì chia đôi (trung
//! bình nhân) để tiến sát 0,45 mà không quá chặt. Tối đa `SO_LAN_TOI_DA` lần; không hội tụ → giữ NGUYÊN khoá
//! gốc (ngưỡng 0) + cảnh báo.

use crate::do_luoi::DoLuoi;
use crate::kieu::{HoatAnhRut, LoiXuat, TuyChonWeb};
use crate::rut_khoa::{rut_hoat_anh, rut_hop::lay_mau_tai};
use xuong_xuat::kieu::HoatAnhXuat;

/// Ngưỡng lệch lưới (mm) để chấp nhận (tiêu chuẩn 0,5 mm trừ biên an toàn).
pub const NGUONG_LUOI_MM: f64 = 0.45;
/// Mục tiêu khi hạ ngưỡng (mm): thấp hơn `NGUONG_LUOI_MM` để lần sau đạt ngay.
const MUC_TIEU_MM: f64 = 0.38;
pub const SO_LAN_TOI_DA: usize = 6;

/// Kết quả một hoạt ảnh.
#[derive(Debug)]
pub struct KetQuaRut {
    pub rut: HoatAnhRut,
    /// Ngưỡng kênh cuối cùng đã dùng (độ, mm).
    pub nguong_goc_do: f32,
    pub nguong_mm: f32,
    /// Lệch lưới đo được sau rút (mm); 0 khi không đo được (không da).
    pub lech_mm: f64,
    pub canh_bao: Option<String>,
}

/// Lệch lưới (mm) của một lần rút.
fn do_lech(do_: &DoLuoi, ha: &HoatAnhXuat, rut: &HoatAnhRut) -> Result<f64, LoiXuat> {
    let mau = lay_mau_tai(ha, rut, ha.thoi_gian.clone())?;
    Ok(do_.lech_mm(ha, &mau))
}

/// Rút `ha` sao cho lệch lưới ≤ `NGUONG_LUOI_MM`. `do_` None (không da) → một lần rút theo ngưỡng kênh.
pub fn rut_theo_luoi(do_: Option<&DoLuoi>, ha: &HoatAnhXuat, tc: &TuyChonWeb) -> Result<KetQuaRut, LoiXuat> {
    let voi_he = |he: f32| TuyChonWeb { sai_so_goc_do: tc.sai_so_goc_do * he, sai_so_mm: tc.sai_so_mm * he, ..*tc };
    let ket = |rut, he: f32, lech_mm, canh_bao| {
        let c = voi_he(he);
        KetQuaRut { rut, nguong_goc_do: c.sai_so_goc_do, nguong_mm: c.sai_so_mm, lech_mm, canh_bao }
    };
    let Some(d) = do_ else { return Ok(ket(rut_hoat_anh(ha, tc)?, 1.0, 0.0, None)) };
    // `tot` = (hệ số, kết quả, lệch) đạt với hệ số lớn nhất; `hong` = hệ số nhỏ nhất đã không đạt.
    let (mut tot, mut hong, mut he, mut lech) = (None::<(f32, HoatAnhRut, f64)>, f32::INFINITY, 1.0f32, 0.0);
    for _ in 0..SO_LAN_TOI_DA {
        let rut = rut_hoat_anh(ha, &voi_he(he))?;
        lech = do_lech(d, ha, &rut)?;
        if lech <= NGUONG_LUOI_MM {
            if tot.as_ref().is_none_or(|t| he > t.0) {
                tot = Some((he, rut, lech));
            }
            // Đạt ngay ở trần, hoặc đã sát ngưỡng: dừng. Còn dư nhiều: thử nới về giữa (hình học) he đạt và he hỏng.
            if !hong.is_finite() || lech >= MUC_TIEU_MM {
                break;
            }
            he = (he * hong).sqrt();
        } else {
            hong = hong.min(he);
            he = match &tot {
                Some(t) => (t.0 * hong).sqrt(),
                None => he * (MUC_TIEU_MM / lech).min(0.7) as f32,
            };
        }
    }
    if let Some((he, rut, lech)) = tot {
        return Ok(ket(rut, he, lech, None));
    }
    // Không hội tụ: giữ khoá gốc (ngưỡng 0 chỉ bỏ khoá nằm CHÍNH XÁC trên nội suy).
    let rut = rut_hoat_anh(ha, &voi_he(0.0))?;
    let lech_cuoi = do_lech(d, ha, &rut)?;
    let canh_bao = Some(format!(
        "hoạt ảnh '{}': rút khoá không đạt lệch lưới ≤ {NGUONG_LUOI_MM} mm sau {SO_LAN_TOI_DA} lần (lần cuối {lech:.3} mm), giữ khoá gốc",
        ha.ten
    ));
    Ok(ket(rut, 0.0, lech_cuoi, canh_bao))
}
