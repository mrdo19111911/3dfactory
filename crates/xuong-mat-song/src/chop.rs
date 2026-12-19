//! Chớp tự động — hàm thuần theo thời gian, không trạng thái ẩn.
//! Trục thời gian chia thành ô dài `chu_ky`; mỗi ô có đúng một lần chớp, bắt đầu ở vị trí ngẫu nhiên
//! (xorshift64* tự viết, theo seed + chỉ số ô) sao cho cả lần chớp nằm gọn trong ô. Nhờ vậy khoảng cách
//! trung bình đúng bằng `chu_ky`, khoảng cách lẻ trải từ ~0,15 s đến ~7,85 s, và giá trị tại `t`
//! chỉ phụ thuộc (t, seed) — không phụ thuộc các lần lấy mẫu trước.
//! Chớp khi liếc lớn: người gọi đưa danh sách (thời điểm bắt đầu liếc, biên độ độ); liếc > 20° → chớp
//! bắt đầu đúng lúc liếc (vẫn thuần: không nhớ gì giữa hai lần gọi).

use crate::kieu::{NutArkit, ThamSoChop, TrongNut};

/// Ngưỡng biên độ liếc (độ) gây chớp.
pub const NGUONG_LIEC_CHOP: f32 = 20.0;

/// Số ngẫu nhiên [0, 1) từ (seed, k) bằng xorshift64* (trộn seed với k trước để seed gần nhau vẫn khác).
pub fn xorshift01(seed: u64, k: i64) -> f32 {
    let mut x = seed ^ (k as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03;
    if x == 0 {
        x = 0x2545_F491_4F6C_DD1D;
    }
    for _ in 0..3 {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
    }
    (x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 40) as f32 / (1u64 << 24) as f32
}

/// Dạng một lần chớp: `dt` = giây kể từ lúc bắt đầu. Nhắm trơn (smoothstep) trong `dong`, mở trong `mo`.
pub fn dang_chop(dt: f32, ts: &ThamSoChop) -> f32 {
    let tron = |x: f32| x * x * (3.0 - 2.0 * x);
    if dt <= 0.0 || dt >= ts.dong + ts.mo {
        0.0
    } else if dt < ts.dong {
        tron(dt / ts.dong)
    } else {
        tron(1.0 - (dt - ts.dong) / ts.mo)
    }
}

/// Thời điểm bắt đầu lần chớp của ô `k` (giây).
pub fn bat_dau_chop(k: i64, seed: u64, ts: &ThamSoChop) -> f64 {
    let khe = (ts.chu_ky - ts.dong - ts.mo).max(0.0) as f64;
    k as f64 * ts.chu_ky as f64 + xorshift01(seed, k) as f64 * khe
}

/// Độ nhắm tự động (0..1) tại thời điểm `t` (giây).
pub fn do_nham(t: f32, seed: u64, ts: &ThamSoChop) -> f32 {
    if ts.chu_ky <= 0.0 {
        return 0.0;
    }
    let k = (t as f64 / ts.chu_ky as f64).floor() as i64;
    dang_chop((t as f64 - bat_dau_chop(k, seed, ts)) as f32, ts)
}

/// Độ nhắm do liếc lớn: mỗi (thời điểm bắt đầu liếc, biên độ độ) có biên độ > 20° sinh một lần chớp.
pub fn do_nham_liec(t: f32, lan_liec: &[(f32, f32)], ts: &ThamSoChop) -> f32 {
    lan_liec
        .iter()
        .filter(|(_, goc)| goc.abs() > NGUONG_LIEC_CHOP)
        .map(|&(t0, _)| dang_chop(t - t0, ts))
        .fold(0.0, f32::max)
}

/// Ghi `v` vào eyeBlinkLeft/Right (lấy max với giá trị đang có, kẹp [0, 1]); không đụng núm khác.
fn ghi_hai_mi(v: f32, w: &mut TrongNut) {
    for n in [NutArkit::EyeBlinkLeft, NutArkit::EyeBlinkRight] {
        w[n.chi_so()] = w[n.chi_so()].max(v).clamp(0.0, 1.0);
    }
}

/// Ghi chớp tự động vào eyeBlinkLeft/Right.
pub fn chop(t: f32, seed: u64, w: &mut TrongNut) {
    ghi_hai_mi(do_nham(t, seed, &ThamSoChop::MAC_DINH), w);
}

/// Chớp tự động + chớp khi liếc lớn (`lan_liec`: (thời điểm bắt đầu liếc s, biên độ liếc độ)).
pub fn chop_co_liec(t: f32, seed: u64, lan_liec: &[(f32, f32)], w: &mut TrongNut) {
    let ts = ThamSoChop::MAC_DINH;
    ghi_hai_mi(do_nham(t, seed, &ts).max(do_nham_liec(t, lan_liec, &ts)), w);
}

#[cfg(test)]
mod thu {
    use super::*;

    const FPS: f64 = 60.0;
    const KHUNG_10P: usize = 36_000;

    fn mau(seed: u64, so: usize) -> Vec<f32> {
        (0..so).map(|f| { let mut w = [0.0; 52]; chop((f as f64 / FPS) as f32, seed, &mut w); w[0] }).collect()
    }

    /// Các đoạn liên tiếp v > 0: (khung đầu, khung cuối).
    fn cac_lan(v: &[f32]) -> Vec<(usize, usize)> {
        let mut kq = Vec::new();
        let mut dau = None;
        for (i, &x) in v.iter().enumerate() {
            match (x > 0.0, dau) {
                (true, None) => dau = Some(i),
                (false, Some(d)) => { kq.push((d, i - 1)); dau = None; }
                _ => {}
            }
        }
        kq
    }

    #[test]
    fn trung_bit_va_khong_phu_thuoc_buoc_lay_mau() {
        let a = mau(42, 6000);
        assert_eq!(a.iter().map(|x| x.to_bits()).collect::<Vec<_>>(), mau(42, 6000).iter().map(|x| x.to_bits()).collect::<Vec<_>>());
        // Lấy mẫu ngược chiều, nhảy cóc, rồi lại khung 60 fps: cùng t → cùng bit.
        let ts = ThamSoChop::MAC_DINH;
        for f in (0..6000).rev().step_by(7) {
            assert_eq!(do_nham((f as f64 / FPS) as f32, 42, &ts).to_bits(), a[f].to_bits());
        }
        assert_ne!(a, mau(43, 6000));
    }

    #[test]
    fn khoang_cach_trung_binh_4s_tren_10_phut() {
        for seed in [1u64, 42, 777, 0xDEAD_BEEF] {
            let lan = cac_lan(&mau(seed, KHUNG_10P));
            let kc: Vec<f64> = lan.windows(2).map(|p| (p[1].0 - p[0].0) as f64 / FPS).collect();
            let tb = kc.iter().sum::<f64>() / kc.len() as f64;
            eprintln!("seed {seed}: {} lần chớp, TB {tb:.3} s", lan.len());
            assert!((tb - 4.0).abs() <= 0.5, "seed {seed}: TB {tb}");
        }
    }

    #[test]
    fn dong_60ms_mo_90ms_sai_1_khung() {
        let v = mau(7, KHUNG_10P);
        let lan = cac_lan(&v);
        assert!(lan.len() > 100);
        let mut dem = std::collections::BTreeMap::new();
        for (d, c) in lan {
            let dinh = (d..=c).max_by(|&a, &b| v[a].total_cmp(&v[b])).unwrap();
            assert!(v[dinh] > 0.9, "đỉnh chưa nhắm kín: {}", v[dinh]);
            // Số khung đóng (đến đỉnh) và mở (sau đỉnh) so với 60 ms = 3,6 → 4 khung, 90 ms = 5,4 → 5 khung, ±1.
            let (dong, mo) = ((dinh - d + 1) as i64, (c - dinh) as i64);
            *dem.entry((dong, mo)).or_insert(0) += 1;
            assert!((dong - 4).abs() <= 1, "đóng {dong} khung");
            assert!((mo - 5).abs() <= 1, "mở {mo} khung");
        }
        eprintln!("(khung đóng, khung mở) → số lần: {dem:?}");
    }

    #[test]
    fn liec_lon_thi_chop_liec_nho_thi_khong() {
        let ts = ThamSoChop::MAC_DINH;
        let lan = [(10.0f32, 25.0f32), (20.0, -30.0), (30.0, 15.0)];
        assert!(do_nham_liec(10.06, &lan, &ts) > 0.99);
        assert!(do_nham_liec(20.06, &lan, &ts) > 0.99);
        assert_eq!(do_nham_liec(30.06, &lan, &ts), 0.0);
        let mut w = [0.0; 52];
        chop_co_liec(10.06, 5, &lan, &mut w);
        assert!(w[NutArkit::EyeBlinkLeft.chi_so()] > 0.99 && w[NutArkit::EyeBlinkRight.chi_so()] > 0.99);
    }

    #[test]
    fn hai_mi_trong_0_1_va_khong_dung_num_khac() {
        for f in 0..KHUNG_10P / 4 {
            let mut w = [0.37f32; 52];
            let t = (f as f64 / FPS) as f32;
            chop_co_liec(t, 9, &[(3.0, 40.0)], &mut w);
            let (l, r) = (w[NutArkit::EyeBlinkLeft.chi_so()], w[NutArkit::EyeBlinkRight.chi_so()]);
            assert!((0.0..=1.0).contains(&l) && l == r);
            assert!(w.iter().enumerate().all(|(i, &x)| i == NutArkit::EyeBlinkLeft.chi_so() || i == NutArkit::EyeBlinkRight.chi_so() || x == 0.37));
        }
    }

    #[test]
    fn xorshift_trong_0_1_va_tat_dinh() {
        let a = xorshift01(7, 3);
        assert!((0.0..1.0).contains(&a) && a == xorshift01(7, 3) && a != xorshift01(8, 3));
    }
}
