//! Đo lặp kín (T-lap): bước nối khung cuối → khung đầu so với bước liền kề lớn nhất, cho VỊ TRÍ và VẬN TỐC khớp.
//!
//! Định nghĩa (p[f][b] = vị trí thế giới đầu xương b ở khung f, F khung, "bước" khung f = max_b |·|):
//! - vị trí: r_p = |p[0] + d − p[F−1]| / max_{f<F−1} |p[f+1] − p[f]|;
//! - vận tốc (sai phân bậc hai): r_v = max(|p[1] − 2p[0] + p[F−1] − d|, |p[0] + d − 2p[F−1] + p[F−2]|)
//!   / max_{1≤f≤F−2} |p[f+1] − 2p[f] + p[f−1]|;
//! - tỉ số = max(r_p, r_v). PASS khi ≤ 1,5.
//!
//! `d` = dịch chu kỳ: 0 nếu nhân vật tại chỗ. `meta["tai_cho"]` là JSON `false`/`0` ⇒ đi tới: d = TRUOC ·
//! `meta["quang_duong_chu_ky"]` (mét); thiếu khoá đó thì ƯỚC d = phần ngang của (c[F−1] − c[0])·F/(F−1), c = trọng
//! tâm hình học mọi khớp ở mỗi khung (ước lượng yếu, chỉ để không báo FAIL oan). Khung nằm ngoài [0, F) được lấy vòng và cộng/trừ d.
//!
//! Sàn nhiễu `SAN_NHIEU_M` (1 µm, do lưu f32): bước nối ≤ sàn ⇒ coi là kín (0); mẫu số kẹp dưới bằng sàn ⇒ clip
//! đứng yên cho tỉ số 0, không chia cho 0. Dưới 2 khung → 0; dưới 3 khung bỏ phần vận tốc.

use crate::gia_toc::vi_tri_khop;
use crate::kieu::{BoKhung, ChuyenDong, TRUOC, V3};

/// Sàn nhiễu vị trí (mét): sai phân nhỏ hơn coi như 0.
pub const SAN_NHIEU_M: f64 = 1e-6;

/// Đọc meta JSON: `tai_cho` = false/0 ⇒ đi tới. Trả `Some(quãng đường chu kỳ)` (None = không khoá) khi đi tới.
fn meta_di_toi(cd: &ChuyenDong) -> Option<Option<f64>> {
    let tai_cho = cd.meta.get("tai_cho").map(|s| s.trim().trim_matches('"').to_ascii_lowercase());
    let di_toi = matches!(tai_cho.as_deref(), Some("false") | Some("0") | Some("0.0"));
    if !di_toi {
        return None;
    }
    Some(cd.meta.get("quang_duong_chu_ky").and_then(|s| s.trim().trim_matches('"').parse::<f64>().ok()))
}

/// Dịch chu kỳ `d` (mét, thế giới) của clip: 0 khi tại chỗ; xem doc đầu file.
pub fn dich_chu_ky(cd: &ChuyenDong, p: &[V3], so_xuong: usize) -> V3 {
    let f = if so_xuong == 0 { 0 } else { p.len() / so_xuong };
    match meta_di_toi(cd) {
        None => V3::ZERO,
        Some(Some(qd)) if qd.is_finite() => TRUOC * qd,
        Some(_) if f >= 2 => {
            let tam = |k: usize| p[k * so_xuong..(k + 1) * so_xuong].iter().copied().sum::<V3>() / so_xuong as f64;
            // Hai đầu mút, coi bước nối = bước trung bình (hồi quy tuyến tính tệ hơn: dao động trong chu kỳ
            // tạo độ dốc giả). Ước lượng này yếu: bước nối ngang gần như tự khớp — nên ghi quang_duong_chu_ky.
            let v = (tam(f - 1) - tam(0)) * (f as f64 / (f - 1) as f64);
            V3::new(v.x, 0.0, v.z)
        }
        Some(_) => V3::ZERO,
    }
}

/// Vị trí khớp `b` ở khung `f` (có thể ngoài [0, F)): lấy vòng, mỗi vòng cộng/trừ `dich`.
pub fn diem_vong(p: &[V3], so_xuong: usize, f: isize, b: usize, dich: V3) -> V3 {
    let n = (p.len() / so_xuong) as isize;
    let vong = f.div_euclid(n);
    p[f.rem_euclid(n) as usize * so_xuong + b] + dich * vong as f64
}

/// max_b |Σ hệ số·p[f + lệch]| — "bước" một khung của sai phân cho bởi `he_so` (lệch, hệ số).
fn buoc(p: &[V3], so_xuong: usize, f: isize, he_so: &[(isize, f64)], dich: V3) -> f64 {
    (0..so_xuong)
        .map(|b| he_so.iter().map(|&(l, c)| diem_vong(p, so_xuong, f + l, b, dich) * c).sum::<V3>().length())
        .fold(0.0, f64::max)
}

/// Tỉ số bước nối / max bước trong, có sàn nhiễu.
fn ti_so(noi: f64, trong: f64) -> f64 {
    if noi <= SAN_NHIEU_M {
        0.0
    } else {
        noi / trong.max(SAN_NHIEU_M)
    }
}

/// Lõi thuần: (r_p, r_v) cho mảng vị trí F·B (ô f·B + b) và dịch chu kỳ `dich`. Xem doc đầu file.
pub fn ti_so_lap_mang(p: &[V3], so_xuong: usize, dich: V3) -> (f64, f64) {
    if so_xuong == 0 || p.len() < 2 * so_xuong {
        return (0.0, 0.0);
    }
    let n = (p.len() / so_xuong) as isize;
    let bac1: [(isize, f64); 2] = [(1, 1.0), (0, -1.0)];
    let trong_p = (0..n - 1).map(|f| buoc(p, so_xuong, f, &bac1, dich)).fold(0.0, f64::max);
    let r_p = ti_so(buoc(p, so_xuong, n - 1, &bac1, dich), trong_p);
    if n < 3 {
        return (r_p, 0.0);
    }
    let bac2: [(isize, f64); 3] = [(1, 1.0), (0, -2.0), (-1, 1.0)];
    let trong_v = (1..n - 1).map(|f| buoc(p, so_xuong, f, &bac2, dich)).fold(0.0, f64::max);
    let noi_v = buoc(p, so_xuong, 0, &bac2, dich).max(buoc(p, so_xuong, n - 1, &bac2, dich));
    (r_p, ti_so(noi_v, trong_v))
}

/// Tỉ số |bước cuối→đầu| / max |bước liền kề| (lấy max của vị trí và vận tốc). `cd.lap = false` → 0.
pub fn do_lap(k: &BoKhung, cd: &ChuyenDong) -> f64 {
    if !cd.lap || cd.so_khung < 2 {
        return 0.0;
    }
    let p = vi_tri_khop(k, cd);
    let b = k.so_xuong();
    let (r_p, r_v) = ti_so_lap_mang(&p, b, dich_chu_ky(cd, &p, b));
    r_p.max(r_v)
}
