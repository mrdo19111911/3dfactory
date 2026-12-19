//! Thoát khe hẹp (VAI-2.3): đỉnh áo còn gần thân hơn khoảng hở sau bước đẩy theo pháp tuyến (`day_ao_dem`).
//!
//! Vì sao: ở khe lõm hẹp hơn 2 × khoảng hở (khe mông/đáy chậu, hai vách da chạm hoặc lồng vào nhau) KHÔNG có
//! điểm nào trong khe cách cả hai vách ≥ khoảng hở. Đẩy theo pháp tuyến vách gần nhất chỉ đưa đỉnh sang vách đối
//! diện rồi bị đẩy ngược lại (dao động, kết thúc sâu ≈ nửa bề rộng khe). Luật chung: đi theo GRADIENT của trường
//! kc làm trơn ở thang khoảng hở (sai phân trung tâm bước h = khoảng hở, 6 truy vấn): thành phần pháp tuyến hai
//! vách triệt nhau, còn lại hướng ra MIỆNG khe (trục giữa) → đỉnh bắc cầu qua khe ở chỗ khe đủ rộng. Trên mặt
//! lồi/phẳng gradient ≈ pháp tuyến (trùng bước đẩy thường). Gradient suy biến → lùi về pháp tuyến điểm gần nhất.
//! Chỉ chạm đỉnh còn kc < khoảng hở − `DUNG_SAI`; đỉnh khác không đổi bit. Tuần tự, không ngẫu nhiên → lặp lại bit.

use crate::kieu::{TruongKc, Vec3};

/// Số bước đi theo gradient tối đa mỗi đỉnh.
pub const BUOC_TOI_DA: usize = 64;
/// kc ≥ khoảng hở − `DUNG_SAI` (m) coi là đủ (như `day_ao::DUNG_SAI_KC`).
pub const DUNG_SAI: f32 = 1e-6;

/// Số đếm thoát khe.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SoThoatKhe {
    /// Số đỉnh phải đi theo gradient.
    pub so_di: u32,
    /// Số đỉnh vẫn chưa đủ khoảng hở sau `BUOC_TOI_DA` bước (giữ vị trí cuối, ĐẾM — không che).
    pub so_ket: u32,
}

/// Gradient (chưa chuẩn hoá) của trường kc tại `p`, sai phân trung tâm bước `h`.
pub fn gradient_tron(kc: &dyn TruongKc, p: Vec3, h: f32) -> Vec3 {
    let d = |q: Vec3| kc.kc(q).0;
    let sp = |e: Vec3| d(p + e * h) - d(p - e * h);
    Vec3::new(sp(Vec3::X), sp(Vec3::Y), sp(Vec3::Z)) / (2.0 * h)
}

/// Đưa mọi đỉnh hữu hạn có kc < `khoang` ra tới kc ≥ `khoang` theo gradient làm trơn (luật ở đầu tệp).
/// Bước = max(khoang − kc, khoang / 4) dọc hướng gradient đơn vị.
pub fn thoat_khe(dinh: &mut [Vec3], kc: &dyn TruongKc, khoang: f32) -> SoThoatKhe {
    let mut s = SoThoatKhe::default();
    if !(khoang > 0.0) {
        return s;
    }
    for p in dinh.iter_mut() {
        if !p.is_finite() {
            continue;
        }
        let (mut d, mut n) = kc.kc(*p);
        if !d.is_finite() || d >= khoang - DUNG_SAI {
            continue;
        }
        s.so_di += 1;
        let mut xong = false;
        for _ in 0..BUOC_TOI_DA {
            let g = gradient_tron(kc, *p, khoang);
            let huong = g.try_normalize().filter(|v| v.is_finite()).unwrap_or(n);
            let q = *p + (khoang - d).max(0.25 * khoang) * huong;
            let (d2, n2) = kc.kc(q);
            if !d2.is_finite() || !q.is_finite() {
                break;
            }
            (*p, d, n) = (q, d2, n2);
            if d >= khoang - DUNG_SAI {
                xong = true;
                break;
            }
        }
        s.so_ket += (!xong) as u32;
    }
    s
}
