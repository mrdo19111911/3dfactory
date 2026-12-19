//! NGUON-4.3 — `dung_nghi`: ma trận nghỉ từ đầu/đuôi, luật trục gập 1–4 + chọn dấu Z (hệ Python, f64).
//!
//! Đáp án Python: `bo_xuong/_tu_ncm_khung.py` (`_bo_doc`, `_truc_gap`, `_chon_dau`, `dung_nghi`) và
//! `bo_xuong/dong_hoc.py::khung_xuong_tu_dau_duoi`. Luật (lấy luật đầu tiên áp được), y = (đuôi − đầu)/dài:
//! 1. Khớp gập sẵn: ứng viên y_cha × y_b (nếu |đầu_b − đuôi_cha| < SAT) và y_b × y_con (đúng MỘT con nối tiếp);
//!    lấy ứng viên dài nhất; |n| ≥ SIN_GAP → X = n/|n|.
//! 2. Có cha và ≥ 2 anh em (cùng cha, ≠ b, y_k·y_b ≥ COS_SONG_SONG): X = bỏ_dọc(đầu_gần_nhất − đầu_b).
//! 3. Có cha: X = bỏ_dọc(X_cha) (X_cha = cột 0 của nghi[cha]).   4. Còn lại: không X.
//!
//! bỏ_dọc(v) = v − (v·y)y, chuẩn hoá; |·| ≤ 1e-6 → None (sang luật sau).
//!
//! Z = TRUOC nếu không X, ngược lại chọn_dấu(X × y): t = z·TRUOC; t < −1e-6 hoặc (|t| ≤ 1e-6 và z·LEN < 0) → −z.
//!
//! nghi = khung_tu_dau_duoi(đầu, đuôi, Z) (f64; cột Y = y, cột W = đầu).
//!
//! Phần luật nằm ở `khung_luat::{truc_gap, chon_dau}`. `dung_nghi_chi_tiet` (CỘNG THÊM so với interface) trả
//! thêm luật/x_gap/dấu Z từng xương để so khoá gỡ lỗi của golden.
//!
//! Kiểm: golden `nguon/khung` nghi ≤ 1e-9 (hạ tay 0 và 45°) + 4 ca suy biến; X trái = gương X phải ≤ 1e-6 CHỈ ở
//! hạ tay 0° (ở 45° chính Python lệch ~1e-4 vì hạ tay bằng LBS nguồn không gương tuyệt đối).

use crate::khung_luat::{chon_dau, truc_gap, LuatTruc, TRUOC};
use crate::kieu::{KhungNghi, LoiNguon};
use glam::{DMat4, DVec3, DVec4};

/// Bản f64 của `dong_hoc.khung_xuong_tu_dau_duoi`: Y = hướng đầu→đuôi, Z = truc_phu bỏ phần dọc Y rồi chuẩn
/// hoá (|·| < 1e-6 → dùng (1,0,0) nếu |y.x| < 0,9, không thì (0,0,1)), X = Y × Z, W = đầu. Dài < 1e-9 → lỗi.
pub fn khung_tu_dau_duoi_d(dau: DVec3, duoi: DVec3, truc_phu: DVec3) -> Result<DMat4, LoiNguon> {
    let y = duoi - dau;
    let n = y.length();
    if n.is_nan() || n < 1e-9 {
        return Err(LoiNguon::KhongHoTro(format!("xương có độ dài 0 (đầu {dau}, đuôi {duoi})")));
    }
    let y = y / n;
    let mut z = truc_phu - truc_phu.dot(y) * y;
    if z.length() < 1e-6 {
        // Trục phụ trùng hướng xương → lấy trục khác.
        let khac = if y.x.abs() < 0.9 { DVec3::X } else { DVec3::Z };
        z = khac - khac.dot(y) * y;
    }
    let z = z / z.length();
    Ok(DMat4::from_cols(y.cross(z).extend(0.0), y.extend(0.0), z.extend(0.0), DVec4::new(dau.x, dau.y, dau.z, 1.0)))
}

/// nghi (B,) và dai (B,) từ đầu/đuôi; cần cha đứng trước con.
pub fn dung_nghi(cha: &[Option<usize>], dau: &[DVec3], duoi: &[DVec3]) -> Result<KhungNghi, LoiNguon> {
    dung_nghi_chi_tiet(cha, dau, duoi).map(|(k, _)| k)
}

/// Như `dung_nghi`, trả thêm `LuatTruc` từng xương (luật 1–4, X gập, dấu Z) — để gỡ lỗi và so golden.
pub fn dung_nghi_chi_tiet(
    cha: &[Option<usize>],
    dau: &[DVec3],
    duoi: &[DVec3],
) -> Result<(KhungNghi, Vec<LuatTruc>), LoiNguon> {
    let b_so = cha.len();
    for (vat, n) in [("dung_nghi: dau", dau.len()), ("dung_nghi: duoi", duoi.len())] {
        if n != b_so {
            return Err(LoiNguon::SaiCo { vat: vat.into(), can: b_so, co: n });
        }
    }
    if let Some((b, p)) = cha.iter().enumerate().find_map(|(b, p)| p.filter(|&p| p >= b).map(|p| (b, p))) {
        return Err(LoiNguon::KhongHoTro(format!("dung_nghi cần cha trước con: cha[{b}] = {p}")));
    }
    let dai: Vec<f64> = (0..b_so).map(|b| (duoi[b] - dau[b]).length()).collect();
    let y: Vec<DVec3> = (0..b_so).map(|b| (duoi[b] - dau[b]) / dai[b]).collect();
    let mut nghi: Vec<DMat4> = Vec::with_capacity(b_so);
    let mut luat = Vec::with_capacity(b_so);
    for b in 0..b_so {
        let x_cha = cha[b].map(|p| nghi[p].x_axis.truncate());
        let (l, x) = truc_gap(b, cha, dau, duoi, &y, x_cha);
        let (z, dau_z) = match x {
            None => (TRUOC, 0),
            Some(x) => chon_dau(x.cross(y[b])),
        };
        nghi.push(khung_tu_dau_duoi_d(dau[b], duoi[b], z)?);
        luat.push(LuatTruc { luat: l, x_gap: x, dau_z });
    }
    Ok((KhungNghi { nghi, dai }, luat))
}

#[cfg(test)]
#[path = "khung_truc_vang.rs"]
mod vang;
