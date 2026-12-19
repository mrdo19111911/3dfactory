//! Liếc nhỏ (saccade nhỏ quanh điểm nhìn, MAT-8.1) — hàm thuần theo (t, seed), không trạng thái, không cấp phát.
//! Kiểu "sóng vuông" của mắt người khi nhìn chăm chú: lần liếc chẵn đưa mắt RỜI điểm nhìn một góc 0,5–2° theo
//! phương ngẫu nhiên, lần lẻ kéo VỀ đúng điểm nhìn ⇒ MỌI bước nhảy dài đúng biên độ đã rút (0,5–2°) và độ lệch
//! khỏi điểm nhìn không bao giờ quá 2° (không trôi dạt). Thời điểm: lần k bắt đầu ở k·chu_ky + u·lech_thoi ⇒
//! khoảng cách 0,34–0,94 s (mặc định), tức 1–3 lần trong mọi cửa sổ 1 s. Chuyển trơn (smoothstep) ~22–25 ms.

use crate::kieu::{bam01, GocMat, ThamSoLiec};

/// Một lần liếc: bắt đầu (s), từ góc → tới góc (độ), thời gian chuyển (s).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LanLiec { pub bat_dau: f64, pub tu: GocMat, pub den: GocMat, pub thoi_gian: f32 }

impl LanLiec {
    /// Biên độ bước nhảy (độ).
    pub fn bien_do(&self) -> f32 {
        (self.den.ngang - self.tu.ngang).hypot(self.den.doc - self.tu.doc)
    }
}

/// Độ lệch khỏi điểm nhìn SAU lần liếc `k` (độ): k chẵn = rời (0,5–2°), k lẻ = về 0.
fn lech_sau(k: i64, seed: u64, ts: &ThamSoLiec) -> GocMat {
    if k.rem_euclid(2) == 1 {
        return GocMat::default();
    }
    let goc = std::f32::consts::TAU * bam01(seed, 4 * k);
    let m = ts.bien_do_min + (ts.bien_do_max - ts.bien_do_min) * bam01(seed, 4 * k + 1);
    GocMat { ngang: m * goc.cos(), doc: m * goc.sin() }
}

/// Thời điểm bắt đầu lần liếc `k` (s).
pub fn bat_dau_liec(k: i64, seed: u64, ts: &ThamSoLiec) -> f64 {
    k as f64 * ts.chu_ky as f64 + bam01(seed, 4 * k + 2) as f64 * ts.lech_thoi as f64
}

/// Lần liếc thứ `k`.
pub fn lan_liec(k: i64, seed: u64, ts: &ThamSoLiec) -> LanLiec {
    let (tu, den) = (lech_sau(k - 1, seed, ts), lech_sau(k, seed, ts));
    let bien_do = (den.ngang - tu.ngang).hypot(den.doc - tu.doc);
    LanLiec { bat_dau: bat_dau_liec(k, seed, ts), tu, den, thoi_gian: ts.t_co_ban + ts.t_moi_do * bien_do }
}

/// Chỉ số lần liếc gần nhất đã bắt đầu tại `t`.
pub fn lan_hien_tai(t: f32, seed: u64, ts: &ThamSoLiec) -> i64 {
    let t = t as f64;
    let k = (t / ts.chu_ky as f64).floor() as i64;
    if t < bat_dau_liec(k, seed, ts) { k - 1 } else { k }
}

/// Độ lệch liếc (độ) tại `t` — cộng vào góc nhìn (`nhin_theo_dau(.., lech, ..)`) trước khi kẹp.
pub fn liec_ts(t: f32, seed: u64, ts: &ThamSoLiec) -> GocMat {
    let ts = &ts.chuan_hoa();
    if !(ts.chu_ky > 0.0) || !t.is_finite() {
        return GocMat::default();
    }
    let l = lan_liec(lan_hien_tai(t, seed, ts), seed, ts);
    let x = (((t as f64 - l.bat_dau) / l.thoi_gian.max(1e-6) as f64) as f32).clamp(0.0, 1.0);
    if x >= 1.0 {
        return l.den;
    }
    let s = x * x * (3.0 - 2.0 * x);
    GocMat { ngang: l.tu.ngang + (l.den.ngang - l.tu.ngang) * s, doc: l.tu.doc + (l.den.doc - l.tu.doc) * s }
}

/// (ngang, dọc) độ tại thời điểm `t`, thông số mặc định.
pub fn liec(t: f32, seed: u64) -> (f32, f32) {
    let g = liec_ts(t, seed, &ThamSoLiec::MAC_DINH);
    (g.ngang, g.doc)
}

#[cfg(test)]
mod thu {
    use super::*;

    const FPS: f64 = 60.0;

    /// Các lần liếc đo từ tín hiệu 60 fps: (khung bắt đầu, biên độ = khoảng cách hai mức đứng yên).
    fn do_tin_hieu(seed: u64, so: usize) -> Vec<(usize, f32)> {
        let v: Vec<(f32, f32)> = (0..so).map(|f| liec((f as f64 / FPS) as f32, seed)).collect();
        let (mut kq, mut dau) = (Vec::new(), None);
        for f in 1..so {
            let doi = v[f] != v[f - 1];
            match (doi, dau) {
                (true, None) => dau = Some(f - 1),
                (false, Some(d)) => {
                    let (a, b) = (v[d], v[f - 1]);
                    kq.push((d, (b.0 - a.0).hypot(b.1 - a.1)));
                    dau = None;
                }
                _ => {}
            }
        }
        kq
    }

    #[test]
    fn bien_do_va_tan_so_tren_10_phut() {
        for seed in [1u64, 9, 42, 0xDEAD_BEEF] {
            let lan = do_tin_hieu(seed, 36_000);
            let (bmin, bmax) = lan.iter().fold((f32::MAX, 0.0f32), |(a, b), x| (a.min(x.1), b.max(x.1)));
            let mut cua = [0usize; 600];
            lan.iter().for_each(|&(f, _)| cua[f / 60] += 1);
            let (cmin, cmax) = (cua.iter().min().copied().unwrap_or(0), cua.iter().max().copied().unwrap_or(0));
            eprintln!("seed {seed}: {} lần/600 s = {:.3} lần/s; biên độ {bmin:.3}–{bmax:.3}°; mỗi cửa sổ 1 s: {cmin}–{cmax} lần", lan.len(), lan.len() as f64 / 600.0);
            assert!(bmin >= 0.5 - 1e-4 && bmax <= 2.0 + 1e-4);
            assert!(cmin >= 1 && cmax <= 3);
        }
    }

    #[test]
    fn min_lon_hon_max_van_duoi_tran() {
        let ts = ThamSoLiec { bien_do_min: 3.0, bien_do_max: 1.0, ..ThamSoLiec::MAC_DINH };
        assert!((0..3000).all(|f| { let g = liec_ts(f as f32 / 60.0, 5, &ts); g.ngang.hypot(g.doc) <= 3.0 + 1e-4 }));
        let xau = ThamSoLiec { chu_ky: f32::NAN, ..ThamSoLiec::MAC_DINH };
        assert!(liec_ts(1.0, 5, &xau).ngang.is_finite());
    }

    #[test]
    fn lech_toi_da_2_do_va_tat_dinh() {
        let ts = ThamSoLiec::MAC_DINH;
        for k in -50..5000 {
            let l = lan_liec(k, 7, &ts);
            assert!((0.5 - 1e-4..=2.0 + 1e-4).contains(&l.bien_do()), "k {k}: {}", l.bien_do());
            let kc = bat_dau_liec(k + 1, 7, &ts) - l.bat_dau;
            assert!((0.34 - 1e-6..=0.94 + 1e-6).contains(&kc) && (l.thoi_gian as f64) < kc);
        }
        let a: Vec<u64> = (0..6000).map(|f| { let (x, y) = liec(f as f32 / 60.0, 3); (x.to_bits() as u64) << 32 | y.to_bits() as u64 }).collect();
        let b: Vec<u64> = (0..6000).rev().map(|f| { let (x, y) = liec(f as f32 / 60.0, 3); (x.to_bits() as u64) << 32 | y.to_bits() as u64 }).collect();
        assert!(a.iter().eq(b.iter().rev()), "không phụ thuộc thứ tự lấy mẫu");
        assert_ne!(liec(12.3, 3), liec(12.3, 4));
        assert!((0..6000).all(|f| { let (x, y) = liec(f as f32 / 60.0, 3); x.hypot(y) <= 2.0 + 1e-4 }));
    }
}
