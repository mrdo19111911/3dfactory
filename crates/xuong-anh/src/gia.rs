//! Ảnh giả tất định để chạy và test crate độc lập.

use xuong_kieu::vat_lieu::AnhRgba8;

/// Bàn cờ hai màu (trắng/xám đậm), ô vuông cạnh `o` điểm (o ≥ 1), alpha 255.
pub fn ban_co(rong: u32, cao: u32, o: u32) -> AnhRgba8 {
    let o = o.max(1);
    let mut dl = Vec::with_capacity(rong as usize * cao as usize * 4);
    for y in 0..cao {
        for x in 0..rong {
            let v = if ((x / o) + (y / o)).is_multiple_of(2) { 255 } else { 40 };
            dl.extend_from_slice(&[v, v, v, 255]);
        }
    }
    AnhRgba8 { rong, cao, dl, srgb: true }
}

/// Dải màu: R tăng theo x, G tăng theo y, B = (x+y) mod 256, alpha giảm theo x.
pub fn dai_mau(rong: u32, cao: u32) -> AnhRgba8 {
    let chia = |v: u32, n: u32| ((v as u64 * 255) / (n.max(2) as u64 - 1)) as u8;
    let mut dl = Vec::with_capacity(rong as usize * cao as usize * 4);
    for y in 0..cao {
        for x in 0..rong {
            let r = chia(x, rong);
            dl.extend_from_slice(&[r, chia(y, cao), ((x + y) % 256) as u8, 255 - r / 2]);
        }
    }
    AnhRgba8 { rong, cao, dl, srgb: true }
}

/// Ảnh nhiễu tất định từ `hat` (splitmix64), mọi kênh kể cả alpha đều ngẫu nhiên.
pub fn nhieu(rong: u32, cao: u32, hat: u64) -> AnhRgba8 {
    let mut s = hat;
    let n = rong as usize * cao as usize * 4;
    let mut dl = Vec::with_capacity(n + 8);
    while dl.len() < n {
        dl.extend_from_slice(&splitmix64(&mut s).to_le_bytes());
    }
    dl.truncate(n);
    AnhRgba8 { rong, cao, dl, srgb: true }
}

/// Bộ sinh số giả ngẫu nhiên splitmix64 (tất định, không cần crate ngoài).
pub fn splitmix64(s: &mut u64) -> u64 {
    *s = s.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *s;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn dung_co_va_tat_dinh() {
        for a in [ban_co(5, 3, 2), dai_mau(7, 4), nhieu(9, 2, 1)] {
            assert_eq!(a.dl.len(), (a.rong * a.cao * 4) as usize);
        }
        assert_eq!(nhieu(4, 4, 7), nhieu(4, 4, 7));
        assert_ne!(nhieu(4, 4, 7), nhieu(4, 4, 8));
        assert_eq!(&ban_co(2, 1, 1).dl[..], &[255, 255, 255, 255, 40, 40, 40, 255]);
    }
}
