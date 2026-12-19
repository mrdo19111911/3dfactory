//! Tuỳ chọn `goi_tru`: hông nhún thêm theo pha để gối chân trụ duỗi gần thẳng (1°–6° ở u ∈ [0,10; 0,30]).
//! Tắt = y bản Python. Chạy SAU `ha_hong`, TRƯỚC `dat_chan`.
//!
//! Bản Python (tắt) để gối trụ 15°–23° trong cửa sổ (hông hạ cố định + nhún). Ở đây cộng thêm độ nâng hông
//! y(t) = Σ_{m=0..2} a_m·cos(4πm t) + b_m·sin(4πm t) — chu kỳ ½ nên lặp kín và hai chân như nhau (đối xứng), trơn.
//! Hệ số tìm bằng bình phương tối thiểu: trong cửa sổ trụ, y = độ nâng để gối = `GOI_DICH`; ở MỌI khung có chân chạm,
//! y ≤ độ nâng làm gối chân đó = `GOI_MIN` (vượt thì IK duỗi thẳng, cổ chân hụt đích → trượt) — ràng buộc bị vi phạm
//! được thêm làm phương trình nặng rồi giải lại (≤ 30 vòng). Phạt nhẹ hài bậc cao (∝ m⁴) để giữ gia tốc hông thấp.

use std::f64::consts::PI;

use super::chan::{pha_ben, TI_LE_CHAM, TI_LE_DAP_GOT};
use crate::kieu::{bat, dat_tinh_tien_tg, dau_nghi, the_gioi_d, theo_ben, BanChan, Ben, BoKhung, ChuyenDong, LoiDong, TenVrm, LEN, V3};

/// Góc gối tuyệt đối đích ở giữa pha trụ, và nhỏ nhất cho phép ở mọi khung chạm (rad).
pub const GOI_DICH: f64 = 3.5 * PI / 180.0;
pub const GOI_MIN: f64 = 1.0 * PI / 180.0;
/// Cửa sổ pha trụ (pha chân u) được đo/đặt gối.
pub const CUA_SO: (f64, f64) = (0.10, 0.30);

/// Hàm cơ sở φ(t) (5 hệ số).
fn co_so(t: f64) -> [f64; 5] {
    let (a, b) = (4.0 * PI * t, 8.0 * PI * t);
    [1.0, a.cos(), a.sin(), b.cos(), b.sin()]
}

/// Độ nâng hông (m) để khoảng háng → cổ chân bằng khoảng ứng với gối `goc` (hai đoạn l1, l2); `v` = háng − đích.
fn nang_toi(v: V3, l1: f64, l2: f64, goc: f64) -> f64 {
    let d2 = l1 * l1 + l2 * l2 + 2.0 * l1 * l2 * goc.cos();
    let ngang2 = v.x * v.x + v.z * v.z;
    (d2 - ngang2).max(0.0).sqrt() - v.y
}

/// Giải hệ 5×5 (khử Gauss chọn trụ). Suy biến → None.
fn giai(mut a: [[f64; 5]; 5], mut b: [f64; 5]) -> Option<[f64; 5]> {
    for c in 0..5 {
        let p = (c..5).max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs()))?;
        if !(a[p][c].abs() > 1e-15) {
            return None;
        }
        a.swap(c, p);
        b.swap(c, p);
        for r in c + 1..5 {
            let h = a[r][c] / a[c][c];
            for j in c..5 {
                a[r][j] -= h * a[c][j];
            }
            b[r] -= h * b[c];
        }
    }
    let mut x = [0.0; 5];
    for c in (0..5).rev() {
        x[c] = (b[c] - (c + 1..5).map(|j| a[c][j] * x[j]).sum::<f64>()) / a[c][c];
    }
    Some(x)
}

/// Bình phương tối thiểu có trọng số trên các (t, giá trị, trọng số), phạt ∝ m⁴ cho hài bậc m.
fn khop(ds: &[(f64, f64, f64)]) -> Option<[f64; 5]> {
    let (mut a, mut b) = ([[0.0; 5]; 5], [0.0; 5]);
    for &(t, y, w) in ds {
        let p = co_so(t);
        for i in 0..5 {
            b[i] += w * p[i] * y;
            for j in 0..5 {
                a[i][j] += w * p[i] * p[j];
            }
        }
    }
    for (i, m) in [(1, 1.0), (2, 1.0), (3, 16.0), (4, 16.0)] {
        a[i][i] += 1e-3 * m;
    }
    giai(a, b)
}

/// Chỉnh tịnh tiến hông theo pha `t[f]` dựa trên đích chân `dich`. Biên độ nâng lớn nhất (m) ghi vào meta
/// `goi_tru_nang`. Không giải được (suy biến / NaN) → `ThamSoSai`.
pub fn goi_tru(k: &BoKhung, cd: &mut ChuyenDong, dich: &[(Ben, BanChan)], t: &[f64]) -> Result<(), LoiDong> {
    if t.len() != cd.so_khung || dich.iter().any(|(_, d)| d.co_chan.len() != cd.so_khung) {
        return Err(LoiDong::ThamSoSai("goi_tru: số pha / đích ≠ số khung".into()));
    }
    let h = bat(k, TenVrm::Hips)?;
    let (mut muc_tieu, mut tran) = (Vec::new(), vec![f64::INFINITY; t.len()]);
    for (ben, d) in dich {
        let b = |x: TenVrm| bat(k, theo_ben(*ben, x));
        let (iu, il, i_f) = (b(TenVrm::LeftUpperLeg)?, b(TenVrm::LeftLowerLeg)?, b(TenVrm::LeftFoot)?);
        let (l1, l2) = ((dau_nghi(k, il) - dau_nghi(k, iu)).length(), (dau_nghi(k, i_f) - dau_nghi(k, il)).length());
        for (f, &tf) in t.iter().enumerate() {
            let u = pha_ben(*ben, tf).rem_euclid(1.0);
            if !(u >= 1.0 - TI_LE_DAP_GOT || u < TI_LE_CHAM) {
                continue;
            }
            let v = the_gioi_d(k, cd, f)[iu].w_axis.truncate() - d.co_chan[f];
            if u >= CUA_SO.0 - 0.02 && u <= CUA_SO.1 + 0.02 {
                muc_tieu.push((tf, nang_toi(v, l1, l2, GOI_DICH), 1.0));
            }
            tran[f] = tran[f].min(nang_toi(v, l1, l2, GOI_MIN));
        }
    }
    let mut ds = muc_tieu.clone();
    let mut c = khop(&ds).ok_or_else(|| LoiDong::ThamSoSai("goi_tru: hệ suy biến".into()))?;
    for _ in 0..30 {
        let vuot: Vec<(f64, f64, f64)> = t
            .iter()
            .zip(&tran)
            .filter(|(&tf, &m)| co_so(tf).iter().zip(&c).map(|(p, x)| p * x).sum::<f64>() > m - 2e-4)
            .map(|(&tf, &m)| (tf, m - 3e-4, 30.0))
            .collect();
        if vuot.is_empty() {
            break;
        }
        ds.extend(vuot);
        c = khop(&ds).ok_or_else(|| LoiDong::ThamSoSai("goi_tru: hệ suy biến".into()))?;
    }
    if !c.iter().all(|x| x.is_finite()) {
        return Err(LoiDong::ThamSoSai("goi_tru: đích/khung có NaN".into()));
    }
    let mut lon: f64 = 0.0;
    for (f, &tf) in t.iter().enumerate() {
        let y: f64 = co_so(tf).iter().zip(&c).map(|(p, x)| p * x).sum();
        lon = lon.max(y.abs());
        dat_tinh_tien_tg(k, cd, f, h, y * LEN);
    }
    cd.meta.insert("goi_tru_nang".into(), format!("{lon:?}"));
    Ok(())
}
