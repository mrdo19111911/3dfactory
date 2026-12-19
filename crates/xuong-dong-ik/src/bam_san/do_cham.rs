//! Dò khung chạm của MỘT điểm tì: thấp (≤ mức sàn tham chiếu + `CAO_CHAM`; tham chiếu = điểm thấp nhất của
//! quỹ đạo kẹp vào [SAN, SAN + `CAO_THAM_CHIEU`] — chìm thì vẫn tính từ SAN) VÀ đứng yên so với mặt đất
//! (tốc độ ngang ≤ `TOC_CHAM`), rồi làm sạch (lấp lỗ 1 khung, bỏ mẩu 1 khung) và gom thành khoảng [tu, den]
//! (clip lặp: khoảng vắt qua mối nối có tu > den).

use crate::kieu::{SAN, V3};

/// Cao hơn mức thấp nhất của điểm tì quá ngần này (m) thì không coi là chạm.
pub const CAO_CHAM: f64 = 0.004;
/// Mức sàn tham chiếu của một điểm tì: không thấp hơn SAN, không cao hơn SAN + ngần này (m) — clip lơ lửng
/// ít vẫn dò được, clip chìm không kéo tham chiếu xuống dưới sàn.
pub const CAO_THAM_CHIEU: f64 = 0.03;
/// Tốc độ ngang so với mặt đất (m/s) tối đa của điểm tì đang chạm.
pub const TOC_CHAM: f64 = 0.15;

/// Cờ chạm từng khung. `qd` = quỹ đạo thế giới (dài F), `v_dat` = vận tốc đất (m/khung), `dich` = dịch chu kỳ.
pub(crate) fn co_cham(qd: &[V3], v_dat: V3, lap: bool, dich: V3, fps: f64) -> Vec<bool> {
    let n = qd.len();
    if n == 0 {
        return Vec::new();
    }
    let day = qd.iter().map(|p| p.y).fold(f64::INFINITY, f64::min).clamp(SAN, SAN + CAO_THAM_CHIEU);
    // Vị trí trong hệ mặt đất tại khung g (cho phép g ngoài [0, n) khi lặp).
    let q = |g: isize| {
        let vong = g.div_euclid(n as isize);
        qd[g.rem_euclid(n as isize) as usize] + dich * vong as f64 + v_dat * g as f64
    };
    let toc_max = TOC_CHAM / fps.max(1e-9);
    (0..n as isize)
        .map(|g| {
            let (a, b) = if lap && n >= 3 {
                (g - 1, g + 1)
            } else {
                ((g - 1).max(0), (g + 1).min(n as isize - 1))
            };
            let d = q(b) - q(a);
            let toc = if b > a { (d.x * d.x + d.z * d.z).sqrt() / (b - a) as f64 } else { 0.0 };
            qd[g as usize].y <= day + CAO_CHAM && toc <= toc_max
        })
        .collect()
}

/// Lấp lỗ đúng 1 khung giữa hai khung chạm, bỏ mẩu chạm đúng 1 khung (khi clip ≥ 3 khung). Lặp → xét vòng.
fn lam_sach(co: &[bool], lap: bool) -> Vec<bool> {
    let n = co.len();
    if n < 3 {
        return co.to_vec();
    }
    let lay = |v: &[bool], i: isize| -> bool {
        if lap {
            v[i.rem_euclid(n as isize) as usize]
        } else if i < 0 || i >= n as isize {
            v[i.clamp(0, n as isize - 1) as usize]
        } else {
            v[i as usize]
        }
    };
    let lap_lo: Vec<bool> = (0..n as isize).map(|i| lay(co, i) || (lay(co, i - 1) && lay(co, i + 1))).collect();
    (0..n as isize).map(|i| lay(&lap_lo, i) && (lay(&lap_lo, i - 1) || lay(&lap_lo, i + 1))).collect()
}

/// Gom cờ chạm thành khoảng [tu, den]. Clip lặp: mẩu chạm ở đầu và cuối (không phủ cả clip) nối thành một
/// khoảng vắt qua mối (tu > den).
pub(crate) fn thanh_khoang(co: &[bool], lap: bool) -> Vec<(usize, usize)> {
    let co = lam_sach(co, lap);
    let mut ds: Vec<(usize, usize)> = Vec::new();
    let mut tu = None;
    for (i, &c) in co.iter().enumerate() {
        match (c, tu) {
            (true, None) => tu = Some(i),
            (false, Some(t)) => {
                ds.push((t, i - 1));
                tu = None;
            }
            _ => {}
        }
    }
    if let Some(t) = tu {
        ds.push((t, co.len() - 1));
    }
    let n = co.len();
    if lap && ds.len() >= 2 && ds[0].0 == 0 && ds[ds.len() - 1].1 == n - 1 {
        let dau = ds.remove(0);
        if let Some(cuoi) = ds.last_mut() {
            cuoi.1 = dau.1;
        }
    }
    ds
}
