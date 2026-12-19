//! Phân luật trục gập X cho từng xương + chọn dấu Z (con của `khung_luat`; dùng bởi `khung_truc::dung_nghi`).
//!
//! Đáp án Python: `bo_xuong/_tu_ncm_khung.py` (`_bo_doc`, `_truc_gap`, `_chon_dau`). Lấy luật đầu tiên áp được,
//! y = hướng đơn vị đầu→đuôi:
//! 1. Khớp gập sẵn: ứng viên y_cha × y_b (nếu |đầu_b − đuôi_cha| < SAT) và y_b × y_con (đúng MỘT con nối tiếp);
//!    lấy ứng viên dài nhất (bằng nhau → cái trước); |n| ≥ SIN_GAP → X = n/|n|.
//! 2. Có cha và ≥ 2 anh em (cùng cha, ≠ b, y_k·y_b ≥ COS_SONG_SONG): X = bỏ_dọc(đầu_gần_nhất − đầu_b).
//! 3. Có cha: X = bỏ_dọc(X_cha).   4. Còn lại: không X.
//!
//! bỏ_dọc(v) = v − (v·y)y, chuẩn hoá; |·| ≤ 1e-6 → None (sang luật sau).

use super::{COS_SONG_SONG, LEN, SAT, SIN_GAP, TRUOC};
use glam::DVec3;

/// Chi tiết luật trục của một xương (khoá gỡ lỗi `luat`/`x_gap`/`dau_z` của golden `nguon/khung`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LuatTruc {
    /// 1 khớp gập, 2 dải song song, 3 thừa hưởng X cha, 4 mặc định (Z = TRUOC).
    pub luat: u8,
    /// X do luật 1–3 trả (trước khi tính Z); None ở luật 4.
    pub x_gap: Option<DVec3>,
    /// −1 = đã đảo Z = X × Y, +1 = giữ, 0 = luật 4 (không chọn dấu).
    pub dau_z: i8,
}

/// Bỏ thành phần dọc `y` của `v` rồi chuẩn hoá; quá ngắn (≤ 1e-6) → None.
fn bo_doc(v: DVec3, y: DVec3) -> Option<DVec3> {
    let v = v - v.dot(y) * y;
    let n = v.length();
    (n > 1e-6).then(|| v / n)
}

/// (luật, X) của xương `b` theo luật 1–3; không luật nào áp được → (4, None).
/// `cha` cùng độ dài `dau`/`duoi`/`y`; `x_cha` = cột X của ma trận nghỉ của cha (None nếu không cha).
/// Đầu vào hỏng (b ≥ B, mảng ngắn hơn `cha`, cha trỏ ra ngoài) → (4, None), không panic.
pub fn truc_gap(
    b: usize,
    cha: &[Option<usize>],
    dau: &[DVec3],
    duoi: &[DVec3],
    y: &[DVec3],
    x_cha: Option<DVec3>,
) -> (u8, Option<DVec3>) {
    let n = cha.len();
    let hop_le = b < n
        && dau.len() >= n
        && duoi.len() >= n
        && y.len() >= n
        && cha.iter().all(|c| c.is_none_or(|p| p < n));
    if !hop_le {
        return (4, None);
    }
    let p = cha[b];
    let mut ung_vien: Vec<DVec3> = Vec::with_capacity(2);
    if let Some(p) = p {
        if (dau[b] - duoi[p]).length() < SAT {
            ung_vien.push(y[p].cross(y[b]));
        }
    }
    let con: Vec<usize> = (0..cha.len()).filter(|&k| cha[k] == Some(b) && (dau[k] - duoi[b]).length() < SAT).collect();
    if con.len() == 1 {
        ung_vien.push(y[b].cross(y[con[0]]));
    }
    if let Some(&dau_tien) = ung_vien.first() {
        let n = ung_vien.iter().skip(1).fold(dau_tien, |m, &v| if v.length() > m.length() { v } else { m });
        if n.length() >= SIN_GAP {
            return (1, Some(n / n.length()));
        }
    }
    let Some(p) = p else { return (4, None) };
    let anh_em: Vec<usize> =
        (0..cha.len()).filter(|&k| cha[k] == Some(p) && k != b && y[k].dot(y[b]) >= COS_SONG_SONG).collect();
    if anh_em.len() >= 2 {
        let kc = |k: usize| (dau[k] - dau[b]).length();
        let gan = anh_em.iter().skip(1).fold(anh_em[0], |m, &k| if kc(k) < kc(m) { k } else { m });
        if let Some(x) = bo_doc(dau[gan] - dau[b], y[b]) {
            return (2, Some(x));
        }
    }
    match x_cha.and_then(|x| bo_doc(x, y[b])) {
        Some(x) => (3, Some(x)),
        None => (4, None),
    }
}

/// Z ngả về trước; vuông góc với hướng trước thì ngả lên. Trả (Z, −1 nếu đã đảo / +1 nếu giữ).
pub fn chon_dau(z: DVec3) -> (DVec3, i8) {
    let t = z.dot(TRUOC);
    if t < -1e-6 || (t.abs() <= 1e-6 && z.dot(LEN) < 0.0) {
        (-z, -1)
    } else {
        (z, 1)
    }
}
