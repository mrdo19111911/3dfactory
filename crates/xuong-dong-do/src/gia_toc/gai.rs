//! Chỉ số GAI (tách từ `gia_toc`; thuật toán và doc đầu file xem `gia_toc`): mẫu cửa, điểm gai một chuỗi, cặp cứng, `chi_so_gai`.

use super::{CUA, CUNG_M, HE_SO_NHAM, HE_SO_TRUNG_VI, SAN_GAI_M, SO_LANG_GIENG};
use crate::kieu::V3;
use glam::{DMat4, DVec4};

/// Mẫu cửa khi f ở vị trí `vt` (0..CUA): lệch 6 khung còn lại, trọng số dự đoán, ma trận phần dư (I − H), γ.
struct MauCua {
    lech: [isize; 6],
    w: [f64; 6],
    r: [[f64; 6]; 6],
    e_t4: f64,
    rho_t4: f64,
}

fn mau_cua(vt: usize) -> MauCua {
    let lech: [isize; 6] = std::array::from_fn(|j| if j < vt { j as isize - vt as isize } else { j as isize + 1 - vt as isize });
    let x: [DVec4; 6] = std::array::from_fn(|j| {
        let t = lech[j] as f64;
        DVec4::new(1.0, t, t * t, t * t * t)
    });
    let a = x.iter().fold(DMat4::ZERO, |m, v| m + DMat4::from_cols(*v * v.x, *v * v.y, *v * v.z, *v * v.w));
    let ai = a.inverse();
    let w = std::array::from_fn(|j| (ai * x[j]).x);
    let r = std::array::from_fn(|i| std::array::from_fn(|j| (i == j) as u8 as f64 - x[i].dot(ai * x[j])));
    let mut m = MauCua { lech, w, r, e_t4: 0.0, rho_t4: 0.0 };
    let y: [f64; 6] = std::array::from_fn(|j| (lech[j] as f64).powi(4));
    m.e_t4 = (0..6).map(|j| m.w[j] * y[j]).sum::<f64>().abs();
    m.rho_t4 = ((0..6).map(|i| (0..6).map(|j| m.r[i][j] * y[j]).sum::<f64>().powi(2)).sum::<f64>() / 2.0).sqrt();
    m
}

/// "Trung vị sạch": phần tử hạng (n − `CUA`)/2 của `v` (đổi thứ tự `v`) — trung vị của n khung sau khi bỏ `CUA`
/// khung lớn nhất (một gai làm bẩn e của chính nó và 6 khung quanh), để clip ngắn vẫn không bị một gai kéo thang lên.
fn trung_vi(v: &mut [f64]) -> f64 {
    if v.len() < CUA {
        return 0.0;
    }
    let k = (v.len() - CUA) / 2;
    *v.select_nth_unstable_by(k, |x, y| x.total_cmp(y)).1
}

/// Bộ mẫu cửa cho mọi vị trí của f trong cửa, kèm γ (đã chia cho γ giữa cửa).
struct BoMau {
    mau: Vec<MauCua>,
    gamma: Vec<f64>,
}

fn bo_mau() -> BoMau {
    let mau: Vec<MauCua> = (0..CUA).map(mau_cua).collect();
    let giua = mau[CUA / 2].e_t4 / mau[CUA / 2].rho_t4;
    let gamma = mau.iter().map(|m| m.e_t4 / m.rho_t4 / giua).collect();
    BoMau { mau, gamma }
}

/// Điểm gai lớn nhất của MỘT chuỗi `c` (n ≥ `CUA` khung, mét); lặp: lấy vòng, mỗi vòng cộng `dich`.
fn gai_chuoi(c: &[V3], lap: bool, dich: V3, bm: &BoMau, e: &mut [f64], th: &mut [f64], tam: &mut [f64]) -> f64 {
    let n = c.len();
    let at = |f: isize| c[f.rem_euclid(n as isize) as usize] + dich * f.div_euclid(n as isize) as f64;
    for f in 0..n {
        let vt = if lap { CUA / 2 } else { f - f.saturating_sub(CUA / 2).min(n - CUA) };
        let m = &bm.mau[vt];
        // Trừ c[f] trước cho đỡ triệt tiêu số lớn (đa thức có hằng số nên kết quả không đổi).
        let y: [V3; 6] = std::array::from_fn(|j| at(f as isize + m.lech[j]) - c[f]);
        e[f] = (0..6).map(|j| y[j] * m.w[j]).sum::<V3>().length();
        // Gãy vận tốc (góc) ở một phía: ngoại suy bậc hai từ phía kia khớp c[f] ⇒ không phải gai. Lấy min.
        let fi = f as isize;
        let trong = |x: isize| lap || (0..n as isize).contains(&x);
        for s in [-1isize, 1] {
            if trong(fi + 3 * s) {
                let ng = at(fi + s) * 3.0 - at(fi + 2 * s) * 3.0 + at(fi + 3 * s) - c[f];
                e[f] = e[f].min(ng.length());
            }
        }
        let rho2: f64 = (0..6).map(|i| (0..6).map(|j| y[j] * m.r[i][j]).sum::<V3>().length_squared()).sum();
        th[f] = HE_SO_NHAM * bm.gamma[vt] * (rho2 / 2.0).sqrt();
    }
    tam.copy_from_slice(e);
    let nen = (HE_SO_TRUNG_VI * trung_vi(tam)).max(SAN_GAI_M);
    (0..n).map(|f| e[f] / th[f].max(nen)).fold(0.0, f64::max)
}

/// Cặp điểm CỨNG (j < k): k thuộc `SO_LANG_GIENG` điểm gần j nhất ở khung 0 và khoảng cách |p_j − p_k| gần như
/// không đổi (lệch tuyệt đối trung vị quanh trung vị < `CUNG_M` — một khung gai không làm hỏng phép thử).
fn cap_cung(p: &[V3], nb: usize, n: usize) -> Vec<(usize, usize)> {
    let mut ra = Vec::new();
    let mut kc = vec![0.0; n];
    for j in 0..nb {
        let mut gan: Vec<(f64, usize)> = (0..nb).filter(|&k| k != j).map(|k| ((p[k] - p[j]).length_squared(), k)).collect();
        let m = SO_LANG_GIENG.min(gan.len());
        if m == 0 {
            continue;
        }
        gan.select_nth_unstable_by(m - 1, |x, y| x.0.total_cmp(&y.0));
        for &(_, k) in &gan[..m] {
            let (a, b) = (j.min(k), j.max(k));
            if ra.contains(&(a, b)) {
                continue;
            }
            kc.iter_mut().enumerate().for_each(|(f, x)| *x = (p[f * nb + a] - p[f * nb + b]).length());
            let giua = *kc.clone().select_nth_unstable_by(n / 2, |x, y| x.total_cmp(y)).1;
            kc.iter_mut().for_each(|x| *x = (*x - giua).abs());
            if *kc.select_nth_unstable_by(n / 2, |x, y| x.total_cmp(y)).1 < CUNG_M {
                ra.push((a, b));
            }
        }
    }
    ra
}

/// Chỉ số gai thuần trên mảng vị trí F·B (mét) — xem doc đầu file. NaN → +∞; dưới `CUA` khung → 0.
/// O(B·F·CUA²) cho vị trí + O(B·`SO_LANG_GIENG`·F·log F) cho cặp cứng.
pub fn chi_so_gai(p: &[V3], so_diem: usize, lap: bool, dich: V3) -> f64 {
    let n = if so_diem == 0 { 0 } else { p.len() / so_diem };
    if p.iter().any(|v| !v.is_finite()) {
        return f64::INFINITY;
    }
    if n < CUA {
        return 0.0;
    }
    let bm = bo_mau();
    let (mut e, mut th, mut tam, mut c) = (vec![0.0; n], vec![0.0; n], vec![0.0; n], vec![V3::ZERO; n]);
    let mut gai: f64 = 0.0;
    for b in 0..so_diem {
        c.iter_mut().enumerate().for_each(|(f, x)| *x = p[f * so_diem + b]);
        gai = gai.max(gai_chuoi(&c, lap, dich, &bm, &mut e, &mut th, &mut tam));
    }
    // Cặp cứng: véc-tơ tương đối (bỏ chuyển động chung của cả nhóm) và độ dài (bất biến với chuyển động đúng).
    for (j, k) in cap_cung(p, so_diem, n) {
        c.iter_mut().enumerate().for_each(|(f, x)| *x = p[f * so_diem + j] - p[f * so_diem + k]);
        gai = gai.max(gai_chuoi(&c, lap, V3::ZERO, &bm, &mut e, &mut th, &mut tam));
        c.iter_mut().for_each(|x| *x = V3::new(x.length(), 0.0, 0.0));
        gai = gai.max(gai_chuoi(&c, lap, V3::ZERO, &bm, &mut e, &mut th, &mut tam));
    }
    gai
}
