//! Lưới proxy để mô phỏng (VAI-3.2): giản lược mảnh đẹp về ≤ `toi_da_dinh` đỉnh, tam giác ĐỀU (gần đều cạnh)
//! để XPBD hội tụ đều (gộp ô cũ cho tam giác méo → vải giãn 9–11 %). Các bước:
//! 1. `don_luoi`: hàn đỉnh trùng, bỏ tam giác suy biến/trùng (đếm vào `BaoCaoProxy`); đỉnh mồ côi → lỗi.
//! 2. `bien_proxy`: lấp lỗ nhỏ hơn ô proxy, đánh dấu góc biên (giữ đúng chỗ).
//! 3. `gian_canh`: gộp cạnh ngắn nhất trước, giữ topology (lỗ lớn, mảnh rời), mép và góc; kẹt (quá nhiều mảnh
//!    vụn) → `manh_nho` bỏ dần mảnh nhỏ hơn ô proxy (đỉnh đẹp của chúng vẫn bám proxy) hoặc lỗi nêu nguyên nhân.
//! 4. `tach_canh`: tách cạnh dài sẵn có (quạt); `lam_deu`: lật cạnh Delaunay + làm trơn tiếp tuyến (góc cố định, đỉnh biên trượt dọc biên).
//! 5. `bam_proxy::bam_vao_proxy`: bám lưới đẹp (Newton) + phần dư khung tam giác → tư thế nghỉ dựng lại đúng.
//! Cạnh đích l = √(2·diện tích / (√3·toi_da_dinh)) (tam giác đều phủ đúng diện tích). Xác định từng bit.
//! Mảnh đã ≤ toi_da_dinh: proxy = chính nó, `bam_dep` rỗng (ap_proxy trả thẳng đỉnh proxy).

use crate::bam_proxy::{ap_bam_proxy, bam_vao_proxy, cong_lech};
use crate::bam_truot::kiem_luoi;
use crate::bien_proxy::{danh_dau_goc, lap_lo_nho};
pub use crate::don_luoi::BaoCaoProxy;
use crate::don_luoi::don_luoi;
use crate::gian_canh::gian_canh;
use crate::manh_nho::gian_canh_bo_manh;
use crate::kieu::{Manh, Proxy, Vec3};
use crate::lam_deu::lam_deu;
use crate::tach_canh::tach_canh_dai;

/// Số vòng làm đều sau giản lược.
pub const VONG_LAM_DEU: usize = 8;
/// Cạnh proxy dài hơn HE_DAI × cạnh đích thì tách (trong ngân sách đỉnh).
pub const HE_DAI: f32 = 1.5;

/// Dựng proxy cho mảnh `m`. Đầu vào hỏng → panic kèm lý do (xem `thu_dung_proxy`).
pub fn dung_proxy(m: &Manh, toi_da_dinh: usize) -> Proxy {
    thu_dung_proxy(m, toi_da_dinh).unwrap_or_else(|e| panic!("dung_proxy: {e}")).0
}

/// Như `dung_proxy`; trả thêm báo cáo (đỉnh trùng/tam giác suy biến/lỗ lấp/đỉnh xấp xỉ — xem
/// `BaoCaoProxy::canh_bao`). Lỗi: đỉnh không hữu hạn, chỉ số sai, đỉnh mồ côi, `toi_da_dinh` < 3, lưới toàn
/// suy biến, giản lược kẹt.
pub fn thu_dung_proxy(m: &Manh, toi_da_dinh: usize) -> Result<(Proxy, BaoCaoProxy), String> {
    kiem_luoi("mảnh", &m.dinh, &m.tam)?;
    if toi_da_dinh < 3 {
        return Err(format!("toi_da_dinh = {toi_da_dinh} quá nhỏ"));
    }
    let mut bc = BaoCaoProxy::default();
    let (mut dinh, mut tam, _) = don_luoi(&m.dinh, &m.tam, &mut bc)?;
    if m.dinh.len() <= toi_da_dinh {
        let p = Proxy { dinh: m.dinh.clone(), tam: m.tam.clone(), ..Default::default() };
        return Ok((p, bc));
    }
    let dien_tich: f64 = tam.iter().map(|t| dien_tich_tam(t.map(|i| dinh[i as usize])) as f64).sum();
    let l = ((2.0 * dien_tich / (3f64.sqrt() * toi_da_dinh as f64)).sqrt() as f32).max(f32::MIN_POSITIVE);
    bc.so_lo_lap = lap_lo_nho(&mut dinh, &mut tam, l);
    let goc = danh_dau_goc(&dinh, &tam, l);
    // Gộp tới (1 − 1/32)·toi_da: phần đỉnh còn lại để tách cạnh dài sẵn của lưới gốc (nan quạt nắp ống).
    let (mut pd, mut pt, mut pg) = gian_canh_bo_manh(dinh, tam, goc, toi_da_dinh - toi_da_dinh / 32, l, &mut bc)?;
    let ngan_sach = toi_da_dinh - pd.len();
    tach_canh_dai(&mut pd, &mut pt, &mut pg, HE_DAI * l, ngan_sach);
    lam_deu(&mut pd, &mut pt, &pg, VONG_LAM_DEU);
    // Làm trơn có thể dồn đỉnh bậc 3 lên cạnh (tam giác dẹt): dọn lại bằng gộp (không thêm đỉnh) rồi làm đều nhẹ.
    for _ in 0..2 {
        let n = pd.len();
        (pd, pt, pg) = gian_canh(pd, pt, pg, n, l)?;
        lam_deu(&mut pd, &mut pt, &pg, 2);
    }
    let (bam_dep, lech, xap_xi, du) = bam_vao_proxy(&m.dinh, &pd, &pt)?;
    (bc.so_xap_xi, bc.du_max) = (xap_xi, du);
    let lech_dep = if lech.iter().all(|l| *l == Vec3::ZERO) { Vec::new() } else { lech };
    Ok((Proxy { dinh: pd, tam: pt, bam_dep, lech_dep }, bc))
}

fn dien_tich_tam(x: [Vec3; 3]) -> f32 {
    0.5 * (x[1] - x[0]).cross(x[2] - x[0]).length()
}

/// Đỉnh lưới đẹp từ đỉnh proxy đã mô phỏng (`dinh_proxy.len() == p.dinh.len()`).
pub fn ap_proxy(p: &Proxy, dinh_proxy: &[Vec3]) -> Vec<Vec3> {
    assert_eq!(dinh_proxy.len(), p.dinh.len(), "ap_proxy: số đỉnh proxy khác lúc dựng");
    if p.bam_dep.tam_than.is_empty() {
        return dinh_proxy.to_vec();
    }
    let mut pt = Vec::new();
    xuong_kieu::lbs::phap_tuyen(dinh_proxy, &p.tam, &mut pt);
    let mut ra = vec![Vec3::ZERO; p.bam_dep.tam_than.len()];
    ap_bam_proxy(&p.bam_dep, dinh_proxy, &p.tam, &pt, &mut ra);
    if !p.lech_dep.is_empty() {
        cong_lech(&p.bam_dep, &p.lech_dep, dinh_proxy, &p.tam, &mut ra);
    }
    ra
}

/// Lệch nghỉ lớn nhất (m) giữa lưới đẹp dựng lại từ proxy ở tư thế nghỉ và đỉnh gốc của `m`. Có đỉnh dựng
/// lại không hữu hạn → NaN (không che).
pub fn lech_nghi(m: &Manh, p: &Proxy) -> f32 {
    ap_proxy(p, &p.dinh)
        .iter()
        .zip(&m.dinh)
        .map(|(a, b)| (*a - *b).length())
        .fold(0.0f32, |s, l| if s.is_nan() || l.is_nan() { f32::NAN } else { s.max(l) })
}
