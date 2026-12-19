//! Đo xuyên áo–thân (VAI-2.8). Định nghĩa số đo ở `kieu::SoDoXuyen`.
//! `an` = mặt nạ ẩn mỗi tam giác thân (`mat_na_an`); đỉnh xuyên vào vùng thân ẩn không tính `so_dinh_xuyen`.
//! Tìm gần nhất (tam giác thân của đỉnh áo; mặt áo phủ trên tam giác thân) qua cây hộp bao của `KcLuoi`.

use crate::bam_truot::{kiem_khong_suy_bien, kiem_luoi};
use crate::kieu::{SoDoXuyen, ThanMac, TruongKc, Vec3};
use xuong_va_cham::kc_luoi::KcLuoi;

/// Tam giác thân "nằm dưới áo": mặt áo cách trọng tâm tam giác ≤ `NGUONG_PHU` (m) và hướng tới mặt áo lệch
/// pháp tuyến tam giác ≤ 45° (|cos| ≥ `COS_PHU`, phía ngoài hay phía trong đều tính).
pub const NGUONG_PHU: f32 = 0.03;
pub const COS_PHU: f32 = std::f32::consts::FRAC_1_SQRT_2;

/// Kc có dấu của mọi đỉnh áo qua trường; lỗi nếu đỉnh hoặc kc trả về không hữu hạn.
fn kc_moi_dinh(dinh_ao: &[Vec3], than_kc: &dyn TruongKc) -> Result<Vec<f32>, String> {
    kiem_luoi("áo", dinh_ao, &[])?;
    dinh_ao
        .iter()
        .enumerate()
        .map(|(i, &p)| {
            let d = than_kc.kc(p).0;
            if d.is_finite() { Ok(d) } else { Err(format!("kc tới thân của đỉnh áo {i} không hữu hạn ({d})")) }
        })
        .collect()
}

/// Gộp: đếm đỉnh có kc < 0 mà `tinh(i)` đúng, độ xuyên lớn nhất (mm); kc không hữu hạn → `so_dinh_khong_huu_han`.
fn gop(kc: &[f32], tinh: impl Fn(usize) -> bool) -> SoDoXuyen {
    let mut s = SoDoXuyen::default();
    let mut sau = 0.0f32;
    for (i, &d) in kc.iter().enumerate() {
        if !d.is_finite() {
            s.so_dinh_khong_huu_han += 1;
            continue;
        }
        if d < 0.0 && tinh(i) {
            s.so_dinh_xuyen += 1;
            sau = sau.max(-d);
        }
    }
    s.xuyen_max_mm = sau * 1000.0;
    s
}

/// Đo nhanh chỉ bằng trường kc (không biết vùng ẩn → tính mọi đỉnh có kc < 0; `so_tam_da_lo` = 0 nếu
/// `an` rỗng, ngược lại = số phần tử `an` là false). Lỗi: đỉnh hoặc kc không hữu hạn.
pub fn thu_do_xuyen(dinh_ao: &[Vec3], than_kc: &dyn TruongKc, an: &[bool]) -> Result<SoDoXuyen, String> {
    let kc = kc_moi_dinh(dinh_ao, than_kc)?;
    let mut s = gop(&kc, |_| true);
    s.so_tam_da_lo = an.iter().filter(|&&a| !a).count() as u32;
    Ok(s)
}

/// Đo mỗi khung KHÔNG dừng vì đỉnh hỏng: đỉnh áo không hữu hạn hoặc kc không hữu hạn được ĐẾM vào
/// `so_dinh_khong_huu_han` (không bỏ qua im lặng, không tính vào xuyên); còn lại như `thu_do_xuyen`.
pub fn do_xuyen_dem(dinh_ao: &[Vec3], than_kc: &dyn TruongKc, an: &[bool]) -> SoDoXuyen {
    let kc: Vec<f32> = dinh_ao.iter().map(|&p| if p.is_finite() { than_kc.kc(p).0 } else { f32::NAN }).collect();
    let mut s = gop(&kc, |_| true);
    s.so_tam_da_lo = an.iter().filter(|&&a| !a).count() as u32;
    s
}

/// Như `thu_do_xuyen`; đầu vào hỏng → panic kèm lý do.
pub fn do_xuyen(dinh_ao: &[Vec3], than_kc: &dyn TruongKc, an: &[bool]) -> SoDoXuyen {
    thu_do_xuyen(dinh_ao, than_kc, an).unwrap_or_else(|e| panic!("do_xuyen: {e}"))
}

/// Số tam giác thân KHÔNG ẩn mà mặt áo phủ trên (định nghĩa ở `NGUONG_PHU`). Tam giác thân diện tích 0 không
/// có điểm ảnh nào nên không đếm. Áo không có tam giác → 0; áo có tam giác nhưng toàn suy biến → lỗi.
fn dem_da_lo(dinh_ao: &[Vec3], tam_ao: &[[u32; 3]], than: &ThanMac, an: &[bool]) -> Result<u32, String> {
    if tam_ao.is_empty() {
        return Ok(0);
    }
    kiem_khong_suy_bien("áo", dinh_ao, tam_ao)?;
    let kc_ao = KcLuoi::moi(dinh_ao, tam_ao);
    let mut dem = 0u32;
    for (ti, t) in than.tam.iter().enumerate() {
        if an.get(ti).copied().unwrap_or(false) {
            continue;
        }
        let [a, b, c] = t.map(|i| than.dinh[i as usize]);
        let n = (b - a).cross(c - a);
        if !(n.length_squared() > 0.0) {
            continue;
        }
        let tam = (a + b + c) / 3.0;
        let d = kc_ao.diem_gan(tam).0 - tam;
        let l = d.length();
        if l <= NGUONG_PHU && (l == 0.0 || d.dot(n.normalize()).abs() >= COS_PHU * l) {
            dem += 1;
        }
    }
    Ok(dem)
}

/// Đo đủ, trả lỗi khi: đỉnh/kc không hữu hạn, chỉ số sai, thân rỗng/toàn suy biến, `an` sai độ dài
/// (phải rỗng = không ẩn gì, hoặc đúng số tam giác thân).
pub fn thu_do_xuyen_than(
    dinh_ao: &[Vec3],
    tam_ao: &[[u32; 3]],
    than: &ThanMac,
    than_kc: &dyn TruongKc,
    an: &[bool],
) -> Result<SoDoXuyen, String> {
    kiem_luoi("áo", dinh_ao, tam_ao)?;
    kiem_luoi("thân", than.dinh, than.tam)?;
    kiem_khong_suy_bien("thân", than.dinh, than.tam)?;
    if !an.is_empty() && an.len() != than.tam.len() {
        return Err(format!("mặt nạ ẩn có {} phần tử, thân có {} tam giác", an.len(), than.tam.len()));
    }
    let kc = kc_moi_dinh(dinh_ao, than_kc)?;
    let mut s = if an.iter().any(|&a| a) {
        let luoi = KcLuoi::moi(than.dinh, than.tam);
        gop(&kc, |i| kc[i] >= 0.0 || !an[luoi.diem_gan(dinh_ao[i]).1 as usize])
    } else {
        gop(&kc, |_| true)
    };
    s.so_tam_da_lo = dem_da_lo(dinh_ao, tam_ao, than, an)?;
    Ok(s)
}

/// Đo đủ: biết lưới thân để phân vùng ẩn/hiện (tam giác thân gần nhất của mỗi đỉnh áo) và đếm tam giác
/// thân hiển thị nằm dưới áo (`tam_ao` = tam giác của áo). Đầu vào hỏng → panic kèm lý do.
pub fn do_xuyen_than(
    dinh_ao: &[Vec3],
    tam_ao: &[[u32; 3]],
    than: &ThanMac,
    than_kc: &dyn TruongKc,
    an: &[bool],
) -> SoDoXuyen {
    thu_do_xuyen_than(dinh_ao, tam_ao, than, than_kc, an).unwrap_or_else(|e| panic!("do_xuyen_than: {e}"))
}
