//! DONG-8.1 — cách đo khớp BẢN LỀ theo hình học nghỉ của chính khung (MẶC ĐỊNH BẬT từ 2026-12-12: cũ → mới, người dùng duyệt qua điều phối; `TuyChonDo::CU` để so).
//!
//! Nhánh cũ (`CachDoBanLe::Cu`): trục gập g = d × f (f = hướng tham chiếu của bảng), góc TƯƠNG ĐỐI so với nghỉ.
//! Nhánh mới (`CachDoBanLe::HinhHoc`), chỉ cho xương có `la_ban_le` (LowerArm, LowerLeg):
//! - u = hướng nghỉ xương cha (cột Y), d = hướng nghỉ xương này; g0 = ∠(u, d); n = chuẩn hoá(u × d) = trục bản lề
//!   thật (xoay dương quanh n làm khớp gập thêm). Nếu n·g < 0 (khung nghỉ gập NGƯỢC hướng gập của bảng, tức duỗi
//!   quá) thì đổi n → −n, g0 → −g0, để trục mới không lệch trục cũ quá 90°.
//! - gập TUYỆT ĐỐI = s·g0 + phần quay quanh trục g_s; dạng/xoắn = phần quay còn lại (cùng `goc_the_gioi`).
//!   g_s, a_s = (g, a) quay quanh d một góc s·θ, θ = góc có dấu từ g tới n quanh d (n ⟂ d, g ⟂ d) — khung trục vẫn
//!   trực chuẩn, giữ chiều; s = 1 ⇒ g_s = n.
//! - **Ngưỡng g0 (trộn liên tục):** s = smoothstep(|g0|; `G0_THAP_DO`, `G0_CAO_DO`). |g0| ≤ 5° ⇒ s = 0, đi ĐÚNG đường
//!   tính của nhánh cũ (trùng bit: khung giả 1,72°); |g0| ≥ 15° ⇒ s = 1, đo hoàn toàn theo n. Ở giữa, trục và phần bù
//!   gập biến thiên liên tục theo g0 ⇒ không có điểm gãy khi khung đổi nhẹ quanh ngưỡng. Lý do chọn 5°/15°: n suy từ
//!   u × d có sai số hướng ~ sai số vị trí / sin g0 — dưới 5° (khung gần thẳng) n gần như nhiễu; trên 15° đã đủ ổn định.
//! - Kẹp dùng CÙNG định nghĩa: kẹp gập tương đối vào (min − bù, max − bù) quanh g_s.

use crate::gioi_han::TrucKhop;
use crate::gioi_han_bang::la_ban_le;
use crate::huong::xoay_nghi;
use crate::kieu::{BoKhung, GioiHanKhop, TenVrm, V3};

/// Dưới mức này (độ) |g0| coi như khớp nghỉ thẳng: dùng nhánh cũ nguyên vẹn.
pub const G0_THAP_DO: f64 = 5.0;
/// Từ mức này (độ) trở lên đo hoàn toàn theo trục bản lề thật n.
pub const G0_CAO_DO: f64 = 15.0;

/// Cách đo khớp bản lề. MẶC ĐỊNH = `HinhHoc` (cũ → mới, người dùng duyệt 2026-12-12); `Cu` giữ làm tuỳ chọn để so.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CachDoBanLe {
    /// Cách cũ: trục gập từ hướng tham chiếu của bảng, góc tương đối so với nghỉ.
    Cu,
    /// Cách mới (mặc định): trục bản lề thật từ hình học nghỉ + cộng góc gập nghỉ.
    #[default]
    HinhHoc,
}

/// Tuỳ chọn đo giới hạn khớp. `Default` = cách MỚI (`HinhHoc`); đo và kẹp (kể cả bộ sinh/IK) cùng dùng mặc định này.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TuyChonDo {
    pub ban_le: CachDoBanLe,
}

impl TuyChonDo {
    /// Cách đo hình học (= mặc định hiện nay).
    pub const HINH_HOC: TuyChonDo = TuyChonDo { ban_le: CachDoBanLe::HinhHoc };
    /// Cách đo cũ, chỉ để so sánh/chẩn đoán.
    pub const CU: TuyChonDo = TuyChonDo { ban_le: CachDoBanLe::Cu };
}

/// Trục đo + phần bù gập (độ) cộng vào gập tương đối để thành gập tuyệt đối. `bu_gap == 0` ⇒ đúng nhánh cũ.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrucDo {
    pub truc: TrucKhop,
    pub bu_gap: f64,
}

/// Hình học nghỉ của bản lề: (n, g0 rad có dấu theo quy ước trên) từ u (cha) và d (con). None = không xác định.
pub fn ban_le_nghi(u: V3, d: V3, g_cu: V3) -> Option<(V3, f64)> {
    let c = u.cross(d);
    let n = c.try_normalize()?;
    let g0 = c.length().atan2(u.dot(d));
    Some(if n.dot(g_cu) < 0.0 { (-n, -g0) } else { (n, g0) })
}

/// Trọng số trộn s ∈ [0, 1] theo |g0| (độ): smoothstep giữa `G0_THAP_DO` và `G0_CAO_DO`.
pub fn trong_so(g0_do: f64) -> f64 {
    let t = ((g0_do.abs() - G0_THAP_DO) / (G0_CAO_DO - G0_THAP_DO)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Thuần f64: trục đo nhánh mới từ trục cũ `cu`, hướng nghỉ cha `u`. Trả `None` khi phải dùng nhánh cũ (s = 0).
pub fn truc_hinh_hoc(cu: &TrucKhop, u: V3) -> Option<TrucDo> {
    let d = cu.xoan;
    let (n, g0) = ban_le_nghi(u, d, cu.gap)?;
    let s = trong_so(g0.to_degrees());
    if s <= 0.0 {
        return None;
    }
    let theta = cu.gap.cross(n).dot(d).atan2(cu.gap.dot(n));
    let (sn, cs) = (s * theta).sin_cos();
    let quay = |v: V3| v * cs + d.cross(v) * sn;
    let truc = TrucKhop { xoan: d, gap: quay(cu.gap), dang: quay(cu.dang) };
    Some(TrucDo { truc, bu_gap: s * g0.to_degrees() })
}

/// Trục đo của xương `i` (tên `t`) theo tuỳ chọn. Nhánh cũ / không phải bản lề / không có cha / g0 nhỏ → trục cũ,
/// bù 0 (trùng bit với `truc_khop_d`).
pub fn truc_do(k: &BoKhung, i: usize, t: TenVrm, tc: TuyChonDo) -> TrucDo {
    let cu = crate::gioi_han::truc_khop_d(xoay_nghi(k, i).y_axis.normalize(), t);
    let moi = match (tc.ban_le, k.xuong[i].cha) {
        (CachDoBanLe::HinhHoc, Some(c)) if la_ban_le(t) => {
            xoay_nghi(k, c).y_axis.try_normalize().and_then(|u| truc_hinh_hoc(&cu, u))
        }
        _ => None,
    };
    moi.unwrap_or(TrucDo { truc: cu, bu_gap: 0.0 })
}

/// Cộng phần bù vào gập (chỉ khi bù ≠ 0, để nhánh cũ giữ nguyên từng bit).
pub fn cong_bu(mut goc: [f64; 3], td: &TrucDo) -> [f64; 3] {
    if td.bu_gap != 0.0 {
        goc[1] += td.bu_gap;
    }
    goc
}

/// Giới hạn đổi sang hệ gập TƯƠNG ĐỐI của `td` (để kẹp theo cùng định nghĩa); bù 0 → nguyên `gh`.
pub fn gh_tuong_doi(gh: &GioiHanKhop, td: &TrucDo) -> GioiHanKhop {
    if td.bu_gap == 0.0 {
        return *gh;
    }
    GioiHanKhop { gap: (gh.gap.0 - td.bu_gap, gh.gap.1 - td.bu_gap), ..*gh }
}
