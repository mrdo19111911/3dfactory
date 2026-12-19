//! Tư thế XEN GIỮA để kiểm chéo ngoài mẫu (luật chung, không ghi cứng khớp/tư thế):
//! - `cap_lien_ke`: tư thế b "nối dài" tư thế a nếu cùng tập xương xoay, mỗi xương xoay cùng chiều (cos ≥ 0,95) và
//!   tổng góc của b lớn hơn; tiền nhiệm của b = tư thế a nối dài tới b có tổng góc lớn nhất, không có thì là NGHỈ.
//!   (vd khuỷu 45 ← nghỉ, 70 ← 45, … ; vai 150 ← vai 90; cổ cúi ← nghỉ, cổ ngửa ← nghỉ.)
//! - `tu_the_giua`: nội suy cầu (slerp) độ lệch từng xương giữa tiền nhiệm và b, cùng vùng đo/tên ngưỡng với b.

use crate::kich::{do_lon, log_q};
use xuong_do_da::tu_the_chuan::TuTheChuan;
use xuong_kieu::kieu::{nghi_cuc_bo, NhanVat, Quat, Trs, TuThe};

/// Xương có xoay (|góc| > 1e-3 rad) và vectơ trục·góc (hệ xương) của nó.
fn xoay_cua(t: &TuTheChuan) -> Vec<(usize, [f64; 3])> {
    t.xoay
        .iter()
        .enumerate()
        .filter_map(|(b, q)| {
            let q = q.as_dquat().normalize();
            let v = log_q(if q.w < 0.0 { -q } else { q });
            (do_lon(&v) > 1e-3).then_some((b, v))
        })
        .collect()
}

fn tong_goc(x: &[(usize, [f64; 3])]) -> f64 {
    x.iter().map(|(_, v)| do_lon(v)).sum()
}

/// b nối dài a: cùng tập xương, cùng chiều từng xương, tổng góc lớn hơn.
fn noi_dai(a: &[(usize, [f64; 3])], b: &[(usize, [f64; 3])]) -> bool {
    let cung_chieu = |u: &[f64; 3], v: &[f64; 3]| (u[0] * v[0] + u[1] * v[1] + u[2] * v[2]) >= 0.95 * do_lon(u) * do_lon(v);
    a.len() == b.len()
        && a.iter().zip(b).all(|((i, u), (j, v))| i == j && cung_chieu(u, v))
        && tong_goc(b) > tong_goc(a) + 1e-3
}

/// Mọi cặp (tiền nhiệm, b) của danh sách tư thế; tiền nhiệm None = nghỉ. Tư thế không xoay xương nào bị bỏ.
pub fn cap_lien_ke(ds: &[TuTheChuan]) -> Vec<(Option<usize>, usize)> {
    let x: Vec<_> = ds.iter().map(xoay_cua).collect();
    (0..ds.len())
        .filter(|&j| !x[j].is_empty())
        .map(|j| {
            let truoc = (0..ds.len())
                .filter(|&i| i != j && noi_dai(&x[i], &x[j]))
                .max_by(|&a, &b| tong_goc(&x[a]).total_cmp(&tong_goc(&x[b])));
            (truoc, j)
        })
        .collect()
}

/// Tư thế ở phân số `f` từ `a` (None = nghỉ) tới `b`: slerp độ lệch từng xương; vùng đo, tên (ngưỡng) như `b`.
pub fn tu_the_giua(nv: &NhanVat, a: Option<&TuTheChuan>, b: &TuTheChuan, f: f32) -> TuTheChuan {
    let xoay: Vec<Quat> = b
        .xoay
        .iter()
        .enumerate()
        .map(|(i, &qb)| a.and_then(|a| a.xoay.get(i).copied()).unwrap_or(Quat::IDENTITY).slerp(qb, f).normalize())
        .collect();
    let cuc_bo = nghi_cuc_bo(&nv.khung).into_iter().zip(&xoay).map(|(g, q)| Trs { r: (g.r * *q).normalize(), ..g }).collect();
    TuTheChuan {
        ten: b.ten.clone(),
        tu_the: TuThe { cuc_bo, hinh: b.tu_the.hinh.clone() },
        xoay,
        ghi: Vec::new(),
        vung: b.vung.clone(),
        doi_xung: b.doi_xung && a.is_none_or(|a| a.doi_xung),
    }
}
