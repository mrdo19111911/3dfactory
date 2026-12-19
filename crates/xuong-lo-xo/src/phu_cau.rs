//! Kiểm mặt cầu S (tâm `dau`, bán kính `l0`) có bị PHỦ KÍN bởi các chỏm của một tập quả cầu (bóng nằm
//! TRONG collider: tâm cầu; các điểm trên trục viên nang) hay không — giải tích, không lấy mẫu.
//!
//! Cơ sở: tập không bị phủ U = S \ ∪chỏm (chỏm mở). Nếu U ≠ ∅ và U ≠ S thì biên của U nằm trên đường tròn
//! biên của một chỏm và ngoài mọi chỏm khác. Nên: mọi đường tròn biên đều bị các chỏm KHÁC phủ kín (và có
//! ít nhất một chỏm) ⇒ S bị phủ kín. Trên đường tròn i, phần nằm trong chỏm j là MỘT cung tính đóng: điểm
//! u(φ) = w_i·c_i + s_i(e1 cos φ + e2 sin φ) trong chỏm j ⇔ K + M cos(φ − φ0) > c_j. Quét các cung đã sắp
//! xếp tìm khe. Khe → điểm không bị phủ (ứng viên ngoài); đầu mút cung → đỉnh (giao hai đường tròn).

use xuong_kieu::kieu::DVec3;

/// Số bóng tối đa (mảng trên ngăn xếp).
pub(crate) const TRAN_BONG: usize = 48;
const HAI_PI: f64 = std::f64::consts::TAU;

/// Chỏm của bóng (q, r) trên S: (w đơn vị từ đầu tới tâm bóng, c = cos nửa góc chỏm); u trong ⇔ u·w > c.
/// None: bóng không cắt S (c ≥ 1) hoặc tâm trùng đầu.
pub(crate) fn chom(dau: DVec3, l0: f64, q: DVec3, r: f64) -> Option<(DVec3, f64)> {
    let v = q - dau;
    let d = v.length();
    if d < 1e-12 {
        return None;
    }
    let c = (l0 * l0 + d * d - r * r) / (2.0 * l0 * d);
    (c < 1.0).then_some((v / d, c))
}

/// Cung (mở) của đường tròn i nằm trong chỏm j: None = không giao; Some(None) = phủ cả vòng;
/// Some(Some((tâm φ0, nửa rộng α))).
fn cung(ci: f64, si: f64, e: (DVec3, DVec3), wi: DVec3, j: (DVec3, f64)) -> Option<Option<(f64, f64)>> {
    let (wj, cj) = j;
    let k = ci * wi.dot(wj);
    let (a, b) = (e.0.dot(wj), e.1.dot(wj));
    let m = si * (a * a + b * b).sqrt();
    if m < 1e-15 {
        return (k > cj).then_some(None);
    }
    let t = (cj - k) / m;
    if t >= 1.0 {
        return None;
    }
    if t < -1.0 {
        return Some(None);
    }
    Some(Some((b.atan2(a), t.acos())))
}

/// Duyệt mọi đường tròn biên. `ung_vien(u, la_khe)` được gọi với điểm khe (la_khe = true) và đỉnh;
/// trả true để dừng sớm. Kết quả: true ⇔ S bị phủ kín (không còn khe nào) — chỉ đúng khi không dừng sớm.
pub(crate) fn phu_kin(chom: &[(DVec3, f64)], mut ung_vien: impl FnMut(DVec3, bool) -> bool) -> bool {
    let mut kin = !chom.is_empty();
    let mut cung_ds = [(0.0f64, 0.0f64); 2 * TRAN_BONG];
    for (i, &(wi, ci)) in chom.iter().enumerate() {
        if ci <= -1.0 {
            return true;
        }
        let si = (1.0 - ci * ci).sqrt();
        let e = wi.any_orthonormal_pair();
        let diem = |phi: f64| wi * ci + (e.0 * phi.cos() + e.1 * phi.sin()) * si;
        let (mut m, mut ca_vong) = (0usize, false);
        for (j, &cj) in chom.iter().enumerate() {
            match (j != i).then(|| cung(ci, si, e, wi, cj)).flatten() {
                None => {}
                Some(None) => ca_vong = true,
                Some(Some((p0, al))) => {
                    let s = (p0 - al).rem_euclid(HAI_PI);
                    let k = s + 2.0 * al;
                    cung_ds[m] = (s, k.min(HAI_PI));
                    m += 1;
                    if k > HAI_PI {
                        cung_ds[m] = (0.0, k - HAI_PI);
                        m += 1;
                    }
                }
            }
            if ca_vong {
                break;
            }
        }
        if ca_vong {
            continue;
        }
        let ds = &mut cung_ds[..m];
        ds.sort_unstable_by(|x, y| x.0.total_cmp(&y.0));
        let mut den = 0.0f64;
        for &(s, k) in ds.iter() {
            if s > den {
                kin = false;
                if ung_vien(diem(0.5 * (s + den)), true) {
                    return false;
                }
            }
            if ung_vien(diem(s), false) {
                return false;
            }
            den = den.max(k);
        }
        if den < HAI_PI {
            kin = false;
            if ung_vien(diem(0.5 * (den + HAI_PI)), true) {
                return false;
            }
        }
    }
    kin
}
