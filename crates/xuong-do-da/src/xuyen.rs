//! Tự xuyên: cặp tam giác KHÔNG chung đỉnh cắt nhau; "xuyên thêm" = số cặp mới trừ số cặp lúc nghỉ (HIỆU SỐ).
//! Chuyển từ Python `_sinh_da_do_chi_so.py`: `_doan_cat_tam` (Möller–Trumbore f64, eps 1e-9, |a| > 1e-18),
//! `cap_tu_xuyen` (pha rộng hộp bao gồm biên → loại cặp chung đỉnh → 3 cạnh mỗi bên thử với tam giác kia).
//! Pha rộng ở đây là `bvh::Bvh`; thêm một phép loại sớm "tam giác kia nằm hẳn một phía mặt phẳng" (cách > 1 nm,
//! chỉ khi mặt phẳng tính đủ chính xác) — không đổi kết quả của phép thử Möller–Trumbore.

use crate::bvh::{Bvh, Hop};
use xuong_kieu::kieu::*;

/// Ngưỡng của `_doan_cat_tam` (u, v, u+v, t).
pub const EPS_CAT: f64 = 1e-9;
/// |a| tối thiểu (đoạn song song mặt tam giác → không cắt).
pub const A_MIN: f64 = 1e-18;
/// Lề loại sớm theo mặt phẳng (m).
const LE_MAT_PHANG: f64 = 1e-9;

/// Tích có hướng đúng công thức numpy `np.cross`.
fn cheo(a: DVec3, b: DVec3) -> DVec3 {
    DVec3::new(a.y * b.z - a.z * b.y, a.z * b.x - a.x * b.z, a.x * b.y - a.y * b.x)
}

/// Tích vô hướng cộng trái → phải (như einsum 3 số hạng).
fn cham(a: DVec3, b: DVec3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

/// Đoạn p→q cắt phần trong tam giác `t` (u, v > eps, u+v < 1−eps, t ∈ (eps, 1−eps)), tính f64.
pub fn doan_cat_tam_f64(p: DVec3, q: DVec3, t: [DVec3; 3]) -> bool {
    doan_cat_tam_eps(p, q, t, EPS_CAT)
}

/// Như [`doan_cat_tam_f64`] với ngưỡng `eps` tuỳ chọn (âm = NỚI: bắt cả đoạn gần chạm).
pub fn doan_cat_tam_eps(p: DVec3, q: DVec3, t: [DVec3; 3], eps: f64) -> bool {
    let d = q - p;
    let (e1, e2) = (t[1] - t[0], t[2] - t[0]);
    let h = cheo(d, e2);
    let a = cham(e1, h);
    if !(a.abs() > A_MIN) {
        return false;
    }
    let f = 1.0 / a;
    let s = p - t[0];
    let u = f * cham(s, h);
    let qq = cheo(s, e1);
    let v = f * cham(d, qq);
    let tt = f * cham(e2, qq);
    u > eps && v > eps && u + v < 1.0 - eps && tt > eps && tt < 1.0 - eps
}

/// Bản f32 của [`doan_cat_tam_f64`] (đổi sang f64 rồi tính).
pub fn doan_cat_tam(p: Vec3, q: Vec3, t: [Vec3; 3]) -> bool {
    doan_cat_tam_f64(p.as_dvec3(), q.as_dvec3(), t.map(|x| x.as_dvec3()))
}

/// `b` nằm hẳn một phía mặt phẳng `a` (cách > 1 nm), chỉ xét khi pháp tuyến `a` tính ổn định.
fn mot_phia(a: &[DVec3; 3], b: &[DVec3; 3]) -> bool {
    let (e1, e2) = (a[1] - a[0], a[2] - a[0]);
    let n = cheo(e1, e2);
    let l = n.length();
    if !(l > 1e-6 * e1.length() * e2.length()) {
        return false;
    }
    let m = LE_MAT_PHANG * l;
    let d = b.map(|p| cham(n, p - a[0]));
    (d[0] > m && d[1] > m && d[2] > m) || (d[0] < -m && d[1] < -m && d[2] < -m)
}

/// Hai tam giác cắt nhau: một cạnh của tam giác này xuyên phần trong tam giác kia (như Python, không xét chung đỉnh).
pub fn hai_tam_cat(a: [DVec3; 3], b: [DVec3; 3]) -> bool {
    if mot_phia(&a, &b) || mot_phia(&b, &a) {
        return false;
    }
    (0..3).any(|k| doan_cat_tam_f64(a[k], a[(k + 1) % 3], b)) || (0..3).any(|k| doan_cat_tam_f64(b[k], b[(k + 1) % 3], a))
}

/// Khuôn chung: các cặp (i < j, sắp từ điển) có hộp bao chồng nhau (gồm biên), không chung đỉnh, và `thu(a, b)`
/// đúng trên hai tam giác (toạ độ f64). Pha rộng `bvh::Bvh`.
fn cap_loc<F: Fn([DVec3; 3], [DVec3; 3]) -> bool + Sync>(dinh: &[DVec3], tam: &[[u32; 3]], thu: F) -> Vec<(u32, u32)> {
    let g = |k: usize| tam[k].map(|i| dinh[i as usize]);
    let hop: Vec<(DVec3, DVec3)> = (0..tam.len())
        .map(|k| {
            let p = g(k);
            (p[0].min(p[1]).min(p[2]), p[0].max(p[1]).max(p[2]))
        })
        .collect();
    let bvh = Bvh::dung_tu_hop(hop.iter().map(|&(a, b)| Hop::bao_f64(a, b)).collect());
    bvh.cap_chong_loc(|i, j| {
        let (i, j) = (i as usize, j as usize);
        let (a, b) = (&hop[i], &hop[j]);
        a.0.cmple(b.1).all()
            && a.1.cmpge(b.0).all()
            && !tam[i].iter().any(|v| tam[j].contains(v))
            && thu(g(i), g(j))
    })
}

/// Các cặp (i < j, chỉ số trong `tam`, sắp từ điển) không chung đỉnh mà cắt nhau — tính f64 như Python.
pub fn cap_tu_xuyen_f64(dinh: &[DVec3], tam: &[[u32; 3]]) -> Vec<(u32, u32)> {
    cap_loc(dinh, tam, hai_tam_cat)
}

/// Bản f32: đổi đỉnh sang f64 rồi gọi [`cap_tu_xuyen_f64`].
pub fn cap_tu_xuyen(dinh: &[Vec3], tam: &[[u32; 3]]) -> Vec<(u32, u32)> {
    let d: Vec<DVec3> = dinh.iter().map(|p| p.as_dvec3()).collect();
    cap_tu_xuyen_f64(&d, tam)
}

/// Số cặp tự xuyên ở `dinh_moi` trừ số cặp ở `dinh_nghi` (HIỆU SỐ, không phải hiệu tập), bão hoà 0.
/// Python giữ được số âm; golden DA-0.3 không có ô âm.
pub fn xuyen_them(dinh_nghi: &[Vec3], dinh_moi: &[Vec3], tam: &[[u32; 3]]) -> u32 {
    let c0 = cap_tu_xuyen(dinh_nghi, tam).len();
    let c1 = cap_tu_xuyen(dinh_moi, tam).len();
    c1.saturating_sub(c0) as u32
}

/// Nới phép thử cắt (tỉ lệ toạ độ trọng tâm, không thứ nguyên) khi tìm cặp cắt/gần chạm lúc nghỉ.
pub const NONG_CHAM: f64 = 1e-3;

/// Mặt nạ tam giác (chỉ số trong `tam`) thuộc một cặp không chung đỉnh CẮT HOẶC GẦN CHẠM ở `dinh`: phép thử nới
/// `eps = −NONG_CHAM` (không loại sớm theo mặt phẳng), pha rộng hộp bao gồm biên. Cùng luật Python
/// `_sinh_da_do_nen_thuoc.cap_cham_nghi`.
pub fn tam_cham(dinh: &[Vec3], tam: &[[u32; 3]]) -> Vec<bool> {
    let d: Vec<DVec3> = dinh.iter().map(|p| p.as_dvec3()).collect();
    let e = -NONG_CHAM;
    let cap = cap_loc(&d, tam, |ta, tb| {
        (0..3).any(|k| doan_cat_tam_eps(ta[k], ta[(k + 1) % 3], tb, e)) || (0..3).any(|k| doan_cat_tam_eps(tb[k], tb[(k + 1) % 3], ta, e))
    });
    let mut m = vec![false; tam.len()];
    for (i, j) in cap {
        m[i as usize] = true;
        m[j as usize] = true;
    }
    m
}

/// Xuyên thêm (THƯỚC CỔNG v3, DA-3.15 vòng 3): số cặp tự xuyên ở `dinh_moi` mà CẢ HAI tam giác không thuộc cặp
/// cắt/gần chạm lúc nghỉ ([`tam_cham`]) — bỏ hẳn mắt/răng/lưới chồng sẵn nên không nhạy làm tròn 1e-7 m (bản hiệu số
/// [`xuyen_them`] đổi ±1 ở vùng đầu/cổ). Cùng luật Python `_sinh_da_do_nen_thuoc.xuyen_them`.
pub fn xuyen_them_bo_cham_nghi(dinh_nghi: &[Vec3], dinh_moi: &[Vec3], tam: &[[u32; 3]]) -> u32 {
    let bo = tam_cham(dinh_nghi, tam);
    cap_tu_xuyen(dinh_moi, tam).iter().filter(|&&(i, j)| !bo[i as usize] && !bo[j as usize]).count() as u32
}
