//! Khớp tự nhiên (KIEN_TRUC §5 #15): trục bản lề tự nhiên và góc gập của khớp ở ĐẦU xương — dùng chung cho
//! DA (xương phụ bản lề, đo da) và DONG (gập khuỷu/gối). DA không được phụ thuộc DONG nên đặt ở lõi.
//!
//! Hai luật trục:
//! - Luật CŨ (LOI-2.5, `bo_xuong/_phu_tu_the.truc_ban_le`, đáp án DA) — `truc_ban_le_tu_nhien`: đoạn trên
//!   u = đầu `i` − đầu cha, đoạn dưới w = hướng xương `i` (cột Y nghỉ); gập sẵn > `NGUONG_THANG_HANG_DO`
//!   → trục = (u × w)/‖·‖, không thì trục X nghỉ của `i`.
//! - Luật MỚI có hướng tới (`bo_xuong/_dong_khop.truc_ban_le`, đợt 1) — `truc_ban_le_toi(k, i, Some(toi))`:
//!   t = chuẩn hoá(s·n + k(g0)·f), n = û × ŵ, f = chuẩn hoá(û × toi), s = ±1 cho n cùng phía f,
//!   k(g0) = sin `GOC_DU_PHONG_DO` · (1 − bước mượt(g0; 0; `GAP_TIN_DO`)). Trục luôn ⟂ đoạn trên, đổi mượt theo
//!   góc gập sẵn g0; mọi góc tuyệt đối ≥ 7° tới được đúng bằng `goc_quay_toi`.

use crate::khung::BoKhung;
use glam::{DVec3, Mat4, Vec3};

/// Góc gập sẵn lúc nghỉ (độ) dưới mức này coi là thẳng hàng → dùng trục X nghỉ (như `nguong_do=2.0` Python).
const NGUONG_THANG_HANG_DO: f32 = 2.0;
/// Luật mới: khi gần thẳng, trục nghiêng về phía trục gập lý tưởng f chừng này (độ) — `GOC_DU_PHONG` Python.
pub const GOC_DU_PHONG_DO: f64 = 12.5;
/// Luật mới: gập sẵn ≥ mức này (độ) thì trục = pháp tuyến mặt phẳng gập (k = 0) — `GAP_TIN` Python.
pub const GAP_TIN_DO: f64 = 31.0;

/// Đoạn trên (đầu cha → đầu con; trùng đầu thì lấy cột Y của cha) và đoạn dưới (cột Y của con), chưa chuẩn hoá.
fn hai_doan(cha: &Mat4, con: &Mat4) -> (Vec3, Vec3) {
    let u = con.w_axis.truncate() - cha.w_axis.truncate();
    let u = if u.length() < 1e-9 { cha.y_axis.truncate() } else { u };
    (u, con.y_axis.truncate())
}

/// Góc (rad, [0, π]) giữa hai véc-tơ, dạng atan2 ổn định số.
fn goc_giua(u: Vec3, w: Vec3) -> f32 {
    u.cross(w).length().atan2(u.dot(w))
}

/// Bước mượt Hermite 3s² − 2s³ của x trên [a, b] (như `_buoc_muot` Python).
fn buoc_muot(x: f64, a: f64, b: f64) -> f64 {
    let s = ((x - a) / (b - a)).clamp(0.0, 1.0);
    s * s * (3.0 - 2.0 * s)
}

/// Trục bản lề tự nhiên (đơn vị, hệ thế giới lúc nghỉ, glTF) của khớp nối xương cha của `i` với xương `i`
/// (khuỷu, gối, đốt ngón) theo luật CŨ. Hướng chọn sao cho xoay dương quanh trục = gập (đuôi `i` tiến về phía
/// đầu cha). Xương gốc, hoặc cha và `i` gần thẳng hàng → trục X nghỉ của `i`.
/// Bằng `truc_ban_le_toi(k, i, None).0`; luật mới có hướng tới: `truc_ban_le_toi(k, i, Some(toi))`.
pub fn truc_ban_le_tu_nhien(k: &BoKhung, i: usize) -> Vec3 {
    truc_ban_le_toi(k, i, None).0
}

/// Trục bản lề + góc gập sẵn lúc nghỉ g0 (rad, [0, π]; xương gốc → 0) của khớp ở đầu xương `i`.
///
/// `toi` = hướng thế giới (glTF, lúc nghỉ) mà đoạn dưới đi tới khi gập (khuỷu: trước = +Z; gối: −Z).
/// - `None` → luật CŨ (`truc_ban_le_tu_nhien`).
/// - `Some(toi)` → luật MỚI của `_dong_khop.truc_ban_le` (xem đầu module). Xoay DƯƠNG quanh trục = gập thêm
///   về phía `toi`; gập sẵn ngược/ngang vẫn duỗi được qua 0° rồi gập về `toi`. Đoạn trên song song `toi`
///   (không xác định trục gập lý tưởng; Python báo lỗi) hoặc `toi` = 0 → rơi về luật CŨ.
pub fn truc_ban_le_toi(k: &BoKhung, i: usize, toi: Option<Vec3>) -> (Vec3, f32) {
    let x = &k.xuong[i];
    let du_phong = x.nghi.x_axis.truncate().normalize_or(Vec3::X);
    let Some(c) = x.cha else {
        return (du_phong, 0.0);
    };
    let (u, w) = hai_doan(&k.xuong[c].nghi, &x.nghi);
    let g0 = goc_giua(u, w);
    let cu = if g0.to_degrees() <= NGUONG_THANG_HANG_DO { du_phong } else { u.cross(w).normalize_or(du_phong) };
    let Some(toi) = toi else {
        return (cu, g0);
    };
    let (u, w, toi) = (u.as_dvec3().normalize(), w.as_dvec3().normalize(), toi.as_dvec3().normalize_or_zero());
    let f = u.cross(toi);
    if f.length() < 1e-6 {
        return (cu, g0);
    }
    let f = f.normalize();
    let n = u.cross(w);
    let s = if n.dot(f) >= 0.0 { 1.0 } else { -1.0 };
    let he_so = GOC_DU_PHONG_DO.to_radians().sin() * (1.0 - buoc_muot(g0 as f64, 0.0, GAP_TIN_DO.to_radians()));
    ((s * n + he_so * f).normalize_or(f).as_vec3(), g0)
}

/// Góc θ (rad) cần xoay xương `i` quanh `truc` (hệ nghỉ, qua đầu `i`) để góc TUYỆT ĐỐI giữa đoạn trên và
/// đoạn dưới bằng `goc_tuyet_doi` (rad) — bản Rust của `_dong_khop.quay_toi_goc`. Nhánh gập (θ tăng → góc
/// tăng); góc không tới được thì kẹp về góc gần nhất. Xương gốc → 0. Tính ở f64 bên trong.
pub fn goc_quay_toi(k: &BoKhung, i: usize, truc: Vec3, goc_tuyet_doi: f32) -> f32 {
    let Some(c) = k.xuong[i].cha else {
        return 0.0;
    };
    let (u, w) = hai_doan(&k.xuong[c].nghi, &k.xuong[i].nghi);
    let (u, w, t): (DVec3, DVec3, DVec3) =
        (u.as_dvec3().normalize(), w.as_dvec3().normalize(), truc.as_dvec3().normalize());
    // w(θ) = w·cosθ + (t×w)·sinθ + t(t·w)(1−cosθ); u·w(θ) = A·cosθ + B·sinθ + C.
    let cc = t.dot(w) * t.dot(u);
    let (a, b) = (u.dot(w) - cc, u.dot(t.cross(w)));
    let (r, phi) = (a.hypot(b), b.atan2(a));
    let x = (((goc_tuyet_doi as f64).cos() - cc) / r.max(1e-12)).clamp(-1.0, 1.0);
    (phi + x.acos()) as f32
}

/// Góc gập (rad, có dấu theo `truc_ban_le_tu_nhien`) của khớp ở đầu xương `i` trong tư thế có ma trận thế
/// giới `the_gioi` (một ma trận mỗi xương, như `dong_hoc::the_gioi`). Góc TUYỆT ĐỐI: 0 = hướng xương cha và
/// xương `i` thẳng hàng (DONG cần góc khuỷu tuyệt đối, không cộng lên độ gập sẵn lúc nghỉ).
/// Bằng `goc_gap_theo(k, the_gioi, i, truc_ban_le_tu_nhien(k, i))`.
pub fn goc_gap(k: &BoKhung, the_gioi: &[Mat4], i: usize) -> f32 {
    goc_gap_theo(k, the_gioi, i, truc_ban_le_tu_nhien(k, i))
}

/// Như `goc_gap` nhưng dấu lấy theo trục nghỉ `truc_nghi` cho sẵn (ví dụ trục của `truc_ban_le_toi`).
///
/// Trục bản lề đi theo xương cha: trục lúc tư thế = `(the_gioi[cha] · nghi[cha]⁻¹) · truc_nghi`. Dấu âm khi
/// mặt phẳng gập ngược trục (gập ngược khớp). Xương gốc → 0.
pub fn goc_gap_theo(k: &BoKhung, the_gioi: &[Mat4], i: usize, truc_nghi: Vec3) -> f32 {
    let Some(c) = k.xuong[i].cha else {
        return 0.0;
    };
    let (u, w) = hai_doan(&the_gioi[c], &the_gioi[i]);
    let truc = (the_gioi[c] * k.xuong[c].nghi.inverse()).transform_vector3(truc_nghi);
    let n = u.cross(w);
    let goc = n.length().atan2(u.dot(w));
    if n.dot(truc) < 0.0 {
        -goc
    } else {
        goc
    }
}

#[cfg(test)]
#[path = "khop_tn_thu.rs"]
mod thu;

#[cfg(test)]
#[path = "khop_tn_toi_thu.rs"]
mod thu_toi;
