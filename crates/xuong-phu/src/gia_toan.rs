//! Toán f64 dùng chung cho dữ liệu giả, viết theo ĐÚNG thứ tự phép tính của numpy để lệch bản Python chỉ cỡ
//! vài ulp. Các hàm ở đây làm trong HỆ PYTHON (z lên, mặt −y); `doi_truc_*` đổi sang glTF ((x, y, z) → (x, z, −y)).
//! Riêng tư trong crate (không dùng `xuong_kieu::toan::khung_tu_dau_duoi` vì lõi còn `todo!`).

use glam::{DMat4, DVec3, DVec4};

/// `np.linspace(a, b, n, endpoint)`: y_i = i·bước + a; endpoint → phần tử cuối gán đúng `b`.
pub fn linspace(a: f64, b: f64, n: usize, endpoint: bool) -> Vec<f64> {
    let chia = if endpoint { n.saturating_sub(1) } else { n };
    if chia == 0 {
        return vec![a; n];
    }
    let buoc = (b - a) / chia as f64;
    let mut v: Vec<f64> = (0..n).map(|i| i as f64 * buoc + a).collect();
    if endpoint && n > 1 {
        v[n - 1] = b;
    }
    v
}

/// `np.clip(x, lo, hi)` = minimum(maximum(x, lo), hi).
pub fn kep(x: f64, lo: f64, hi: f64) -> f64 {
    x.max(lo).min(hi)
}

/// Smoothstep trên bề rộng `rong` quanh `tam` (như `_tron` của Python): 0 trước khớp → 1 sau khớp.
pub fn tron(s: f64, tam: f64, rong: f64) -> f64 {
    let u = kep((s - tam) / rong + 0.5, 0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// `np.linalg.norm` của véc-tơ 3 = sqrt(dot).
pub fn chuan(v: DVec3) -> f64 {
    v.dot(v).sqrt()
}

/// `dong_hoc.khung_xuong_tu_dau_duoi` (HỆ PYTHON): gốc = đầu, Y = đầu→đuôi, Z gần `truc_phu` nhất, X = Y × Z.
/// Python mặc định `truc_phu = (0, −1, 0)` (= `TRUC_PHU_PY`). Độ dài 0 → None.
pub fn khung_dau_duoi(dau: DVec3, duoi: DVec3, truc_phu: DVec3) -> Option<DMat4> {
    let y = duoi - dau;
    let n = chuan(y);
    if n < 1e-9 {
        return None;
    }
    let y = y / n;
    let mut z = truc_phu - truc_phu.dot(y) * y;
    if chuan(z) < 1e-6 {
        let khac = if y.x.abs() < 0.9 { DVec3::X } else { DVec3::Z };
        z = khac - khac.dot(y) * y;
    }
    let z = z / chuan(z);
    let x = y.cross(z);
    Some(DMat4::from_cols(x.extend(0.0), y.extend(0.0), z.extend(0.0), DVec4::new(dau.x, dau.y, dau.z, 1.0)))
}

/// Trục phụ mặc định của Python.
pub const TRUC_PHU_PY: DVec3 = DVec3::new(0.0, -1.0, 0.0);

/// Điểm/hướng hệ Python → glTF: (x, y, z) → (x, z, −y). Chính xác (chỉ hoán vị và đổi dấu).
pub fn doi_truc_diem(p: DVec3) -> DVec3 {
    DVec3::new(p.x, p.z, -p.y)
}

/// Ma trận thế giới của xương: C4 · M (đổi trục từng cột, hệ cục bộ xương giữ nguyên).
pub fn doi_truc_ma_tran(m: DMat4) -> DMat4 {
    let c = |v: DVec4| DVec4::new(v.x, v.z, -v.y, v.w);
    DMat4::from_cols(c(m.x_axis), c(m.y_axis), c(m.z_axis), c(m.w_axis))
}

/// Tam giác của ống `so_tang` tầng × `so_vong` đỉnh/vòng (như Python), cộng `lech` vào chỉ số.
pub fn tam_ong(so_vong: usize, so_tang: usize, lech: usize) -> Vec<[u32; 3]> {
    let mut tam = Vec::with_capacity(2 * so_vong * so_tang.saturating_sub(1));
    for t in 0..so_tang.saturating_sub(1) {
        for v in 0..so_vong {
            let (a, b) = (t * so_vong + v + lech, t * so_vong + (v + 1) % so_vong + lech);
            let n = so_vong;
            tam.push([a as u32, b as u32, (a + n) as u32]);
            tam.push([b as u32, (b + n) as u32, (a + n) as u32]);
        }
    }
    tam
}

/// `_da_chuoi`: (K+1) trọng số của chuỗi xương nối qua K khớp từ độ "đã qua" `u` (K): w_k = d_k · (1 − d_{k+1}),
/// với d = [1, u…, 0].
pub fn da_chuoi(u: &[f64]) -> Vec<f64> {
    let mut d = Vec::with_capacity(u.len() + 2);
    d.push(1.0);
    d.extend_from_slice(u);
    d.push(0.0);
    d.windows(2).map(|c| c[0] * (1.0 - c[1])).collect()
}

/// Chia hàng cho tổng (thứ tự cộng như reduce của numpy: a0 + (((a1 + a2) + a3) …)).
pub fn chia_tong(w: &mut [f64]) {
    if w.is_empty() {
        return;
    }
    let mut r = 0.0;
    for x in &w[1..] {
        r += *x;
    }
    let tong = w[0] + r;
    for x in w.iter_mut() {
        *x /= tong;
    }
}
