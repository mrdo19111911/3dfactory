//! Tìm các đoạn đỉnh THẬT SỰ đổi giữa bản đã ghi lên GPU (giữ trên CPU) và bản mới (XEM-8.4) → `KhoLuoi`
//! chỉ ghi những đoạn đó. Thuần (không GPU, không cấp phát): so từng bit theo khối bằng so sánh bộ nhớ.
//!
//! Vì sao so trên CPU: ứng dụng (gắn da, núm mặt) thường gửi cả lưới mỗi khung; so 24 B/đỉnh rẻ hơn nhiều
//! so với chép cùng ngần ấy byte lên GPU, và "không đổi gì" thì ghi 0 byte.

use std::ops::Range;

use crate::kieu::Vec3;

/// Gộp hai đoạn đổi cách nhau ít hơn ngần này đỉnh (bớt số lần `write_buffer`; ghi dư ≤ 64 × 24 B mỗi chỗ hở).
pub const GOP: usize = 64;
/// Cỡ khối so nhanh: khối giống hệt thì bỏ qua cả khối.
const KHOI: usize = 32;

fn byte(v: &[Vec3]) -> &[u8] {
    bytemuck::cast_slice(v)
}

/// Gọi `ra(đoạn)` cho từng đoạn [đầu, cuối) mà (vị trí, pháp) của `cu` khác `moi` (so từng bit), đã gộp các
/// khoảng hở < `gop` đỉnh, theo thứ tự tăng. Cần 4 lát cùng độ dài.
pub fn doan_doi(cu: (&[Vec3], &[Vec3]), moi: (&[Vec3], &[Vec3]), gop: usize, mut ra: impl FnMut(Range<usize>)) {
    let n = moi.0.len();
    debug_assert!(cu.0.len() == n && cu.1.len() == n && moi.1.len() == n, "doan_doi: lệch độ dài");
    let khac = |i: usize| byte(&cu.0[i..i + 1]) != byte(&moi.0[i..i + 1]) || byte(&cu.1[i..i + 1]) != byte(&moi.1[i..i + 1]);
    let mut dang: Option<Range<usize>> = None;
    let mut i = 0;
    while i < n {
        let j = (i + KHOI).min(n);
        if byte(&cu.0[i..j]) == byte(&moi.0[i..j]) && byte(&cu.1[i..j]) == byte(&moi.1[i..j]) {
            i = j;
            continue;
        }
        for k in (i..j).filter(|&k| khac(k)) {
            dang = match dang.take() {
                Some(d) if k - d.end < gop => Some(d.start..k + 1),
                Some(d) => {
                    ra(d);
                    Some(k..k + 1)
                }
                None => Some(k..k + 1),
            };
        }
        i = j;
    }
    if let Some(d) = dang {
        ra(d);
    }
}

#[cfg(test)]
mod thu {
    use super::*;

    fn doan(cu: &[Vec3], moi: &[Vec3], gop: usize) -> Vec<Range<usize>> {
        let mut v = Vec::new();
        doan_doi((cu, cu), (moi, moi), gop, |d| v.push(d));
        v
    }

    #[test]
    fn khong_doi_thi_khong_co_doan() {
        let a: Vec<Vec3> = (0..1000).map(|i| Vec3::splat(i as f32)).collect();
        assert!(doan(&a, &a, GOP).is_empty());
        assert!(doan(&[], &[], GOP).is_empty());
    }

    #[test]
    fn doan_giua_va_gop_cho_ho() {
        let a: Vec<Vec3> = (0..1000).map(|i| Vec3::splat(i as f32)).collect();
        let mut b = a.clone();
        for p in &mut b[400..500] {
            p.x += 1.0;
        }
        assert_eq!(doan(&a, &b, GOP), vec![400..500]);
        b[530].y = -1.0; // hở 30 < 64 → gộp
        b[999].z = 7.0; // hở xa → đoạn riêng
        assert_eq!(doan(&a, &b, GOP), vec![400..531, 999..1000]);
        assert_eq!(doan(&a, &b, 1), vec![400..500, 530..531, 999..1000]);
    }

    #[test]
    fn so_tung_bit_va_chi_phap_doi() {
        let a = vec![Vec3::ZERO; 10];
        let mut b = a.clone();
        b[3].x = -0.0; // khác bit dù == nhau về số
        assert_eq!(doan(&a, &b, 1), vec![3..4]);
        let mut p = a.clone();
        p[9] = Vec3::Y;
        let mut v = Vec::new();
        doan_doi((&a, &a), (&a, &p), GOP, |d| v.push(d));
        assert_eq!(v, vec![9..10]);
    }
}
