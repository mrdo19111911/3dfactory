//! Băm bit của mảng số thực — để test kiểm "chạy lại cho kết quả y hệt" (FNV-1a 64 bit trên bit f32).

/// Băm FNV-1a 64 bit trên byte little-endian của từng `f32` (phân biệt 0.0 và −0.0, NaN theo bit).
pub fn bam_f32(v: &[f32]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for x in v {
        for b in x.to_bits().to_le_bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    h
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn on_dinh_va_nhay() {
        assert_eq!(bam_f32(&[]), 0xcbf2_9ce4_8422_2325);
        assert_eq!(bam_f32(&[1.0, 2.0]), bam_f32(&[1.0, 2.0]));
        assert_ne!(bam_f32(&[1.0, 2.0]), bam_f32(&[2.0, 1.0]));
        assert_ne!(bam_f32(&[0.0]), bam_f32(&[-0.0]));
    }
}
