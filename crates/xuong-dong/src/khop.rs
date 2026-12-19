//! Khớp bản lề (khuỷu, gối): port `bo_xuong/_dong_khop.py` VÒNG 2, md5 `b0c0f3ec6c7283996b29c52ffb33b37a`
//! (quyết định người dùng 2026-12-11, `ke_hoach/bao_cao/codex_tu_van.md` mục B2). File Python đổi md5 → phải port lại.
//!
//! ĐƯỜNG CHÍNH = `phan_ra` + `q_gap` (tổ hợp ba phép quay, đúng CHÍNH XÁC mọi góc tuyệt đối 0…π):
//! - u = hướng đoạn trên (đầu tren → đầu giua), w = hướng đoạn dưới (đầu giua → đầu duoi), lúc nghỉ.
//! - f = (u × toi)/‖·‖ = trục gập lý tưởng (chỉ phụ thuộc u và `toi`, nên KHÔNG nhảy khi chi đi qua thẳng);
//!   v = f × u (phía `toi`). Phân rã w = cosλ0·(cosφ0·u + sinφ0·v) + sinλ0·f:
//!   λ0 = asin(w·f) (lệch NGANG, góc mang tay), φ0 = atan2(w·v, w·u) (gập quanh f), g0 = acos(u·w).
//! - Tới góc tuyệt đối α: λ = lech·λ0·min(1, α/g0); φ = acos(cosα / cosλ) ≥ 0;
//!   q = q(f, φ) · q(v, λ0 − λ) · q(f, −φ0)  (quaternion THẾ GIỚI cho đoạn giữa, cha coi như nghỉ).
//!   Vì |λ| ≤ α nên cosα/cosλ ≤ 1: mọi α đạt đúng; φ ≥ 0 nên đoạn dưới luôn ở phía `toi`.
//! - `truc_ban_le`/`quay_toi_goc` (một trục) chỉ GIỮ CHỮ KÝ cho caller cũ: Python vòng 2 đã bỏ, và một trục không
//!   thể vừa đạt góc nhỏ vừa đổi trục mượt khi chi gập sẵn gần thẳng sang ngang → KHÔNG dùng cho góc tuyệt đối.
//! Mọi hàm `*_diem` là THUẦN f64 trên ba điểm; hàm trên `BoKhung` chỉ lấy đầu xương rồi gọi chúng.

use crate::huong::{dau_nghi, don_vi, huong, q_truc, truc_gap};
use crate::kieu::{BoKhung, LoiDong, Q, V3};

/// Kết quả phân rã đoạn dưới trong hệ (u, v, f) của đoạn trên (Python `phan_ra` → (f, v, lam0, phi0, g0)).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PhanRa {
    /// Trục gập lý tưởng ⟂ u và `toi`; xoay DƯƠNG quanh f = gập thêm về phía `toi`.
    pub f: V3,
    /// f × u: hướng ⟂ u về phía `toi`.
    pub v: V3,
    /// Phần lệch ngang (rad), asin(w·f).
    pub lam0: f64,
    /// Phần gập quanh f (rad), atan2(w·v, w·u).
    pub phi0: f64,
    /// Góc gập sẵn tuyệt đối (rad), acos(u·w).
    pub g0: f64,
}

/// Hai hướng đơn vị (u, w) của ba điểm; đoạn dài 0 → véc-tơ 0 (như `huong` Python).
pub fn hai_doan_diem(tren: V3, giua: V3, duoi: V3) -> (V3, V3) {
    (huong(tren, giua), huong(giua, duoi))
}

/// Góc (rad, [0, π]) giữa hai đoạn (0 = thẳng). Python `goc_gap`.
pub fn goc_gap_diem(tren: V3, giua: V3, duoi: V3) -> f64 {
    let (u, w) = hai_doan_diem(tren, giua, duoi);
    u.cross(w).length().atan2(u.dot(w))
}

/// Python `phan_ra` trên ba điểm. Đoạn trên dài 0, `toi` = 0 hoặc song song đoạn trên → `LoiDong::NgoaiTam`.
pub fn phan_ra_diem(tren: V3, giua: V3, duoi: V3, toi: V3) -> Result<PhanRa, LoiDong> {
    let (u, w) = hai_doan_diem(tren, giua, duoi);
    let f = truc_gap(u, toi)?;
    let v = f.cross(u);
    Ok(PhanRa {
        f,
        v,
        lam0: w.dot(f).clamp(-1.0, 1.0).asin(),
        phi0: w.dot(v).atan2(w.dot(u)),
        g0: u.dot(w).clamp(-1.0, 1.0).acos(),
    })
}

/// Quaternion thế giới (đoạn giữa) đưa góc hai đoạn về đúng `goc_tuyet_doi` (rad) theo phân rã `p`.
/// `lech` ∈ [0, 1] = phần góc mang tay λ0 được giữ (0 = gập thuần trong mặt phẳng (u, v)). Python `q_gap`.
///
/// LƯU Ý CHO NƠI GỌI (áp cho mọi `q_gap*`):
/// - Theo góc đích α, kết quả liên tục C0 nhưng KHÔNG C1: φ = acos(cosα / cosλ) gãy kiểu căn bậc hai khi
///   cosα/cosλ → ±1 (vd α ≈ g0 lúc gập sẵn nằm ngang) — tốc độ quay cục bộ không bị chặn (đo ~5,5 rad/độ ở
///   δ = 1e-4°). Góc đích chạy qua vùng này theo thời gian thì nơi gọi phải tự làm mượt (lọc/giới hạn tốc độ).
/// - Không đạt được α > π − |λ| (λ = góc mang tay giữ lại): đích lớn hơn bị kẹp về π − |λ| (vd λ = 20° → tối đa
///   160°). Cần bảo đảm góc thì nơi gọi phải kẹp đích trước hoặc giảm `lech`.
pub fn q_gap_phan_ra(p: &PhanRa, goc_tuyet_doi: f64, lech: f64) -> Q {
    let a = goc_tuyet_doi;
    let lam = lech * p.lam0 * (a / p.g0.max(1e-12)).min(1.0);
    let phi = (a.cos() / lam.cos()).clamp(-1.0, 1.0).acos();
    q_truc(p.f, phi) * (q_truc(p.v, p.lam0 - lam) * q_truc(p.f, -p.phi0))
}

/// `phan_ra_diem` rồi `q_gap_phan_ra` (C0 không C1, trần π − |λ| — xem `q_gap_phan_ra`).
pub fn q_gap_diem(tren: V3, giua: V3, duoi: V3, toi: V3, goc_tuyet_doi: f64, lech: f64) -> Result<Q, LoiDong> {
    Ok(q_gap_phan_ra(&phan_ra_diem(tren, giua, duoi, toi)?, goc_tuyet_doi, lech))
}

/// Python `q_xoan_ve` trên hai điểm đoạn trên: xoắn quanh trục dọc đoạn trên (đã xoay bởi `q_tren`) để trục gập
/// `truc` (vd `PhanRa::f`) lại ⟂ `toi`, tức mặt phẳng gập hướng về `toi`.
pub fn q_xoan_ve_diem(tren: V3, giua: V3, truc: V3, q_tren: Q, toi: V3) -> Result<Q, LoiDong> {
    let qn = q_tren.normalize();
    let u1 = qn * huong(tren, giua);
    let n1 = qn * truc;
    let n1 = don_vi(n1 - n1.dot(u1) * u1, None);
    let dich = truc_gap(u1, toi)?;
    Ok(q_truc(u1, n1.cross(dich).dot(u1).atan2(n1.dot(dich))))
}

/// Góc θ (rad) xoay đoạn dưới quanh MỘT trục `truc` để góc hai đoạn = `goc_tuyet_doi` (nhánh gập: θ tăng →
/// góc tăng); không tới được thì kẹp về góc gần nhất. Chỉ đúng khi `truc` ⟂ cả u và w — xem đầu module.
pub fn quay_toi_goc_diem(tren: V3, giua: V3, duoi: V3, truc: V3, goc_tuyet_doi: f64) -> f64 {
    let (u, w) = hai_doan_diem(tren, giua, duoi);
    let t = don_vi(truc, Some(V3::ZERO));
    // w(θ) = w·cosθ + (t×w)·sinθ + t(t·w)(1−cosθ) ⇒ u·w(θ) = A·cosθ + B·sinθ + C.
    let c = t.dot(w) * t.dot(u);
    let (a, b) = (u.dot(w) - c, u.dot(t.cross(w)));
    let r = a.hypot(b);
    if !(r > 1e-12) {
        return 0.0;
    }
    b.atan2(a) + ((goc_tuyet_doi.cos() - c) / r).clamp(-1.0, 1.0).acos()
}

fn ba_dau(k: &BoKhung, tren: usize, giua: usize, duoi: usize) -> (V3, V3, V3) {
    (dau_nghi(k, tren), dau_nghi(k, giua), dau_nghi(k, duoi))
}

/// Góc (rad) giữa hai đoạn lúc nghỉ (0 = thẳng). Python `goc_gap(khung, tren, giua, duoi)`.
pub fn goc_gap_nghi(k: &BoKhung, tren: usize, giua: usize, duoi: usize) -> f64 {
    let (a, b, c) = ba_dau(k, tren, giua, duoi);
    goc_gap_diem(a, b, c)
}

/// Python `phan_ra(khung, tren, giua, duoi, toi)`; `toi` = phía đoạn dưới đi tới khi gập (khuỷu TRUOC, gối −TRUOC).
pub fn phan_ra(k: &BoKhung, tren: usize, giua: usize, duoi: usize, toi: V3) -> Result<PhanRa, LoiDong> {
    let (a, b, c) = ba_dau(k, tren, giua, duoi);
    phan_ra_diem(a, b, c, toi)
}

/// Python `q_gap(khung, tren, giua, duoi, toi, goc_tuyet_doi, lech)` — ĐƯỜNG CHÍNH để đặt góc khuỷu/gối.
/// C0 không C1 theo góc đích, trần π − |λ| — xem `q_gap_phan_ra`.
pub fn q_gap(k: &BoKhung, tren: usize, giua: usize, duoi: usize, toi: V3, goc_tuyet_doi: f64, lech: f64) -> Result<Q, LoiDong> {
    Ok(q_gap_phan_ra(&phan_ra(k, tren, giua, duoi, toi)?, goc_tuyet_doi, lech))
}

/// (Giữ chữ ký cũ.) Trục bản lề = trục gập lý tưởng f của `phan_ra` (⟂ đoạn trên và `toi`, không phụ thuộc độ gập
/// sẵn nên đổi mượt tuyệt đối) + góc gập sẵn g0 (rad). `toi` không xác định được f (song song đoạn trên, bằng 0,
/// xương dài 0) → pháp tuyến mặt phẳng hai đoạn, hoặc một hướng bất kỳ ⟂ đoạn trên; không panic.
pub fn truc_ban_le(k: &BoKhung, tren: usize, giua: usize, duoi: usize, toi: V3) -> (V3, f64) {
    let (a, b, c) = ba_dau(k, tren, giua, duoi);
    let g0 = goc_gap_diem(a, b, c);
    match phan_ra_diem(a, b, c, toi) {
        Ok(p) => (p.f, g0),
        Err(_) => {
            let (u, w) = hai_doan_diem(a, b, c);
            let n = u.cross(w);
            let du_phong = if u.length() > 0.5 { u.any_orthonormal_vector() } else { crate::huong::TRAI };
            (n.try_normalize().filter(|_| n.length() > 1e-9).unwrap_or(du_phong), g0)
        }
    }
}

/// (Giữ chữ ký cũ.) Góc θ quanh MỘT trục `truc`, xem `quay_toi_goc_diem`. Góc tuyệt đối chính xác: dùng `q_gap`.
pub fn quay_toi_goc(k: &BoKhung, tren: usize, giua: usize, duoi: usize, truc: V3, goc_tuyet_doi: f64) -> f64 {
    let (a, b, c) = ba_dau(k, tren, giua, duoi);
    quay_toi_goc_diem(a, b, c, truc, goc_tuyet_doi)
}

/// Quaternion thế giới xoắn quanh trục dọc đoạn trên (đã xoay bởi `q_tren`) để mặt phẳng gập hướng về `toi`.
/// Không xác định được (đoạn trên ∥ `toi`, dài 0) → đơn vị (bản có lỗi: `q_xoan_ve_diem`).
pub fn q_xoan_ve(k: &BoKhung, tren: usize, giua: usize, truc: V3, q_tren: Q, toi: V3) -> Q {
    q_xoan_ve_diem(dau_nghi(k, tren), dau_nghi(k, giua), truc, q_tren, toi).unwrap_or(Q::IDENTITY)
}
