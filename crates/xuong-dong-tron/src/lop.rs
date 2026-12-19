//! Xếp lớp cộng (additive) + mặt nạ nhóm xương (DONG-5.4).
//!
//! QUYẾT ĐỊNH ĐÃ CHỐT:
//! - Thứ tự nhân: xoay_ra = xoay_gốc ∘ lũy_thừa(xoay_lớp, w) (lớp nhân SAU gốc). Lý do: ChuyenDong lưu độ lệch
//!   so với nghỉ (cục bộ = nghỉ ∘ q), nên lớp là một độ lệch tiếp theo trong hệ đã xoay của gốc — cùng quy ước
//!   additive cục bộ của glTF/Unreal. "Nghỉ" = đồng nhất là phần tử trung hoà: lớp nghỉ → gốc giữ nguyên.
//!   lũy_thừa(q, w) = slerp(đồng nhất, q, w) khi 0 ≤ w ≤ 1, và ngoại suy được khi w > 1 (phóng đại lớp).
//! - Tịnh tiến: gốc + w·lớp. Kênh `hinh`: cùng tên thì gốc + trong_so·lớp (nút gạt không có mặt nạ xương).
//! - Khác fps/số khung: lớp lấy mẫu tại giây k/fps_gốc bằng `noi_suy::lay_mau` (lớp lặp → vòng; không lặp →
//!   kẹp cuối). Kết quả mang fps, số khung, `lap`, `ten`, `meta` của gốc.
//! - Khác số xương: chỉ cộng trên min(B_gốc, B_lớp) xương đầu; xương còn lại giữ gốc. Mặt nạ ngắn hơn → phần
//!   thiếu coi là 0; giá trị NaN → 0; kẹp vào [0, 1]. Không bao giờ panic: lớp vi phạm bất biến độ dài
//!   (xoay/tinh_tien < F·B, kênh hinh < F) → trả bản sao gốc; mẫu lớp không hữu hạn ở xương b → xương đó giữ gốc.
//! - Đường tắt từng bit: w = 0 (mặt nạ 0 hoặc trong_so 0), xoay lớp đồng nhất, tịnh tiến lớp 0, nút gạt lớp 0
//!   → giữ nguyên dữ liệu f32 của gốc, không nhân quaternion. Tính f64 bên trong, ép f32 đầu ra.

use crate::kieu::{BoKhung, ChuyenDong, TenVrm, Q};
use crate::noi_suy::lay_mau;
use glam::{DVec3, Quat, Vec3};

/// goc ⊕ (lop so với nghỉ) × mat_na[b] × trong_so. Lớp = nghỉ → không đổi. Thời lượng theo `goc`
/// (lớp lặp nếu `lop.lap`). Xem quyết định ở đầu file.
pub fn cong_lop(goc: &ChuyenDong, lop: &ChuyenDong, mat_na: &[f64], trong_so: f64) -> ChuyenDong {
    let mut ra = goc.clone();
    if !trong_so.is_finite() || trong_so == 0.0 || goc.so_khung == 0 || lop.so_khung == 0 || !du_dai(lop) {
        return ra;
    }
    let nb = goc.so_xuong.min(lop.so_xuong);
    let w: Vec<f64> = (0..nb).map(|b| he_so_mat_na(mat_na, b) * trong_so).collect();
    let kenh: Vec<Option<usize>> =
        goc.hinh.iter().map(|(ten, _)| lop.hinh.iter().position(|(t, _)| t == ten)).collect();
    if w.iter().all(|x| *x == 0.0) && kenh.iter().all(Option::is_none) {
        return ra;
    }
    let fps = goc.fps as f64;
    let co_fps = fps.is_finite() && fps > 0.0;
    for f in 0..goc.so_khung {
        let m = lay_mau(lop, if co_fps { f as f64 / fps } else { 0.0 });
        for (b, &wb) in w.iter().enumerate() {
            let o = goc.o(f, b);
            if wb == 0.0 || o >= ra.xoay.len() || o >= ra.tinh_tien.len() {
                continue;
            }
            let tr = &m.cuc_bo[b];
            if !tr.r.is_finite() || !tr.t.is_finite() {
                continue; // lớp hỏng ở xương này → coi như không có lớp (mọi w)
            }
            if !la_dong_nhat(tr.r) {
                ra.xoay[o] = cong_xoay(goc.xoay[o], tr.r, wb);
            }
            if tr.t != Vec3::ZERO {
                ra.tinh_tien[o] = (goc.tinh_tien[o].as_dvec3() + tr.t.as_dvec3() * wb).as_vec3();
            }
        }
        for (c, k) in kenh.iter().enumerate() {
            let (Some(k), Some(g)) = (k, ra.hinh[c].1.get_mut(f)) else { continue };
            let l = m.hinh[*k];
            if l != 0.0 {
                *g = (*g as f64 + trong_so * l as f64) as f32;
            }
        }
    }
    ra
}

/// Lớp đủ dữ liệu cho `lay_mau`: xoay/tinh_tien ≥ F·B, mọi kênh hinh ≥ F (tràn số → không đủ).
fn du_dai(cd: &ChuyenDong) -> bool {
    let Some(n) = cd.so_khung.checked_mul(cd.so_xuong) else { return false };
    cd.xoay.len() >= n && cd.tinh_tien.len() >= n && cd.hinh.iter().all(|(_, v)| v.len() >= cd.so_khung)
}

/// Hệ số mặt nạ của xương b: thiếu/NaN → 0, kẹp [0, 1].
fn he_so_mat_na(mat_na: &[f64], b: usize) -> f64 {
    match mat_na.get(b) {
        Some(x) if x.is_finite() => x.clamp(0.0, 1.0),
        _ => 0.0,
    }
}

/// Quaternion nghỉ (phần vectơ đúng bằng 0; w = ±1).
fn la_dong_nhat(q: Quat) -> bool {
    q.x == 0.0 && q.y == 0.0 && q.z == 0.0
}

/// xoay_gốc ∘ lũy_thừa(xoay_lớp, w), f64, chuẩn hoá rồi ép f32.
fn cong_xoay(g: Quat, l: Quat, w: f64) -> Quat {
    let ql = l.as_dquat();
    let qw = if w == 1.0 { ql } else { luy_thua(ql, w) };
    (g.as_dquat() * qw).normalize().as_quat()
}

/// q^w theo trục–góc (chọn bán cầu w ≥ 0 → đường ngắn). 0 ≤ w ≤ 1 trùng slerp(đồng nhất, q, w).
pub fn luy_thua(q: Q, w: f64) -> Q {
    let q = if q.w < 0.0 { -q } else { q };
    let v = DVec3::new(q.x, q.y, q.z);
    let s = v.length();
    if !(s > 1e-300) {
        return Q::IDENTITY;
    }
    let goc = 2.0 * s.atan2(q.w);
    Q::from_axis_angle(v / s, goc * w)
}

/// Nhóm xương cơ bản — một phân hoạch: mỗi xương thuộc ĐÚNG một nhóm (xem `nhom_co_ban`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NhomCoBan {
    /// neck, head, hai mắt, hàm.
    DauCo,
    /// spine, chest, upperChest.
    ThanTren,
    /// hips + hai chân (đùi, cẳng, bàn, ngón chân). Xương gốc không tên VRM (vd "dat") cũng vào đây.
    ThanDuoi,
    /// Vai → bàn tay (không gồm ngón), trái / phải.
    TayTrai, TayPhai,
    /// 15 đốt ngón tay, trái / phải.
    NgonTrai, NgonPhai,
}

impl NhomCoBan {
    pub const TAT_CA: [NhomCoBan; 7] = {
        use NhomCoBan::*;
        [DauCo, ThanTren, ThanDuoi, TayTrai, TayPhai, NgonTrai, NgonPhai]
    };

    /// Nhóm của một xương VRM.
    pub fn cua(t: TenVrm) -> NhomCoBan {
        use TenVrm::*;
        let i = t.chi_so();
        match t {
            Hips => return NhomCoBan::ThanDuoi,
            Spine | Chest | UpperChest => return NhomCoBan::ThanTren,
            Neck | Head | LeftEye | RightEye | Jaw => return NhomCoBan::DauCo,
            _ => {}
        }
        // Khối một bên (23): 0–3 tay, 4–7 chân, 8–22 ngón.
        let trai = i < 9 + 23;
        match (i - 9) % 23 {
            0..=3 => if trai { NhomCoBan::TayTrai } else { NhomCoBan::TayPhai },
            4..=7 => NhomCoBan::ThanDuoi,
            _ => if trai { NhomCoBan::NgonTrai } else { NhomCoBan::NgonPhai },
        }
    }

    /// Các xương VRM thuộc nhóm (theo thứ tự bảng).
    pub fn ten_vrm(self) -> Vec<TenVrm> {
        TenVrm::TAT_CA.into_iter().filter(|t| NhomCoBan::cua(*t) == self).collect()
    }
}

/// Nhóm cơ bản của từng xương: xương VRM theo bảng; xương phụ thừa hưởng nhóm tổ tiên VRM gần nhất;
/// không có tổ tiên VRM → ThanDuoi. O(B) (cha trước con).
pub fn nhom_co_ban(k: &BoKhung) -> Vec<NhomCoBan> {
    let (n, vrm) = (k.so_xuong(), vrm_tung_xuong(k));
    let mut ra: Vec<NhomCoBan> = Vec::with_capacity(n);
    for i in 0..n {
        let theo_cha = k.xuong[i].cha.filter(|&c| c < i).map(|c| ra[c]);
        ra.push(vrm[i].map(NhomCoBan::cua).or(theo_cha).unwrap_or(NhomCoBan::ThanDuoi));
    }
    ra
}

/// Tên VRM của từng xương (None = xương phụ).
fn vrm_tung_xuong(k: &BoKhung) -> Vec<Option<TenVrm>> {
    let mut vrm = vec![None; k.so_xuong()];
    for &(t, i) in &k.ten_vrm {
        if let Some(o) = vrm.get_mut(i) {
            *o = Some(t);
        }
    }
    vrm
}

/// Mặt nạ 1 cho xương thuộc một trong các nhóm cơ bản `nhom`, 0 còn lại.
pub fn mat_na_co_ban(k: &BoKhung, nhom: &[NhomCoBan]) -> Vec<f64> {
    nhom_co_ban(k).into_iter().map(|g| if nhom.contains(&g) { 1.0 } else { 0.0 }).collect()
}

/// Mặt nạ (dài = số xương): 1 cho xương VRM trong `nhom` và xương phụ (không tên VRM) có tổ tiên VRM gần nhất
/// thuộc `nhom`; `co_con` = thêm MỌI con cháu (kể cả xương VRM). Thiếu xương tuỳ chọn → bỏ qua. O(B).
pub fn mat_na_nhom(k: &BoKhung, nhom: &[TenVrm], co_con: bool) -> Vec<f64> {
    let (n, vrm) = (k.so_xuong(), vrm_tung_xuong(k));
    let mut m = vec![0.0; n];
    for i in 0..n {
        let theo_cha = k.xuong[i].cha.filter(|&c| c < i).map_or(0.0, |c| m[c]);
        m[i] = match vrm[i] {
            Some(t) if nhom.contains(&t) => 1.0,
            Some(_) if !co_con => 0.0,
            _ => theo_cha,
        };
    }
    m
}

/// Làm mềm biên: xương cách vùng mặt nạ d bậc cha–con nhận max(m, m_nguồn − d/(so_bac+1)) → giảm dần về 0
/// sau `so_bac` bậc. Một lượt đi lên (con → cha) rồi một lượt đi xuống (cha → con) phủ mọi đường trên cây. O(B).
pub fn lam_mem_bien(k: &BoKhung, mat_na: &[f64], so_bac: usize) -> Vec<f64> {
    let n = k.so_xuong();
    let mut m: Vec<f64> = (0..n).map(|b| he_so_mat_na(mat_na, b)).collect();
    let buoc = 1.0 / (so_bac as f64 + 1.0);
    for i in (0..n).rev() {
        if let Some(c) = k.xuong[i].cha.filter(|&c| c < i) {
            m[c] = m[c].max(m[i] - buoc);
        }
    }
    for i in 0..n {
        if let Some(c) = k.xuong[i].cha.filter(|&c| c < i) {
            m[i] = m[i].max(m[c] - buoc);
        }
    }
    m
}
