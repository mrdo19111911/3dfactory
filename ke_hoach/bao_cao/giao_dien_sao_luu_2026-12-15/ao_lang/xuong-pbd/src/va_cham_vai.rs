//! Va chạm đỉnh vải (dày `day`) với vật qua trường khoảng cách có dấu (VAI-1.6). Không tự va chạm (Q25: để sau).
//!
//! Với đỉnh w > 0: (d, n) = vc.kc(x); nếu d < day (và d, n hữu hạn):
//! 1. Đẩy ra theo pháp tuyến: x ← x + (day − d)·n; độ xuyên s = day − d > 0.
//! 2. Ma sát kiểu PBD (Macklin 2014, chỉ sửa VỊ TRÍ): dời trong bước con Δ = x − x_cu, phần tiếp tuyến
//!    Δt = Δ − (Δ·n)n; x ← x − min(1, ma_sat·s/|Δt|)·Δt.
//!    LỰA CHỌN: kẹp theo ĐỘ XUYÊN (Coulomb: phần tiếp tuyến bị khử tối đa ma_sat × phần pháp tuyến vừa đẩy),
//!    không theo tỉ lệ cố định → mặt nghiêng góc β đứng yên khi tan β ≤ ma_sat, trượt khi lớn hơn, độc lập dt.
//!    ma_sat = 0: trượt tự do; |Δt| ≤ ma_sat·s: dính hẳn (trở về x_cu theo phương tiếp tuyến).
//! 3. KẸP (vòng 2 VAI-3.6): khe giữa hai mặt vật < 2·day (dò một điểm thêm, xem `xu_ly`) → đặt vào giữa khe.
//! Đỉnh w = 0, d ≥ day, kc không hữu hạn hoặc pháp tuyến không hữu hạn: không đổi bit (trường hỏng bị
//! đếm qua giá trị trả về của `va_cham`).

use crate::kieu::{TruongKc, Vec3};
use crate::nhom_luong::NhomLuong;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

/// Kết quả xử lý một điểm.
enum KetQua {
    /// Không chạm (hoặc đã ở ngoài): giữ nguyên.
    Ngoai,
    /// Đã đẩy ra: vị trí mới.
    Day(Vec3),
    /// Trường trả số không hữu hạn: bỏ qua.
    Hong,
}

fn xu_ly(p: Vec3, p_cu: Vec3, vc: &dyn TruongKc, day: f32, ma_sat: f32) -> KetQua {
    let (d, n) = vc.kc(p);
    xu_ly_dn(p, p_cu, d, n, vc, day, ma_sat)
}

/// Như `xu_ly` với (d, n) = `vc.kc(p)` đã tính sẵn. Trả vị trí mới (Some) hoặc None = giữ nguyên/hỏng; cờ hỏng riêng.
pub(crate) fn day_dn(p: Vec3, p_cu: Vec3, d: f32, n: Vec3, vc: &dyn TruongKc, day: f32, ma_sat: f32) -> (Option<Vec3>, bool) {
    match xu_ly_dn(p, p_cu, d, n, vc, day, ma_sat) {
        KetQua::Day(q) => (Some(q), false),
        KetQua::Ngoai => (None, false),
        KetQua::Hong => (None, true),
    }
}

fn xu_ly_dn(p: Vec3, p_cu: Vec3, d: f32, n: Vec3, vc: &dyn TruongKc, day: f32, ma_sat: f32) -> KetQua {
    if !d.is_finite() || !n.is_finite() {
        return KetQua::Hong;
    }
    if d >= day {
        return KetQua::Ngoai;
    }
    let s = day - d;
    // KẸP giữa hai mặt (đùi–đùi, đùi–bụng khi ngồi xổm): dò điểm cách mặt gần nhất 2·day theo n; nếu nó đã nằm
    // TRONG một mặt quay ngược lại (d2 < 0, n2·n < 0) thì khe g = 2·day + d2 < 2·day — không thể cách cả hai mặt
    // `day`. Đẩy ra như thường sẽ ném đỉnh sang mặt bên kia (hai đầu một cạnh bị đẩy ngược chiều, giãn 870 %):
    // đặt đỉnh vào GIỮA khe (khe âm → trên mặt gần), không ma sát.
    let mat = p - n * d;
    let (d2, n2) = vc.kc(mat + n * (2.0 * day));
    if d2.is_finite() && n2.is_finite() && d2 < 0.0 && n2.dot(n) < 0.0 {
        let q = mat + n * (0.5 * (2.0 * day + d2).max(0.0));
        return if q.is_finite() { KetQua::Day(q) } else { KetQua::Hong };
    }
    let mut q = p + n * s;
    if ma_sat > 0.0 {
        let dd = q - p_cu;
        let dt = dd - n * dd.dot(n);
        let lt = dt.length();
        if lt > 0.0 {
            let k = (ma_sat * s / lt).min(1.0);
            q -= dt * k;
        }
    }
    if q.is_finite() {
        KetQua::Day(q)
    } else {
        KetQua::Hong
    }
}

/// Xử lý một điểm: trả vị trí mới (hàm thuần). `p_cu` = vị trí đầu bước con (trước `du_doan`).
pub fn day_dinh(p: Vec3, p_cu: Vec3, vc: &dyn TruongKc, day: f32, ma_sat: f32) -> Vec3 {
    match xu_ly(p, p_cu, vc, day, ma_sat) {
        KetQua::Day(q) => q,
        _ => p,
    }
}

/// Số lần chia đôi đoạn [vị trí hiện tại, vị trí đầu bước con] tìm điểm cắt mặt (`va_cham_phia_cu`).
pub const CHIA_DOI: u32 = 12;

/// Dung sai số học (m) của cận Lipschitz.
const DUNG_SAI_LIP: f32 = 1e-5;

/// VA CHẠM CHỌN PHÍA THEO VỊ TRÍ ĐẦU BƯỚC CON (VAI-3.6 vòng 7, `ThamSoVai::phia_cu`): ở chỗ thân tự chồng (đùi đè bụng
/// khi ngồi xổm) đẩy theo mặt GẦN NHẤT ném đỉnh sang mặt bên kia (giữa hai đùi) trong khi láng giềng ở mặt trước →
/// cạnh giãn 90 %. Luật: đỉnh đã ở TRONG vật (kc < 0) mà vị trí đầu bước con `x_cu` ở NGOÀI (kc ≥ 0) → chia đôi đoạn
/// hai điểm `CHIA_DOI` lần tìm điểm b ngoài sát mặt, đặt đỉnh = b + n(b)·(day − kc(b)): đỉnh thoát về phía nó tới
/// (liên tục theo thời gian), không ma sát. Mọi trường hợp khác như `va_cham`. Tất định.
///
/// `nho[i]` = (kc, vị trí) lần truy vấn trước của đỉnh i với CÙNG `vc` (rỗng = chưa có): trường có `lip` thì đỉnh dời ít
/// hơn kc − `day` chắc chắn còn ngoài → bỏ truy vấn, kết quả không đổi. Trường hỏi được từ nhiều luồng
/// (`TruongKc::song_song`) thì chia đỉnh cho `nhom` (mỗi đỉnh độc lập → cùng bit).
#[allow(clippy::too_many_arguments)]
pub fn va_cham_phia_cu(x: &mut [Vec3], x_cu: &[Vec3], w: &[f32], vc: &dyn TruongKc, day: f32, ma_sat: f32, nho: &mut Vec<(f32, Vec3)>, nhom: &mut NhomLuong) -> u32 {
    let n = x.len().min(x_cu.len()).min(w.len());
    nho.resize(n, (f32::NEG_INFINITY, Vec3::ZERO));
    let Some(vc) = vc.song_song() else {
        return khuc_phia_cu(x, x_cu, w, vc, day, ma_sat, nho);
    };
    let hong = AtomicU32::new(0);
    nhom.chia(&mut x[..n], nho, |d, x, nho| _ = hong.fetch_add(khuc_phia_cu(x, &x_cu[d..], &w[d..], vc, day, ma_sat, nho), Relaxed));
    hong.into_inner()
}

/// `va_cham_phia_cu` cho một khúc đỉnh liền (`nho.len()` đỉnh đầu của các mảng).
fn khuc_phia_cu(x: &mut [Vec3], x_cu: &[Vec3], w: &[f32], vc: &dyn TruongKc, day: f32, ma_sat: f32, nho: &mut [(f32, Vec3)]) -> u32 {
    let mut hong = 0;
    for i in 0..nho.len() {
        if w[i] == 0.0 {
            continue;
        }
        let p = x[i];
        if nho[i].0.min(vc.lip()) - p.distance(nho[i].1) > day + DUNG_SAI_LIP {
            continue;
        }
        let (d, nn) = vc.kc(p);
        nho[i] = (d, p);
        if d.is_finite() && d < 0.0 {
            let (dc, _) = vc.kc(x_cu[i]);
            if dc.is_finite() && dc >= 0.0 {
                let (mut a, mut b) = (p, x_cu[i]);
                for _ in 0..CHIA_DOI {
                    let m = (a + b) * 0.5;
                    if vc.kc(m).0 < 0.0 { a = m } else { b = m }
                }
                let (db, nb) = vc.kc(b);
                let q = b + nb * (day - db).max(0.0);
                if q.is_finite() {
                    x[i] = q;
                    continue;
                }
            }
        }
        match xu_ly_dn(p, x_cu[i], d, nn, vc, day, ma_sat) {
            KetQua::Day(q) => x[i] = q,
            KetQua::Ngoai => {}
            KetQua::Hong => hong += 1,
        }
    }
    hong
}

/// Xử lý mọi đỉnh theo thứ tự chỉ số. `x_cu.len() == x.len() == w.len()` (thừa/thiếu: chỉ xét phần chung).
/// Trả số đỉnh bị bỏ qua vì trường khoảng cách trả số không hữu hạn (cộng vào `DemBoQua::va_cham`).
pub fn va_cham(x: &mut [Vec3], x_cu: &[Vec3], w: &[f32], vc: &dyn TruongKc, day: f32, ma_sat: f32) -> u32 {
    let mut hong = 0;
    let n = x.len().min(x_cu.len()).min(w.len());
    for i in 0..n {
        if w[i] == 0.0 {
            continue;
        }
        match xu_ly(x[i], x_cu[i], vc, day, ma_sat) {
            KetQua::Day(q) => x[i] = q,
            KetQua::Ngoai => {}
            KetQua::Hong => hong += 1,
        }
    }
    hong
}
