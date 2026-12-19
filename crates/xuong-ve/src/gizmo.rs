//! Gizmo xoay (XEM-6.2) — phần TOÁN thuần, test không cần GPU: đặt 3 vòng, chọn vòng theo px, kéo vòng → góc.
//! Phần vẽ (sinh `Doan`) ở `gizmo_ve.rs`.
//!
//! QUY ƯỚC:
//! - Vòng của trục k nằm trong mặt phẳng vuông góc trục k (đi qua `tam`), cơ sở (e1, e2) với e1 × e2 = n,
//!   góc trên vòng đo từ e1 sang e2; góc xoay dương theo quy tắc tay phải quanh n (= `he * trục`).
//! - Bán kính cố định theo px màn hình (`ban_kinh_px` tại độ sâu của tâm) → không đổi khi phóng.
//! - Kéo: mỗi sự kiện cộng một GÓC NHỎ (gói về (−π, π]) vào góc tích luỹ → kéo qua ±180° hay nhiều vòng không nhảy.
//!   Góc nhỏ đo bằng giao tia–mặt vòng; khi tia gần song song mặt vòng (|cos| < `COS_SONG_SONG`) thì đo theo
//!   tiếp tuyến màn hình của vòng tại điểm đang nắm. Hai cách chỉ đổi phần cộng thêm → không nhảy góc khi chuyển.
//! Không cấp phát: mọi hàm ở đây chỉ dùng biến cục bộ.

use std::f32::consts::{PI, TAU};

use crate::chon::ndc_sang_px;
use crate::kieu::{MayQuay, Mat4, Quat, Tia, Vec2, Vec3};
use crate::may_quay::GOC_NHIN;

/// Số đoạn mỗi vòng (cả để chọn lẫn để vẽ).
pub const SO_DOAN_VONG: usize = 64;
/// Bán kính vòng mặc định (px).
pub const BAN_KINH_PX: f32 = 80.0;
/// Ngưỡng chọn vòng mặc định (px).
pub const NGUONG_PX: f32 = 8.0;
/// Tia có |cos(tia, pháp tuyến vòng)| dưới mức này → coi như song song mặt vòng → đo theo tiếp tuyến màn hình.
pub const COS_SONG_SONG: f32 = 0.15;
/// Điểm vòng có (p − tâm)·(hướng về mắt) ≥ −SAU_AN·r là phía trước (nửa quay về máy; nới 0,2 r để vòng
/// gần đối diện máy — nghiêng < ~11° — vẫn chọn/vẽ sáng được cả vòng).
pub const SAU_AN: f32 = 0.2;

/// Trục của một vòng (theo hệ trục của gizmo).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Truc {
    X = 0,
    Y = 1,
    Z = 2,
}

impl Truc {
    pub const CA: [Truc; 3] = [Truc::X, Truc::Y, Truc::Z];
}

/// Trạng thái một lần kéo.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Keo {
    pub truc: Truc,
    /// Góc trên vòng (rad, trong cơ sở e1, e2) của điểm bấm.
    pub goc_dau: f32,
    /// Góc đã xoay, tích luỹ (rad, có thể vượt ±π).
    pub goc: f32,
    px: Vec2,
    tia: Tia,
    /// Chiều (±1) của bước góc khác 0 gần nhất, 0 lúc đầu — vòng nhìn đúng cạnh có hai nghiệm trùng điểm ảnh
    /// quanh chỗ gập, hoà thì giữ chiều đang quay (`gizmo_keo::tim_goc`).
    chieu: f32,
}

/// Gizmo xoay 3 vòng quanh `tam`, theo hệ trục `he`.
#[derive(Clone, Debug, PartialEq)]
pub struct Gizmo {
    pub tam: Vec3,
    pub he: Quat,
    pub ban_kinh_px: f32,
    pub nguong_px: f32,
    /// Vòng đang sáng (chuột lướt qua); khi kéo thì vòng đang kéo luôn sáng.
    pub sang: Option<Truc>,
    keo: Option<Keo>,
}

/// (pháp tuyến n, e1, e2) của vòng `truc` trong thế giới; e1 × e2 = n.
pub fn co_so_vong(he: Quat, truc: Truc) -> (Vec3, Vec3, Vec3) {
    let a = [Vec3::X, Vec3::Y, Vec3::Z];
    let k = truc as usize;
    (he * a[k], he * a[(k + 1) % 3], he * a[(k + 2) % 3])
}

/// Bán kính thế giới (m) ứng với `r_px` điểm ảnh ở độ sâu của `tam`; None nếu tâm sau mặt cắt gần / vùng rỗng.
pub fn ban_kinh_the_gioi(may: &MayQuay, tam: Vec3, r_px: f32, cao_px: u32) -> Option<f32> {
    let sau = (tam - may.mat()).dot(-may.truc().2);
    let r = r_px * 2.0 * sau * (GOC_NHIN * 0.5).tan() / cao_px as f32;
    (sau >= may.gan_xa().0 && cao_px > 0 && r.is_finite() && r > 0.0).then_some(r)
}

/// Gói góc về (−π, π].
pub fn boc_goc(a: f32) -> f32 {
    let b = (a + PI).rem_euclid(TAU) - PI;
    if b <= -PI { b + TAU } else { b }
}

/// Góc trên vòng (cơ sở e1, e2) của giao điểm tia với mặt (tam, n). None nếu |cos| < `cos_min`, cắt sau gốc tia
/// hay giao điểm trùng tâm.
fn goc_giao(t: &Tia, tam: Vec3, (n, e1, e2): (Vec3, Vec3, Vec3), cos_min: f32) -> Option<f32> {
    let c = t.huong.dot(n);
    if !(c.abs() >= cos_min && c.abs() > 1e-6) {
        return None;
    }
    let k = (tam - t.goc).dot(n) / c;
    let v = t.goc + t.huong * k - tam;
    let goc = v.dot(e2).atan2(v.dot(e1));
    (k > 0.0 && v.length() > 1e-6 * (t.goc - tam).length() && goc.is_finite()).then_some(goc)
}

/// Góc (rad, có dấu theo quy tắc tay phải quanh `truc`) khi kéo con trỏ từ tia `t0` sang tia `t1`
/// trên vòng tâm `tam` (m), pháp tuyến mặt vòng `truc` (đơn vị). Kết quả trong (−π, π].
/// Tia song song mặt vòng, cắt phía sau, hay đầu vào hỏng → 0.
pub fn keo_vong(t0: &Tia, t1: &Tia, tam: Vec3, truc: Vec3) -> f32 {
    let n = truc.normalize_or_zero();
    if n == Vec3::ZERO || !tam.is_finite() {
        return 0.0;
    }
    let e1 = n.any_orthonormal_vector();
    let cs = (n, e1, n.cross(e1));
    match (goc_giao(t0, tam, cs, 0.0), goc_giao(t1, tam, cs, 0.0)) {
        (Some(a), Some(b)) => boc_goc(b - a),
        _ => 0.0,
    }
}

/// Chiếu điểm thế giới ra px cửa sổ bằng ma trận `vp` đã tính sẵn (như `chon::chieu_px`).
pub(crate) fn chieu(vp: Mat4, gan: f32, p: Vec3, vung: [u32; 4]) -> Option<Vec2> {
    let c = vp * p.extend(1.0);
    let px = ndc_sang_px(Vec2::new(c.x / c.w, c.y / c.w), vung);
    (c.w >= gan && px.is_finite()).then_some(px)
}

impl Gizmo {
    pub fn moi(tam: Vec3, he: Quat) -> Self {
        Gizmo { tam, he, ban_kinh_px: BAN_KINH_PX, nguong_px: NGUONG_PX, sang: None, keo: None }
    }

    /// Lần kéo đang diễn ra (nếu có).
    pub fn keo_hien(&self) -> Option<&Keo> {
        self.keo.as_ref()
    }

    /// Điểm trên vòng `truc` ở góc `goc`, bán kính `r` (m).
    pub fn diem_vong(&self, truc: Truc, goc: f32, r: f32) -> Vec3 {
        let (_, e1, e2) = co_so_vong(self.he, truc);
        let (s, c) = goc.sin_cos();
        self.tam + (e1 * c + e2 * s) * r
    }

    /// Đoạn k của vòng có thuộc nửa quay về máy không (`ve_mat` = hướng từ tâm về mắt, đơn vị).
    pub(crate) fn phia_truoc(&self, p: Vec3, ve_mat: Vec3, r: f32) -> bool {
        (p - self.tam).dot(ve_mat) >= -SAU_AN * r
    }
}

#[path = "gizmo_keo.rs"]
mod keo;
#[path = "gizmo_ve.rs"]
mod ve;
pub use ve::{MAU_CUNG, MAU_VONG, SO_DOAN_TOI_DA};
#[path = "gizmo_chon.rs"]
mod chon_vong;
