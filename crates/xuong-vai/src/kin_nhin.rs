//! Kín tầm nhìn (VAI-2.6 vòng 3): tam giác thân chỉ được ẩn khi KHÔNG có đường nhìn nào từ ngoài tới nó lọt
//! qua khe cổ/gấu/nách giữa áo và thân. Che theo pháp tuyến (`mat_na_an`, lề mép cố định) chưa đủ: nhìn xiên
//! góc φ so với mặt da vào khe rộng g thấy da sâu tới g/tan φ tính từ mép áo — lề cố định thủng khi φ nhỏ,
//! nhất là ở tư thế cong khi trục ống áo quay trùng hướng camera.
//!
//! Luật chung: từ điểm da p (pháp tuyến n) bắn tia theo một bộ hướng CỐ ĐỊNH phủ bán cầu ngoài (độ cao
//! φ ∈ [`goc_sat`, 90°], chia cấp số nhân để dày ở góc sượt; `so_phuong_vi` phương vị đều) — p "kín" ⇔ MỌI tia
//! đều chạm một mảnh áo (hai mặt) hoặc phần thân chắc chắn hiện, trong độ dài `dai`. Tia trượt khỏi mép áo = có
//! đường nhìn → không ẩn. Bề rộng dải giữ lại tự thích nghi theo khe thật (khe hẹp → dải hẹp) thay vì lề cố định.
//! Dò tia qua lưới băm (`TiaAo::chan`, DDA, cắt theo hộp lưới); thứ tự cố định → lặp lại bit.

use crate::kieu::Vec3;
use crate::tia_ao::TiaAo;

/// Tham số kín tầm nhìn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThamSoNhin {
    /// Độ cao nhỏ nhất (radian) của tia thử so với mặt tiếp tuyến da (góc nhìn sượt nhất được bảo đảm).
    pub goc_sat: f32,
    /// Số mức độ cao (cấp số nhân từ `goc_sat` tới 90°, mức cuối = pháp tuyến).
    pub so_do_cao: u32,
    /// Số phương vị đều trong mặt tiếp tuyến (hoặc quanh trục đứng khi có `dai_cao`).
    pub so_phuong_vi: u32,
    /// Some((thấp, cao)) (radian, độ cao máy quay so với mặt ngang thế giới, y lên): chỉ thử các hướng NHÌN thật
    /// của dải chấm — phương vị đều × `so_do_cao` mức đều từ `thap` tới `cao` (gồm hai đầu), bỏ hướng lệch mặt
    /// da dưới `goc_sat` (sượt/ra sau da). Hướng nhìn dốc hơn dải chỉ được GHI số, không bảo đảm (quyết định
    /// người dùng, VAI-2.6). None = cả bán cầu ngoài như bản vòng 3 (đắt: dải ẩn hẹp tới g/tan 3°).
    pub dai_cao: Option<(f32, f32)>,
    /// Áo LÚN dưới da (đẩy áo chưa tới, vài mm): hướng nhìn d có áo nằm NGAY SAU điểm da (tia từ p theo −d chạm áo
    /// trong `sau_toi_da` mét) thì ẩn da chỉ lộ chính áo đó → hướng d coi là kín dù tia ra ngoài lọt khe. 0 = tắt.
    pub sau_toi_da: f32,
}

impl Default for ThamSoNhin {
    fn default() -> Self {
        // Dải chấm −30°…+45° cộng lề 10° (thấp) và 25° (cao: nội suy giữa tư thế mở khe); 1° sượt khỏi mặt da (đo: 3° bỏ sót tia sượt ở mép tư thế → 12 px; 1° → 0 px).
        ThamSoNhin { goc_sat: 1f32.to_radians(), so_do_cao: 16, so_phuong_vi: 48, dai_cao: Some((-40f32.to_radians(), 70f32.to_radians())), sau_toi_da: 0.02 }
    }
}

impl ThamSoNhin {
    /// Kiểm tham số: góc trong (0, 90°], số mức ≥ 1.
    pub fn kiem(&self) -> Result<(), String> {
        let goc_ok = self.goc_sat.is_finite() && self.goc_sat > 0.0 && self.goc_sat <= std::f32::consts::FRAC_PI_2;
        let q = std::f32::consts::FRAC_PI_2;
        let sau_ok = self.sau_toi_da.is_finite() && self.sau_toi_da >= 0.0;
        let dai_ok = self.dai_cao.is_none_or(|(a, b)| a.is_finite() && b.is_finite() && -q <= a && a <= b && b <= q);
        if goc_ok && dai_ok && sau_ok && self.so_do_cao >= 1 && self.so_phuong_vi >= 1 {
            Ok(())
        } else {
            Err(format!("tham số kín tầm nhìn không hợp lệ: {self:?}"))
        }
    }

    /// Bộ hướng NHÌN (từ điểm da ra phía máy quay) trong hệ THẾ GIỚI (y lên) của `dai_cao`; None → rỗng.
    pub fn huong_the_gioi(&self) -> Vec<Vec3> {
        let Some((a, b)) = self.dai_cao else { return Vec::new() };
        let m = self.so_do_cao;
        let mut ra = Vec::new();
        for k in 0..m {
            let e = if m == 1 { 0.5 * (a + b) } else { a + (b - a) * k as f32 / (m - 1) as f32 };
            for j in 0..self.so_phuong_vi {
                let az = std::f32::consts::TAU * j as f32 / self.so_phuong_vi as f32;
                ra.push(Vec3::new(e.cos() * az.sin(), e.sin(), e.cos() * az.cos()));
            }
        }
        ra
    }

    /// Bộ hướng trong hệ cục bộ (x, y tiếp tuyến; z = pháp tuyến), góc sượt trước (tia dễ lọt nhất → dừng sớm).
    pub fn huong_cuc_bo(&self) -> Vec<Vec3> {
        let pi2 = std::f32::consts::FRAC_PI_2;
        let m = self.so_do_cao;
        let mut ra = Vec::new();
        for k in 0..m {
            let phi = if m == 1 { self.goc_sat } else { self.goc_sat * (pi2 / self.goc_sat).powf(k as f32 / (m - 1) as f32) };
            if k + 1 == m && m > 1 {
                ra.push(Vec3::Z);
                break;
            }
            for j in 0..self.so_phuong_vi {
                let a = std::f32::consts::TAU * j as f32 / self.so_phuong_vi as f32;
                ra.push(Vec3::new(phi.cos() * a.cos(), phi.cos() * a.sin(), phi.sin()));
            }
        }
        ra
    }
}

/// Đường chéo hộp bao mọi đỉnh áo (độ dài tia thử); áo rỗng → 0.
pub fn duong_cheo(ao: &[(&[Vec3], &[[u32; 3]])]) -> f32 {
    let (mut lo, mut hi) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
    for p in ao.iter().flat_map(|m| m.0.iter()) {
        lo = lo.min(*p);
        hi = hi.max(*p);
    }
    if hi.x >= lo.x { (hi - lo).length() } else { 0.0 }
}

/// Thân chắn bỏ qua chạm gần hơn mức này (m): tam giác kề p ở góc sượt (mặt lồi) không tính là che.
pub const BO_GAN_THAN: f32 = 0.002;

/// Điểm p (pháp tuyến đơn vị n) kín: mọi hướng của `huong` (hệ cục bộ) đều bị chặn trong `dai` bởi một mảnh áo
/// hoặc bởi phần thân CHẮC CHẮN hiện (`than_chan`, chạm cách p ≥ `BO_GAN_THAN`; vd. thân dưới ở khớp cúi).
pub fn kin(ao: &[TiaAo], than_chan: Option<&TiaAo>, p: Vec3, n: Vec3, huong: &[Vec3], dai: f32) -> bool {
    let (t1, t2) = n.any_orthonormal_pair();
    huong.iter().all(|h| {
        let d = h.x * t1 + h.y * t2 + h.z * n;
        ao.iter().any(|t| t.chan(p, d, 0.0, dai)) || than_chan.is_some_and(|t| t.chan(p, d, BO_GAN_THAN, dai))
    })
}

/// Như `kin` với hướng THẾ GIỚI `huong` (`ThamSoNhin::huong_the_gioi`): chỉ thử hướng ra khỏi mặt da ít nhất
/// `goc_sat` (hướng lệch hơn: máy quay không thấy mặt da đó từ phía ngoài). Không còn hướng nào → coi là kín.
pub fn kin_the_gioi(ao: &[TiaAo], than_chan: Option<&TiaAo>, p: Vec3, n: Vec3, huong: &[Vec3], goc_sat: f32, dai: f32, sau: f32) -> bool {
    let sin_sat = goc_sat.sin();
    huong.iter().filter(|d| d.dot(n) >= sin_sat).all(|&d| {
        ao.iter().any(|t| t.chan(p, d, 0.0, dai))
            || than_chan.is_some_and(|t| t.chan(p, d, BO_GAN_THAN, dai))
            || (sau > 0.0 && ao.iter().any(|t| t.chan(p, -d, 0.0, sau)))
    })
}
