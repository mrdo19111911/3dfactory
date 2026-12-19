//! Chọn bằng chuột — thuần toán, test không cần GPU (XEM-6.1).
//!
//! QUY ƯỚC TOẠ ĐỘ (đã chốt):
//! - `px`: điểm ảnh VẬT LÝ, gốc ở góc trên-trái CỬA SỔ, x sang phải, y đi xuống (như `SuKienChuot::px`).
//! - `vung` = [x, y, rộng, cao] (px vật lý, gốc trên-trái cửa sổ) của vùng 3D mà `MayQuay::nhin_chieu` phủ kín.
//!   Mép trái vùng ↔ NDC x = −1, mép phải ↔ +1; mép trên ↔ NDC y = +1, mép dưới ↔ −1.
//!   Điểm giữa vùng = (x + rộng/2, y + cao/2) → tia trùng hướng nhìn của máy.
//! - Tỉ lệ ngang/dọc dùng `may.ti_le` (giống hệt ma trận chiếu), KHÔNG tự suy từ `vung` — ứng dụng phải giữ
//!   `ti_le = rộng / cao` thì hình mới không méo; dù lệch, `tia`/`chieu_px` vẫn nhất quán với `nhin_chieu`.
//! - Vùng rộng hoặc cao = 0, hay đầu vào NaN/vô hạn → không panic: `tia` trả tia giữa, các hàm khác trả None.

use crate::kieu::{Doan, MayQuay, Tia, Vec2, Vec3};
use crate::may_quay::GOC_NHIN;
use glam::Vec4;

/// Hai đoạn có khoảng cách màn hình chênh nhau ≤ ngần này px coi là HOÀ → chọn đoạn gần mắt hơn.
pub const HOA_PX: f32 = 1.0;

/// px cửa sổ → NDC (x, y ∈ [−1, 1] trong vùng). None nếu vùng rỗng hoặc px không hữu hạn.
pub fn px_sang_ndc(px: Vec2, vung: [u32; 4]) -> Option<Vec2> {
    let (rong, cao) = (vung[2] as f32, vung[3] as f32);
    if rong <= 0.0 || cao <= 0.0 || !px.is_finite() {
        return None;
    }
    let x = (px.x - vung[0] as f32) / rong * 2.0 - 1.0;
    let y = 1.0 - (px.y - vung[1] as f32) / cao * 2.0;
    Some(Vec2::new(x, y))
}

/// NDC → px cửa sổ (nghịch đảo của `px_sang_ndc`).
pub fn ndc_sang_px(ndc: Vec2, vung: [u32; 4]) -> Vec2 {
    let x = vung[0] as f32 + (ndc.x + 1.0) * 0.5 * vung[2] as f32;
    let y = vung[1] as f32 + (1.0 - ndc.y) * 0.5 * vung[3] as f32;
    Vec2::new(x, y)
}

/// Chiếu điểm thế giới `p` ra px cửa sổ qua `may.nhin_chieu()`. None nếu điểm ở sau (hoặc sát) mặt cắt gần,
/// vùng rỗng, hay kết quả không hữu hạn. Điểm ngoài vùng nhìn vẫn trả px (có thể ngoài `vung`).
pub fn chieu_px(may: &MayQuay, p: Vec3, vung: [u32; 4]) -> Option<Vec2> {
    if vung[2] == 0 || vung[3] == 0 {
        return None;
    }
    let c = may.nhin_chieu() * p.extend(1.0);
    let gan = may.gan_xa().0;
    if !(c.w >= gan) {
        return None;
    }
    let px = ndc_sang_px(Vec2::new(c.x / c.w, c.y / c.w), vung);
    px.is_finite().then_some(px)
}

/// Tia từ MẮT máy quay qua điểm ảnh `px` trong vùng `vung`. Điểm giữa vùng → tia trùng hướng nhìn của máy.
/// Tính giải tích từ trục máy + góc nhìn + `ti_le` (đúng các hệ số của `nhin_chieu`), nên chính xác hơn nghịch đảo ma trận.
/// Đầu vào hỏng (vùng rỗng, px NaN) → tia giữa màn hình.
pub fn tia(may: &MayQuay, px: Vec2, vung: [u32; 4]) -> Tia {
    let (phai, len, lui) = may.truc();
    let goc = may.mat();
    let giua = Tia { goc, huong: -lui };
    let Some(ndc) = px_sang_ndc(px, vung) else { return giua };
    let tan = (GOC_NHIN * 0.5).tan();
    let d = -lui + phai * (ndc.x * tan * may.ti_le.max(1e-3)) + len * (ndc.y * tan);
    let l = d.length();
    if !(l.is_finite() && l > 0.0) {
        return giua;
    }
    Tia { goc, huong: d / l }
}

/// Khoảng cách px từ `m` tới đoạn [a, b] trên màn hình, kèm tham số s ∈ [0, 1] của điểm gần nhất.
fn kc_doan_2d(m: Vec2, a: Vec2, b: Vec2) -> (f32, f32) {
    let ab = b - a;
    let l2 = ab.length_squared();
    let s = if l2 > 0.0 { ((m - a).dot(ab) / l2).clamp(0.0, 1.0) } else { 0.0 };
    ((a + ab * s - m).length(), s)
}

/// Cắt đoạn (toạ độ clip) theo mặt cắt gần w ≥ `gan`. None nếu cả đoạn ở sau.
fn cat_gan(c0: Vec4, c1: Vec4, gan: f32) -> Option<(Vec4, Vec4)> {
    let (t0, t1) = (c0.w >= gan, c1.w >= gan);
    match (t0, t1) {
        (true, true) => Some((c0, c1)),
        (false, false) => None,
        _ => {
            let s = (gan - c0.w) / (c1.w - c0.w);
            let c = c0 + (c1 - c0) * s;
            if t0 { Some((c0, c)) } else { Some((c, c1)) }
        }
    }
}

/// (khoảng cách px tới chuột, độ sâu w của điểm gần nhất) của một đoạn; None nếu đoạn ở sau máy / hỏng.
fn do_doan(d: &Doan, chuot: Vec2, vp: glam::Mat4, gan: f32, vung: [u32; 4]) -> Option<(f32, f32)> {
    let (c0, c1) = cat_gan(vp * d.0.extend(1.0), vp * d.1.extend(1.0), gan)?;
    let a = ndc_sang_px(Vec2::new(c0.x / c0.w, c0.y / c0.w), vung);
    let b = ndc_sang_px(Vec2::new(c1.x / c1.w, c1.y / c1.w), vung);
    let (kc, s) = kc_doan_2d(chuot, a, b);
    // trên màn hình 1/w nội suy tuyến tính → độ sâu thật của điểm gần nhất
    let sau = 1.0 / ((1.0 - s) / c0.w + s / c1.w);
    (kc.is_finite() && sau.is_finite()).then_some((kc, sau))
}

/// Chỉ số đoạn gần con trỏ nhất, đo bằng khoảng cách TRÊN MÀN HÌNH (px); None nếu mọi đoạn xa hơn `nguong_px`.
/// Vị trí con trỏ lấy bằng cách chiếu một điểm trên tia `t` (tia nên xuất phát từ mắt, như `tia()` trả).
/// Phần đoạn nằm sau mặt cắt gần bị cắt bỏ; đoạn nằm hẳn sau máy bị bỏ qua.
/// Hoà (chênh ≤ `HOA_PX` so với đoạn gần nhất) → đoạn có điểm gần nhất sát mắt hơn thắng; còn hoà → chỉ số nhỏ hơn.
pub fn doan_gan_nhat(t: &Tia, doan: &[Doan], nguong_px: f32, may: &MayQuay, vung: [u32; 4]) -> Option<usize> {
    if doan.is_empty() || !(nguong_px >= 0.0) {
        return None;
    }
    let (gan, _) = may.gan_xa();
    let chuot = chieu_px(may, t.goc + t.huong * may.khoang_cach.max(gan * 2.0), vung)?;
    let vp = may.nhin_chieu();
    let do_: Vec<Option<(f32, f32)>> = doan.iter().map(|d| do_doan(d, chuot, vp, gan, vung)).collect();
    let kc_min = do_.iter().flatten().map(|x| x.0).fold(f32::INFINITY, f32::min);
    if !(kc_min <= nguong_px) {
        return None;
    }
    let han = (kc_min + HOA_PX).min(nguong_px);
    let mut tot: Option<(usize, f32)> = None;
    for (i, x) in do_.iter().enumerate() {
        if let Some((kc, sau)) = *x {
            if kc <= han && tot.map_or(true, |(_, s)| sau < s) {
                tot = Some((i, sau));
            }
        }
    }
    tot.map(|x| x.0)
}

/// Tam giác GẦN NHẤT phía trước mà tia đâm trúng (Möller–Trumbore): (chỉ số tam giác, khoảng cách t > 0 dọc tia).
/// `t.huong` đơn vị thì t tính theo m. None nếu trượt hết. Bỏ qua tam giác suy biến, tia song song mặt,
/// chỉ số đỉnh lạ (≥ `dinh.len()`) và giá trị NaN — không panic.
pub fn tia_tam_giac(t: &Tia, dinh: &[Vec3], tam: &[[u32; 3]]) -> Option<(usize, f32)> {
    let mut tot: Option<(usize, f32)> = None;
    for (i, tg) in tam.iter().enumerate() {
        let lay = |k: u32| dinh.get(k as usize).copied();
        let (Some(a), Some(b), Some(c)) = (lay(tg[0]), lay(tg[1]), lay(tg[2])) else { continue };
        let (e1, e2) = (b - a, c - a);
        let p = t.huong.cross(e2);
        let det = e1.dot(p);
        // suy biến (diện tích 0) hoặc tia gần song song mặt → bỏ; NaN cũng rơi vào đây
        if !(det.abs() > 1e-7 * e1.cross(e2).length() * t.huong.length()) {
            continue;
        }
        let inv = 1.0 / det;
        let s = t.goc - a;
        let u = s.dot(p) * inv;
        if !(u >= 0.0 && u <= 1.0) {
            continue;
        }
        let q = s.cross(e1);
        let v = t.huong.dot(q) * inv;
        if !(v >= 0.0 && u + v <= 1.0) {
            continue;
        }
        let k = e2.dot(q) * inv;
        if k > 0.0 && k.is_finite() && tot.map_or(true, |(_, kt)| k < kt) {
            tot = Some((i, k));
        }
    }
    tot
}
